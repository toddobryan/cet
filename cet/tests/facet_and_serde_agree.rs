//! The premise `#[cet::serde]` rests on: a facet key and the serde key of the
//! same name say the same thing, so copying one into the other keeps a
//! model's facet form and its serde form alike (`REF_AND_REPR_DECISIONS.md`,
//! H).
//!
//! No macro here: each model states its representation twice, by hand, in
//! `#[facet(…)]` and in `#[serde(…)]`, and `common::agree` checks that
//! `serde_json` and `facet_json` write the same JSON and read each other's.
//! A failure here is a difference between facet and serde themselves, which
//! the macro cannot paper over by copying; `serde_macro.rs` runs the same
//! models through the macro.
//!
//! The rename rules get the most cases: facet and serde accept the same eight
//! names, but each converts with its own code, so acronyms, digits and
//! one-letter words are where they could part.

// facet's derive puts `unsafe` code on every model here, which pedantic
// clippy flags on a type that also derives `Deserialize` (trap 5).
#![allow(clippy::unsafe_derive_deserialize)]

mod common;

use common::agree;
use facet::Facet;
use googletest::prelude::*;
use serde::{Deserialize, Serialize};

// ── tag and rename_all on an enum: apcsp's `QuestionGroup` ───────────────

#[derive(Facet, Serialize, Deserialize, Debug, PartialEq)]
#[facet(tag = "type", rename_all = "snake_case")]
#[serde(tag = "type", rename_all = "snake_case")]
#[repr(u8)]
enum QuestionGroup {
    All {
        questions: Vec<String>,
        shuffle_questions: bool,
    },
    Random {
        set: Vec<String>,
        how_many: u32,
    },
    BigIdea {
        idea: u8,
    },
}

#[gtest]
fn an_internally_tagged_enum() {
    agree(&QuestionGroup::All {
        questions: vec!["q1".into(), "q2".into()],
        shuffle_questions: true,
    });
    agree(&QuestionGroup::Random {
        set: vec![],
        how_many: 3,
    });
    agree(&QuestionGroup::BigIdea { idea: 5 });
}

/// serde's `rename_all` on an enum renames its variants and nothing inside
/// them; whether facet's leaves a struct variant's fields alone too only
/// shows under a rule that changes them.
#[derive(Facet, Serialize, Deserialize, Debug, PartialEq)]
#[facet(tag = "type", rename_all = "camelCase")]
#[serde(tag = "type", rename_all = "camelCase")]
#[repr(u8)]
enum CamelGroup {
    BigIdea { shuffle_questions: bool },
}

#[gtest]
fn rename_all_on_an_enum_leaves_variant_fields_alone() {
    agree(&CamelGroup::BigIdea {
        shuffle_questions: true,
    });
}

// ── tag and content: adjacently tagged ───────────────────────────────────

#[derive(Facet, Serialize, Deserialize, Debug, PartialEq)]
#[facet(tag = "t", content = "c")]
#[serde(tag = "t", content = "c")]
#[repr(u8)]
enum Message {
    Empty,
    Text(String),
    Pair { a: u8, b: u8 },
}

#[gtest]
fn an_adjacently_tagged_enum() {
    agree(&Message::Empty);
    agree(&Message::Text("hi".into()));
    agree(&Message::Pair { a: 1, b: 2 });
}

// ── untagged ─────────────────────────────────────────────────────────────

#[derive(Facet, Serialize, Deserialize, Debug, PartialEq)]
#[facet(untagged)]
#[serde(untagged)]
#[repr(u8)]
enum Answer {
    Number(u32),
    Word(String),
    Pair { a: u8, b: u8 },
}

#[gtest]
fn an_untagged_enum() {
    agree(&Answer::Number(7));
    agree(&Answer::Word("seven".into()));
    agree(&Answer::Pair { a: 1, b: 2 });
}

// ── rename on a variant and on a field ───────────────────────────────────

#[derive(Facet, Serialize, Deserialize, Debug, PartialEq)]
#[repr(u8)]
enum Figure {
    #[facet(rename = "circle")]
    #[serde(rename = "circle")]
    Round {
        #[facet(rename = "r")]
        #[serde(rename = "r")]
        radius: u8,
    },
    Square(u8),
    #[facet(rename = "nothing")]
    #[serde(rename = "nothing")]
    Empty,
}

#[gtest]
fn rename_on_a_variant_and_a_field() {
    agree(&Figure::Round { radius: 3 });
    agree(&Figure::Square(4));
    agree(&Figure::Empty);
}

// ── rename_all on a struct, with a field's own rename winning ────────────

#[derive(Facet, Serialize, Deserialize, Debug, PartialEq)]
#[facet(rename_all = "camelCase")]
#[serde(rename_all = "camelCase")]
struct Student {
    first_name: String,
    graduation_year: u16,
    #[facet(rename = "ID")]
    #[serde(rename = "ID")]
    school_id: u32,
}

#[gtest]
fn rename_all_on_a_struct() {
    agree(&Student {
        first_name: "Ada".into(),
        graduation_year: 2027,
        school_id: 42,
    });
}

// ── a generic struct ─────────────────────────────────────────────────────

#[derive(Facet, Serialize, Deserialize, Debug, PartialEq)]
#[facet(rename_all = "kebab-case")]
#[serde(rename_all = "kebab-case")]
struct Labelled<T> {
    label_text: String,
    the_value: T,
}

#[gtest]
fn a_generic_struct() {
    agree(&Labelled {
        label_text: "n".into(),
        the_value: 3u8,
    });
    agree(&Labelled {
        label_text: "group".into(),
        the_value: QuestionGroup::BigIdea { idea: 1 },
    });
}

// ── every rename rule, on names where the two agree ──────────────────────

/// One unit enum per rule, each with the same variant names.
macro_rules! variants_under {
    ($name:ident, $rule:literal) => {
        #[derive(Facet, Serialize, Deserialize, Debug, PartialEq)]
        #[facet(rename_all = $rule)]
        #[serde(rename_all = $rule)]
        #[repr(u8)]
        enum $name {
            Plain,
            BigIdea,
            Q2Answer,
            Version2,
            A,
        }

        impl $name {
            const ALL: [Self; 5] = [
                Self::Plain,
                Self::BigIdea,
                Self::Q2Answer,
                Self::Version2,
                Self::A,
            ];
        }
    };
}

/// One struct per rule, each with the same field names.
macro_rules! fields_under {
    ($name:ident, $rule:literal) => {
        #[derive(Facet, Serialize, Deserialize, Debug, PartialEq, Default)]
        #[facet(rename_all = $rule)]
        #[serde(rename_all = $rule)]
        struct $name {
            plain: u8,
            big_idea: u8,
            http_server_url: u8,
            q2_answer: u8,
            a_b_test: u8,
            io_error: u8,
            version_2: u8,
            a: u8,
        }
    };
}

variants_under!(VariantsPascal, "PascalCase");
variants_under!(VariantsCamel, "camelCase");
variants_under!(VariantsSnake, "snake_case");
variants_under!(VariantsScreamingSnake, "SCREAMING_SNAKE_CASE");
variants_under!(VariantsKebab, "kebab-case");
variants_under!(VariantsScreamingKebab, "SCREAMING-KEBAB-CASE");
variants_under!(VariantsLower, "lowercase");
variants_under!(VariantsUpper, "UPPERCASE");

fields_under!(FieldsPascal, "PascalCase");
fields_under!(FieldsCamel, "camelCase");
fields_under!(FieldsSnake, "snake_case");
fields_under!(FieldsScreamingSnake, "SCREAMING_SNAKE_CASE");
fields_under!(FieldsKebab, "kebab-case");
fields_under!(FieldsScreamingKebab, "SCREAMING-KEBAB-CASE");

#[gtest]
fn every_rule_renames_these_variants_alike() {
    VariantsPascal::ALL.iter().for_each(agree);
    VariantsCamel::ALL.iter().for_each(agree);
    VariantsSnake::ALL.iter().for_each(agree);
    VariantsScreamingSnake::ALL.iter().for_each(agree);
    VariantsKebab::ALL.iter().for_each(agree);
    VariantsScreamingKebab::ALL.iter().for_each(agree);
    VariantsLower::ALL.iter().for_each(agree);
    VariantsUpper::ALL.iter().for_each(agree);
}

#[gtest]
fn six_rules_rename_fields_alike() {
    // Acronyms and digits included: a field's name is already snake_case,
    // so both split it at the underscores.
    agree(&FieldsPascal::default());
    agree(&FieldsCamel::default());
    agree(&FieldsSnake::default());
    agree(&FieldsScreamingSnake::default());
    agree(&FieldsKebab::default());
    agree(&FieldsScreamingKebab::default());
}

// ── where they part (found 2026-12-06) ───────────────────────────────────
//
// Pinned exactly, so that a facet or serde release that changes either side
// fails here. Until then, copying `rename_all` from facet to serde as it is
// writes these names differently in the two forms.

/// How serde and facet each write `value`, as JSON text.
fn both<T>(value: &T) -> (String, String)
where
    T: for<'f> Facet<'f> + Serialize,
{
    (
        serde_json::to_string(value).unwrap(),
        facet_json::to_string(value).unwrap(),
    )
}

#[derive(Facet, Serialize, Debug)]
#[facet(rename_all = "snake_case")]
#[serde(rename_all = "snake_case")]
#[repr(u8)]
enum SnakeAcronyms {
    HTTPServer,
    IOError,
}

#[derive(Facet, Serialize, Debug)]
#[facet(rename_all = "camelCase")]
#[serde(rename_all = "camelCase")]
#[repr(u8)]
enum CamelAcronyms {
    HTTPServer,
}

#[derive(Facet, Serialize, Debug)]
#[facet(rename_all = "PascalCase")]
#[serde(rename_all = "PascalCase")]
#[repr(u8)]
enum PascalAcronyms {
    HTTPServer,
}

#[gtest]
fn a_variant_with_an_acronym_is_renamed_differently() {
    // serde starts a new word at every capital; facet keeps a run of
    // capitals as one word. Seen under all eight rules; three pinned.
    expect_that!(
        both(&SnakeAcronyms::HTTPServer),
        eq(&(r#""h_t_t_p_server""#.into(), r#""http_server""#.into()))
    );
    expect_that!(
        both(&SnakeAcronyms::IOError),
        eq(&(r#""i_o_error""#.into(), r#""io_error""#.into()))
    );
    expect_that!(
        both(&CamelAcronyms::HTTPServer),
        eq(&(r#""hTTPServer""#.into(), r#""httpServer""#.into()))
    );
    expect_that!(
        both(&PascalAcronyms::HTTPServer),
        eq(&(r#""HTTPServer""#.into(), r#""HttpServer""#.into()))
    );
}

#[derive(Facet, Serialize, Debug, Default)]
#[facet(rename_all = "lowercase")]
#[serde(rename_all = "lowercase")]
struct LowerFields {
    big_idea: u8,
}

#[derive(Facet, Serialize, Debug, Default)]
#[facet(rename_all = "UPPERCASE")]
#[serde(rename_all = "UPPERCASE")]
struct UpperFields {
    big_idea: u8,
}

#[gtest]
fn lowercase_and_uppercase_fields_are_renamed_differently() {
    // serde changes only the letters' case; facet also drops the
    // underscores.
    expect_that!(
        both(&LowerFields::default()),
        eq(&(r#"{"big_idea":0}"#.into(), r#"{"bigidea":0}"#.into()))
    );
    expect_that!(
        both(&UpperFields::default()),
        eq(&(r#"{"BIG_IDEA":0}"#.into(), r#"{"BIGIDEA":0}"#.into()))
    );
}
