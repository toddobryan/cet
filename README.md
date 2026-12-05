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

## Constraints

The rest of what is true of the data goes on the model, in facet's own
attribute, under `cet::`:

```rust
use facet::Facet;

#[derive(Facet)]
#[facet(cet::unique_together(course, number))]
struct Unit {
    #[facet(cet::min_length = 1, cet::max_length = 30)]
    name: String,
    course: String,
    #[facet(cet::min = 1)]
    number: u32,
    #[facet(cet::min_items = 1)]
    topics: Vec<String>,
    #[facet(cet::readonly, cet::computed)]
    created_at: u64,
}
```

- **On a number**: `min`, `max`, values of the field's own type.
- **On text**: `min_length`, `max_length` (characters), `pattern` (HTML's
  syntax, checked when the model compiles).
- **On a list or a set**: `min_items`, `max_items`.
- **On any field**: `check = f`, where `f` is `fn(&T) -> Result<(), String>`;
  `unique`, `readonly`, `computed`.
- **On the struct**: `unique_together(a, b, …)`.

On an `Option`, a constraint applies when there is a value. A key that does
not fit the field's type, a misspelt key, a bad regular expression and a
`unique_together` naming no field are compile errors, at the token at fault.

A reader (a form library, a storage layer) reads them back with
`cet::Descriptor::of(field)`; `cet::Descriptor::verify(shape)` checks a whole
model in a test, for what compiles but cannot hold (`min` above `max`).
`examples/` has models from apcsp and formoxus written this way, and the
design is [`MODEL_CONSTRAINTS_PLAN.md`](MODEL_CONSTRAINTS_PLAN.md).

[formoxus](https://github.com/toddobryan/formoxus) gives every `cet` type a
form field and widget, so a model holding one becomes a form with nothing
more to write.

## Crates

- `cet`: the types, the constraint grammar and its reader.
- `cet-macros`: proc macros behind the grammar. Not used directly.
- `examples` (`cet-examples`, not published): real models with constraints,
  read back in its tests.

## License

MIT OR Apache-2.0.
