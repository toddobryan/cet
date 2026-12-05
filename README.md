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

Model constraints, written as `#[facet(cet::min = 1)]` and the like, are
being built: see [`MODEL_CONSTRAINTS_PLAN.md`](MODEL_CONSTRAINTS_PLAN.md).

[formoxus](https://github.com/toddobryan/formoxus) gives every `cet` type a
form field and widget, so a model holding one becomes a form with nothing
more to write.

## Crates

- `cet`: the types, and (soon) the constraint grammar and its reader.
- `cet-macros`: proc macros behind the grammar. Not used directly.

## License

MIT OR Apache-2.0.
