use std::fmt;

use facet::{Attr, Def, Field, Shape, Type, UserType};

use crate::private::Fields;

/// The namespace every key of this crate is stored under, whatever the
/// model called the crate.
const NS: Option<&str> = Some("cet_storage");

/// What a model says about one field through `#[facet(cet_storage::…)]`.
///
/// Read with [`StorageDescriptor::of`]. Every field has one; a field with no
/// `cet_storage` key has every flag `false`. The struct's own key,
/// `unique_together`, is read with [`StorageDescriptor::unique_together`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct StorageDescriptor {
    /// `cet_storage::unique`: no two records share this value. A store
    /// enforces it; a form cannot.
    pub unique: bool,
    /// `cet_storage::readonly`: set when the record is created, never
    /// changed after.
    pub readonly: bool,
    /// `cet_storage::computed`: never supplied by whoever creates the
    /// record. The type has a `Default` to stand in until it is computed.
    pub computed: bool,
}

/// `cet_storage` keys that compile but cannot all hold: refused when the
/// model is read, since each key is expanded alone and no expansion sees
/// another.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StorageDescriptorError {
    /// Where the problem is: a field's name from [`StorageDescriptor::of`];
    /// `Type.field`, `Enum::Variant.field` or, for a `unique_together`, the
    /// struct's name from [`StorageDescriptor::verify`].
    pub at: String,
    pub problem: StorageProblem,
}

/// What is wrong with a model's `cet_storage` keys.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum StorageProblem {
    /// The same flag twice on one field, as in `cet_storage::unique,
    /// cet_storage::unique`.
    Repeated { key: &'static str },
    /// Two `unique_together` lists on one struct naming the same fields, in
    /// the same order or not: one rule written twice. Each list is as
    /// written, `first` before `second`.
    RepeatedTogether {
        first: &'static [&'static str],
        second: &'static [&'static str],
    },
}

impl fmt::Display for StorageDescriptorError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "`{}`: {}", self.at, self.problem)
    }
}

impl fmt::Display for StorageProblem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            StorageProblem::Repeated { key } => {
                write!(f, "`cet_storage::{key}` is written twice")
            }
            StorageProblem::RepeatedTogether { first, second } if first == second => write!(
                f,
                "`cet_storage::unique_together({})` is written twice",
                second.join(", ")
            ),
            StorageProblem::RepeatedTogether { first, second } => write!(
                f,
                "`cet_storage::unique_together({})` covers the same fields as \
                 `cet_storage::unique_together({})`",
                second.join(", "),
                first.join(", ")
            ),
        }
    }
}

impl std::error::Error for StorageDescriptorError {}

impl StorageDescriptor {
    /// Reads a field's `cet_storage` keys.
    ///
    /// # Errors
    ///
    /// A key written twice, the one problem the grammar cannot see.
    ///
    /// # Panics
    ///
    /// When a `cet_storage` key was written by another version of
    /// `cet-storage` than this one, which knows a key this one does not.
    /// Two versions of `cet-storage` in one build, one used by the model and
    /// one by its reader, is the cause.
    pub fn of(field: &Field) -> Result<StorageDescriptor, StorageDescriptorError> {
        let mut storage = StorageDescriptor::default();
        for attr in field.attributes.iter().filter(|attr| attr.ns == NS) {
            let flag = match attr.key {
                "unique" => &mut storage.unique,
                "readonly" => &mut storage.readonly,
                "computed" => &mut storage.computed,
                other => panic!(
                    "field `{}` has `cet_storage::{other}`, which this version of `cet-storage` \
                     does not know: is there more than one version of `cet-storage` in the build?",
                    field.name
                ),
            };
            if *flag {
                return Err(StorageDescriptorError {
                    at: field.name.to_string(),
                    problem: StorageProblem::Repeated { key: attr.key },
                });
            }
            *flag = true;
        }
        Ok(storage)
    }

    /// The struct's `cet_storage::unique_together` lists, in the order
    /// written, each the field names it covers. Every name is a field of the
    /// struct, two or more of them and none twice: all checked when the
    /// model compiled. A list written twice is returned twice; that is
    /// [`verify`](StorageDescriptor::verify)'s to refuse.
    ///
    /// Empty for a struct without one, and for a shape that is not a struct.
    ///
    /// # Panics
    ///
    /// As [`of`](StorageDescriptor::of) does, when the list was stored by
    /// another version of `cet-storage`.
    pub fn unique_together(shape: &Shape) -> Vec<&'static [&'static str]> {
        shape
            .attributes
            .iter()
            .filter(|attr| attr.ns == NS && attr.key == "unique_together")
            .map(|attr| fields(shape, attr))
            .collect()
    }

    /// Reads every field's `cet_storage` keys, and every struct's
    /// `unique_together` lists, in `shape` and every type it holds: struct
    /// fields, enum variants' fields, and what an `Option`, a list, a set, a
    /// map or a `Box` holds, each type once.
    ///
    /// Call it in a test, or at startup, to find a model's errors before a
    /// reader meets the field: a field inside an enum variant, or inside a
    /// list that is empty, may otherwise go unread for a long time.
    ///
    /// ```
    /// #[derive(facet::Facet)]
    /// #[facet(
    ///     cet_storage::unique_together(number, row),
    ///     cet_storage::unique_together(row, number)
    /// )]
    /// struct Seat {
    ///     row: char,
    ///     number: u8,
    /// }
    ///
    /// let errors = cet_storage::StorageDescriptor::verify(<Seat as facet::Facet>::SHAPE)
    ///     .unwrap_err();
    /// assert_eq!(
    ///     errors[0].to_string(),
    ///     "`Seat`: `cet_storage::unique_together(row, number)` covers the same fields \
    ///      as `cet_storage::unique_together(number, row)`",
    /// );
    /// ```
    ///
    /// # Errors
    ///
    /// Every error, not only the first.
    pub fn verify(shape: &'static Shape) -> Result<(), Vec<StorageDescriptorError>> {
        let mut walk = Walk::default();
        walk.shape(shape);
        if walk.errors.is_empty() {
            Ok(())
        } else {
            Err(walk.errors)
        }
    }
}

/// A `unique_together`'s names, as the `__attr!` of this version of
/// `cet-storage` stores them. `Attr::get_as` checks the stored shape, so a
/// payload of another type is `None` rather than a misread.
fn fields(shape: &Shape, attr: &'static Attr) -> &'static [&'static str] {
    attr.get_as::<Fields>()
        .unwrap_or_else(|| {
            panic!(
                "`cet_storage::unique_together` on `{shape}` holds a `{}` where this version of \
                 `cet-storage` stores a list of fields: is there more than one version of \
                 `cet-storage` in the build?",
                attr.data.shape(),
            )
        })
        .0
}

/// [`StorageDescriptor::verify`]'s walk. The same walk as `cet`'s
/// `FieldDescriptor::verify`, which keeps its own private.
#[derive(Default)]
struct Walk {
    seen: Vec<&'static Shape>,
    errors: Vec<StorageDescriptorError>,
}

impl Walk {
    fn shape(&mut self, shape: &'static Shape) {
        if self.seen.contains(&shape) {
            return;
        }
        self.seen.push(shape);
        match shape.ty {
            Type::User(UserType::Struct(st)) => {
                self.unique_together(shape);
                self.fields(&shape.to_string(), st.fields);
            }
            Type::User(UserType::Enum(en)) => {
                for variant in en.variants {
                    self.fields(&format!("{shape}::{}", variant.name), variant.data.fields);
                }
            }
            _ => {}
        }
        match shape.def {
            Def::Option(def) => self.shape(def.t),
            Def::List(def) => self.shape(def.t),
            Def::Set(def) => self.shape(def.t),
            Def::Array(def) => self.shape(def.t),
            Def::Slice(def) => self.shape(def.t),
            Def::Map(def) => {
                self.shape(def.k);
                self.shape(def.v);
            }
            Def::Pointer(def) => {
                if let Some(pointee) = def.pointee {
                    self.shape(pointee);
                }
            }
            _ => {}
        }
    }

    /// A list naming the same fields as an earlier one, in any order. Each
    /// repeat is reported once, against the first list it repeats.
    fn unique_together(&mut self, shape: &'static Shape) {
        let lists = StorageDescriptor::unique_together(shape);
        for (i, &second) in lists.iter().enumerate() {
            if let Some(&first) = lists[..i].iter().find(|&&first| same_fields(first, second)) {
                self.errors.push(StorageDescriptorError {
                    at: shape.to_string(),
                    problem: StorageProblem::RepeatedTogether { first, second },
                });
            }
        }
    }

    fn fields(&mut self, owner: &str, fields: &'static [Field]) {
        for field in fields {
            if let Err(error) = StorageDescriptor::of(field) {
                self.errors.push(StorageDescriptorError {
                    at: format!("{owner}.{}", field.name),
                    problem: error.problem,
                });
            }
            self.shape(field.shape());
        }
    }
}

/// Whether two lists name the same fields. Neither names a field twice (the
/// grammar refuses it), so equal lengths and one inside the other is enough.
fn same_fields(a: &[&str], b: &[&str]) -> bool {
    a.len() == b.len() && a.iter().all(|name| b.contains(name))
}
