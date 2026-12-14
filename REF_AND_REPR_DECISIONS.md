# REF_AND_REPR_DECISIONS: `Ref<T>`, and one statement of a type's representation

**Status: DRAFT, 2026-12-05.** Written by Claude at Todd's request, from
ithell's decisions B, C and J (`../ithell/ITHELL_DECISIONS.md`). What those
settle is listed first and is not reopened here. Todd decided A to J on
2026-12-05; B changes ithell's B and H (see "B's conflict, resolved"). The work
is `REF_AND_REPR_PLAN.md`.

## Why this is cet's

Ithell, the SurrealDB layer replacing apcsp's surreal-table, needs two
things from the models before it can read them, and both belong to cet
because a models crate depends on cet and on nothing storage-specific.

1. **`Ref<T>`**, a typed reference from one model to another. A model's
   own id is one too (`id: Ref<Self>`). It must name no database, since an
   app with no storage at all may hold one, and Ithell maps it to a
   SurrealDB `RecordId`. formoxus has been waiting for the same type
   (its `CUSTOM_FIELDS_PLAN.md` decision I): apcsp's assignment form holds
   question ids as `String`s until it exists.

2. **A macro that states a type's representation once.** An enum such as
   apcsp's `QuestionGroup` is stored and sent as `{ type: "all", … }`.
   Ithell converts a model by walking its facet shape, so it reads the
   representation from `#[facet(tag = "type", rename_all = "snake_case")]`.
   Dioxus's server functions send models with serde, which reads only
   `#[serde(…)]`. Written by hand, the two say the same thing twice and can
   drift.

## Settled in ithell, not reopened here

1. **`Ref<T>` lives in cet, with `T: Facet`** (ithell C, Todd 2026-12-05).
   `T` need not be a table: without storage, a `Ref<T>` is just a reference
   to a `T`.
2. **Its key is a `String`, for now** (ithell C). A random SurrealDB id is a
   string, and every record's id is random and meaningless
   (`feedback_random_ids.md` in ithell's memory), so array keys never come
   up.
3. **The id is always present** (ithell B). A new model gets a fresh random
   id from the code that builds it, not from the database, so a saved and an
   unsaved model look the same.
4. **The representation is written in facet's attributes, and an attribute
   macro in cet copies it into serde's** (ithell J, Todd 2026-12-05). facet
   is the source because Ithell needs it there anyway. It cannot be the
   other way round: facet's derive ignores `#[serde]` (probed), and a
   derive cannot add attributes to its own item, so only an attribute macro
   written above `#[derive(…)]` can write both.

## What box 1 found

Probed 2026-12-05 in a scratch workspace on facet 0.46.5 and facet-reflect
0.46.5, with a stand-in `Ref<T>` and a stand-in attribute macro.

1. **`id: Ref<Self>` works.** `struct Ref<T> { key: String, _t:
   PhantomData<T> }` derives `Facet`, and so does `struct Question { id:
   Ref<Question>, parent: Option<Ref<Question>>, tags: Vec<Ref<Tag>> }`.
   Reading the shapes terminates, three levels deep and more: a field's
   shape is behind a function pointer, so `Question`'s shape names
   `Ref<Question>`'s without building it first.
2. **A reader finds `T`.** `Ref<Question>`'s shape lists one type
   parameter, `T`, whose shape is `Question`'s. It is not the same pointer
   as `Question::SHAPE` (a `const` can be copied), but its `id` is equal, so
   a reader compares shapes by `Shape.id`, never by address.
3. **`PhantomData<fn() -> T>` works as well,** with `T` still listed, and
   then `Ref<T>` is `Send` and `Sync` whatever `T` is (checked with
   `Ref<Rc<u8>>`). With a plain `PhantomData<T>` it would be `Send` only
   when `T` is.
4. **`transparent` is not possible.** facet's derive accepts
   `#[facet(transparent)]` only on a tuple struct with at most one field,
   and refuses the `PhantomData` even with `#[facet(skip)]`. A hand-written
   `Facet` impl is `unsafe`, which cet forbids. So `Ref<T>` is a plain
   struct, and a reader takes its key from the `key` field (read with
   `Peek` in the probe: `"abc123"`).
5. **Below `#[derive(…)]`, the macro runs too late, silently.** Written
   above, the macro receives the item with its `#[derive(Serialize)]`
   still on it, and the `rename_all` it adds reaches serde
   (`"big_idea"`). Written below, it receives the item with the derive
   already gone, serde has already run without the added attribute, and
   the output is `"BigIdea"`: wrong, with no error or warning.
6. **The serde attributes go after the derive, not before.** The probe's
   first version put `#[serde(…)]` in front of `#[derive(Serialize)]`, and
   rustc refused it ("derive helper attribute is used before it is
   introduced", the `legacy_derive_helpers` lint, denied by default). The
   macro must insert its attributes after every `#[derive]` it receives.

7. **`T: Facet` cannot be a bound on the struct** (probed later the same
   day, at Todd's question). With `struct Ref<T: Facet<'static>>`, or the
   same with `for<'f> Facet<'f>`, or either in a `where` clause, facet
   0.46.5's derive fails on `Ref` itself: "type annotations needed: cannot
   satisfy `T: Facet<'static>`" (E0283), because the derive adds a
   `T: Facet<'ʄ>` bound of its own and the two are ambiguous. Without a
   bound on the struct, `Ref<Question>`, `Ref<Wrapper<U>>` in a generic
   model, and `Ref<Rc<u8>>` all compile. The bound can go on the impls
   instead: with `impl<T: for<'f> Facet<'f>> Ref<T> { fn new … }` and the
   same on `Default`, `Ref::<NotFacet>::new("x")` is refused (E0599), and
   a model field `Ref<NotFacet>` is refused by the model's own derive
   (E0277, `NotFacet: Facet` not satisfied), since the derived `Facet` for
   `Ref<T>` needs `T: Facet`.

## Decisions for Todd

**A. How `Ref<T>` carries `T`. DECIDED (Todd, 2026-12-05): as recommended, field `key`.**
Todd then asked for the `T: Facet` bound (settled point 1). Finding 7 rules
it out on the struct, so it goes on every way to make one: `new`,
`Default` and `FromStr` are implemented only for `T: for<'f> Facet<'f>`.
The six traits of D, `key()` and `has_key()` need no bound, since they
only work on a `Ref` that already exists. Recommended to Todd 2026-12-05,
awaiting his OK. Ithell has to learn `T` from a
`Ref<T>`'s shape, to find `T`'s table. Box 1 settled what is possible
(findings 1 to 4): a plain struct with a `key: String` and a
`PhantomData`, not `transparent`, and `T` read from the shape's type
parameter. Recommended: exactly that, with `PhantomData<fn() -> T>`
(finding 3), so that a `Ref<T>` can cross threads whatever `T` is. Left to
decide: the key field's name, which readers see (`key` in the probe).

**B. Making a new key. DECIDED (Todd, 2026-12-05): cet never makes a
random key; the database does. `Ref::new(key: impl Into<String>)` builds one
from a key already known, and `Ref::default()` is a `Ref` with no key yet,
for a model not yet saved.** See "B's conflict", now resolved, for how this
replaces settled point 3. The paragraph below was the first answer: This contradicts
settled point 3 (ithell B: the caller makes a fresh id, so the id is
always present) and with it ithell H ("under B, the caller supplies it").
If only the database makes ids, a model not yet saved has none, and
`id: Ref<Self>` cannot always hold one. To resolve: see "B's conflict"
below. The text that follows is the original recommendation, kept for the
record.

**B (original).** The id is supplied by whoever builds a new model
(settled point 3), so cet needs something like `Ref::new()` that makes a
random key. Two questions: which source of randomness (`getrandom`, whose
browser support apcsp already turns on with its `wasm_js` feature), and
what format. Recommended: SurrealDB's own format, 20 characters of
lowercase letters and digits, so that ids made by an app and ids made by
the database look alike. It is still storage-neutral: a random string any
store can hold.

**C. A `Ref<T>` as text. DECIDED (Todd, 2026-12-05): as recommended.** Ithell turns the key into a `RecordId` with its table. cet does not know table names (they are
declared in Ithell), so a `Ref<T>`'s text is its key alone, `abc123`, not
`question:abc123`. That changes what formoxus's decision I assumed. To
decide: whether any non-empty string is a valid key (SurrealDB can store
any string, escaping it), and what `Display`, `FromStr` and the
constructor from an existing key are called. Recommended: any non-empty
string, `Display` and `FromStr` on the key.

**D. Which traits `Ref<T>` has, and their bounds. DECIDED (Todd, 2026-12-05): as recommended.** It needs `Clone`,
`PartialEq`, `Eq`, `Hash`, `Ord` and `Debug` whatever `T` is, since a model
rarely implements `Ord` or `Hash`. `#[derive(…)]` would add a `T: Clone`
(and so on) bound to each, so these impls are written by hand with no
bound on `T`. Recommended: all six, `Debug` printing the type and key, as
`Ref<Question>("abc123")`.

**E. serde for cet's types. DECIDED (Todd, 2026-12-05): an optional `serde` feature, and `Password` `Deserialize` only. The `Password` half REVERSED by N (2026-12-14).** apcsp's models cross the wire with serde, so
a model holding a `Ref<T>` or an `Email` can derive `Serialize` only if
those types implement it, and cet has no serde dependency today. `Email`
already has this gap; nothing has used it in a serde model yet. Options:
an optional `serde` feature on cet, or serde always on. Recommended: an
optional feature. `Ref<T>` would serialize as its key and `Email` as its
address (checked when read back). `Password` is a separate question: it
is never meant to be sent back to a browser, so perhaps `Deserialize`
only.

Box 5's scope, agreed with Todd 2026-12-05:

1. `serde` is an optional run-time dependency, without its derive (the
   impls are by hand); `serde_json` is a dev-dependency for the tests.
   CLAUDE.md rule 1 names it.
2. `Ref<T>`'s serde form carries `T`, and reading one checks it, so a
   `Ref<X>` sent where a `Ref<Y>` is expected is refused (Todd: "It would
   be bad if we got a `Ref<X>` when we were expecting a `Ref<Y>`."). Which
   name and which form are open: W and X below. Reading one needs
   `T: Facet`, like every way to make one; writing one does not. The
   name is `std::any::type_name::<T>()` (W) and the form an object (X).
   **Reversed by M (2026-12-13):** the form is the key alone, and nothing
   is checked.
3. `Email` is written as its address; reading an invalid one fails with
   `EmailError`'s message.
4. `Password` is `Deserialize` only; writing one does not compile (a
   golden). **Reversed by N (2026-12-14):** it is `Serialize` too, and the
   golden is gone. Reading one from any JSON is fine (decided, V): it crosses the
   wire encrypted, and storing it is Ithell's business.
5. A model holding all three derives `Deserialize`; one without the
   `Password` round-trips.
6. With the feature off, cet builds and none of these impls exist.
7. CI runs clippy and the tests with `--all-features`, and the MSRV check
   with and without it (T).
8. The serde-only golden lives in `tests/ui-serde/`, whose runner exists
   only with the feature on (U).

**W. Which name `Ref<T>`'s serde form carries. DECIDED (Todd,
2026-12-05), REVERSED by M (2026-12-13): `std::any::type_name::<T>()`,** since renaming a model is as
likely as moving it or changing the toolchain. So the docs say plainly that
a `Ref<T>`'s serde form is only safe to write and read back within a single
run of an application: to keep a reference, convert it to something stable,
a primary key for a database, or for an app with no storage some way to
recreate the object. The concerns, as raised: Todd asked for
`std::any::type_name::<T>()`. Raised: its documentation says the text is
for diagnostics, "may change between compiler versions", and is not
guaranteed unique; it is the full path (`apcsp::models::Question`), so
moving a model to another module changes it. A browser and a server built
together from one source and toolchain agree, so the check works on the
wire; anything kept as JSON across a rebuild might not. The alternative is
`T::SHAPE.type_identifier` (`Question`), which is the dev's own name and
stable across compilers, but two types of one name in two modules share it.

**X. The form. DECIDED (Todd, 2026-12-05), REVERSED by M (2026-12-13):
an object,** `{"type": …,
"key": …}`: "Let's not send things that aren't RecordIds, but look like
RecordIds." The options were: An object, `{"type": "Question", "key": "abc123"}`;
or one string, `"Question:abc123"`, which looks like a SurrealDB record id
although the name is a type, not a table, and so may mislead.

**F. Where the representation macro lives, and `syn`. DECIDED (Todd, 2026-12-05): as recommended, its own crate using `syn`, behind `serde`.** `cet-macros`
avoids `syn` so that a models crate builds quickly, which works for its
two small macros. The representation macro has to read a whole struct or
enum: the item's attributes, every field's and every variant's, and
generics, whose `<…>` hold commas of their own. Doing that without `syn`
is possible but long and easy to get wrong. Recommended: a third proc-macro
crate (`cet-serde-macros`, say) that uses `syn`, enabled by the same
`serde` feature as E. A crate that derives serde already builds `syn`
(serde's derive uses it), and a crate that does not pays nothing.

**G. Its name. DECIDED (Todd, 2026-12-05): `#[cet::serde]`.** For example `#[cet::serde]`, `#[cet::mirror_serde]` or
`#[cet::repr]`. Todd's choice.

**H. Which facet keys it copies. DECIDED (Todd, 2026-12-05): the six recommended.** At least what apcsp uses: `tag` and
`rename_all` on an enum. Then the other keys that change what is
written: `content` and `untagged` on an enum, `rename` on a variant or a
field, and `rename_all` on a struct. Recommended: those six, with any
other facet key left alone and not copied. `transparent` is worth a
thought, since `Email` is `#[facet(transparent)]`, but a type in cet gets
its serde impls by hand (E), so a dev's type is the only case.

**H's `rename_all` does not copy as it is (found 2026-12-06). DECIDED (Todd, 2026-12-06): option 1, facet's names everywhere,** lowercase and UPPERCASE fields included, though Todd prefers serde's treatment of those: devs rarely see these names unless something goes wrong, so one rule, facet's, wins.
`cet/tests/facet_and_serde_agree.rs` states each model's representation in
both attributes by hand and compares `serde_json` with `facet_json`. `tag`,
`content`, `untagged`, `rename`, a struct's `rename_all` under six rules,
and a generic struct all agree, and neither renames a struct variant's
fields under an enum's `rename_all`. Two cases do not, pinned in that file:

1. **A variant with an acronym, under every rule.** serde starts a word at
   every capital, facet keeps a run of capitals as one word:
   `HTTPServer` is `h_t_t_p_server` to serde and `http_server` to facet
   under `snake_case`, `hTTPServer` against `httpServer` under
   `camelCase`, and even `HTTPServer` against `HttpServer` under
   `PascalCase`.
2. **A field under `lowercase` or `UPPERCASE`.** serde changes the case
   only (`big_idea`, `BIG_IDEA`); facet drops the underscores too
   (`bigidea`, `BIGIDEA`).

So a copied `rename_all` makes the two forms differ for those names, with
no error. Options put to Todd:

1. **Recommended: the macro renames each name itself, with facet's own
   code,** and writes an explicit `#[serde(rename = "…")]` on every variant
   or field that `rename_all` covers, instead of copying `rename_all`.
   facet's rule is public (`facet_macro_types::RenameRule::parse(rule)`,
   then `.apply(name)`, the code facet's derive runs), and the macro crate
   can depend on it at compile time, pinned to facet's version. serde then
   says exactly what facet says, for every name.
2. Copy `rename_all` as it is, and refuse at compile time a name where the
   two would differ. The macro would need both rules to know.
3. Copy it as it is and document the difference.

**I. Written below `#[derive(…)]`. DECIDED (Todd, 2026-12-05): as recommended.** The macro must come first, or the
derives have already run without the serde attributes it adds, and the
result is silently wrong (finding 5). `serde_with` documents the same rule
for its `#[serde_as]`. The macro cannot see where it was written, but it
can see what it received: below the derive, it receives no
`#[derive(…)]` naming `Serialize` or `Deserialize`. Recommended: refuse
exactly that case, with a compile error saying to put the macro above the
derive that names serde. The same error then covers a type that derives
no serde trait at all, where the macro has nothing to do (trap 3, which
this replaces as a silent no-op), and a type whose serde derive sits
above the macro while another derive sits below it.

**J. serde attributes a dev also wrote. DECIDED (Todd, 2026-12-05): as recommended.** A `#[serde(tag = …)]`,
`rename`, `rename_all`, `content` or `untagged` written by hand next to the
macro is a second statement of the fact the macro exists to state once.
Recommended: a compile error at that attribute, saying the facet one is
copied. Other serde attributes (`default`, `skip_serializing_if`, …) are
left alone, since facet's equivalents are not copied either (H).
`default` is now copied, and so refused by hand like the others (K).

**K. `default` is copied too. DECIDED (Todd, 2026-12-10), reopening H and
J for this one key.** Ithell reads a missing field with a facet `default`
(ithell `read.rs`, `has_default`), so a model whose settings gain a field
still reads rows and JSON written before it, and serde must fill the same
fields with the same values. The two attributes agree on a field and not
on a container:

1. **`#[facet(default)]` on a field** and serde's both take the field's
   type's `Default`. Copied as it is.
2. **`#[facet(default)]` on a struct** takes, for each missing
   field, the FIELD's type's `Default`, and leaves a field whose type has
   none required. serde's on a struct takes the field's value in the
   STRUCT's `Default`. apcsp's `AssignmentSettings` shows the difference:
   its `Default` gives `late_policy` `Accept`, and `AssignmentLatePolicy`
   has no `Default` of its own. DECIDED: copied as `#[serde(default)]` on
   every field of the struct, so serde too takes each field's type's
   `Default`. A field whose type has none is
   serde's compile error at the field's type, and no field can opt out;
   the other two options were refusing it (one `#[facet(default)]` per
   field instead) and copying it onto the container (the two then
   disagree).
3. **`#[facet(default = expr)]`** takes an expression, serde's a function's
   path. DECIDED: refused, at the key, saying to give the field's type a
   `Default`, until a model needs it; generating a function for serde was
   the other option.
4. **`#[serde(default)]` by hand** is refused on a container or a field,
   as J refuses the other copied keys.

**On an enum,** facet's `default` says only that the enum has a
`Default`: facet-json fills in none of its variants' fields from it (found
writing the tests). So it is not copied, and Ithell's read ignores it too.

Not covered: facet fills in a whole struct from its `Default` when NO
field is present, where serde (and Ithell) fill each field. Settled by L.

**L. What `default` means, settled. DECIDED (Todd, 2026-12-10).** The
meaning is the one serde (as `#[cet::serde]` writes it) and Ithell
already share: a missing field gets its own type's `Default`. facet is
used for reflection, not serialization, so facet-json is not the
reference; it runs only in cet's tests. Where it differed (K's "not
covered"), the rules below make it agree anyway.

1. **A struct's `#[facet(default)]` needs `#[derive(Default)]`** below
   the macro, or it is refused at the key. A derived `Default` is each
   field's type's `Default`, so the struct's `Default`, facet-json's
   empty-object read and serde's old container meaning all give the same
   value. It also closes a trap apcsp fell into: on `main`,
   `AssignmentSettings` had a hand-written `Default` (`late_policy:
   Accept`) that K's per-field reading silently stopped using.
2. **`#[facet(default)]` on an enum is refused,** at the key. It fills in
   nothing (not a variant's missing field, not a missing value of the
   enum), so writing it could only mislead. The enum's `Default` comes
   from `#[derive(Default)]` and `#[default]` on a variant.
3. **A missing list, map or set stays refused** by serde and Ithell,
   though facet-json fills it in empty. On `main` neither serde nor
   surreal-table's `SurrealValue` defaulted one either.
4. **What a hand-written `Default` could do that this cannot:** give a
   field a value other than its type's `Default`, or one worked out from
   other fields. The first is K3's `default = expr`, still refused since
   no model needs it. If it is ever allowed, rule 1 needs rethinking: a
   derived `Default` would then disagree with the read. The second is
   never wanted for reading, since the default would ignore the stored
   fields it was worked out from.

**M. `Ref<T>`'s serde form is its key alone. DECIDED (Todd, 2026-12-13),
reversing box 5's item 2, W and X.** A `Ref` is written as a plain string,
its key, the same text as its `Display`, and is read back from any string.
Reading still needs `T: Facet`. Why:

1. **Dioxus server functions.** Dioxus writes a server function's path
   parameter with `Display` and reads it with serde (axum's `Path`), so a
   type whose two forms differ cannot be one: the call fails at request
   time, with HTTP 500 "Unsupported type" in the repro. apcsp met this with
   `questions_for_course(course_id: Ref<Course>)`. Reported upstream as
   DioxusLabs/dioxus#6243, with a repro at
   github.com/toddobryan/dioxus-path-params-repro. Page routes were never
   affected: Dioxus's router uses `Display` and `FromStr` both ways.
2. **Kept across builds.** W made the form safe only within one build, but
   apcsp keeps models holding `Ref`s (the session's `User` and `Role`) in
   tower-sessions, stored in SurrealDB across rebuilds. Moving or renaming
   a model, or a new toolchain, would have made every stored session
   unreadable.
3. **What item 2's check bought.** Both ends of the wire are built from one
   set of types, so the compiler already keeps a `Ref<X>` from being read
   where a `Ref<Y>` is expected. The check never stopped a hand-made
   request either, whose author can write any type name.

Considered: `type_identifier:key` (`"Question:q1"`). It is stable across
module moves and toolchains, but it still differs from `Display`, so it
fails 1 unless `Display` carries the type too, which would put
`Course:APCSP` in every page URL. It is also X's look-alike of a SurrealDB
record id. If Dioxus's fix lands with the client writing path parameters
with serde, it would work as a path parameter, and switching to it would
change `serde_impls` alone.

What is given up: a `Ref<Tag>`'s JSON reads as a `Ref<Question>` with the
same key (`a_ref_to_another_type_reads_as_this_one` pins it), and in JSON
a `Ref` looks like a `String`, which matters only to an `untagged` enum
holding both. JSON in the old object form is refused
(`the_old_object_form_is_refused`), so a session stored before M fails to
load once.

**N. `Password` is `Serialize` too. DECIDED (Todd, 2026-12-14), reversing
E's `Password` half and box 5's item 4.** It is written as its text, a
plain string, the same as it is read. What still keeps it out of sight is
what never depended on serde: `Debug` prints `Password("***")`, there is no
`Display`, `Deref` or `as_str`, and the text is read only through
`expose()`. Why:

1. **Dioxus server functions.** A server function's JSON arguments must be
   `DeserializeOwned + Serialize`, checked in the server's build as well as
   the browser's (dioxus-fullstack 0.7.10, `magic.rs`: the encoder's bound
   has no `cfg` split). So apcsp's `login(username, password)` could not
   take a `Password`: it took a `String` and wrapped it on its first line,
   and the browser called `expose().to_string()` to send it. Probed in
   apcsp, 2026-12-14: changing the argument to `cet::Password` fails the
   server build with "Invalid Arguments to ServerFn".
2. **The refusal protected less than it seemed to.** `Password` is
   `#[facet(transparent)]`, so anything that writes a model through facet
   (formoxus's wire forms, a storage layer) already writes the text. serde
   was one door of two.
3. **The accidental leaks are still closed.** A password usually leaks
   through `{:?}` in a log line, or through `format!`/`to_string()`, and
   `Debug` and the missing `Display` still cover both. Writing one with
   serde means putting it in a model that is sent back, logged as JSON or
   stored, which is a choice a dev makes, not a slip.

Considered and not taken:

1. **`Serialize` only in the browser's build**, behind a feature. Cargo
   unifies features within a build, and the server's build needs the impl
   anyway (1), so it cannot be left out there.
2. **`Serialize` in every build, but refusing off wasm32**
   (`#[cfg(not(target_arch = "wasm32"))]` returning `S::Error::custom`).
   It compiles everywhere and fails only at run time, so it trades E's
   compile error for a 500, breaks any native client, and cet's own tests
   could check only the refusal.
3. **A credentials type with its own `IntoRequest`/`FromRequest`**, Dioxus's
   other way to take arguments. Real work in every app, to save one line.

What is given up: a model that derives `Serialize` and holds a `Password`
now compiles and writes the password. The doc comment says so, and an app
can keep a narrower type for what it stores (apcsp's `models::Password`
has no serde at all).

## B's conflict, resolved

**DECIDED (Todd, 2026-12-05): 3, without a second struct.** A new model is
built with `id: Ref::default()`, which has no key. When Ithell creates it,
the id is left out of what is sent (and so are the fields the database
sets, H's trap 1), and the database makes the key. Todd's sketch:
`m.without_id()` or `m.without_computed()`, telling the conversion which
fields not to send; the details are Ithell's. Since Ithell converts a model
by walking its facet shape (ithell D), not through serde, leaving a field
out is Ithell's own code and needs nothing from cet.

**What a key means is up to the reader** (Todd, 2026-12-05, answering
whether an empty key is an error). For a database it is a primary key, and
it is non-empty once the model is saved; an app with no storage might use
it as some other pointer to the `T`. So cet accepts any string, the empty
one included, and refuses nothing. This replaces C's "any non-empty
string": `FromStr` cannot fail.

Follow-ups, DECIDED (Todd, 2026-12-05):

1. **Two unsaved models have equal ids** (both keys empty), so `==` on ids
   says two new models are the same, and a `HashSet` of them keeps one.
   Accepted, and documented on `Ref`; its `Eq` stays the key's. A reader
   that must tell new models apart compares them structurally, through
   facet, not by id.
2. **An empty key in any `Ref` but the model's own id is refused by
   Ithell,** before it calls SurrealDB (which would refuse it too, less
   clearly).
3. **`Ref` gets `has_key()`,** false for `Ref::default()`. The name says
   nothing about storage.
4. **Ithell's B and H were updated** to match, by Claude, at Todd's
   request.

The options as first raised:

Todd's B answer says the database makes every id. ithell's B and H say the
caller does, so that a model has the same shape saved and unsaved and no
`…ForCreate` struct is needed. The two cannot both hold. Ways out:

1. **Keep ithell's B: the caller makes the id, but not cet.** Ithell (or the
   app) provides the random key and passes it to `Ref::new(key)`. cet stays
   free of `getrandom`. This keeps H as decided.
2. **The database makes it, and the field is `id: Option<Ref<Self>>`**
   (ithell B's rejected option 2). Every reader handles a missing id.
3. **The database makes it, and a model is never built before it is
   saved:** ithell inserts with no id and returns the full model. That needs
   something like `…ForCreate` again, which H removed.

## Traps

1. **A shape that contains itself.** `id: Ref<Self>` is the first field of
   every model with a table. Box 1 found that it works (finding 1), and
   that two shapes of one type may be different pointers (finding 2): any
   code here or in Ithell that compares shapes uses `Shape.id`.
2. **The macro sees tokens, not types.** It runs before the derives, so it
   knows nothing about a field's type: a `rename` on a field of an enum
   type it cannot see is still just copied. That is fine for copying
   attributes, and is why it cannot check anything deeper.
3. **Emitting `#[serde]` on a type that derives neither serde trait** does
   not compile ("cannot find attribute `serde`"). Decision I's
   recommendation refuses that case with a clearer error. Either way, the
   attributes go after the derive (finding 6).
4. **formoxus registers a field per type,** and `Ref<Question>` and
   `Ref<Assignment>` are two types. apcsp's `types!` list needs an entry
   for each, or a way to say "every `Ref<T>`" (formoxus's `same_type` in
   `field_kind.rs` already tells the two apart). That is formoxus's to
   solve, after this plan.
5. **Pedantic clippy flags every model that derives `Facet` and
   `Deserialize`** (`clippy::unsafe_derive_deserialize`, found 2026-12-06
   in box 5's tests): facet's derive puts `unsafe` code on the type, and the
   lint assumes that code relies on invariants serde's derive could bypass.
   It does not, so the lint is allowed in `with_serde.rs`. apcsp's models
   will meet it too, so `#[cet::serde]` adds the `allow` to the item it
   rewrites (DECIDED, Todd, 2026-12-06).
