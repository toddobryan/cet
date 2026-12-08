//! `cet-storage`'s grammar and its reader, end to end: a model is written
//! with `#[facet(cet_storage::…)]`, and `StorageDescriptor` reads back what
//! it says.
//!
//! The compile errors are in `tests/ui/` (`compile_fail.rs`).

use cet::FieldDescriptor;
use cet_storage::{StorageDescriptor, StorageDescriptorError};
use facet::{Facet, Field, Shape, Type, UserType};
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

/// A field's three flags, `(unique, readonly, computed)`.
fn flags(shape: &'static Shape, name: &str) -> (bool, bool, bool) {
    let storage = StorageDescriptor::of(field(shape, name)).unwrap();
    (storage.unique, storage.readonly, storage.computed)
}

/// Every key, and a field with none.
#[derive(Facet)]
#[facet(
    cet_storage::unique_together(name, number),
    cet_storage::unique_together(email, label)
)]
struct Everything {
    #[facet(cet_storage::unique)]
    name: String,
    #[facet(cet_storage::readonly, cet_storage::computed)]
    created_at: u64,
    #[facet(cet_storage::computed)]
    updated_at: u64,
    #[facet(cet_storage::readonly)]
    email: String,
    #[facet(cet_storage::unique, cet_storage::readonly, cet_storage::computed)]
    slug: String,
    label: String,
    number: u32,
}

const EVERYTHING: &Shape = Everything::SHAPE;

// ----- Flags ---------------------------------------------------------------

#[gtest]
fn each_flag_reads_back_alone() {
    expect_that!(flags(EVERYTHING, "name"), eq((true, false, false)));
    expect_that!(flags(EVERYTHING, "email"), eq((false, true, false)));
    expect_that!(flags(EVERYTHING, "updated_at"), eq((false, false, true)));
}

#[gtest]
fn flags_read_back_together() {
    expect_that!(flags(EVERYTHING, "created_at"), eq((false, true, true)));
    expect_that!(flags(EVERYTHING, "slug"), eq((true, true, true)));
}

#[gtest]
fn a_field_without_keys_has_every_flag_false() {
    expect_that!(flags(EVERYTHING, "number"), eq((false, false, false)));
}

/// The other half of trap 1: a key `cet-storage` stores under its own
/// namespace is not one `cet`'s reader sees, so `FieldDescriptor::of` neither
/// panics on it as a key it does not know nor reports a constraint.
#[gtest]
fn cets_reader_does_not_see_these_keys() {
    for name in ["name", "created_at", "slug"] {
        let descriptor = FieldDescriptor::of(field(EVERYTHING, name)).unwrap();
        expect_that!(descriptor.constraints.is_none(), eq(true), "{name}");
        expect_that!(descriptor.validator.is_none(), eq(true), "{name}");
    }
}

// ----- unique_together -----------------------------------------------------

#[gtest]
fn unique_together_lists_read_back_in_order() {
    expect_that!(
        StorageDescriptor::unique_together(EVERYTHING),
        elements_are![
            eq(&["name", "number"].as_slice()),
            eq(&["email", "label"].as_slice())
        ]
    );
}

#[gtest]
fn a_struct_without_unique_together_has_none() {
    #[derive(Facet)]
    struct Plain {
        #[facet(cet_storage::unique)]
        n: u8,
    }
    expect_that!(StorageDescriptor::unique_together(Plain::SHAPE), is_empty());
}

#[gtest]
fn a_type_that_is_not_a_struct_has_none() {
    expect_that!(StorageDescriptor::unique_together(u8::SHAPE), is_empty());
}

#[derive(Facet)]
#[facet(cet_storage::unique_together(items, n))]
struct Page<T> {
    items: Vec<T>,
    #[facet(cet_storage::readonly)]
    n: u32,
}

/// facet's derive calls the grammar with `@const` on a struct with type
/// parameters; the keys read back the same.
#[gtest]
fn a_generic_struct_takes_the_keys() {
    let shape = Page::<String>::SHAPE;
    expect_that!(
        StorageDescriptor::unique_together(shape),
        elements_are![eq(&["items", "n"].as_slice())]
    );
    expect_that!(flags(shape, "n"), eq((false, true, false)));
}

// ----- An alias (trap 1) ---------------------------------------------------

/// The namespace a reader filters on is the one the grammar writes into the
/// `Attr`, not the one the dev wrote. A grammar arm that writes anything but
/// `"cet_storage"` makes its key invisible here.
mod aliased {
    use cet_storage as ds;
    use facet::Facet;

    #[derive(Facet)]
    #[facet(ds::unique_together(code, term))]
    pub(super) struct Course {
        #[facet(ds::unique)]
        pub(super) code: String,
        #[facet(ds::readonly, ds::computed)]
        pub(super) created_at: u64,
        pub(super) term: u32,
    }

    // `ds` is only reached through the derive's expansion.
    const _: () = {
        let _ = ds::StorageDescriptor::of;
    };
}

#[gtest]
fn a_key_written_through_an_alias_reads_back() {
    let shape = aliased::Course::SHAPE;
    expect_that!(flags(shape, "code"), eq((true, false, false)));
    expect_that!(flags(shape, "created_at"), eq((false, true, true)));
    expect_that!(
        StorageDescriptor::unique_together(shape),
        elements_are![eq(&["code", "term"].as_slice())]
    );
}

#[gtest]
fn cets_reader_does_not_see_an_aliased_key() {
    let descriptor = FieldDescriptor::of(field(aliased::Course::SHAPE, "created_at")).unwrap();
    expect_that!(descriptor.constraints.is_none(), eq(true));
}

// ----- Two namespaces in one attribute (trap 2) ----------------------------

#[derive(Facet)]
struct Account {
    #[facet(cet::max_length = 30, cet_storage::unique)]
    username: String,
    #[facet(cet_storage::readonly)]
    #[facet(cet::min = 1)]
    number: u32,
}

#[gtest]
fn each_namespace_goes_to_its_own_reader() {
    let username = field(Account::SHAPE, "username");
    let Some(cet::Constraints::Text { max_length, .. }) =
        FieldDescriptor::of(username).unwrap().constraints
    else {
        panic!("not text")
    };
    expect_that!(max_length, some(eq(30)));
    expect_that!(flags(Account::SHAPE, "username"), eq((true, false, false)));
}

#[gtest]
fn each_namespace_goes_to_its_own_reader_across_two_attributes() {
    let number = field(Account::SHAPE, "number");
    expect_that!(
        matches!(
            FieldDescriptor::of(number).unwrap().constraints,
            Some(cet::Constraints::Ordered { .. })
        ),
        eq(true)
    );
    expect_that!(flags(Account::SHAPE, "number"), eq((false, true, false)));
}

// ----- What compiles but cannot hold ---------------------------------------

// clippy's `duplicated_attributes` (1.100 on) flags the repeated keys below,
// which are the point.
#[expect(
    clippy::duplicated_attributes,
    reason = "a key written twice is what `StorageDescriptor::of` must refuse"
)]
#[derive(Facet)]
struct Broken {
    #[facet(cet_storage::readonly, cet_storage::readonly)]
    created_at: u64,
    #[facet(cet_storage::unique)]
    #[facet(cet_storage::unique)]
    code: String,
}

mod broken_through_an_alias {
    use cet_storage as ds;
    use facet::Facet;

    /// The same key, written once through the alias and once by its name.
    #[derive(Facet)]
    pub(super) struct Broken {
        #[facet(ds::computed, cet_storage::computed)]
        pub(super) total: u64,
    }

    const _: () = {
        let _ = ds::StorageDescriptor::of;
    };
}

fn error(shape: &'static Shape, name: &str) -> String {
    StorageDescriptor::of(field(shape, name))
        .unwrap_err()
        .to_string()
}

#[gtest]
fn a_key_written_twice_is_refused() {
    expect_that!(
        error(Broken::SHAPE, "created_at"),
        eq("`created_at`: `cet_storage::readonly` is written twice")
    );
}

#[gtest]
fn a_key_written_twice_in_two_attributes_is_refused() {
    expect_that!(
        error(Broken::SHAPE, "code"),
        eq("`code`: `cet_storage::unique` is written twice")
    );
}

/// The message names `cet_storage` whatever the dev wrote: the grammar sees
/// the alias, but the reader sees only the namespace the grammar stored
/// (decisions, "What was checked" 2).
#[gtest]
fn a_key_written_twice_through_an_alias_is_named_by_the_crate() {
    expect_that!(
        error(broken_through_an_alias::Broken::SHAPE, "total"),
        eq("`total`: `cet_storage::computed` is written twice")
    );
}

// ----- verify --------------------------------------------------------------

#[expect(
    clippy::duplicated_attributes,
    reason = "a key written twice is what `verify` must find"
)]
#[derive(Facet)]
struct School {
    #[facet(cet_storage::unique, cet_storage::unique)]
    code: String,
    units: Vec<Unit>,
    head: Option<Box<Teacher>>,
    rooms_by_code: std::collections::BTreeMap<String, Room>,
}

/// Reached only as a map's value.
// Not `expect`: whether clippy flags a key repeated across two attributes,
// rather than within one, is not what this test is about.
#[allow(
    clippy::duplicated_attributes,
    reason = "a key written twice is what `verify` must find"
)]
#[derive(Facet)]
struct Room {
    #[facet(cet_storage::readonly)]
    #[facet(cet_storage::readonly)]
    built: u16,
}

#[expect(
    clippy::duplicated_attributes,
    reason = "a key written twice is what `verify` must find"
)]
#[derive(Facet)]
#[repr(u8)]
#[allow(dead_code)]
enum Unit {
    Reading {
        #[facet(cet_storage::unique)]
        pages: u32,
    },
    Quiz {
        #[facet(cet_storage::computed, cet_storage::computed)]
        questions: u8,
    },
}

#[allow(
    clippy::duplicated_attributes,
    reason = "a key written twice is what `verify` must find"
)]
#[derive(Facet)]
struct Teacher {
    #[facet(cet_storage::computed)]
    #[facet(cet_storage::computed)]
    hired: u64,
    // A cycle: verify reads each type once.
    mentor: Option<Box<Teacher>>,
}

#[gtest]
fn verify_finds_every_error_in_every_nested_type() {
    let errors = StorageDescriptor::verify(School::SHAPE).unwrap_err();
    expect_that!(
        errors
            .iter()
            .map(StorageDescriptorError::to_string)
            .collect::<Vec<_>>(),
        elements_are![
            eq("`School.code`: `cet_storage::unique` is written twice"),
            eq("`Unit::Quiz.questions`: `cet_storage::computed` is written twice"),
            eq("`Teacher.hired`: `cet_storage::computed` is written twice"),
            eq("`Room.built`: `cet_storage::readonly` is written twice"),
        ]
    );
}

#[gtest]
fn verify_finds_an_error_inside_a_variant() {
    let errors = StorageDescriptor::verify(Unit::SHAPE).unwrap_err();
    expect_that!(
        errors
            .iter()
            .map(StorageDescriptorError::to_string)
            .collect::<Vec<_>>(),
        elements_are![eq(
            "`Unit::Quiz.questions`: `cet_storage::computed` is written twice"
        )]
    );
}

#[gtest]
fn verify_passes_a_sound_model() {
    expect_that!(StorageDescriptor::verify(EVERYTHING), ok(eq(&())));
    expect_that!(
        StorageDescriptor::verify(aliased::Course::SHAPE),
        ok(eq(&()))
    );
}

/// `cet`'s keys are `cet`'s reader's business: a model `FieldDescriptor`
/// would refuse is sound as far as storage goes.
#[gtest]
fn verify_ignores_cets_keys() {
    #[derive(Facet)]
    struct Crossed {
        #[facet(cet::min = 9, cet::max = 1, cet_storage::unique)]
        seats: u8,
    }
    expect_that!(StorageDescriptor::verify(Crossed::SHAPE), ok(eq(&())));
}

// ----- A unique_together written twice (decision D) ------------------------

#[expect(
    clippy::duplicated_attributes,
    reason = "a list written twice is what `verify` must refuse"
)]
#[derive(Facet)]
#[facet(
    cet_storage::unique_together(student, section),
    cet_storage::unique_together(student, section)
)]
struct Enrolment {
    student: u32,
    section: u32,
}

// clippy's `duplicated_attributes` flags a field named in two lists, in any
// order, even where the lists differ.
#[allow(
    clippy::duplicated_attributes,
    reason = "two lists naming the same fields in another order is the point"
)]
#[derive(Facet)]
#[facet(
    cet_storage::unique_together(number, row),
    cet_storage::unique_together(row, number)
)]
struct Seat {
    row: char,
    number: u8,
}

/// Overlapping lists are different rules, not a repeat.
// clippy's `duplicated_attributes` flags a field named in two lists, in any
// order, even where the lists differ.
#[allow(
    clippy::duplicated_attributes,
    reason = "two lists naming the same fields in an overlap is the point"
)]
#[derive(Facet)]
#[facet(
    cet_storage::unique_together(row, number),
    cet_storage::unique_together(row, number, hall)
)]
struct HallSeat {
    hall: u8,
    row: char,
    number: u8,
}

fn verify_errors(shape: &'static Shape) -> Vec<String> {
    StorageDescriptor::verify(shape)
        .unwrap_err()
        .iter()
        .map(StorageDescriptorError::to_string)
        .collect()
}

#[gtest]
fn verify_refuses_a_unique_together_written_twice() {
    expect_that!(
        verify_errors(Enrolment::SHAPE),
        elements_are![eq(
            "`Enrolment`: `cet_storage::unique_together(student, section)` is written twice"
        )]
    );
}

#[gtest]
fn verify_refuses_a_unique_together_written_twice_in_another_order() {
    expect_that!(
        verify_errors(Seat::SHAPE),
        elements_are![eq(
            "`Seat`: `cet_storage::unique_together(row, number)` covers the same fields \
             as `cet_storage::unique_together(number, row)`"
        )]
    );
}

#[gtest]
fn overlapping_unique_together_lists_are_not_a_repeat() {
    expect_that!(StorageDescriptor::verify(HallSeat::SHAPE), ok(eq(&())));
}

/// `unique_together` reads what was written; only `verify` judges it.
#[gtest]
fn unique_together_returns_a_repeated_list_as_written() {
    expect_that!(
        StorageDescriptor::unique_together(Seat::SHAPE),
        elements_are![
            eq(&["number", "row"].as_slice()),
            eq(&["row", "number"].as_slice())
        ]
    );
}
