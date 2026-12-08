//! Models from apcsp (`apcsp-dioxus/crates/models`), with what their
//! `#[surreal_table(…)]` attributes and doc comments say about the data
//! written as `cet` constraints instead, and what they say about storing it
//! as `cet-storage` keys.
//!
//! apcsp's own types that are not models (`RecordId`, `Ref<T>`, chrono's
//! dates) are replaced by small stand-ins at the bottom, so this crate
//! depends on `facet`, `cet` and `cet-storage` alone, as a models crate
//! would. Each model says which of its constraints apcsp states today
//! ("apcsp:") and which are added to show a key ("shown:").

use std::marker::PhantomData;

use cet::{Email, Password};
use facet::Facet;

// ----- Users ---------------------------------------------------------------

/// apcsp's `users::User`.
///
/// apcsp: `username` and `email` are `#[surreal_table(unique)]`, `email` also
/// carries `assertion = "string::is_email($value)"`, and `created_at` is
/// `value = "time::now()", readonly`. Here the assertion is gone: the field's
/// TYPE, `cet::Email`, says it to every reader, which is `CET_PLAN.md`'s
/// point. The storage layer's `time::now()` is how a store computes the
/// value; `cet_storage::computed` only says whoever creates a user does not supply
/// it.
///
/// shown: `username`'s length and pattern.
#[derive(Facet, Clone, Debug, PartialEq)]
pub struct User {
    pub id: RecordId,
    #[facet(
        cet_storage::unique,
        cet::min_length = 2,
        cet::max_length = 30,
        cet::pattern = "[a-z0-9_.]+"
    )]
    pub username: String,
    pub name: Option<Name>,
    #[facet(cet_storage::unique)]
    pub email: Email,
    pub is_active: bool,
    pub must_change_password: bool,
    /// DECISION (I): `computed` needs a `Default` to stand in until the
    /// store fills it, so `Timestamp` derives one. chrono's `DateTime<Utc>`,
    /// which apcsp uses, has one (the epoch).
    #[facet(cet_storage::readonly, cet_storage::computed)]
    pub created_at: Timestamp,
    #[facet(cet_storage::computed)]
    pub last_modified: Timestamp,
    pub last_login: Option<Timestamp>,
}

/// apcsp's `users::Name`, which has no constraints.
///
/// shown: every part is optional except two, and each has a length. On the
/// `Option`s, `max_length` applies when there is a value and never makes the
/// field required (decision C).
#[derive(Facet, Clone, Debug, PartialEq)]
pub struct Name {
    #[facet(cet::min_length = 1, cet::max_length = 100)]
    pub family_name: String,
    #[facet(cet::min_length = 1, cet::max_length = 100)]
    pub given_name: String,
    #[facet(cet::max_length = 200)]
    pub middle_names: Option<String>,
    #[facet(cet::max_length = 10)]
    pub suffix: Option<String>,
    #[facet(cet::max_length = 100)]
    pub preferred_name: Option<String>,
}

/// A login form's model (apcsp's `api::auth`), to show `Password` is text.
///
/// shown: `min_length` on a `Password`.
#[derive(Facet, Clone, Debug, PartialEq)]
pub struct Credentials {
    pub username: String,
    #[facet(cet::min_length = 8)]
    pub password: Password,
}

/// apcsp's `users::role::Student`.
///
/// apcsp: `jcps_id` is unique. `graduation_year` is `type = "int"`, a
/// storage detail with nothing to say here.
///
/// shown: the id's pattern, the year's bounds, and a date of birth bounded
/// by a type of apcsp's own: [`Date`] opts in to `min` and `max` with one
/// `impl cet::Constrained`, and its bounds are written with a `const fn`.
#[derive(Facet, Clone, Debug, PartialEq)]
pub struct Student {
    pub id: RecordId,
    #[facet(cet_storage::unique, cet::pattern = "[0-9]{6,10}")]
    pub jcps_id: String,
    #[facet(cet::min = 2000, cet::max = 2100)]
    pub graduation_year: u16,
    #[facet(cet::min = Date::ymd(1990, 1, 1))]
    pub date_of_birth: Date,
    pub magnet: Magnet,
}

/// apcsp's `users::role::Magnet`. A unit enum is already a closed list of
/// legal values, so it needs no constraint.
#[derive(Facet, Clone, Copy, Debug, PartialEq)]
#[repr(u8)]
pub enum Magnet {
    Hsu,
    Jc,
    Mst,
    Va,
    Ypas,
}

// ----- Scheduling ----------------------------------------------------------

/// apcsp's `scheduling::Period`.
///
/// apcsp: `name` and `slug` are unique, and `order: u8` carries
/// `assertion = "$value >= 0 AND $value <= 255"`. That assertion has no
/// `cet` equivalent here, on purpose: a `u8` can only hold 0 to 255, so the
/// TYPE says it already. (Storage needed it because the column is an `int`.)
///
/// shown: `slug`'s pattern.
#[derive(Facet, Clone, Debug, PartialEq)]
pub struct Period {
    pub id: RecordId,
    #[facet(cet_storage::unique)]
    pub name: String,
    pub order: u8,
    #[facet(cet_storage::unique, cet::pattern = "[a-z0-9]+(-[a-z0-9]+)*")]
    pub slug: String,
}

/// apcsp's `scheduling::Term`.
///
/// apcsp: `name` and `slug` are unique.
///
/// NOT EXPRESSIBLE: that `end_date` falls after `start_date`. Every `cet`
/// key is about one field, and `check` sees only its own field's value. A
/// rule across fields is the storage layer's (`ithell`'s), decided
/// 2026-12-05, not a struct-level `check` in `cet`.
#[derive(Facet, Clone, Debug, PartialEq)]
pub struct Term {
    pub id: RecordId,
    #[facet(cet_storage::unique)]
    pub name: String,
    pub academic_year: Ref<AcademicYear>,
    #[facet(cet_storage::unique)]
    pub slug: String,
    pub start_date: Date,
    pub end_date: Date,
}

/// apcsp's `scheduling::AcademicYear`.
#[derive(Facet, Clone, Debug, PartialEq)]
pub struct AcademicYear {
    pub id: RecordId,
    #[facet(cet_storage::unique)]
    pub name: String,
}

/// apcsp's `scheduling::Section`.
///
/// apcsp: `section_id` is unique.
///
/// shown: a section meets in at least one term and one period, on a list of
/// references.
#[derive(Facet, Clone, Debug, PartialEq)]
pub struct Section {
    pub id: RecordId,
    pub course: Ref<Course>,
    #[facet(cet_storage::unique)]
    pub section_id: String,
    #[facet(cet::min_items = 1)]
    pub terms: Vec<Ref<Term>>,
    #[facet(cet::min_items = 1, cet::max_items = 8)]
    pub periods: Vec<Ref<Period>>,
    pub room: Ref<Room>,
}

/// apcsp's `scheduling::Course`.
#[derive(Facet, Clone, Debug, PartialEq)]
pub struct Course {
    pub id: RecordId,
    #[facet(cet_storage::unique)]
    pub name: String,
    #[facet(cet_storage::unique)]
    pub master_number: String,
}

/// apcsp's `scheduling::Room`.
#[derive(Facet, Clone, Debug, PartialEq)]
pub struct Room {
    pub id: RecordId,
    #[facet(cet_storage::unique)]
    pub name: String,
}

/// apcsp's `scheduling::room::TeacherRoom`.
///
/// apcsp: `unique_together(fields(teacher, room))`, and `primary_for` is
/// `value = "(IF is_primary THEN in ELSE NONE END)", unique`. The value
/// expression is how the store computes it; the model only says that it is
/// computed and unique.
#[derive(Facet, Clone, Debug, PartialEq)]
#[facet(cet_storage::unique_together(teacher, room))]
pub struct TeacherRoom {
    pub id: RecordId,
    pub is_primary: bool,
    #[facet(cet_storage::unique, cet_storage::computed)]
    pub primary_for: Option<Ref<Teacher>>,
    pub teacher: Ref<Teacher>,
    pub room: Ref<Room>,
}

/// apcsp's `users::role::Teacher`.
#[derive(Facet, Clone, Debug, PartialEq)]
pub struct Teacher {
    pub id: RecordId,
}

// ----- Content -------------------------------------------------------------

/// apcsp's `content::assignment::AssignmentVersion`.
///
/// apcsp: `unique_together(fields(assignment, number))`, `number`'s
/// `assertion = "$value >= 1"`, and `created_at` readonly and computed by
/// the store. All four are `cet` keys now, and the doc comment's "1, 2, 3, …"
/// is `cet::min = 1`.
#[derive(Facet, Clone, Debug, PartialEq)]
#[facet(cet_storage::unique_together(assignment, number))]
pub struct AssignmentVersion {
    pub id: RecordId,
    pub assignment: Ref<Assignment>,
    #[facet(cet::min = 1)]
    pub number: u32,
    pub data: AssignmentData,
    #[facet(cet_storage::readonly, cet_storage::computed)]
    pub created_at: Timestamp,
}

/// apcsp's `content::assignment::Assignment`.
///
/// apcsp: `created_at` readonly, computed by the store.
///
/// shown: a name's length.
#[derive(Facet, Clone, Debug, PartialEq)]
pub struct Assignment {
    pub id: RecordId,
    pub course: Ref<Course>,
    #[facet(cet::min_length = 1, cet::max_length = 200)]
    pub name: String,
    #[facet(cet_storage::readonly, cet_storage::computed)]
    pub created_at: Timestamp,
    pub data: AssignmentData,
}

/// apcsp's `content::assignment::AssignmentData`.
#[derive(Facet, Clone, Debug, PartialEq)]
pub struct AssignmentData {
    pub settings: AssignmentSettings,
    pub question_groups: Vec<QuestionGroup>,
}

/// A stand-in for apcsp's question group, holding question data directly.
#[derive(Facet, Clone, Debug, PartialEq)]
pub struct QuestionGroup {
    #[facet(cet::min_items = 1)]
    pub questions: Vec<QuestionData>,
}

/// apcsp's `content::assignment::AssignmentSettings`.
///
/// apcsp: none on the struct. Its doc comments and `parse_time_limit` say
/// the rest: a time limit is between 30 seconds and 24 hours
/// (`check_time_range`), and attempts are "at least 1". Both are bounds on
/// an `Option`, which apply only when there is a value: `None` still means
/// "no limit" and "unlimited".
///
/// DECISION: a bound may be any `const` expression of the field's type, so
/// `24 * 60 * 60` is written as the arithmetic it is, not as `86400`.
#[derive(Facet, Clone, Debug, PartialEq)]
pub struct AssignmentSettings {
    pub late_policy: AssignmentLatePolicy,
    #[facet(cet::min = 30, cet::max = 24 * 60 * 60)]
    pub time_limit_secs: Option<u32>,
    #[facet(cet::min = 1)]
    pub attempts_allowed: Option<u8>,
}

/// apcsp's `content::assignment::AssignmentLatePolicy`.
///
/// apcsp: the doc comments say `deduction_percent` is "0–100". Fields of an
/// enum's variants take constraints like a struct's, and
/// `FieldDescriptor::verify` reads them (as `AssignmentLatePolicy::AcceptWithPenalty.deduction_percent`).
#[derive(Facet, Clone, Debug, PartialEq)]
#[repr(u8)]
pub enum AssignmentLatePolicy {
    Accept,
    DontAccept,
    AcceptWithPenaltyPerDay {
        #[facet(cet::min = 0.0, cet::max = 100.0)]
        deduction_percent: f64,
    },
    AcceptWithPenalty {
        #[facet(cet::min = 0.0, cet::max = 100.0)]
        deduction_percent: f64,
    },
}

/// apcsp's `content::assignment::IsAssignedTo`, with `assignee` simplified
/// to a section (apcsp's is a section or a student).
///
/// apcsp: `unique_together(fields(assignment, assignee))`, and `due_by`'s
/// `assertion = "$value IS NONE OR $this.available_at IS NONE OR $value >
/// $this.available_at"`.
///
/// NOT EXPRESSIBLE: that assertion, like [`Term`]'s dates. It stays the
/// store's (`ithell`'s).
#[derive(Facet, Clone, Debug, PartialEq)]
#[facet(cet_storage::unique_together(assignment, assignee))]
pub struct IsAssignedTo {
    pub id: RecordId,
    pub available_at: Option<Timestamp>,
    pub due_by: Option<Timestamp>,
    pub assignment: Ref<Assignment>,
    pub assignee: Ref<Section>,
}

/// apcsp's `content::question::QuestionData`.
///
/// shown: a multiple choice question has two choices or more, and a `check`
/// that at least one is correct. The check sees the whole list, the one
/// place a rule about several values fits in a field's `check`.
#[derive(Facet, Clone, Debug, PartialEq)]
#[repr(u8)]
pub enum QuestionData {
    Composite {
        text: Markdown,
    },
    MultipleChoice {
        #[facet(cet::min_length = 1)]
        text: Markdown,
        can_shuffle: bool,
        #[facet(cet::min_items = 2, cet::max_items = 10, cet::check = one_is_correct)]
        answer_choices: Vec<AnswerChoice>,
        explanation: Markdown,
        next_choice_id: u32,
    },
    TrueFalse {
        #[facet(cet::min_length = 1)]
        text: Markdown,
        answer: bool,
        explanation: Markdown,
    },
}

/// `QuestionData::MultipleChoice`'s check: at least one choice is correct.
/// It takes a slice, though the field is a `Vec`: a check on a `Vec<T>` may
/// take `&[T]`, so clippy's `ptr_arg` has nothing to say. Its `Err` text is the message a reader shows, so it is written for the
/// user (a teacher here), not for a developer.
pub fn one_is_correct(choices: &[AnswerChoice]) -> Result<(), String> {
    if choices.iter().any(|choice| choice.is_correct) {
        Ok(())
    } else {
        Err("Mark at least one answer choice as correct.".into())
    }
}

/// apcsp's `content::question::AnswerChoice`.
///
/// shown: [`Markdown`], apcsp's own newtype over `String`, opts in to the
/// text keys with one `impl cet::Constrained`.
#[derive(Facet, Clone, Debug, PartialEq)]
pub struct AnswerChoice {
    pub id: String,
    #[facet(cet::min_length = 1, cet::max_length = 2000)]
    pub text: Markdown,
    pub is_correct: bool,
}

// ----- apcsp's own types, and stand-ins --------------------------------------

/// apcsp's `Markdown(String)`. A type of the app's own that is text.
///
/// DECISION (A, N): a type's kind is declared once, by the type's owner. Here
/// that is the app, so the impl is in the app's crate, which the orphan rule
/// allows (`cet::Constrained` is foreign, `Markdown` is local).
///
/// DECISION: a text type must be `#[facet(transparent)]` over a `String`, as
/// `cet::Email` is, or a reader holding only its shape cannot read the text
/// to measure it. Without `transparent`, `FieldDescriptor::of` refuses the
/// field's `max_length` with `Problem::Unreadable`, and
/// `FieldDescriptor::verify` finds it in a test.
#[derive(Facet, Clone, Debug, PartialEq)]
#[facet(transparent)]
pub struct Markdown(pub String);

impl cet::Constrained for Markdown {
    type Kind = cet::kind::Text;
    type Value = Self;
}

/// A calendar date, standing in for chrono's `NaiveDate`. Ordered, so it
/// takes `min` and `max`, whose values are `Date`s.
///
/// NOT POSSIBLE for chrono's own `NaiveDate`: the orphan rule forbids an app
/// to implement a foreign trait (`cet::Constrained`) for a foreign type. `cet`
/// would implement it behind a `chrono` feature, or the app wraps the type,
/// as here (decision A).
#[derive(Facet, Clone, Copy, Debug, PartialEq, PartialOrd)]
pub struct Date {
    pub year: i16,
    pub month: u8,
    pub day: u8,
}

impl Date {
    /// A `const fn`, so that it can write a bound: `cet::min =
    /// Date::ymd(1990, 1, 1)`.
    pub const fn ymd(year: i16, month: u8, day: u8) -> Self {
        Self { year, month, day }
    }
}

impl cet::Constrained for Date {
    type Kind = cet::kind::Ordered;
    type Value = Self;
}

/// A moment, standing in for chrono's `DateTime<Utc>`: seconds since the
/// epoch. `Default` because computed fields hold one.
#[derive(Facet, Clone, Copy, Debug, Default, PartialEq, PartialOrd)]
pub struct Timestamp(pub i64);

/// A stand-in for surrealdb's `RecordId`.
#[derive(Facet, Clone, Debug, PartialEq)]
pub struct RecordId(pub String);

/// A stand-in for apcsp's `Ref<T>`, a typed record id.
#[derive(Facet, Clone, Debug, PartialEq)]
pub struct Ref<T> {
    pub id: String,
    table: PhantomData<T>,
}

impl<T> Ref<T> {
    pub fn new(id: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            table: PhantomData,
        }
    }
}
