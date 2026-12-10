//! `#[cet::serde]`: a model's representation, written once in `#[facet(…)]`,
//! is what serde writes too (`REF_AND_REPR_DECISIONS.md`, F to J and H's
//! `rename_all` decision).
//!
//! The models are the ones in `facet_and_serde_agree.rs`, without their
//! hand-written `#[serde(…)]`: the macro supplies it. `common::agree` checks
//! that `serde_json` and `facet_json` write the same JSON and read each
//! other's. The names facet and serde rename differently by themselves
//! (acronyms; `lowercase` and `UPPERCASE` fields) agree here, because the
//! macro writes facet's name for each one.
//!
//! No `allow(clippy::unsafe_derive_deserialize)` in this file, unlike the
//! other serde tests: `#[cet::serde]` adds it to each item (decision Z), so
//! clippy passing on this file is that test.
#![cfg(feature = "serde")]

mod common;

use cet::{Email, Ref};
use common::agree;
use facet::Facet;
use googletest::prelude::*;
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};

// ── tag and rename_all on an enum: apcsp's `QuestionGroup` ───────────────

#[cet::serde]
#[derive(Facet, Serialize, Deserialize, Debug, PartialEq)]
#[facet(tag = "type", rename_all = "snake_case")]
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

#[gtest]
fn the_tag_is_the_renamed_variant() {
    // What apcsp stores and sends today, spelled out once.
    let json = serde_json::to_value(QuestionGroup::BigIdea { idea: 5 }).unwrap();
    expect_that!(
        json,
        eq(&serde_json::json!({ "type": "big_idea", "idea": 5 }))
    );
}

#[cet::serde]
#[derive(Facet, Serialize, Deserialize, Debug, PartialEq)]
#[facet(tag = "type", rename_all = "camelCase")]
#[repr(u8)]
enum CamelGroup {
    BigIdea { shuffle_questions: bool },
}

#[gtest]
fn rename_all_on_an_enum_leaves_variant_fields_alone() {
    // The macro renames the variants an enum's `rename_all` covers, and not
    // the fields inside them, as both facet and serde do.
    agree(&CamelGroup::BigIdea {
        shuffle_questions: true,
    });
}

// ── tag and content: adjacently tagged ───────────────────────────────────

#[cet::serde]
#[derive(Facet, Serialize, Deserialize, Debug, PartialEq)]
#[facet(tag = "t", content = "c")]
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

#[cet::serde]
#[derive(Facet, Serialize, Deserialize, Debug, PartialEq)]
#[facet(untagged)]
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

#[cet::serde]
#[derive(Facet, Serialize, Deserialize, Debug, PartialEq)]
#[repr(u8)]
enum Figure {
    #[facet(rename = "circle")]
    Round {
        #[facet(rename = "r")]
        radius: u8,
    },
    Square(u8),
    #[facet(rename = "nothing")]
    Empty,
}

#[gtest]
fn rename_on_a_variant_and_a_field() {
    agree(&Figure::Round { radius: 3 });
    agree(&Figure::Square(4));
    agree(&Figure::Empty);
}

// ── rename_all on a struct, with a field's own rename winning ────────────

#[cet::serde]
#[derive(Facet, Serialize, Deserialize, Debug, PartialEq)]
#[facet(rename_all = "camelCase")]
struct Student {
    first_name: String,
    graduation_year: u16,
    #[facet(rename = "ID")]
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

#[cet::serde]
#[derive(Facet, Serialize, Deserialize, Debug, PartialEq)]
#[facet(rename_all = "kebab-case")]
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

// ── every rename rule, on every name, facet's way ────────────────────────

/// One unit enum per rule, with names facet and serde alone would part on.
macro_rules! variants_under {
    ($name:ident, $rule:literal) => {
        #[cet::serde]
        #[derive(Facet, Serialize, Deserialize, Debug, PartialEq)]
        #[facet(rename_all = $rule)]
        #[repr(u8)]
        enum $name {
            Plain,
            BigIdea,
            HTTPServer,
            Q2Answer,
            ABTest,
            IOError,
            Version2,
            A,
        }

        impl $name {
            const ALL: [Self; 8] = [
                Self::Plain,
                Self::BigIdea,
                Self::HTTPServer,
                Self::Q2Answer,
                Self::ABTest,
                Self::IOError,
                Self::Version2,
                Self::A,
            ];
        }
    };
}

/// One struct per rule, `lowercase` and `UPPERCASE` included.
macro_rules! fields_under {
    ($name:ident, $rule:literal) => {
        #[cet::serde]
        #[derive(Facet, Serialize, Deserialize, Debug, PartialEq, Default)]
        #[facet(rename_all = $rule)]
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
fields_under!(FieldsLower, "lowercase");
fields_under!(FieldsUpper, "UPPERCASE");

#[gtest]
fn every_rule_renames_every_variant_alike() {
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
fn every_rule_renames_every_field_alike() {
    agree(&FieldsPascal::default());
    agree(&FieldsCamel::default());
    agree(&FieldsSnake::default());
    agree(&FieldsScreamingSnake::default());
    agree(&FieldsKebab::default());
    agree(&FieldsScreamingKebab::default());
    agree(&FieldsLower::default());
    agree(&FieldsUpper::default());
}

#[gtest]
fn an_acronym_is_written_facets_way() {
    // Decided 2026-12-06 (H, option 1): one rule, facet's.
    expect_that!(
        serde_json::to_string(&VariantsSnake::HTTPServer).unwrap(),
        eq(r#""http_server""#)
    );
    expect_that!(
        serde_json::to_string(&FieldsLower::default()).unwrap(),
        contains_substring(r#""bigidea":0"#)
    );
}

// ── raw names, and a variant's own rename_all ────────────────────────────

/// A keyword as a name: facet renames it without its `r#`, so serde must.
#[cet::serde]
#[derive(Facet, Serialize, Deserialize, Debug, PartialEq)]
#[facet(rename_all = "camelCase")]
struct Keywords {
    r#type: u8,
    r#match_case: u8,
}

#[gtest]
fn a_raw_name_is_renamed_without_its_r_hash() {
    let keywords = Keywords {
        r#type: 1,
        r#match_case: 2,
    };
    agree(&keywords);
    expect_that!(
        serde_json::to_value(&keywords).unwrap(),
        eq(&serde_json::json!({ "type": 1, "matchCase": 2 }))
    );
}

/// facet's `rename_all` on a struct variant renames that variant's fields.
#[cet::serde]
#[derive(Facet, Serialize, Deserialize, Debug, PartialEq)]
#[repr(u8)]
enum Step {
    #[facet(rename_all = "camelCase")]
    BigIdea {
        shuffle_questions: bool,
    },
    Plain {
        shuffle_questions: bool,
    },
}

#[gtest]
fn a_variants_rename_all_renames_its_fields() {
    agree(&Step::BigIdea {
        shuffle_questions: true,
    });
    agree(&Step::Plain {
        shuffle_questions: true,
    });
    expect_that!(
        serde_json::to_value(Step::BigIdea {
            shuffle_questions: true,
        })
        .unwrap(),
        eq(&serde_json::json!({ "BigIdea": { "shuffleQuestions": true } }))
    );
}

// ── what the macro leaves alone ──────────────────────────────────────────

/// A `cet::` constraint is facet's and a reader's, not serde's.
#[cet::serde]
#[derive(Facet, Serialize, Deserialize, Debug, PartialEq)]
#[facet(rename_all = "camelCase")]
struct PageSize {
    #[facet(cet::min = 1, cet::max = 10)]
    page_size: u8,
}

#[gtest]
fn other_keys_pass_through() {
    agree(&PageSize { page_size: 5 });
}

/// Only `Deserialize`: the macro works with either serde derive alone.
#[cet::serde]
#[derive(Facet, Deserialize, Debug, PartialEq)]
#[facet(rename_all = "camelCase")]
struct ReadOnly {
    page_size: u8,
}

#[gtest]
fn a_model_that_only_deserializes() {
    let read: ReadOnly = serde_json::from_str(r#"{"pageSize":5}"#).unwrap();
    expect_that!(read, eq(&ReadOnly { page_size: 5 }));
}

// ── default (K) ──────────────────────────────────────────────────────────

/// Both readers fill in each missing field of `json` alike, with `expected`.
fn both_read<T>(json: &str, expected: &T)
where
    T: for<'f> Facet<'f> + DeserializeOwned + PartialEq + std::fmt::Debug,
{
    expect_that!(
        serde_json::from_str::<T>(json).map_err(|e| e.to_string()),
        ok(eq(expected)),
        "serde reading {json}"
    );
    expect_that!(
        facet_json::from_str::<T>(json).map_err(|e| e.to_string()),
        ok(eq(expected)),
        "facet reading {json}"
    );
}

#[cet::serde]
#[derive(Facet, Serialize, Deserialize, Debug, PartialEq)]
#[facet(rename_all = "camelCase")]
struct Settings {
    page_size: u8,
    #[facet(default)]
    dark_mode: bool,
}

#[gtest]
fn a_fields_default_is_copied() {
    agree(&Settings {
        page_size: 5,
        dark_mode: true,
    });
    both_read(
        r#"{"pageSize":5}"#,
        &Settings {
            page_size: 5,
            dark_mode: false,
        },
    );
}

/// Its own `Default` gives `rounds` 5; a missing `rounds` is still 0, its
/// type's `Default`, in both readers.
#[cet::serde]
#[derive(Facet, Serialize, Deserialize, Debug, PartialEq)]
#[facet(default)]
struct Round {
    rounds: u32,
    name: String,
}

impl Default for Round {
    fn default() -> Self {
        Self {
            rounds: 5,
            name: "five".to_string(),
        }
    }
}

#[gtest]
fn a_structs_default_is_copied_to_each_field() {
    agree(&Round {
        rounds: 2,
        name: "two".to_string(),
    });
    both_read(
        r#"{"name":"n"}"#,
        &Round {
            rounds: 0,
            name: "n".to_string(),
        },
    );
}

/// With NO field present, facet takes the struct's own `Default` and serde
/// each field's type's (K's "not covered"). Ithell reads as serde does.
#[gtest]
fn an_empty_object_is_where_the_two_differ() {
    expect_that!(
        serde_json::from_str::<Round>("{}").map_err(|e| e.to_string()),
        ok(eq(&Round {
            rounds: 0,
            name: String::new(),
        }))
    );
    expect_that!(
        facet_json::from_str::<Round>("{}").map_err(|e| e.to_string()),
        ok(eq(&Round::default()))
    );
}

#[cet::serde]
#[derive(Facet, Serialize, Deserialize, Debug, PartialEq, Default)]
#[facet(default)]
#[repr(u8)]
enum Solid {
    #[default]
    Dot,
    Square {
        side: u32,
        depth: u32,
    },
}

/// facet's `default` on an enum fills none of its variants' fields (facet-json
/// refuses a missing one), so the macro copies nothing and serde refuses it
/// too. A field's own `default` is copied as on a struct.
#[gtest]
fn an_enums_default_is_not_copied_to_its_variants_fields() {
    agree(&Solid::Square { side: 2, depth: 3 });
    let json = r#"{"Square":{"side":2}}"#;
    expect_that!(serde_json::from_str::<Solid>(json), err(anything()));
    expect_that!(facet_json::from_str::<Solid>(json), err(anything()));
}

#[cet::serde]
#[derive(Facet, Serialize, Deserialize, Debug, PartialEq)]
#[repr(u8)]
enum Cube {
    Sized {
        side: u32,
        #[facet(default)]
        depth: u32,
    },
}

#[gtest]
fn a_variants_fields_default_is_copied() {
    agree(&Cube::Sized { side: 2, depth: 3 });
    both_read(
        r#"{"Sized":{"side":2}}"#,
        &Cube::Sized { side: 2, depth: 0 },
    );
}

/// A tuple's field gets serde's `default` too: a short array is filled in.
#[cet::serde]
#[derive(Facet, Serialize, Deserialize, Debug, PartialEq)]
struct Pair(u32, #[facet(default)] u32);

#[gtest]
fn a_tuple_fields_default_is_copied() {
    expect_that!(
        serde_json::from_str::<Pair>("[1]").map_err(|e| e.to_string()),
        ok(eq(&Pair(1, 0)))
    );
}

// ── a model with cet's own types ─────────────────────────────────────────

/// `Ref` is written differently by serde and by facet on purpose (its serde
/// form carries `T`'s name, decision W), so this model round-trips through
/// serde alone rather than going through `agree`.
#[cet::serde]
#[derive(Facet, Serialize, Deserialize, Debug, PartialEq)]
#[facet(rename_all = "camelCase")]
struct Question {
    id: Ref<Question>,
    author_email: Email,
    group: QuestionGroup,
}

#[gtest]
fn a_model_with_a_ref_and_an_email() {
    let question = Question {
        id: Ref::new("q1"),
        author_email: Email::new("ada@example.org").unwrap(),
        group: QuestionGroup::BigIdea { idea: 2 },
    };
    let json = serde_json::to_value(&question).unwrap();
    expect_that!(
        json,
        eq(&serde_json::json!({
            "id": { "type": std::any::type_name::<Question>(), "key": "q1" },
            "authorEmail": "ada@example.org",
            "group": { "type": "big_idea", "idea": 2 },
        }))
    );
    let back: Question = serde_json::from_value(json).unwrap();
    expect_that!(back, eq(&question));
}
