# cet

Value types and constraints for plain [facet](https://facet.rs) models.

A model that only derives `Facet` cannot say that a `String` is an email
address, or that a quantity is at least 1. `cet` lets it say both, once, on
the model, to every consumer at the same time: a form library, a storage
layer, a serializer. The model depends on `cet` and on nothing else.

```rust
use facet::Facet;

#[derive(Facet)]
struct Account {
    email: cet::Email,
    password: cet::Password,
}
```

- **`Email`**: a valid email address by the rule a browser's
  `<input type=email>` uses (WHATWG), plus SMTP's length limits.
- **`Password`**: a string whose `Debug` never shows it.
- **`Ref<T>`**: a model's id, or its link to another model: a key, typed
  by the model it names, with no database in it. A new model's id is
  `Ref::default()`, with no key, until a storage layer saves it.

## Constraints

The rest of what is true of the data goes on the model, in facet's own
attribute, under `cet::`:

```rust
use facet::Facet;

#[derive(Facet)]
struct Unit {
    #[facet(cet::min_length = 1, cet::max_length = 30)]
    name: String,
    course: String,
    #[facet(cet::min = 1)]
    number: u32,
    #[facet(cet::min_items = 1)]
    topics: Vec<String>,
}
```

- **On a number**: `min`, `max`, values of the field's own type.
- **On text**: `min_length`, `max_length` (characters), `pattern` (HTML's
  syntax, checked when the model compiles).
- **On a list or a set**: `min_items`, `max_items`.
- **On any field**: `check = f`, where `f` is `fn(&T) -> Result<(), String>`.

On an `Option`, a constraint applies when there is a value. A key that does
not fit the field's type, a misspelt key and a bad regular expression are
compile errors, at the token at fault.

A reader (a form library, a storage layer) reads them back with
`cet::FieldDescriptor::of(field)`; `cet::FieldDescriptor::verify(shape)`
checks a whole model in a test, for what compiles but cannot hold (`min`
above `max`). `examples/` has models from apcsp and formoxus written this
way, and the design is [`MODEL_CONSTRAINTS_PLAN.md`](MODEL_CONSTRAINTS_PLAN.md).

## Storage keys

What means something only once a model is stored is a crate of its own,
`cet-storage`, written the same way under `cet_storage::`, so a model that
is never stored never sees it:

```rust
use facet::Facet;

#[derive(Facet)]
#[facet(cet_storage::unique_together(course, number))]
struct Unit {
    #[facet(cet_storage::unique, cet::max_length = 30)]
    slug: String,
    course: String,
    number: u32,
    #[facet(cet_storage::readonly, cet_storage::computed)]
    created_at: u64,
}
```

- **On any field**: `unique`, `readonly`, and `computed`, which needs the
  type to have a `Default` to stand in until the value is computed.
- **On the struct**: `unique_together(a, b, …)`, two fields or more, each
  checked to be one of the struct's when the model compiles.

A storage layer reads them back with
`cet_storage::StorageDescriptor::of(field)` and
`StorageDescriptor::unique_together(shape)`, and
`StorageDescriptor::verify(shape)` finds a key written twice. The design is
[`CET_STORAGE_DECISIONS.md`](CET_STORAGE_DECISIONS.md).

## serde

With the `serde` feature (off by default), `Email`, `Password` and `Ref`
are `Serialize` and `Deserialize`. A `Password` is written as its text, a
plain string, so a model holding one writes the password wherever the
model goes: keep it out of models that are logged or sent back. Its
`Debug` is redacted and it has no `Display`. A `Ref` is written as its key
alone, a plain string, the same text as its `Display`. So it still reads
after the app is rebuilt, and it works where a value is written with
`Display` and read with serde, as a Dioxus server function's path
parameter is. Nothing in the text says what the `Ref` points at: the types
on each side of the wire do that.

The feature also brings `#[cet::serde]`, so a model says how it is
represented once, in facet's attribute, and serde writes the same form:

```rust
use facet::Facet;
use serde::{Deserialize, Serialize};

#[cet::serde]
#[derive(Facet, Serialize, Deserialize)]
#[facet(tag = "type", rename_all = "snake_case")]
#[repr(u8)]
enum QuestionGroup {
    All { questions: Vec<String> },
    BigIdea { idea: u8 },
}
```

It copies `tag`, `content`, `untagged`, `rename` and a field's `default`,
turns `rename_all` into a `rename` for each name, made by facet's rule,
since facet and serde split acronyms differently, and turns a struct's
`default` into one on each field, since serde's would take the struct's
`Default` and facet's takes each field's type's. It goes above the derive. The
same keys written in `#[serde(…)]` as well are a compile error. The
design is [`REF_AND_REPR_DECISIONS.md`](REF_AND_REPR_DECISIONS.md).

[formoxus](https://github.com/toddobryan/formoxus) gives every `cet` type a
form field and widget, so a model holding one becomes a form with nothing
more to write.

## Crates

- `cet`: the types, the constraint grammar and its reader.
- `cet-storage`: the storage keys and their reader. Depends on `cet`.
- `cet-macros`: proc macros behind the grammar. Not used directly.
- `cet-serde-macros`: `#[cet::serde]`, through `cet`'s `serde` feature.
  Not used directly.
- `examples` (`cet-examples`, not published): real models with constraints
  and storage keys, read back in its tests.

## License

MIT OR Apache-2.0.
