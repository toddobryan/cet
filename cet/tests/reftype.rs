//! `cet::Ref<T>`, from outside the crate: a typed reference from one model to
//! another, naming no database (`REF_AND_REPR_DECISIONS.md`, decisions A to
//! D and "B's conflict, resolved").
//!
//! What a key means is up to the reader: for a database it is a primary key,
//! non-empty once the model is saved. So `Ref` accepts any string, the empty
//! one included, and the empty key is what a model not yet saved holds.

use std::collections::{BTreeSet, HashSet};
use std::convert::Infallible;
use std::rc::Rc;

use cet::Ref;
use facet::{Facet, Field, Shape, Type, UserType};
use facet_reflect::Peek;
use googletest::prelude::*;

/// A model that implements `Facet` and nothing else, so every trait test
/// below shows that `Ref<T>`'s impls ask nothing of `T` (decision D).
#[derive(Facet)]
struct Bare {
    n: u8,
}

#[derive(Facet)]
struct Person {
    id: Ref<Person>,
    name: String,
}

/// A model with a table: its own id first, as every such model has, then a
/// reference to itself through an `Option`, a list of references, and a
/// reference to another model.
#[derive(Facet)]
struct Question {
    id: Ref<Question>,
    parent: Option<Ref<Question>>,
    tags: Vec<Ref<Tag>>,
    author: Ref<Person>,
}

#[derive(Facet)]
struct Tag {
    id: Ref<Tag>,
}

/// A generic model's id names the model with its parameter.
#[derive(Facet)]
struct Wrapper<U> {
    id: Ref<Wrapper<U>>,
    value: U,
}

fn field(shape: &'static Shape, name: &str) -> &'static Field {
    let Type::User(UserType::Struct(st)) = shape.ty else {
        panic!("{shape} is not a struct");
    };
    st.fields
        .iter()
        .find(|field| field.name == name)
        .unwrap_or_else(|| panic!("{shape} has no field {name}"))
}

/// The `T` of a `Ref<T>`'s shape, as a reader such as Ithell finds it.
fn referent(shape: &'static Shape) -> &'static Shape {
    let [param] = shape.type_params else {
        panic!("{shape} should have exactly one type parameter");
    };
    param.shape
}

// ── Building one ─────────────────────────────────────────────────────────

#[gtest]
fn new_keeps_the_key_it_is_given() {
    let r = Ref::<Bare>::new("abc123");
    expect_that!(r.key(), eq("abc123"));
    expect_that!(r.has_key(), eq(true));
}

#[gtest]
fn new_takes_a_string_as_well_as_a_str() {
    let r = Ref::<Bare>::new(String::from("abc123"));
    expect_that!(r.key(), eq("abc123"));
}

#[gtest]
fn default_has_no_key() {
    // What a model holds until it is saved and the database makes its key.
    let r = Ref::<Bare>::default();
    expect_that!(r.key(), eq(""));
    expect_that!(r.has_key(), eq(false));
}

#[gtest]
fn new_with_an_empty_key_is_the_default() {
    // Any string is a key, so the empty one is not refused; it is simply the
    // same as having none yet.
    let r = Ref::<Bare>::new("");
    expect_that!(r.has_key(), eq(false));
    expect_that!(r, eq(&Ref::<Bare>::default()));
}

#[gtest]
fn a_key_is_kept_exactly() {
    // cet checks nothing about a key: spaces, a colon (no table prefix is
    // parsed off) and non-ASCII come back as they went in.
    for key in [" ", "question:abc123", "ünïcødé", "a b\tc"] {
        expect_that!(Ref::<Bare>::new(key).key(), eq(key));
    }
}

#[gtest]
fn a_new_model_is_built_with_a_default_id() {
    let person = Person {
        id: Ref::default(),
        name: "Ada".into(),
    };
    expect_that!(person.id.has_key(), eq(false));
    expect_that!(person.name, eq("Ada"));
}

#[gtest]
fn a_generic_model_has_an_id_too() {
    let w = Wrapper {
        id: Ref::new("w1"),
        value: 3u8,
    };
    expect_that!(w.id.key(), eq("w1"));
    expect_that!(w.value, eq(3));
}

// ── As text ──────────────────────────────────────────────────────────────

#[gtest]
fn displays_as_its_key_alone() {
    // No table name: cet does not know it (decision C).
    expect_that!(Ref::<Bare>::new("abc123").to_string(), eq("abc123"));
    expect_that!(Ref::<Bare>::default().to_string(), eq(""));
}

#[gtest]
fn parses_any_string_as_its_key() {
    // `FromStr` cannot fail, and says so in its type.
    let parsed: Result<Ref<Bare>, Infallible> = "abc123".parse();
    expect_that!(parsed, ok(eq(&Ref::new("abc123"))));
    let empty: Result<Ref<Bare>, Infallible> = "".parse();
    expect_that!(empty, ok(eq(&Ref::default())));
}

#[gtest]
fn parses_the_text_exactly() {
    // Not trimmed: the text is the key, whatever it is.
    let parsed: Ref<Bare> = " a b ".parse().unwrap();
    expect_that!(parsed.key(), eq(" a b "));
}

#[gtest]
fn display_and_parse_round_trip() {
    for key in ["abc123", "", "question:abc123", "ünïcødé"] {
        let r = Ref::<Bare>::new(key);
        let back: Ref<Bare> = r.to_string().parse().unwrap();
        expect_that!(back, eq(&r));
    }
}

// ── Its traits, on a `T` that has none of them (decision D) ──────────────

#[gtest]
fn clones() {
    let r = Ref::<Bare>::new("abc123");
    expect_that!(r.clone(), eq(&r));
}

#[gtest]
fn equal_by_key() {
    expect_that!(Ref::<Bare>::new("a"), eq(&Ref::new("a")));
    expect_that!(Ref::<Bare>::new("a"), not(eq(&Ref::new("b"))));
}

#[gtest]
fn two_unsaved_ids_are_equal() {
    // Accepted (decided 2026-12-05): `Eq` is the key's, and two new models
    // both have the empty key. A reader that must tell new models apart
    // compares the models, not their ids.
    expect_that!(Ref::<Bare>::default(), eq(&Ref::default()));
    let set: HashSet<Ref<Bare>> = [Ref::default(), Ref::default()].into();
    expect_that!(set.len(), eq(1));
}

#[gtest]
fn hashes_by_key() {
    let set: HashSet<Ref<Bare>> = [Ref::new("a"), Ref::new("b"), Ref::new("a")].into();
    expect_that!(set.len(), eq(2));
    expect_that!(set.contains(&Ref::new("b")), eq(true));
}

#[gtest]
fn orders_by_key() {
    let set: BTreeSet<Ref<Bare>> = [Ref::new("b"), Ref::new(""), Ref::new("a")].into();
    let keys: Vec<&str> = set.iter().map(Ref::key).collect();
    expect_that!(keys, elements_are![eq(&""), eq(&"a"), eq(&"b")]);
    expect_that!(
        Ref::<Bare>::new("a").partial_cmp(&Ref::new("b")),
        some(eq(std::cmp::Ordering::Less))
    );
}

#[gtest]
fn debugs_as_its_type_and_key() {
    expect_that!(
        format!("{:?}", Ref::<Bare>::new("abc123")),
        eq(r#"Ref<Bare>("abc123")"#)
    );
    expect_that!(
        format!("{:?}", Ref::<Bare>::default()),
        eq(r#"Ref<Bare>("")"#)
    );
}

#[gtest]
fn is_send_and_sync_whatever_t_is() {
    // `Rc` is neither, so a plain `PhantomData<T>` would make the `Ref`
    // neither too; `PhantomData<fn() -> T>` does not (box 1, finding 3).
    // Only the type is named, so `Local` needs no `Facet`.
    fn send_and_sync<X: Send + Sync>() {}
    #[allow(dead_code)]
    struct Local(Rc<u8>);
    send_and_sync::<Ref<Local>>();
}

// ── Its shape, as a reader sees it (decision A) ──────────────────────────

#[gtest]
fn a_reader_finds_t_in_the_shape() {
    // Compared by `Shape.id`, never by address: two shapes of one type may be
    // different pointers (box 1, finding 2).
    let id = field(Question::SHAPE, "id").shape();
    expect_that!(referent(id).id, eq(Question::SHAPE.id));
    let author = field(Question::SHAPE, "author").shape();
    expect_that!(referent(author).id, eq(Person::SHAPE.id));
    expect_that!(referent(author).id, not(eq(Question::SHAPE.id)));
}

#[gtest]
fn a_generic_models_id_names_the_model_with_its_parameter() {
    let id = field(<Wrapper<u8>>::SHAPE, "id").shape();
    expect_that!(referent(id).id, eq(<Wrapper<u8>>::SHAPE.id));
    expect_that!(referent(id).id, not(eq(<Wrapper<u16>>::SHAPE.id)));
}

#[gtest]
fn a_reader_finds_the_key_in_the_key_field() {
    // `Ref` cannot be `transparent` (box 1, finding 4), so a reader takes its
    // key from the field named `key`.
    let question = Question {
        id: Ref::new("q1"),
        parent: None,
        tags: vec![],
        author: Ref::new("p1"),
    };
    let model = Peek::new(&question).into_struct().unwrap();
    let key = |name: &str| {
        model
            .field_by_name(name)
            .unwrap()
            .into_struct()
            .unwrap()
            .field_by_name("key")
            .unwrap()
            .as_str()
            .map(str::to_owned)
    };
    expect_that!(key("id"), some(eq("q1")));
    expect_that!(key("author"), some(eq("p1")));
}

#[gtest]
fn reading_a_self_referencing_shape_terminates() {
    // `id: Ref<Self>` and `parent: Option<Ref<Self>>` name the model inside
    // its own shape; walking down the type parameters reaches it again
    // rather than building it first (box 1, finding 1).
    let mut shape = Question::SHAPE;
    for _ in 0..4 {
        shape = referent(field(shape, "id").shape());
    }
    expect_that!(shape.id, eq(Question::SHAPE.id));
    let _ = field(Question::SHAPE, "parent").shape();
    let _ = field(Question::SHAPE, "tags").shape();
}
