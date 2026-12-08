# Model constraints in `cet`: `#[facet(cet::…)]` on a plain model

**Note, 2026-12-07:** `unique`, `unique_together`, `readonly` and
`computed` have moved to the `cet-storage` crate and are written
`cet_storage::unique` and so on, read back with
`cet_storage::StorageDescriptor`; `cet`'s `Descriptor` is now
`FieldDescriptor`, without the flags. Their meaning did not change. What
this plan says about them is history: see `CET_STORAGE_DECISIONS.md`.

Status: 2026-12-04. Written by Claude at Todd's request in the formoxus repo,
the day `cet` (Email and Password) merged into formoxus's `main`; moved here
the same day, when `cet` became its own repo, and split in two. This half is
the grammar and its reader. formoxus's half, how formoxus applies the
constraints, is `formoxus/MODEL_CONSTRAINTS_PLAN.md` in the formoxus repo.

The two halves share one set of decision letters, A to M, decided together
(M first, then A to L, all by Todd on 2026-12-04). Each decision's text
lives with the work it shapes: B, F, H and J are formoxus's alone and are
only there; A, C, G, I and L are split, each half in its repo. N (the
reader's API, 2026-12-05) came after and is this repo's alone. Paths such
as `formoxus-macros/src/form/field.rs` or `CUSTOM_FIELDS_PLAN.md` are the
formoxus repo's, as is any `.claude/memory/` file not in this repo's.

## Why

A model is plain: it derives `Facet` and nothing else (formoxus's
`.claude/memory/models_stay_plain.md`). But some facts about its data are
true wherever the data goes, and every consumer needs them: a quantity is at
least 1, a username is at most 30 characters, no two users share one. Today
each layer says them again in its own words. apcsp's `number: u32` carries
`#[surreal_table(type = "int", assertion = "$value >= 1")]` for storage, and a
form over the same model would need `number => { min: 1 }` in `form!`. The two
can drift, and the model, which is where a reader looks, says nothing.

`CET_PLAN.md` decisions K to Q settled WHERE each constraint lives. This plan
builds the ones that live on the model, written in `cet`'s namespace so the
model depends on `cet` and not on formoxus or a storage layer:

```rust
#[derive(Facet, Clone, Debug, PartialEq)]
#[facet(cet::unique_together(name, parent))]
struct Topic {
    #[facet(cet::unique, cet::max_length = 30)]
    name: String,
    parent: Ref<Course>,
    #[facet(cet::min = 1)]
    number: u32,
    #[facet(cet::readonly, cet::computed)]
    created_at: Timestamp,
}
```

formoxus is the first reader. `ithell`'s `table!` will be the second, and is
out of this plan.

## What exists, checked 2026-12-04

1. **The grammar is proven**, first on 2026-11-25 (facet 0.46.5, probed
   under the name `facetous`; `.claude/memory/cet_constraints_probe.md`)
   and again, more thoroughly, in box 2 below:
   1. The facet derive expands a field's `#[facet(cet::min = 1)]` to
      `cet::__attr!(…)` and hands it the field's TYPE. A hand-written
      `macro_rules! __attr` in `cet` can therefore store each value typed by
      the field: `min = 1` on a `u8` is a `u8`, and on an `Option<u64>` a
      `u64`.
   2. Every misuse is a compile error at the key or value, with no formoxus
      involved: `max = 256` on a `u8`, `min = 0.5` on a `u32`, `min` on a
      `String`, `max_length` on a `u32`, `min_items` on a `String`, a `check`
      function taking the wrong type, and an unknown key.
   3. `check = f` is stored type-erased, so a reader holding only the shape
      can call it. It cannot name a generic struct's type parameters, the
      same limit facet's own `validator` has.
   4. `use cet as rules;` then `rules::min` works; the stored namespace is
      still `"cet"`.
   5. A `const fn` can read a field's attributes off its parent's shape, by
      field name, so `form!`'s `const _` items can see them.
   6. NOT checkable at compile time: `min` above `max`, since each attribute
      expands alone (decision F, formoxus's). A `pattern`'s regex syntax IS,
      through `cet-macros` (decision E).
2. **`cet-macros` exists** (2026-12-04): `__pattern!` and `__error!`,
   re-exported hidden from `cet`. Box 4.

## The design

1. **`cet`** gains the grammar: `__attr!`, a payload type per constraint, the
   trait that types each value by the field and gives it its kind (decision
   N, which replaces A's three traits), and the reader. The keys, from `CET_PLAN.md` decision L:
   1. On a number: `min`, `max`.
   2. On text: `min_length`, `max_length`, `pattern` (HTML's syntax, matching
      the whole value).
   3. On a list or set: `min_items`, `max_items`.
   4. On any field: `check = fn(&T) -> Result<(), String>`.
   5. Flags: `unique`, `readonly`, `computed`.
   6. On the struct: `unique_together(a, b, …)`.
2. **Readers** apply them: formoxus when it builds a form (its half of the
   plan), `ithell` later.

## Decisions

A. **(`cet`'s half.) A constraint must fit the field's Rust TYPE, checked
   at compile time.** Todd asked whether the field could be checked to allow
   the constraint. It can, against the field's Rust type (formoxus's half
   says why that is the right question there, not its formoxus `Field`).
   facet's derive hands `cet::__attr!` the field's type, and each key needs a
   `cet` trait on it, so a misfit is a compile error at the key, with an
   `on_unimplemented` message:

   1. `min`, `max` need `cet::Numeric`: the integers and floats.
   2. `min_length`, `max_length`, `pattern` need `cet::Text`: `String`,
      `Email`, `Password`.
   3. `min_items`, `max_items` need `cet::Items`: `Vec`, `BTreeSet`,
      `HashSet`.
   4. Each also on an `Option` of those (decision C).

   **Todd then asked: does `cet` implement the traits for the standard
   types?** Yes, the ones formoxus renders, and an `Option` of each.
   DECIDED (Todd, 2026-12-04):

   1. `Numeric`: `i8`, `i16`, `i32`, `i64`, `u8`, `u16`, `u32`, `u64`,
      `f32`, `f64`. `Bound` is the type itself (the `Option` peeled).
   2. `Text`: `String`, `Email`, `Password`. The bound is a `usize`, a
      character count, whatever the type.
   3. `Items`: `Vec<T>`, `BTreeSet<T>`, `HashSet<T, S>`, for any `T`. The
      bound is a `usize`.

   Left out for now, each addable later without breaking anything:
   `usize`, `isize`, `i128`, `u128` (formoxus does not render them), and
   `&str`, `Box<str>`, `Cow<str>`, arrays. A dev's own type opts in with
   an impl in their crate (`impl cet::Text for Markdown`), and a `Numeric`
   bound on it must then be a `const` expression of that type, since
   `__attr!` stores the value in a `const`. `Numeric` requires `PartialOrd`,
   which facet records and a reader compares through. A third-party type in
   a model (say `rust_decimal::Decimal`) cannot be opted in by the dev
   (orphan rule): `cet` would impl it behind a feature, or the dev wraps it.

C. **(`cet`'s half.) On an `Option`, a constraint applies to the value when
   there is one**, and the bound is stored peeled (`Option<u64>`'s `min` is
   a `u64`). It never makes the field required: `nickname: Option<String>`
   with `max_length = 30` may be blank. DECIDED (Todd, 2026-12-04), as
   recommended.

D. **Field-level only, for now.** A constraint on the TYPE
   (`#[facet(cet::max_length = 40)] struct Tag(String);`) would apply
   wherever the type appears, list and set items included, and the probe
   showed a `const fn` can read type-level attributes. But it raises
   questions this plan need not answer (a type's constraint and a field's on
   the same value, a constraint on a type a reader reaches through a list
   entry). DECIDED (Todd, 2026-12-04), as recommended: refuse it now (the
   `__attr!` arm without a field is a compile error, at the key, through
   `__error!`), and plan it later if apcsp wants one.

E. **A `pattern`'s regex syntax is checked at compile time, through
   `cet-macros`. DECIDED (Todd, 2026-12-04).**

   Todd asked how formoxus does it: `form!` is a proc macro, so it hands the
   pattern literal to `regress` while it runs (`checked_pattern` in
   `formoxus-macros/src/form/field.rs`), with the `v` flag a browser uses,
   and a bad pattern is a compile error at the literal. `cet` cannot do that
   in `__attr!` itself: facet's derive calls `cet::__attr!` by name, so it is
   a `macro_rules!`, which matches tokens but cannot run code. So
   `__attr!`'s `pattern` arm forwards the literal to `cet::__pattern!`, in
   `cet-macros`, which depends on `regress` and `litrs` (to read the string
   literal), and no `syn`. The error matches `form!`'s, at the literal. Cost:
   one small proc-macro crate, run at compile time and absent at run time,
   and no extra line on any struct (the extra line is what sank
   `#[cet::model]`, decision M). `cet-macros` must use the same `regress`
   version formoxus checks values with. The rejected alternative was a panic
   when a form is built, which `ithell` would have needed a copy of.

   A reader still compiles the pattern at run time to use it, and
   `cet::pattern`'s docs say the syntax is HTML's (ECMAScript, `v` flag).

G. **(`cet`'s half.) `check = fn(&T) -> Result<(), String>`**, one per
   field, stored type-erased so a reader can call it with only the shape. A
   reader runs it after the built-in constraints, and its `Err` text is the
   message. Not on a field of a generic struct (a limit of the grammar,
   documented). DECIDED (Todd, 2026-12-04), as recommended.

I. **(`cet`'s half.) `computed` requires `Default`, in `cet`, for every
   reader.** DECIDED (Todd, 2026-12-04), after box 2: "it doesn't have to be
   the real value, just a reasonable default". A computed field is one
   whoever creates the record does not supply, so any reader that builds the
   model before the value exists needs a placeholder. The `computed` arm
   checks it with `pub const fn __default<T: Default>() {}`, so a type
   without one is rustc's "the trait bound `Stamp: Default` is not
   satisfied" at the field's type. (`CET_PLAN.md` decision O: formoxus fills
   a computed field with its `Default`.) `ithell` reading a stored record
   loses nothing.

K. **DECIDED (Todd, 2026-12-04): the reader lives in `cet`, with facet's
   `reflect`.** `cet::Constraints::of(field: &facet::Field)` (and `of_struct`
   for `unique_together`), so formoxus and `ithell` share one reader and
   cannot disagree about the grammar. The draft made that conditional on
   writing it without `reflect`; Todd: `ithell` will likely need `reflect`
   too, so `cet` turns it on, always, with no `cet` feature. In an app with
   formoxus or `ithell`, `reflect` was compiled anyway (cargo unifies
   features), so only a model crate built alone pays.

   The reader needs one `unsafe` (box 2, finding 8). DECIDED (Todd,
   2026-12-04): allow it on that one item, with a SAFETY comment, and ask
   facet upstream for a safe `Peek` from an `OxRef` (or from an `Attr`). The
   workspace denies `unsafe_code`, which an `#[allow]` on one item overrides.

L. **(`cet`'s half.) Who builds what.** DECIDED (Todd, 2026-12-04), as in
   `CET_PLAN.md` decision I: Claude probes and writes the tests first; Todd
   writes the grammar and the reader (box 4). Claude wrote `cet-macros`
   (Todd asked).

M. **DECIDED (Todd, 2026-12-04): constraints are spelled
   `#[facet(cet::…)]`**, several on one field sharing one attribute:
   `#[facet(cet::unique, cet::max_length = 30)]`. Todd asked whether it could
   be shorter; neither shorter spelling works at a price worth paying:
   1. **`#[cet(min = 3)]` alone is refused by rustc** ("cannot find
      attribute `cet`"). A field attribute must be a helper some derive on
      the struct declares, and facet's declares only `facet`
      (`#[proc_macro_derive(Facet, attributes(facet))]` in facet-macros
      0.46.5). A `cet` derive could declare it, but could not put the
      values into the shape, which only facet's derive writes and which is
      the only place a reader walking a model's nested types can find them.
      Rust has no attribute macros on fields, so `#[cet::min(3)]` is out
      too. What would work is a struct-level `#[cet::model]` above the
      derive that rewrites `#[cet(…)]` into `#[facet(cet::…)]`; Todd ruled
      it out as not worth a proc-macro crate in `cet` and one more line on
      every struct.
   2. **`#[facet(min = 3)]`, with no namespace, cannot be made to reach
      `cet`.** facet's derive sends a key without a namespace to
      `::facet::__attr!` by an absolute path (`emit_attr_for_field` in
      facet-macros-impl 0.46.5's `extension.rs`), so no import can step in,
      and facet's own grammar refuses `min`. `#[facet(crate = ::cet)]` would
      reroute every key without a namespace, facet's own `rename` and
      `transparent` included, to `cet`, which would then have to re-export
      all of facet and forward the keys it does not know. That ties `cet` to
      facet's internal routing, costs a line per struct anyway, and puts
      `cet`'s keys in facet's namespace, where a future facet `min` would
      collide.
   3. **An alias does work** (the stored namespace stays `"cet"`):
      `use cet as c;` then `#[facet(c::min = 1)]`. Allowed, not
      recommended: `cet::` tells a reader which crate the rule comes from.

N. **(`cet`'s.) The reader's API.** DECIDED (Todd, 2026-12-05), before
   box 3, because the tests pin it. Todd writes the types with the names he
   likes; the names below are the ones agreed so far.

   1. **`Descriptor::of(field: &facet::Field) -> Result<Descriptor,
      ConstraintError>`** reads one field. A `Descriptor` holds the field's
      value constraints as `Option<Constraints>`, plus `check:
      Option<Check>` and the flags `unique`, `readonly` and `computed` as
      `bool`s, which may sit on any field.
   2. **`Constraints` is an enum, one variant per kind**: `Numeric { min,
      max }`, `Text { min_length, max_length, pattern }` and `Collection {
      min_items, max_items }`, each field an `Option`. Todd chose an enum
      over one struct of `Option`s because a reader's code then cannot hold
      `min` and `max_length` together, and a new kind breaks every reader's
      `match` instead of being silently ignored. It is `None` on a field
      with no value constraint: the shape does not record which kind a
      field's type has, so the kind comes from the keys present, and a
      variant with every field `None` is never produced.
   3. **One trait with a `const KIND`** (`Numeric`, `Text` or
      `Collection`) replaces decision A's three traits `Numeric`, `Text`
      and `Items`. Each key's `__attr!` arm checks the kind in a `const` and
      refuses a misfit with `cet`'s own message, so a type can have only one
      kind (coherence allows one impl), and keys from two kinds on one field
      can never compile. A's impl lists are unchanged; `Items` is now the
      `Collection` kind.
   4. **`Bound`** wraps a stored `min` or `max`, with `peek()` (a generator
      or a schema writer needs the value itself) and a comparison with a
      value's `Peek`. **`Check`** wraps a stored `check`, with `call(value:
      Peek)`. Both panic naming the two shapes when the value's shape is not
      the one they hold, which catches trap 1 (an `Option` compared instead
      of the value in it) in the first test that does it.

      **No `unsafe` at all, PROBED 2026-12-05** (replacing K's one
      `unsafe`, after Todd asked whether it could be avoided). Box 2 looked
      for a safe `Peek` from an `OxRef` and found none; the way round is to
      store only payload types `cet` defines, which the safe, shape-checked
      `Attr::get_as::<T>()` reads. The probe, with `#![deny(unsafe_code)]`
      in `cet` and `#![forbid(unsafe_code)]` in the model crate:

      1. `Bound` and `Check` each derive `Facet` and hold one field,
         `#[facet(opaque)] inner: &'static dyn Erased…`, so each has one
         shape whatever it holds. `__attr!` builds the trait object in a
         `const` from a hidden generic struct, `TypedBound<B>(value)` or
         `TypedCheck<A>(fn(&A) -> Result<(), String>)`, coerced to the
         `dyn`. The `Erased…` traits need `Sync` as a supertrait, since
         `Attr::new` requires the payload to be `Sync`.
      2. The typed struct's method reads the value with facet-reflect's safe
         `Peek::get::<B>()`, which checks the shape, then compares with
         `PartialOrd` or calls the function. `B` needs `for<'f>
         Facet<'f>`, which every owned type has.
      3. Works on a concrete struct, an `Option` field (bound stored
         peeled), a closure as the `check`, and a generic struct
         (`max_items` on a `Vec<T>`, `min` on a `u32` field), read through
         `Generic::<u8>::SHAPE`.
      4. The trap 1 panic reads "a bound of type `u32` compared with a value
         of type `Option<u32>`": a `Shape`'s `Display` prints the type.
      5. The cost: one indirect call per comparison or check, and four
         hidden public items (`TypedBound`, `TypedCheck`, the two `Erased…`
         traits) the expansion names. The upstream request in K is no
         longer needed.

      **`check` on an `Option` field may take either `&T` or `&Option<T>`**
      (probed, not decided): a hidden trait `CheckArg<A>` with `impl<T>
      CheckArg<T> for T` and `impl<T> CheckArg<T> for Option<T>` (they do
      not overlap) lets `__attr!` infer `A` from the function. `Check::call`
      peels the `Option` when the function takes the inner type, and never
      calls it on `None` (decision C); a function taking `&Option<T>` sees
      `None` itself, so it can require a value. A function of the wrong
      type is E0308 at the function's name.

      **`check` on a field of a generic struct** fails with rustc's
      "implementation of `Facet` is not general enough" at
      `#[derive(Facet)]`, which says nothing useful. The `@const` prefix
      marks every generic struct, so an `@const … check` arm should refuse
      it through `__error!` at the key, with decision G's reason.
   5. **`of` refuses, with `ConstraintError`**, what no single `__attr!`
      call can see: a key written twice on one field (`cet::min = 1,
      cet::min = 2` compiles), and `min` above `max`, `min_length` above
      `max_length`, `min_items` above `max_items`. These are facts about the
      data, so they are `cet`'s, and `ithell` gets them too. formoxus still
      panics at build on an `Err` (its decision F); only where the check
      lives moved.
   6. **`Descriptor::of_struct(shape: &facet::Shape)`** returns the struct's
      `unique_together` lists, several allowed, each stored as a `Fields`
      payload.

   Raised and not decided: every consumer except a form (an API boundary, a
   file import, a config file) wants one walk that checks a whole value
   against every constraint in its shape, nested ones included, and returns
   each problem with its path. It would sit beside the reader in `cet`. Not
   in box 4; the API above must only not stand in its way.

O. **(`cet`'s.) What Claude decided writing box 4** (2026-12-05). Todd
   handed box 4 over ("Go ahead and write the cet module … focus on clear
   error messages that happen as early as possible"), so these were made on
   his behalf, each for him to keep or overturn. The names in his skeleton
   (`Descriptor`, `validator`, `Constraints::Ordered`, `DescriptorError`)
   were kept. CONFIRMED (Todd, 2026-12-05), all of them. And a rule across
   fields (`Term`'s end date after its start, `IsAssignedTo`'s due date
   after its available date) is `ithell`'s, not a struct-level `check` in
   `cet`.

   1. **The kind is an associated TYPE, not N's `const KIND`.** `trait
      Constrained { type Kind; type Value; }`, the kinds being the sealed
      marker types `cet::kind::{Ordered, Text, Collection}`. Trap 5's three
      faults are why: a misfit is now one error at the field's type
      ("expected `Ordered`, found `Text`"), refused on a generic struct that
      is never used, and never hidden behind a type error at the value.
      `Value` is the type a bound and a `check` see (an `Option` peeled).
   2. **A bound's type is chosen by the kind** (`__private::KindBound`): the
      field's `Value` when `Ordered`, an `i64` for the other kinds, whose
      `min` is refused anyway. Without it, `min = 1` on a `String` was the
      kind error AND "expected `String`, found integer"; with it, one error.
   3. **No `unsafe`, and the workspace now `forbid`s it** (it was `deny`,
      awaiting the one `unsafe` K expected). Decision N item 4's design.
   4. **`facet-reflect` directly, without its `regex` feature.** facet's
      `reflect` feature turns on facet-reflect's defaults, `regex` among
      them, which would put a regex engine in every model through `cet`
      (CLAUDE.md rule 1). K's "always on, no `cet` feature" holds; only the
      path changed. `Peek` is `facet_reflect::Peek`.
   5. **A `check` may take a borrowed form**: on a `String`, `&str`; on a
      `Vec<T>`, `&[T]`, inside an `Option` too, as well as `&T` and the
      inner type of an `Option` (N item 4). clippy's default `ptr_arg` flags
      `&String` and `&Vec<T>` parameters, so without this every dev's check
      on a list or a string was a warning. `TypedCheck` now knows the
      field's type, reads the value by it, and lends the function the form
      it takes (`CheckArg::arg`). Not solved: pedantic clippy's `ref_option`
      flags a check taking `&Option<T>` (to see `None`); `fn(&A)` cannot be
      `Option<&T>`.
   6. **`check` is refused on every generic struct**, at the key (N item 4
      proposed it). Broader than needed (a check on a field whose type does
      not mention the parameters would work), but `macro_rules!` cannot
      tell which fields mention them, and the alternative is rustc's
      useless error.
   7. **`DescriptorError { field, problem }`**, with `Problem` an enum
      (`Repeated`, `Crossed`, `Unordered`, `Unreadable`), `#[non_exhaustive]`,
      and a `Display` that names the key and its value: "`Range.n`: `cet::min
      = 10` is above `cet::max = 1`, so no value can satisfy both". `of`
      returns the first problem.
   8. **Two problems N did not list**: a NaN bound (`Unordered`), which
      every value would break; and a text or collection key on a type of
      the dev's own that a reader cannot measure through facet
      (`Unreadable`): text must be a `String` or `#[facet(transparent)]` over
      one (`cet::Email` is), a collection a list or set to facet. Both found
      by `of`, so every reader meets them on first read.
   9. **`Descriptor::verify(shape)`**, the early half of the walk N raised:
      every field's descriptor in a shape and every type it holds (variants,
      `Option`, lists, sets, maps, `Box`, each type once), returning every
      error with `Type.field` or `Enum::Variant.field`. For a dev's test, or
      #18's startup walk. Checking VALUES against the constraints stays
      undecided.
   10. **Misuses refused at compile time beyond N's list**: a key with no
       value (`cet::max_length`), with an example of one; `unique_together`
       with one field (use `unique`), none, or a field twice (rustc's "bound
       more than once" at the second, from binding the names in a pattern);
       `unique_together` on a field. A flag or value key on a variant is the
       "goes on a field" error.

## Traps

1. **A bound is stored as the field's type with `Option` peeled**, so on an
   `Option<u64>` field it is a `u64`; a reader compares it with the value
   inside the `Option`, never with the `Option`.
2. **The namespace is matched as the string `"cet"`**, whatever alias the
   model wrote (`use cet as rules;`).
3. **facet 0.50 changes the reader, not the grammar.** formoxus stays on
   0.46.5 until 0.50 is stable (formoxus's `facet_050_compatibility.md`).
   Box 2 found the derive calls `__attr!` the same way in 0.50.0-rc.7, but
   `Attr`'s fields become methods and `TypeOps` non-exhaustive.
4. **`__attr!`'s own `compile_error!` points at `#[derive(Facet)]`.** Every
   refusal `__attr!` writes itself goes through `__error!` with the token
   at fault (box 2, finding 6).
5. **A `const KIND` checked by a `const` assert has three faults, all
   PROBED 2026-12-05.** Each is a reason to carry the kind as an
   associated TYPE instead (below); Todd decides.
   1. **The error points at `#[derive(Facet)]`**, not the key or the
      field: "evaluation panicked: `min` needs a field of kind Numeric".
      Respanning the `const` block's tokens to the key through a proc macro
      does NOT move it, and it moved the other errors to the derive too.
   2. **On a generic struct the assert runs only when the struct is
      used.** A `const` naming a type parameter is evaluated after
      monomorphization, so `min` on a `Vec<T>` field is no error until
      something reads `Model::<u8>::SHAPE`.
   3. **`min = 0.5` on a `String` gives only the wrong error**: E0308
      "expected `usize`, found floating-point number" at `0.5`. The value
      is type-checked against `Text`'s `usize` bound before any `const`
      runs, so the kind refusal never appears.

   **The associated-type alternative**: `trait Constrained { type Kind; …
   }` with marker types for the three kinds, and per kind a blanket marker
   trait (`impl<T: Constrained<Kind = Numeric>> IsNumeric for T {}`) that
   the key's arm requires through a `const fn __numeric<T: IsNumeric>()`.
   Coherence still allows one kind per type. Probed: `min` on a `String`
   is E0271 "type mismatch resolving `<String as Constrained>::Kind ==
   Numeric`, expected `Numeric`, found `Text`" AT THE FIELD'S TYPE; a
   generic struct's misfit is refused at definition, with no use needed
   (pointing at the derive); `min = 0.5` on a `String` gives the E0271
   first, then the E0308. For a type of ANOTHER kind, rustc reports the
   projection mismatch and not `IsNumeric`'s `on_unimplemented`, so the
   marker types' names are the message: name them `Numeric`, `Text`,
   `Collection`. A type with no kind at all is E0277 at the field's type
   with `IsNumeric`'s message ("`min` and `max` need a number, and `Mine`
   is not one"). The probe is in `probes/no-unsafe-reader/`, one binary
   per misuse in its `misuse/`.

## Later: constraints a dev defines

**Noted 2026-12-05 (Todd): a dev should be able to create their own
attributes.** "Not sure how we'll do that, but it's probably a good idea."
Not part of this plan and not designed. What follows is what is already
known, so a later plan starts from it.

1. **What exists comes close, but not all the way.** `check = f` lets a dev
   attach any test of a value, but a reader can only call it: formoxus
   cannot turn it into a browser attribute, and `ithell` cannot turn it into
   a SurrealQL `ASSERT`. Decision A's traits let a dev's own TYPE take
   `cet`'s keys (`impl cet::Text for Markdown`), but not add a key.

2. **facet already routes a namespace to its crate.** `#[facet(cet::min =
   1)]` reaches `cet` because facet's derive calls `cet::__attr!`. A dev's
   crate can define its own `__attr!` the same way, so
   `#[facet(myapp::even)]` should compile today (not probed). What it would not do is
   reach any reader: nothing in `cet`'s `Descriptor` knows the key, and
   neither formoxus nor `ithell` would know what to do with it.

3. **Questions a plan would have to answer:**

   1. Is a dev's key in their own namespace (`myapp::even`), or under `cet`
      (`cet::custom(…)`)? Trap 2 matches the namespace as the string
      `"cet"`, so the reader would need to change either way.
   2. What does a reader do with a key it does not know: ignore it, or
      refuse it? A form that silently skips a rule the database enforces
      is the kind of quiet mismatch `cet` exists to prevent.
   3. Can a dev's key carry what each reader needs, such as a value check,
      a message, a browser attribute for formoxus and a SurrealQL expression
      for `ithell`, without `cet` naming either reader (CLAUDE.md's rule 2,
      "No reader owns `cet`")?
   4. Is a dev's key checked against the field's type at compile time, the
      way decision A checks `cet`'s own?

## Boxes

- [x] **1.** (Todd) Decide A to M. All decided 2026-12-04.

- [x] **2.** (Claude) Probe, on facet 0.46.5, in the scratchpad:

  1. A struct-level attribute that lists fields: `unique_together(name,
     parent)`, and a compile error for a name that is not a field.
  2. Bounds on a field of a generic struct.
  3. Bare flags: `unique`, `readonly`, `computed`.
  4. `__attr!`'s `pattern` arm forwarding the literal to a proc macro in
     `cet-macros` (decision E), unwrapping the invisible group.
  5. Reading a shape's default function in a `const` (decision I).
  6. Whether facet 0.50.0-rc's derive calls `__attr!` the same way.

  **DONE 2026-12-04**, all six working, on 0.46.5 and on 0.50.0-rc.7
  alike. The probe was a scratch workspace (`cet`, `cet-macros`, a `model`
  crate with one passing binary and one binary per misuse), not kept. What
  box 4 needs from it:

  1. **The protocol, exactly.** A field key arrives as
     `@ns { cet } min { number : u32 | 1 }`: the value follows `|` with NO
     `=` in 0.46.5. `cet_constraints_probe.md` said `| = value`, taken from
     facet's own arms, which accept both; match `| $(=)? $v:expr`. A flag
     arrives as `unique { name : String }`. A struct-level key with a list
     arrives as `unique_together { | name, parent }`, with no parentheses.
     A struct with type or const parameters gets an `@const` prefix on every
     call, and its payloads must be `&const { … }` (no `static` can name the
     parameters); one arm, `(@const $($rest:tt)*) => { $crate::__attr!($($rest)*) }`,
     plus `&const` in every arm, covers both cases.
  2. **`unique_together` checks its names** with
     `let _ = ::core::mem::offset_of!(Self, name);` inside the `&const`:
     `Self` is the model there, and a wrong name is rustc's own "no field
     `nme` on type `T`" at the name, with its "a field with a similar name
     exists" suggestion. It works on a generic struct too. Stored as a
     `Fields(&'static [&'static str])` payload deriving `Facet`.
  3. **A generic struct works** for every key on a field whose type does not
     mention the parameters, and for `max_items` on a `Vec<T>`. `min` on a
     field of type `X` is the `Numeric` refusal ("`X` is not one"), as it
     should be.
  4. **Flags** store `&()`. A value on one is refused at the value.
  5. **`pattern` through `cet-macros` works.** The literal reaches the proc
     macro inside exactly ONE invisible group, which it unwraps. A bad regex
     is "`pattern` is not a valid regular expression: …" at the literal, the
     same words as `form!`. A non-literal (`pattern = PAT`) is refused at
     `PAT`.
  6. **Errors at the right token.** A `compile_error!` from `__attr!` itself
     points at `#[derive(Facet)]`, not at the key. `__error!(token
     "message")` emits it at the token's span instead, so an unknown key, a
     type-level key (decision D) and a value on a flag all point at the key
     or value. Every other misuse already pointed at the key, value or field
     type (`on_unimplemented`, `overflowing_literals`, E0308).
  7. **`computed` can demand `Default` in `cet` itself**:
     `const { cet::__default::<$ty>() }`. A `const fn` can also read a
     shape's default function (`shape.type_ops` → `default_in_place.is_some()`;
     a derived `Default` shows up there), but `form!` cannot reach a field's
     shape in a `const` (a function pointer), so the check belongs here.
     Decided: I.
  8. **The reader needs one `unsafe`.** Comparing a stored bound with a
     value goes through a `Peek` of the attribute's data, and facet has no
     safe way to make one from an `Attr`'s `OxRef`, in 0.46.5 or in
     0.50.0-rc.7: `Peek::unchecked_new(attr.data.ptr(), attr.data.shape())`.
     It is sound (`Attr::new` paired the pointer with its type's shape), and
     `Peek::partial_cmp` then gives `Less`/`Equal`/`Greater` against
     `Peek::new(&value)`. Decided: K.
  9. **facet 0.50.0-rc.7**: the derive calls `__attr!` exactly the same way;
     every arm and every misuse message is unchanged. Two changes reach the
     reader only: `Attr`'s fields became methods (`ns()`, `key()`,
     `data()`), and `TypeOps` is `#[non_exhaustive]`. One more reason for
     ONE reader in `cet` (K).

- [x] **3.** (Claude) Tests first. The grammar: a passing model using every
  key (stored values read back through the reader), and a trybuild golden
  for each misuse in "What exists" 1.2 and box 2 (an unknown key, a key on
  a type, a value on a flag, `unique_together` naming no field, `computed`
  without `Default`, a non-literal `pattern`), in `cet/tests/ui/`. The
  reader: each key read back typed, a bound compared through `Peek`.

  **DONE 2026-12-05**, written with box 4 once Todd handed it over:
  `cet/tests/descriptor.rs` (35 tests: every key on every type it fits,
  `Option`s, an alias, a generic struct, a type of the dev's own, every
  `Problem`, the panics, `verify` on nested types and a cycle) and 26
  goldens in `cet/tests/ui/`, none of whose models is ever used: every
  error fires while the model compiles. Not mutation-checked yet: Todd
  wants to do that together, later.

- [x] **4.** `cet-macros` DONE 2026-12-04 by Claude (Todd asked):
  `__pattern!` and `__error!`, re-exported hidden from `cet`, with unit
  tests, `cet-macros/tests/pattern.rs` (fragments unwrapped;
  mutation-checked) and 7 trybuild goldens. The rest DONE 2026-12-05 by
  Claude, Todd having asked: the grammar (`cet/src/grammar.rs`), the kinds
  (`cet/src/kind.rs`), the hidden items the expansion names
  (`cet/src/private.rs`), the reader (`cet/src/descriptors/`), and docs on
  each key (`cet`'s crate docs). Decision O lists what was decided on the
  way. The examples crate (`examples/`, `cet-examples`) holds apcsp and
  formoxus models written with the keys, read back in its tests by a
  40-line reader that applies them through `Peek`.

- [x] **5.** (Claude) The README's constraints section, and memory. DONE
  2026-12-05.

- [ ] **6.** (Todd) Merge, then formoxus's half takes over.
