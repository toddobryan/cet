//! The constraint grammar and its reader, end to end: a model is written
//! with `#[facet(cet::…)]`, and `Descriptor` reads back what it says.
//!
//! The compile errors are in `tests/ui/` (`compile_fail.rs`).

use std::cmp::Ordering::{Equal, Greater, Less};
use std::collections::{BTreeMap, BTreeSet, HashSet};

use cet::{Constraints, Descriptor, DescriptorError, Email, Password, Problem};
use facet::{Facet, Field, Shape, Type, UserType};
use facet_reflect::Peek;
use googletest::prelude::*;

fn field(shape: &'static Shape, name: &str) -> &'static Field {
    let Type::User(UserType::Struct(st)) = shape.ty else {
        panic!("{shape} is not a struct");
    };
    st.fields
        .iter()
        .find(|field| field.name == name)
        .unwrap_or_else(|| panic!("{shape} has no field {name}"))
}

fn descriptor(shape: &'static Shape, name: &str) -> Descriptor {
    Descriptor::of(field(shape, name)).unwrap()
}

fn no_spaces(text: &str) -> Result<(), String> {
    if text.contains(' ') {
        Err("no spaces".into())
    } else {
        Ok(())
    }
}

#[expect(
    clippy::ref_option,
    reason = "a check sees its field by reference; to see `None`, it takes `&Option<T>`"
)]
fn required(text: &Option<String>) -> Result<(), String> {
    text.as_ref().map(|_| ()).ok_or_else(|| "required".into())
}

/// Every key, on every type it fits.
#[derive(Facet)]
#[facet(cet::unique_together(name, number), cet::unique_together(email, label))]
struct Everything {
    #[facet(cet::min = 1, cet::max = 10)]
    small: u8,
    #[facet(cet::min = -40, cet::max = 60)]
    signed: i32,
    #[facet(cet::min = 0.5)]
    fraction: f64,
    #[facet(cet::min = 5)]
    maybe: Option<u32>,
    #[facet(
        cet::unique,
        cet::min_length = 3,
        cet::max_length = 30,
        cet::pattern = "[a-z]+"
    )]
    name: String,
    #[facet(cet::max_length = 254)]
    email: Email,
    #[facet(cet::min_length = 12)]
    password: Password,
    #[facet(cet::max_length = 20)]
    nickname: Option<String>,
    #[facet(cet::min_items = 1, cet::max_items = 3)]
    tags: Vec<String>,
    #[facet(cet::max_items = 7)]
    days: BTreeSet<u8>,
    #[facet(cet::min_items = 2)]
    hashed: HashSet<String>,
    #[facet(cet::check = no_spaces)]
    label: String,
    #[facet(cet::check = no_spaces)]
    peeled: Option<String>,
    #[facet(cet::check = required)]
    whole: Option<String>,
    #[facet(cet::check = |n: &u32| if n.is_multiple_of(2) { Ok(()) } else { Err("even, please".into()) })]
    even: u32,
    #[facet(cet::check = not_empty)]
    listed: Vec<String>,
    #[facet(cet::check = not_empty)]
    maybe_listed: Option<Vec<String>>,
    #[facet(cet::check = |text: &String| if text.is_empty() { Err("empty".into()) } else { Ok(()) })]
    owned: String,
    #[facet(cet::readonly, cet::computed)]
    created_at: u64,
    number: u32,
}

fn not_empty(items: &[String]) -> Result<(), String> {
    if items.is_empty() {
        Err("at least one".into())
    } else {
        Ok(())
    }
}

const EVERYTHING: &Shape = Everything::SHAPE;

// ----- Ordered -------------------------------------------------------------

#[gtest]
fn a_bound_is_a_value_of_the_fields_type() {
    let Some(Constraints::Ordered { min, max }) = descriptor(EVERYTHING, "small").constraints
    else {
        panic!("not ordered")
    };
    let (min, max) = (min.unwrap(), max.unwrap());
    expect_that!(min.peek().shape(), eq(u8::SHAPE));
    expect_that!(*min.peek().get::<u8>().unwrap(), eq(1));
    expect_that!(*max.peek().get::<u8>().unwrap(), eq(10));
}

#[gtest]
fn a_bound_compares_as_bound_cmp_value() {
    let Some(Constraints::Ordered { min, max }) = descriptor(EVERYTHING, "small").constraints
    else {
        panic!("not ordered")
    };
    let (min, max) = (min.unwrap(), max.unwrap());
    expect_that!(min.partial_cmp(Peek::new(&0u8)), some(eq(Greater)));
    expect_that!(min.partial_cmp(Peek::new(&1u8)), some(eq(Equal)));
    expect_that!(max.partial_cmp(Peek::new(&11u8)), some(eq(Less)));
}

#[gtest]
fn a_negative_bound_on_a_signed_field() {
    let Some(Constraints::Ordered { min, .. }) = descriptor(EVERYTHING, "signed").constraints
    else {
        panic!("not ordered")
    };
    expect_that!(*min.unwrap().peek().get::<i32>().unwrap(), eq(-40));
}

#[gtest]
fn a_float_bound_has_no_order_with_nan() {
    let Some(Constraints::Ordered { min, max }) = descriptor(EVERYTHING, "fraction").constraints
    else {
        panic!("not ordered")
    };
    expect_that!(max.is_none(), eq(true));
    let min = min.unwrap();
    expect_that!(min.partial_cmp(Peek::new(&0.25f64)), some(eq(Greater)));
    expect_that!(min.partial_cmp(Peek::new(&f64::NAN)), none());
}

#[gtest]
fn a_bound_on_an_option_is_the_type_inside_it() {
    let Some(Constraints::Ordered { min, .. }) = descriptor(EVERYTHING, "maybe").constraints else {
        panic!("not ordered")
    };
    let min = min.unwrap();
    expect_that!(min.peek().shape(), eq(u32::SHAPE));
    expect_that!(min.partial_cmp(Peek::new(&9u32)), some(eq(Less)));
}

#[test]
#[should_panic(
    expected = "a `cet` bound of type `u32` was compared with a value of type `Option<u32>`"
)]
fn comparing_a_bound_with_the_option_panics() {
    let Some(Constraints::Ordered { min, .. }) = descriptor(EVERYTHING, "maybe").constraints else {
        panic!("not ordered")
    };
    let _ = min.unwrap().partial_cmp(Peek::new(&Some(9u32)));
}

#[gtest]
fn a_bound_debugs_as_its_value() {
    let Some(Constraints::Ordered { min, .. }) = descriptor(EVERYTHING, "small").constraints else {
        panic!("not ordered")
    };
    expect_that!(format!("{:?}", min.unwrap()), eq("Bound(1)"));
}

// ----- Text ----------------------------------------------------------------

#[gtest]
fn text_constraints_read_back() {
    let constraints = descriptor(EVERYTHING, "name").constraints;
    let Some(Constraints::Text {
        min_length,
        max_length,
        pattern,
    }) = constraints
    else {
        panic!("not text")
    };
    expect_that!(min_length, some(eq(3)));
    expect_that!(max_length, some(eq(30)));
    expect_that!(pattern, some(eq("[a-z]+")));
}

#[gtest]
fn email_password_and_an_optional_string_are_text() {
    for (name, expected) in [("email", 254), ("nickname", 20)] {
        let Some(Constraints::Text { max_length, .. }) = descriptor(EVERYTHING, name).constraints
        else {
            panic!("{name} is not text")
        };
        expect_that!(max_length, some(eq(expected)));
    }
    let Some(Constraints::Text { min_length, .. }) = descriptor(EVERYTHING, "password").constraints
    else {
        panic!("password is not text")
    };
    expect_that!(min_length, some(eq(12)));
}

// ----- Collection ----------------------------------------------------------

#[gtest]
fn a_vec_and_both_sets_are_collections() {
    let items = |name| match descriptor(EVERYTHING, name).constraints {
        Some(Constraints::Collection {
            min_items,
            max_items,
        }) => (min_items, max_items),
        other => panic!("{name}: {other:?}"),
    };
    expect_that!(items("tags"), eq((Some(1), Some(3))));
    expect_that!(items("days"), eq((None, Some(7))));
    expect_that!(items("hashed"), eq((Some(2), None)));
}

// ----- check ---------------------------------------------------------------

#[gtest]
fn a_check_is_called_with_the_fields_value() {
    let check = descriptor(EVERYTHING, "label").validator.unwrap();
    expect_that!(
        check.call(Peek::new(&"a b".to_string())),
        err(eq("no spaces"))
    );
    expect_that!(check.call(Peek::new(&"ab".to_string())), ok(eq(&())));
    expect_that!(check.field_type(), eq(String::SHAPE));
    expect_that!(format!("{check:?}"), eq("Check(on String)"));
}

#[gtest]
fn a_check_taking_the_inner_type_skips_none() {
    let check = descriptor(EVERYTHING, "peeled").validator.unwrap();
    expect_that!(
        check.call(Peek::new(&Some("a b".to_string()))),
        err(eq("no spaces"))
    );
    expect_that!(check.call(Peek::new(&None::<String>)), ok(eq(&())));
}

#[gtest]
fn a_check_taking_the_option_sees_none() {
    let check = descriptor(EVERYTHING, "whole").validator.unwrap();
    expect_that!(check.call(Peek::new(&None::<String>)), err(eq("required")));
    expect_that!(check.call(Peek::new(&Some(String::new()))), ok(eq(&())));
}

#[gtest]
fn a_closure_is_a_check() {
    let check = descriptor(EVERYTHING, "even").validator.unwrap();
    expect_that!(check.call(Peek::new(&3u32)), err(eq("even, please")));
    expect_that!(check.call(Peek::new(&4u32)), ok(eq(&())));
}

#[gtest]
fn a_check_on_a_vec_may_take_a_slice() {
    let listed = descriptor(EVERYTHING, "listed").validator.unwrap();
    expect_that!(
        listed.call(Peek::new(&Vec::<String>::new())),
        err(eq("at least one"))
    );
    expect_that!(listed.call(Peek::new(&vec!["a".to_string()])), ok(eq(&())));
    let maybe = descriptor(EVERYTHING, "maybe_listed").validator.unwrap();
    expect_that!(
        maybe.call(Peek::new(&Some(Vec::<String>::new()))),
        err(eq("at least one"))
    );
    expect_that!(maybe.call(Peek::new(&None::<Vec<String>>)), ok(eq(&())));
}

#[gtest]
fn a_check_on_a_string_may_take_the_string() {
    let owned = descriptor(EVERYTHING, "owned").validator.unwrap();
    expect_that!(owned.call(Peek::new(&String::new())), err(eq("empty")));
    expect_that!(owned.field_type(), eq(String::SHAPE));
}

#[test]
#[should_panic(
    expected = "a `cet` check on a field of type `Option<String>` was called with a value of type `String`"
)]
fn a_check_on_an_option_called_with_the_inner_value_panics() {
    let check = descriptor(EVERYTHING, "peeled").validator.unwrap();
    let _ = check.call(Peek::new(&"a b".to_string()));
}

#[test]
#[should_panic(
    expected = "a `cet` check on a field of type `String` was called with a value of type `u8`"
)]
fn a_check_called_with_another_type_panics() {
    let check = descriptor(EVERYTHING, "label").validator.unwrap();
    let _ = check.call(Peek::new(&3u8));
}

// ----- Flags and the struct ------------------------------------------------

#[gtest]
fn flags_read_back() {
    let name = descriptor(EVERYTHING, "name");
    expect_that!(
        (name.unique, name.readonly, name.computed),
        eq((true, false, false))
    );
    let created = descriptor(EVERYTHING, "created_at");
    expect_that!(
        (created.unique, created.readonly, created.computed),
        eq((false, true, true))
    );
    expect_that!(created.constraints.is_none(), eq(true));
}

#[gtest]
fn a_field_without_keys_has_an_empty_descriptor() {
    let number = descriptor(EVERYTHING, "number");
    expect_that!(number.constraints.is_none(), eq(true));
    expect_that!(number.validator.is_none(), eq(true));
    expect_that!(
        (number.unique, number.readonly, number.computed),
        eq((false, false, false))
    );
}

#[gtest]
fn unique_together_lists_read_back_in_order() {
    expect_that!(
        Descriptor::of_struct(EVERYTHING),
        elements_are![
            eq(&["name", "number"].as_slice()),
            eq(&["email", "label"].as_slice())
        ]
    );
}

#[gtest]
fn a_struct_without_unique_together_has_none() {
    expect_that!(Descriptor::of_struct(u8::SHAPE), is_empty());
}

// ----- An alias, a generic struct, a type of your own ----------------------

mod aliased {
    use cet as rules;
    use facet::Facet;

    #[derive(Facet)]
    pub(super) struct Aliased {
        #[facet(rules::max = 3)]
        pub(super) n: u8,
    }

    // `rules` is only reached through the derive's expansion.
    const _: () = {
        let _ = rules::Password::new;
    };
}

#[gtest]
fn an_alias_still_stores_cet() {
    let Some(Constraints::Ordered { max, .. }) =
        descriptor(aliased::Aliased::SHAPE, "n").constraints
    else {
        panic!("not ordered")
    };
    expect_that!(*max.unwrap().peek().get::<u8>().unwrap(), eq(3));
}

#[derive(Facet)]
#[facet(cet::unique_together(items, n))]
struct Page<T> {
    #[facet(cet::max_items = 50)]
    items: Vec<T>,
    #[facet(cet::min = 1)]
    n: u32,
}

#[gtest]
fn a_generic_struct_takes_constraints() {
    let shape = Page::<String>::SHAPE;
    let Some(Constraints::Collection { max_items, .. }) = descriptor(shape, "items").constraints
    else {
        panic!("not a collection")
    };
    expect_that!(max_items, some(eq(50)));
    expect_that!(
        Descriptor::of_struct(shape),
        elements_are![eq(&["items", "n"].as_slice())]
    );
}

#[derive(Facet, Clone, Copy, Debug, PartialEq, PartialOrd)]
struct Minutes(u32);

impl cet::Constrained for Minutes {
    type Kind = cet::kind::Ordered;
    type Value = Self;
}

#[derive(Facet)]
struct Quiz {
    #[facet(cet::min = Minutes(5), cet::max = Minutes(90))]
    time_limit: Option<Minutes>,
}

#[gtest]
fn a_type_of_your_own_takes_bounds_of_itself() {
    let Some(Constraints::Ordered { min, max }) = descriptor(Quiz::SHAPE, "time_limit").constraints
    else {
        panic!("not ordered")
    };
    expect_that!(
        min.unwrap().partial_cmp(Peek::new(&Minutes(3))),
        some(eq(Greater))
    );
    expect_that!(
        *max.unwrap().peek().get::<Minutes>().unwrap(),
        eq(Minutes(90))
    );
}

// ----- What compiles but cannot hold ---------------------------------------

// clippy's `duplicated_attributes` (1.100 on) flags the repeated keys below,
// which are the point.
#[expect(
    clippy::duplicated_attributes,
    reason = "a key written twice is what `Descriptor::of` must refuse"
)]
#[derive(Facet)]
struct Broken {
    #[facet(cet::min = 1, cet::min = 2)]
    repeated: u8,
    #[facet(cet::unique, cet::unique)]
    repeated_flag: u8,
    #[facet(cet::min = 5, cet::max = 2)]
    crossed: u8,
    #[facet(cet::min = 3, cet::max = 3)]
    exactly_three: u8,
    #[facet(cet::min_length = 3, cet::max_length = 3)]
    exactly_three_long: String,
    #[facet(cet::min_items = 2, cet::max_items = 2)]
    exactly_two_items: Vec<u8>,
    #[facet(cet::min_length = 10, cet::max_length = 2)]
    crossed_length: String,
    #[facet(cet::min_items = 4, cet::max_items = 1)]
    crossed_items: Vec<u8>,
    #[facet(cet::max = f64::NAN)]
    nan: f64,
}

fn problem(name: &str) -> Problem {
    Descriptor::of(field(Broken::SHAPE, name))
        .unwrap_err()
        .problem
}

#[gtest]
fn a_key_written_twice_is_refused() {
    expect_that!(problem("repeated"), eq(&Problem::Repeated { key: "min" }));
    expect_that!(
        problem("repeated_flag"),
        eq(&Problem::Repeated { key: "unique" })
    );
    expect_that!(
        problem("repeated").to_string(),
        eq("`cet::min` is written twice")
    );
}

#[gtest]
fn a_min_above_its_max_is_refused() {
    let error = Descriptor::of(field(Broken::SHAPE, "crossed")).unwrap_err();
    expect_that!(
        error.to_string(),
        eq("`crossed`: `cet::min = 5` is above `cet::max = 2`, so no value can satisfy both")
    );
}

#[gtest]
fn a_min_equal_to_its_max_is_one_value() {
    expect_that!(
        Descriptor::of(field(Broken::SHAPE, "exactly_three")).is_ok(),
        eq(true)
    );
}

#[gtest]
fn a_length_or_a_count_equal_to_its_max_is_one_value() {
    expect_that!(
        Descriptor::of(field(Broken::SHAPE, "exactly_three_long")).is_ok(),
        eq(true)
    );
    expect_that!(
        Descriptor::of(field(Broken::SHAPE, "exactly_two_items")).is_ok(),
        eq(true)
    );
}

#[gtest]
fn crossed_lengths_and_item_counts_are_refused() {
    expect_that!(
        problem("crossed_length").to_string(),
        eq("`cet::min_length = 10` is above `cet::max_length = 2`, so no value can satisfy both")
    );
    expect_that!(
        problem("crossed_items").to_string(),
        eq("`cet::min_items = 4` is above `cet::max_items = 1`, so no value can satisfy both")
    );
}

#[gtest]
fn a_nan_bound_is_refused() {
    expect_that!(
        problem("nan").to_string(),
        eq("`cet::max = NaN` cannot be compared with any value, so every value would break it")
    );
}

// ----- A type of your own that no reader can measure ----------------------

/// Text, but not `transparent`: a reader sees a struct with a field `0`.
#[derive(Facet)]
struct Opaque(String);

impl cet::Constrained for Opaque {
    type Kind = cet::kind::Text;
    type Value = Self;
}

/// Text, and `transparent`: a reader sees through it to the `String`.
#[derive(Facet)]
#[facet(transparent)]
struct Markdown(String);

impl cet::Constrained for Markdown {
    type Kind = cet::kind::Text;
    type Value = Self;
}

/// A collection, but not `transparent`.
#[derive(Facet)]
struct Steps(Vec<String>);

impl cet::Constrained for Steps {
    type Kind = cet::kind::Collection;
    type Value = Self;
}

#[derive(Facet)]
struct Notes {
    #[facet(cet::max_length = 10)]
    opaque: Opaque,
    #[facet(cet::pattern = "[a-z]+")]
    opaque_pattern: Option<Opaque>,
    #[facet(cet::max_length = 10)]
    markdown: Option<Markdown>,
    #[facet(cet::min_items = 1)]
    steps: Steps,
}

#[gtest]
fn text_a_reader_cannot_read_is_refused() {
    expect_that!(
        Descriptor::of(field(Notes::SHAPE, "opaque"))
            .unwrap_err()
            .to_string(),
        eq(
            "`opaque`: `cet::max_length` is on a `Opaque`, whose text a reader cannot read: \
            it must be a `String`, or `#[facet(transparent)]` over one"
        )
    );
    expect_that!(
        problem_of(Notes::SHAPE, "opaque_pattern"),
        eq(&Problem::Unreadable {
            key: "pattern",
            ty: "Option<Opaque>".into()
        })
    );
}

#[gtest]
fn transparent_text_is_read_through() {
    expect_that!(
        Descriptor::of(field(Notes::SHAPE, "markdown")).is_ok(),
        eq(true)
    );
}

#[gtest]
fn items_a_reader_cannot_count_are_refused() {
    expect_that!(
        Descriptor::of(field(Notes::SHAPE, "steps"))
            .unwrap_err()
            .to_string(),
        eq(
            "`steps`: `cet::min_items` is on a `Steps`, whose items a reader cannot count: \
            facet must see it as a list or a set, or it must be `#[facet(transparent)]` over one"
        )
    );
}

fn problem_of(shape: &'static Shape, name: &str) -> Problem {
    Descriptor::of(field(shape, name)).unwrap_err().problem
}

// ----- verify --------------------------------------------------------------

#[derive(Facet)]
struct Course {
    #[facet(cet::max_length = 3, cet::min_length = 5)]
    code: String,
    units: Vec<Unit>,
    head: Option<Box<Teacher>>,
    rooms_by_code: BTreeMap<String, Room>,
}

/// Reached only as a map's value.
#[derive(Facet)]
struct Room {
    #[facet(cet::min = 9, cet::max = 1)]
    seats: u8,
}

#[derive(Facet)]
#[repr(u8)]
#[allow(dead_code)]
enum Unit {
    Reading {
        pages: u32,
    },
    Quiz {
        #[facet(cet::min = 10, cet::max = 1)]
        questions: u8,
    },
}

#[derive(Facet)]
struct Teacher {
    #[facet(cet::min_items = 2, cet::max_items = 1)]
    rooms: Vec<String>,
    // A cycle: verify reads each type once.
    mentor: Option<Box<Teacher>>,
}

#[gtest]
fn verify_finds_every_error_in_every_nested_type() {
    let errors = Descriptor::verify(Course::SHAPE).unwrap_err();
    expect_that!(
        errors
            .iter()
            .map(DescriptorError::to_string)
            .collect::<Vec<_>>(),
        elements_are![
            eq(
                "`Course.code`: `cet::min_length = 5` is above `cet::max_length = 3`, so no value can satisfy both"
            ),
            eq(
                "`Unit::Quiz.questions`: `cet::min = 10` is above `cet::max = 1`, so no value can satisfy both"
            ),
            eq(
                "`Teacher.rooms`: `cet::min_items = 2` is above `cet::max_items = 1`, so no value can satisfy both"
            ),
            eq(
                "`Room.seats`: `cet::min = 9` is above `cet::max = 1`, so no value can satisfy both"
            ),
        ]
    );
}

#[gtest]
fn verify_passes_a_sound_model() {
    expect_that!(Descriptor::verify(EVERYTHING), ok(eq(&())));
}
