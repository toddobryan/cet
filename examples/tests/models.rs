//! The examples read back, as a reader (formoxus, `ithell`) would read them.
//!
//! 1. Every model passes `FieldDescriptor::verify` and
//!    `StorageDescriptor::verify`: the test an app writes once, listing its
//!    models, to find what compiles but cannot hold.
//! 2. The interesting constraints read back typed.
//! 3. A small reader, `problems`, applies them to values through `Peek`
//!    alone, to show the API end to end. Its wording is its own: `cet` says
//!    what is true of the data, and each reader says it to its users.

use std::cmp::Ordering::{Greater, Less};
use std::collections::BTreeSet;

use cet::{Constraints, Email, FieldDescriptor, Password};
use cet_examples::apcsp::{self, Date};
use cet_examples::formoxus::{self, TimeLimit, Weekday};
use cet_storage::StorageDescriptor;
use facet::{Facet, Field, Shape, Type, UserType};
use facet_reflect::Peek;
use googletest::prelude::*;

fn fields(shape: &'static Shape) -> &'static [Field] {
    match shape.ty {
        Type::User(UserType::Struct(st)) => st.fields,
        _ => panic!("{shape} is not a struct"),
    }
}

fn field(shape: &'static Shape, name: &str) -> &'static Field {
    fields(shape)
        .iter()
        .find(|field| field.name == name)
        .unwrap_or_else(|| panic!("{shape} has no field {name}"))
}

fn descriptor(shape: &'static Shape, name: &str) -> FieldDescriptor {
    FieldDescriptor::of(field(shape, name)).unwrap()
}

/// What a reader applies to one struct value, as messages. Top-level fields
/// only; formoxus walks nested ones as it builds a form.
fn problems<'a, T: Facet<'a>>(value: &'a T) -> Vec<String> {
    let value = Peek::new(value).into_struct().unwrap();
    let mut problems = Vec::new();
    for field in fields(T::SHAPE) {
        let descriptor = FieldDescriptor::of(field).unwrap();
        let whole = value.field_by_name(field.name).unwrap();
        // Decision C: a constraint applies to the value when there is one.
        let present = match whole.into_option() {
            Ok(option) => option.value(),
            Err(_) => Some(whole),
        };
        let mut say = |message: String| problems.push(format!("{}: {message}", field.name));
        if let (Some(constraints), Some(value)) = (descriptor.constraints, present) {
            match constraints {
                Constraints::Ordered { min, max } => {
                    if let Some(min) = min
                        && min.partial_cmp(value) == Some(Greater)
                    {
                        say(format!("at least {:?}", min.peek()));
                    }
                    if let Some(max) = max
                        && max.partial_cmp(value) == Some(Less)
                    {
                        say(format!("at most {:?}", max.peek()));
                    }
                }
                Constraints::Text {
                    min_length,
                    max_length,
                    // A reader brings its own regex engine; formoxus uses
                    // `regress`, the one `cet` checks patterns with.
                    pattern: _,
                } => {
                    // `FieldDescriptor::of` refused a text type a reader
                    // cannot read this way (`Problem::Unreadable`).
                    let text = value.innermost_peek().as_str().unwrap();
                    let length = text.chars().count();
                    if min_length.is_some_and(|min| length < min) {
                        say(format!("at least {} characters", min_length.unwrap()));
                    }
                    if max_length.is_some_and(|max| length > max) {
                        say(format!("at most {} characters", max_length.unwrap()));
                    }
                }
                Constraints::Collection {
                    min_items,
                    max_items,
                } => {
                    let inner = value.innermost_peek();
                    let count = match inner.into_list_like() {
                        Ok(list) => list.len(),
                        Err(_) => inner.into_set().unwrap().len(),
                    };
                    if min_items.is_some_and(|min| count < min) {
                        say(format!("at least {} items", min_items.unwrap()));
                    }
                    if max_items.is_some_and(|max| count > max) {
                        say(format!("at most {} items", max_items.unwrap()));
                    }
                }
            }
        }
        // Decision G: the model's own check runs after the constraints, on
        // the whole field, `Option` and all.
        if let Some(check) = descriptor.validator
            && let Err(message) = check.call(whole)
        {
            say(message);
        }
    }
    problems
}

// ----- 1. Every model verifies ---------------------------------------------

#[gtest]
fn every_model_verifies() {
    let models: [&'static Shape; 13] = [
        apcsp::User::SHAPE,
        apcsp::Credentials::SHAPE,
        apcsp::Student::SHAPE,
        apcsp::Period::SHAPE,
        apcsp::Term::SHAPE,
        apcsp::Section::SHAPE,
        apcsp::TeacherRoom::SHAPE,
        apcsp::AssignmentVersion::SHAPE,
        apcsp::IsAssignedTo::SHAPE,
        formoxus::Feedback::SHAPE,
        formoxus::Account::SHAPE,
        formoxus::Quiz::SHAPE,
        formoxus::Signup::SHAPE,
    ];
    for model in models {
        expect_that!(FieldDescriptor::verify(model), ok(eq(&())), "{model}");
        expect_that!(StorageDescriptor::verify(model), ok(eq(&())), "{model}");
    }
    // Reached through the models above, so verified too: `Name`, `Assignment`,
    // `AssignmentData`, `AssignmentSettings`, `AssignmentLatePolicy`,
    // `QuestionData`, `AnswerChoice`, `QuizSection`, `TimeLimit`.
    expect_that!(
        FieldDescriptor::verify(formoxus::Meeting::SHAPE),
        ok(eq(&()))
    );
    expect_that!(
        FieldDescriptor::verify(formoxus::Recipe::SHAPE),
        ok(eq(&()))
    );
    expect_that!(FieldDescriptor::verify(formoxus::Post::SHAPE), ok(eq(&())));
}

// ----- 2. Read back --------------------------------------------------------

#[gtest]
fn a_storage_assertion_became_a_bound() {
    // apcsp: `#[surreal_table(type = "int", assertion = "$value >= 1")]`.
    let Some(Constraints::Ordered { min, max }) =
        descriptor(apcsp::AssignmentVersion::SHAPE, "number").constraints
    else {
        panic!("not ordered")
    };
    expect_that!(*min.unwrap().peek().get::<u32>().unwrap(), eq(1));
    expect_that!(max.is_none(), eq(true));
}

#[gtest]
fn a_bound_may_be_a_const_expression() {
    let Some(Constraints::Ordered { max, .. }) =
        descriptor(apcsp::AssignmentSettings::SHAPE, "time_limit_secs").constraints
    else {
        panic!("not ordered")
    };
    expect_that!(*max.unwrap().peek().get::<u32>().unwrap(), eq(86_400));
}

#[gtest]
fn a_bound_of_an_apps_own_type_is_of_that_type() {
    let Some(Constraints::Ordered { min, .. }) =
        descriptor(apcsp::Student::SHAPE, "date_of_birth").constraints
    else {
        panic!("not ordered")
    };
    let min = min.unwrap();
    expect_that!(
        min.partial_cmp(Peek::new(&Date::ymd(1989, 12, 31))),
        some(eq(Greater))
    );
    expect_that!(
        min.partial_cmp(Peek::new(&Date::ymd(2008, 5, 1))),
        some(eq(Less))
    );
}

#[gtest]
fn a_storage_unique_together_became_a_key() {
    // apcsp: `unique_together(fields(assignment, number))`.
    expect_that!(
        StorageDescriptor::unique_together(apcsp::AssignmentVersion::SHAPE),
        elements_are![eq(&["assignment", "number"].as_slice())]
    );
}

#[gtest]
fn flags_are_carried_for_the_store() {
    let flags = |shape, name| {
        let storage = StorageDescriptor::of(field(shape, name)).unwrap();
        (storage.unique, storage.readonly, storage.computed)
    };
    expect_that!(
        flags(apcsp::User::SHAPE, "created_at"),
        eq((false, true, true))
    );
    expect_that!(
        flags(apcsp::TeacherRoom::SHAPE, "primary_for"),
        eq((true, false, true))
    );
}

#[gtest]
fn a_text_type_of_the_apps_own_takes_lengths() {
    let Some(Constraints::Text { max_length, .. }) =
        descriptor(apcsp::AnswerChoice::SHAPE, "text").constraints
    else {
        panic!("not text")
    };
    expect_that!(max_length, some(eq(2000)));
}

// ----- 3. Applied to values ------------------------------------------------

#[gtest]
fn feedback_out_of_range() {
    let feedback = formoxus::Feedback {
        satisfaction: 0,
        hours_a_week: 20.5,
        loudness: 10,
    };
    expect_that!(
        problems(&feedback),
        elements_are![
            eq("satisfaction: at least 1"),
            eq("hours_a_week: at most 20.0")
        ]
    );
}

#[gtest]
fn an_empty_option_is_never_checked() {
    let settings = apcsp::AssignmentSettings {
        late_policy: apcsp::AssignmentLatePolicy::Accept,
        time_limit_secs: None,
        attempts_allowed: None,
    };
    expect_that!(problems(&settings), is_empty());
    let settings = apcsp::AssignmentSettings {
        time_limit_secs: Some(10),
        attempts_allowed: Some(0),
        ..settings
    };
    expect_that!(
        problems(&settings),
        elements_are![
            eq("time_limit_secs: at least 30"),
            eq("attempts_allowed: at least 1")
        ]
    );
}

#[gtest]
fn an_optional_password_is_measured_when_given() {
    let account = |new_password: Option<&str>| formoxus::Account {
        email: Email::new("a@b.co").unwrap(),
        new_password: new_password.map(|text| Password::new(text.into())),
        current_password: Password::new("old".into()),
    };
    expect_that!(problems(&account(None)), is_empty());
    expect_that!(
        problems(&account(Some("short"))),
        elements_are![eq("new_password: at least 12 characters")]
    );
}

#[gtest]
fn a_set_is_counted() {
    let meeting = formoxus::Meeting {
        name: "Standup".into(),
        days: BTreeSet::from([
            Weekday::Monday,
            Weekday::Tuesday,
            Weekday::Wednesday,
            Weekday::Thursday,
        ]),
    };
    expect_that!(
        problems(&meeting),
        elements_are![eq("days: at most 3 items")]
    );
}

#[gtest]
fn a_check_sees_its_whole_field() {
    let signup = formoxus::Signup {
        email: Email::new("a@b.co").unwrap(),
        password: Password::new("long enough, really".into()),
        bio: String::new(),
        agreed: false,
    };
    expect_that!(
        problems(&signup),
        elements_are![eq("agreed: You must agree to the terms to sign up.")]
    );
    let recipe = formoxus::Recipe {
        name: "Toast".into(),
        steps: vec!["Toast the bread.".into(), "x".repeat(201)],
    };
    expect_that!(
        problems(&recipe),
        elements_are![eq("steps: Step 2 is longer than 200 characters.")]
    );
}

#[gtest]
fn a_bound_of_an_apps_own_type_is_applied() {
    let quiz = formoxus::Quiz {
        title: "Unit 1".into(),
        sections: vec![formoxus::QuizSection::Drawn {
            how_many: 0,
            pool: vec![],
        }],
        time_limit: Some(TimeLimit(4 * 3600)),
    };
    // `sections`' own constraints hold; the section's fields are a nested
    // reader's business, which `problems` is not.
    expect_that!(
        problems(&quiz),
        elements_are![eq("time_limit: at most TimeLimit(10800)")]
    );
}
