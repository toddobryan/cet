//! Models from formoxus's gallery (`formoxus/examples/src/examples/`), with
//! the facts about their data moved out of `form!` and onto the model.
//!
//! The rule for what moves (`CET_PLAN.md` decisions K to Q): what is true of
//! the data wherever it goes moves to the model as `cet::`; how a form shows
//! it (`label`, `widget`, `step`, `help_text`, `choices`) stays in `form!`.
//! Each model quotes the `form!` entries it replaces.

use std::collections::BTreeSet;

use cet::{Email, Password};
use facet::Facet;

/// The sliders example's `Feedback`.
///
/// Was in `form!`: `satisfaction => { widget: range, min: 1, max: 5 }`,
/// `hours_a_week => { widget: range, min: 0.0, max: 20.0, step: 0.5 }`,
/// `loudness => { widget: range, min: 0, max: 10 }`. The bounds move; the
/// widget and the step stay in `form!`, being how a form shows the value.
///
/// DECISION: a bound is a value of the field's own type, so on an `f64` it
/// is written `0.0`, not `0`. `cet::min = 0` on an `f64` is rustc's
/// "expected `f64`, found integer", with "use a float literal: `0.0`".
/// `form!` accepted `min: 0` there; the model is stricter, and the error
/// says exactly what to write.
#[derive(Facet, Clone, Debug, PartialEq)]
pub struct Feedback {
    #[facet(cet::min = 1, cet::max = 5)]
    pub satisfaction: u8,
    #[facet(cet::min = 0.0, cet::max = 20.0)]
    pub hours_a_week: f64,
    #[facet(cet::max = 10)]
    pub loudness: u8,
}

/// The account example's `Account`.
///
/// Was in `form!`: `new_password? => { min_length: 12, help_text: … }`. The
/// length moves; the help text stays. On an `Option<Password>`, the length
/// applies only when there is a value, so leaving the field blank still
/// means "keep the current one" (decision C).
#[derive(Facet, Clone, Debug, PartialEq)]
pub struct Account {
    pub email: Email,
    #[facet(cet::min_length = 12)]
    pub new_password: Option<Password>,
    pub current_password: Password,
}

/// The sets example's `Weekday`.
#[derive(Facet, Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
#[repr(u8)]
pub enum Weekday {
    Monday,
    Tuesday,
    Wednesday,
    Thursday,
    Friday,
}

/// The sets example's `Meeting`.
///
/// Was in `form!`: `days => { widget: checkboxes, min_items: 1, max_items: 3
/// }`. The counts move to the set itself.
#[derive(Facet, Clone, Debug, PartialEq)]
pub struct Meeting {
    #[facet(cet::min_length = 1)]
    pub name: String,
    #[facet(cet::min_items = 1, cet::max_items = 3)]
    pub days: BTreeSet<Weekday>,
}

/// The sets example's `Post`.
///
/// shown: `max_items` on a set of strings, and `max_length` on the title.
#[derive(Facet, Clone, Debug, PartialEq)]
pub struct Post {
    #[facet(cet::max_length = 120)]
    pub title: String,
    #[facet(cet::max_items = 5)]
    pub tags: BTreeSet<String>,
}

/// The lists example's `Quiz`.
#[derive(Facet, Clone, Debug, PartialEq)]
pub struct Quiz {
    #[facet(cet::min_length = 1)]
    pub title: String,
    #[facet(cet::min_items = 1)]
    pub sections: Vec<QuizSection>,
    #[facet(cet::max = TimeLimit::hours(3))]
    pub time_limit: Option<TimeLimit>,
}

/// The lists example's `Section`, a quiz section of one of two kinds.
///
/// Was in `form!`: `sections[].$Section::Drawn.how_many => { min: 1 }`, a
/// path through a list, an enum and a variant to reach one field. On the
/// model it is written on the field itself.
///
/// shown: a drawn section draws from a pool of at least one question.
#[derive(Facet, Clone, Debug, PartialEq)]
#[repr(u8)]
pub enum QuizSection {
    InOrder {
        #[facet(cet::min_items = 1)]
        questions: Vec<String>,
    },
    Drawn {
        #[facet(cet::min = 1)]
        how_many: u8,
        #[facet(cet::min_items = 1)]
        pool: Vec<String>,
    },
}

/// The lists example's `Recipe`.
///
/// shown: a recipe has a step, and each step is a line, not an essay. A
/// list's ITEMS cannot be constrained from the field (`max_length` on a
/// `Vec<String>` is the kind error); that would be a constraint on a type,
/// which `cet` does not have yet (decision D). A `check` on the list can
/// say it instead.
#[derive(Facet, Clone, Debug, PartialEq)]
pub struct Recipe {
    #[facet(cet::min_length = 1, cet::max_length = 80)]
    pub name: String,
    #[facet(cet::min_items = 1, cet::check = steps_are_short)]
    pub steps: Vec<String>,
}

/// `Recipe::steps`'s check: every step fits on a line.
pub fn steps_are_short(steps: &[String]) -> Result<(), String> {
    match steps.iter().position(|step| step.chars().count() > 200) {
        Some(at) => Err(format!("Step {} is longer than 200 characters.", at + 1)),
        None => Ok(()),
    }
}

/// The basics example's `Signup`.
///
/// Was in `form!`: only widgets (`email`, `password`, `textarea`), which stay
/// there. The model gains what was never written anywhere: the bio's length,
/// and that agreeing to the terms is not optional.
///
/// DECISION (G): `check` takes any field, whatever its kind, a `bool`
/// included, which has no kind and so no other constraint.
#[derive(Facet, Clone, Debug, PartialEq)]
pub struct Signup {
    pub email: Email,
    #[facet(cet::min_length = 12)]
    pub password: Password,
    #[facet(cet::max_length = 500)]
    pub bio: String,
    #[facet(cet::check = must_agree)]
    pub agreed: bool,
}

/// `Signup::agreed`'s check.
pub fn must_agree(agreed: &bool) -> Result<(), String> {
    if *agreed {
        Ok(())
    } else {
        Err("You must agree to the terms to sign up.".into())
    }
}

/// The app types example's `TimeLimit`: seconds, typed by the user as
/// `1h15m`. How a form reads and writes it is formoxus's `TimeLimitField`;
/// what values are legal is the model's.
///
/// DECISION (A, N): `TimeLimit` opts in to `min` and `max` as an ordered
/// type, and its bounds are `TimeLimit`s, written with a `const fn` so a
/// bound reads `TimeLimit::hours(3)`, not `TimeLimit(10800)`.
#[derive(Facet, Clone, Copy, Debug, PartialEq, PartialOrd)]
pub struct TimeLimit(pub u32);

impl TimeLimit {
    pub const fn hours(hours: u32) -> Self {
        Self(hours * 3600)
    }
}

impl cet::Constrained for TimeLimit {
    type Kind = cet::kind::Ordered;
    type Value = Self;
}
