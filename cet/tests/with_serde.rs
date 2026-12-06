//! cet's `serde` feature: `Ref`, `Email` and `Password` in a model that
//! crosses the wire with serde (`REF_AND_REPR_DECISIONS.md`, E, W and X).
//!
//! JSON stands in for any serde format. Error text is matched with
//! `starts_with` or `contains`, since `serde_json` appends where in the input
//! it stopped.
#![cfg(feature = "serde")]
// facet's derive puts `unsafe` code on the model, so pedantic clippy flags
// every model that also derives `Deserialize`. Nothing here relies on an
// invariant serde could break: facet's code reads the fields, it does not
// assume anything about their values.
#![allow(clippy::unsafe_derive_deserialize)]

use std::any::type_name;

use cet::{Email, EmailError, Password, Ref};
use facet::Facet;
use googletest::prelude::*;
use serde::{Deserialize, Serialize};
use serde_json::json;
use serde_test::{Token, assert_de_tokens, assert_de_tokens_error, assert_ser_tokens};

#[derive(Facet)]
struct Question {
    id: Ref<Question>,
}

#[derive(Facet)]
struct Tag {
    id: Ref<Tag>,
}

/// A model that is written and read back: every `Ref` shape a model uses,
/// and an `Email`.
#[derive(Facet, Debug, Serialize, Deserialize)]
struct Profile {
    id: Ref<Profile>,
    email: Email,
    manager: Option<Ref<Profile>>,
    friends: Vec<Ref<Profile>>,
}

/// A model that is only ever read: it holds a `Password`, which cannot be
/// written.
#[derive(Facet, Debug, Deserialize)]
struct SignUp {
    id: Ref<SignUp>,
    email: Email,
    password: Password,
}

// ── Ref: written as its type and its key ─────────────────────────────────

#[gtest]
fn a_ref_is_written_as_its_type_and_key() {
    // The type is `std::any::type_name`, the full path (W): only safe to read
    // back in the same build of the app that wrote it.
    let value = serde_json::to_value(Ref::<Question>::new("abc123")).unwrap();
    expect_that!(
        value,
        eq(&json!({ "type": type_name::<Question>(), "key": "abc123" }))
    );
}

#[gtest]
fn a_ref_is_a_struct_of_two_fields_to_serde() {
    // What JSON shows as an object is a struct named `Ref` to serde, so a
    // format that writes structs by position (bincode) keeps both fields.
    let tokens = [
        Token::Struct {
            name: "Ref",
            len: 2,
        },
        Token::Str("type"),
        Token::Str(type_name::<Question>()),
        Token::Str("key"),
        Token::Str("abc123"),
        Token::StructEnd,
    ];
    let r = Ref::<Question>::new("abc123");
    assert_ser_tokens(&r, &tokens);
    assert_de_tokens(&r, &tokens);
}

#[gtest]
fn a_ref_without_a_key_is_written_with_the_empty_key() {
    let value = serde_json::to_value(Ref::<Question>::default()).unwrap();
    expect_that!(
        value,
        eq(&json!({ "type": type_name::<Question>(), "key": "" }))
    );
}

#[gtest]
fn a_ref_reads_back() {
    for key in ["abc123", "", "question:abc123", "ünïcødé"] {
        let text = serde_json::to_string(&Ref::<Question>::new(key)).unwrap();
        let back: Ref<Question> = serde_json::from_str(&text).unwrap();
        expect_that!(back, eq(&Ref::new(key)));
    }
}

#[gtest]
fn a_ref_reads_regardless_of_field_order() {
    let value = json!({ "key": "abc123", "type": type_name::<Question>() });
    let back: Ref<Question> = serde_json::from_value(value).unwrap();
    expect_that!(back.key(), eq("abc123"));
}

// ── Ref: refused when it is not what was expected ────────────────────────

#[gtest]
fn a_ref_to_another_type_is_refused() {
    // The point of writing the type (Todd, 2026-12-05): a browser and a
    // server built from different versions of a model must not swap one
    // reference for another without a word.
    let text = serde_json::to_string(&Ref::<Tag>::new("abc123")).unwrap();
    let read = serde_json::from_str::<Ref<Question>>(&text);
    expect_that!(
        read,
        err(displays_as(starts_with(format!(
            r#"expected a `Ref<{}>`, found a `Ref<{}>` with key "abc123"; a `Ref` is read back only by the same build of the app that wrote it"#,
            type_name::<Question>(),
            type_name::<Tag>(),
        ))))
    );
}

#[gtest]
fn a_ref_without_its_type_is_refused() {
    let read = serde_json::from_value::<Ref<Question>>(json!({ "key": "abc123" }));
    expect_that!(read, err(displays_as(starts_with("missing field `type`"))));
}

#[gtest]
fn a_ref_without_its_key_is_refused() {
    let read = serde_json::from_value::<Ref<Question>>(json!({ "type": type_name::<Question>() }));
    expect_that!(read, err(displays_as(starts_with("missing field `key`"))));
}

#[gtest]
fn a_ref_with_another_field_is_refused() {
    // Nothing but the two fields: an extra one means the sender is not what
    // this reader thinks it is.
    let read = serde_json::from_value::<Ref<Question>>(json!({
        "type": type_name::<Question>(),
        "key": "abc123",
        "table": "question",
    }));
    expect_that!(read, err(displays_as(starts_with("unknown field `table`"))));
}

#[gtest]
fn a_ref_with_a_field_twice_is_refused() {
    // JSON text, since a `json!` object cannot hold one key twice.
    let other = type_name::<Tag>();
    let ours = type_name::<Question>();
    for text in [
        format!(r#"{{"type":"{other}","type":"{ours}","key":"a"}}"#),
        format!(r#"{{"type":"{ours}","key":"a","key":"b"}}"#),
    ] {
        let read = serde_json::from_str::<Ref<Question>>(&text);
        expect_that!(
            read,
            err(displays_as(starts_with("duplicate field `"))),
            "{text}"
        );
    }
}

#[gtest]
fn a_bare_key_is_refused() {
    // Not the `Display` form, and not a record id's `table:key` either (X).
    for text in [r#""abc123""#, r#""question:abc123""#] {
        let read = serde_json::from_str::<Ref<Question>>(text);
        expect_that!(
            read,
            err(displays_as(contains_substring(
                r#"expected a `cet::Ref`, an object with "type" and "key""#
            ))),
            "{text}"
        );
    }
}

#[gtest]
fn a_ref_of_another_json_type_is_refused() {
    for text in ["12", "null", "[]"] {
        let read = serde_json::from_str::<Ref<Question>>(text);
        expect_that!(read, err(anything()), "{text}");
    }
}

// ── Email: written as its address ────────────────────────────────────────

#[gtest]
fn an_email_is_written_as_its_address() {
    let email = Email::new("ada@example.org").unwrap();
    expect_that!(
        serde_json::to_value(&email).unwrap(),
        eq(&json!("ada@example.org"))
    );
}

#[gtest]
fn an_email_reads_back() {
    let email: Email = serde_json::from_str(r#""ada@example.org""#).unwrap();
    expect_that!(email, eq(&Email::new("ada@example.org").unwrap()));
}

#[gtest]
fn an_invalid_email_is_refused_with_its_message() {
    // An `Email` that fails the check is never built, by serde either (E).
    let read = serde_json::from_str::<Email>(r#""nope""#);
    expect_that!(read, err(displays_as(starts_with(EmailError.to_string()))));
}

#[gtest]
fn an_email_that_is_not_a_string_is_refused() {
    let read = serde_json::from_str::<Email>("12");
    expect_that!(read, err(anything()));
}

#[gtest]
fn an_email_is_a_plain_string_to_serde() {
    // JSON writes a newtype struct as its contents, so only serde's own
    // tokens show that an `Email` is a string, not a newtype around one.
    // A format that marks newtypes (RON) would otherwise disagree with
    // facet's `transparent`.
    let email = Email::new("ada@example.org").unwrap();
    assert_ser_tokens(&email, &[Token::Str("ada@example.org")]);
    assert_de_tokens(&email, &[Token::Str("ada@example.org")]);
    assert_de_tokens(&email, &[Token::String("ada@example.org")]);
    assert_de_tokens_error::<Email>(&[Token::Str("nope")], &EmailError.to_string());
}

// ── Password: read, never written ────────────────────────────────────────

#[gtest]
fn a_password_is_read_exactly() {
    // Read as given, spaces included; never trimmed or checked here.
    let password: Password = serde_json::from_str(r#"" correct horse ""#).unwrap();
    expect_that!(password.expose(), eq(" correct horse "));
}

#[gtest]
fn a_password_that_is_not_a_string_is_refused() {
    let read = serde_json::from_str::<Password>("12");
    expect_that!(read, err(anything()));
}

#[gtest]
fn a_password_is_a_plain_string_to_serde() {
    let password = Password::new(" correct horse ".into());
    assert_de_tokens(&password, &[Token::Str(" correct horse ")]);
    assert_de_tokens(&password, &[Token::String(" correct horse ")]);
}

// Writing a `Password` does not compile: `tests/ui-serde/`.

// ── Whole models ─────────────────────────────────────────────────────────

#[gtest]
fn a_model_round_trips() {
    let profile = Profile {
        id: Ref::new("p1"),
        email: Email::new("ada@example.org").unwrap(),
        manager: Some(Ref::new("p0")),
        friends: vec![Ref::new("p2"), Ref::new("p3")],
    };
    let text = serde_json::to_string(&profile).unwrap();
    let back: Profile = serde_json::from_str(&text).unwrap();
    expect_that!(back.id, eq(&profile.id));
    expect_that!(back.email, eq(&profile.email));
    expect_that!(back.manager, eq(&profile.manager));
    expect_that!(back.friends, eq(&profile.friends));
}

#[gtest]
fn a_new_model_round_trips_without_an_id() {
    let profile = Profile {
        id: Ref::default(),
        email: Email::new("ada@example.org").unwrap(),
        manager: None,
        friends: vec![],
    };
    let back: Profile = serde_json::from_str(&serde_json::to_string(&profile).unwrap()).unwrap();
    expect_that!(back.id.has_key(), eq(false));
    expect_that!(back.manager, none());
}

#[gtest]
fn a_model_with_a_password_is_read() {
    let sign_up: SignUp = serde_json::from_value(json!({
        "id": { "type": type_name::<SignUp>(), "key": "" },
        "email": "ada@example.org",
        "password": "correct horse",
    }))
    .unwrap();
    expect_that!(sign_up.id.has_key(), eq(false));
    expect_that!(sign_up.email.as_str(), eq("ada@example.org"));
    expect_that!(sign_up.password.expose(), eq("correct horse"));
}

#[gtest]
fn a_model_with_an_invalid_email_is_refused() {
    let read = serde_json::from_value::<SignUp>(json!({
        "id": { "type": type_name::<SignUp>(), "key": "" },
        "email": "nope",
        "password": "correct horse",
    }));
    expect_that!(read, err(displays_as(starts_with(EmailError.to_string()))));
}

#[gtest]
fn a_model_with_a_ref_to_the_wrong_type_is_refused() {
    let read = serde_json::from_value::<Profile>(json!({
        "id": { "type": type_name::<Profile>(), "key": "p1" },
        "email": "ada@example.org",
        "manager": { "type": type_name::<Question>(), "key": "q1" },
        "friends": [],
    }));
    expect_that!(
        read,
        err(displays_as(starts_with(format!(
            "expected a `Ref<{}>`, found a `Ref<{}>`",
            type_name::<Profile>(),
            type_name::<Question>(),
        ))))
    );
}
