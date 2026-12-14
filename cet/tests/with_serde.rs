//! cet's `serde` feature: `Ref`, `Email` and `Password` in a model that
//! crosses the wire with serde (`REF_AND_REPR_DECISIONS.md`, E and M).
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

use cet::{Email, EmailError, Password, Ref};
use facet::Facet;
use googletest::prelude::*;
use serde::{Deserialize, Serialize};
use serde_json::json;
use serde_test::{
    Token, assert_de_tokens, assert_de_tokens_error, assert_ser_tokens, assert_tokens,
};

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

/// A model holding a `Password`, written and read back like any other.
#[derive(Facet, Debug, Serialize, Deserialize)]
struct SignUp {
    id: Ref<SignUp>,
    email: Email,
    password: Password,
}

// ── Ref: written as its key alone ────────────────────────────────────────

#[gtest]
fn a_ref_is_written_as_its_key() {
    // The key alone, with no type (M): the same text as `Display`.
    let value = serde_json::to_value(Ref::<Question>::new("abc123")).unwrap();
    expect_that!(value, eq(&json!("abc123")));
}

#[gtest]
fn a_ref_is_a_plain_string_to_serde() {
    // Not a struct or a newtype around a string, so a format that marks
    // either (bincode, RON) writes it as a string too.
    let r = Ref::<Question>::new("abc123");
    assert_ser_tokens(&r, &[Token::Str("abc123")]);
    assert_de_tokens(&r, &[Token::Str("abc123")]);
    assert_de_tokens(&r, &[Token::String("abc123")]);
}

#[gtest]
fn a_ref_without_a_key_is_written_as_the_empty_string() {
    let value = serde_json::to_value(Ref::<Question>::default()).unwrap();
    expect_that!(value, eq(&json!("")));
}

#[gtest]
fn a_refs_serde_form_is_its_display_form() {
    // The reason for M: Dioxus writes a server function's path parameter
    // with `Display` and reads it back with serde, so the two must agree.
    for key in ["abc123", "", "question:abc123", "AP Classroom/Data"] {
        let r = Ref::<Question>::new(key);
        expect_that!(
            serde_json::to_value(&r).unwrap(),
            eq(&json!(r.to_string())),
            "{key:?}"
        );
    }
}

#[gtest]
fn a_ref_reads_back() {
    for key in [
        "abc123",
        "",
        "question:abc123",
        "AP Classroom/Data",
        "ünïcødé",
    ] {
        let text = serde_json::to_string(&Ref::<Question>::new(key)).unwrap();
        let back: Ref<Question> = serde_json::from_str(&text).unwrap();
        expect_that!(back, eq(&Ref::new(key)), "{key:?}");
    }
}

#[gtest]
fn a_key_that_looks_like_a_record_id_is_only_a_key() {
    // Nothing before a `:` is taken for a table or a type.
    let back: Ref<Question> = serde_json::from_str(r#""question:abc123""#).unwrap();
    expect_that!(back.key(), eq("question:abc123"));
}

#[gtest]
fn a_ref_to_another_type_reads_as_this_one() {
    // What M gives up: nothing in the text says which type it was written
    // for, so a `Ref<Tag>` reads back as a `Ref<Question>` with the same key.
    // Within one build the compiler keeps the two apart.
    let text = serde_json::to_string(&Ref::<Tag>::new("abc123")).unwrap();
    let back: Ref<Question> = serde_json::from_str(&text).unwrap();
    expect_that!(back, eq(&Ref::new("abc123")));
}

// ── Ref: refused when it is not a string ─────────────────────────────────

#[gtest]
fn the_old_object_form_is_refused() {
    // What a `Ref` was written as before M, by an older build.
    let read = serde_json::from_value::<Ref<Question>>(json!({
        "type": "with_serde::Question",
        "key": "abc123",
    }));
    expect_that!(read, err(anything()));
}

#[gtest]
fn a_ref_of_another_json_type_is_refused() {
    for text in ["12", "true", "null", "[]", r#"["abc123"]"#] {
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

// ── Password: a plain string, both ways ─────────────────────────────────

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
    // Both ways (N): a Dioxus server function needs `Serialize` on its
    // arguments in the server's build as well as the browser's.
    let password = Password::new(" correct horse ".into());
    assert_tokens(&password, &[Token::Str(" correct horse ")]);
    assert_de_tokens(&password, &[Token::String(" correct horse ")]);
}

#[gtest]
fn a_password_is_written_exactly() {
    // Spaces kept, as when read: what was typed is what is sent.
    let value = serde_json::to_value(Password::new(" correct horse ".into())).unwrap();
    expect_that!(value, eq(&json!(" correct horse ")));
}

#[gtest]
fn a_password_is_still_redacted_in_debug() {
    // Writing it with serde (N) did not open `Debug`: a model holding one
    // can still be logged with `{:?}`.
    let sign_up = SignUp {
        id: Ref::default(),
        email: Email::new("ada@example.org").unwrap(),
        password: Password::new("correct horse".into()),
    };
    let debug = format!("{sign_up:?}");
    expect_that!(debug, contains_substring(r#"Password("***")"#));
    expect_that!(debug, not(contains_substring("correct horse")));
}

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
        "id": "",
        "email": "ada@example.org",
        "password": "correct horse",
    }))
    .unwrap();
    expect_that!(sign_up.id.has_key(), eq(false));
    expect_that!(sign_up.email.as_str(), eq("ada@example.org"));
    expect_that!(sign_up.password.expose(), eq("correct horse"));
}

#[gtest]
fn a_model_with_a_password_round_trips() {
    let sign_up = SignUp {
        id: Ref::new("s1"),
        email: Email::new("ada@example.org").unwrap(),
        password: Password::new("correct horse".into()),
    };
    let back: SignUp = serde_json::from_str(&serde_json::to_string(&sign_up).unwrap()).unwrap();
    expect_that!(back.id, eq(&sign_up.id));
    expect_that!(back.email, eq(&sign_up.email));
    expect_that!(back.password, eq(&sign_up.password));
}

#[gtest]
fn a_model_with_an_invalid_email_is_refused() {
    let read = serde_json::from_value::<SignUp>(json!({
        "id": "",
        "email": "nope",
        "password": "correct horse",
    }));
    expect_that!(read, err(displays_as(starts_with(EmailError.to_string()))));
}

#[gtest]
fn a_model_is_written_with_bare_keys() {
    let profile = Profile {
        id: Ref::new("p1"),
        email: Email::new("ada@example.org").unwrap(),
        manager: Some(Ref::new("p0")),
        friends: vec![Ref::new("p2"), Ref::new("p3")],
    };
    expect_that!(
        serde_json::to_value(&profile).unwrap(),
        eq(&json!({
            "id": "p1",
            "email": "ada@example.org",
            "manager": "p0",
            "friends": ["p2", "p3"],
        }))
    );
}

#[gtest]
fn a_model_holding_the_old_object_form_is_refused() {
    let read = serde_json::from_value::<Profile>(json!({
        "id": { "type": "with_serde::Profile", "key": "p1" },
        "email": "ada@example.org",
        "manager": null,
        "friends": [],
    }));
    expect_that!(read, err(anything()));
}
