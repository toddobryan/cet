use std::{cmp::Ordering, fmt};

use facet::{Attr, Def, Facet, Field, Shape, Type, UserType};

use super::{Bound, Check};
use crate::private::Fields;

/// What a model says about one field through `#[facet(cet::…)]`.
///
/// Read with [`FieldDescriptor::of`]. Every field has one; a field with no `cet`
/// key has an empty one, with no constraints and every flag `false`.
#[derive(Debug, Clone, Copy, Default)]
pub struct FieldDescriptor {
    /// The value constraints, of the one kind the field's type has. `None`
    /// when the field has none: the shape does not record a type's kind, so
    /// the kind is read from the keys present, and a variant with every
    /// field `None` is never returned.
    pub constraints: Option<Constraints>,
    /// `cet::check = f`: the model's own rule, run by a reader after the
    /// constraints above, its `Err` text the message (decision G).
    pub validator: Option<Check>,
    /// `cet::unique`: no two records share this value. A store enforces it;
    /// a form cannot.
    pub unique: bool,
    /// `cet::readonly`: set when the record is created, never changed after.
    pub readonly: bool,
    /// `cet::computed`: never supplied by whoever creates the record. The
    /// type has a `Default` to stand in until it is computed (decision I).
    pub computed: bool,
}

/// A field's value constraints, one variant per kind of type
/// ([`cet::kind`](crate::kind)).
///
/// An enum rather than one struct of every key, so that a reader cannot hold
/// `min` and `max_length` together, and a kind added later breaks every
/// reader's `match` rather than being skipped.
#[derive(Debug, Clone, Copy)]
pub enum Constraints {
    /// `cet::min`, `cet::max`, on a number or another ordered type.
    Ordered {
        min: Option<Bound>,
        max: Option<Bound>,
    },
    /// `cet::min_length`, `cet::max_length` (in characters) and
    /// `cet::pattern` (HTML's syntax, matching the whole value), on text.
    Text {
        min_length: Option<usize>,
        max_length: Option<usize>,
        pattern: Option<&'static str>,
    },
    /// `cet::min_items`, `cet::max_items`, on a list or a set.
    Collection {
        min_items: Option<usize>,
        max_items: Option<usize>,
    },
}

/// A field's `cet` keys that compile but cannot all hold: refused when the
/// model is read, since each key is expanded alone and no expansion sees
/// another.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FieldDescriptorError {
    /// The field: its name from [`FieldDescriptor::of`], `Type.name` from
    /// [`FieldDescriptor::verify`].
    pub field: String,
    pub problem: Problem,
}

/// What is wrong with a field's `cet` keys.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum Problem {
    /// The same key twice, as in `cet::min = 1, cet::min = 2`.
    Repeated { key: &'static str },
    /// A lower bound above its upper bound, as in `cet::min = 5, cet::max =
    /// 2`, which no value can satisfy. The values are as `Debug` prints them.
    Crossed {
        low: &'static str,
        low_value: String,
        high: &'static str,
        high_value: String,
    },
    /// A bound with no order, such as `f64::NAN`, which every value would
    /// break.
    Unordered { key: &'static str, value: String },
    /// A text or collection key on a type of the dev's own that a reader,
    /// holding only its shape, cannot measure: text that is not a `String`
    /// or `#[facet(transparent)]` over one, a collection facet does not see
    /// as a list or a set. `Constrained` lets the type take the key; this
    /// is where it turns out no reader can apply it.
    Unreadable { key: &'static str, ty: String },
}

impl fmt::Display for FieldDescriptorError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "`{}`: {}", self.field, self.problem)
    }
}

impl fmt::Display for Problem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Problem::Repeated { key } => write!(f, "`cet::{key}` is written twice"),
            Problem::Crossed {
                low,
                low_value,
                high,
                high_value,
            } => write!(
                f,
                "`cet::{low} = {low_value}` is above `cet::{high} = {high_value}`, so no value can satisfy both"
            ),
            Problem::Unordered { key, value } => write!(
                f,
                "`cet::{key} = {value}` cannot be compared with any value, so every value would break it"
            ),
            Problem::Unreadable { key, ty } if key.ends_with("_items") => write!(
                f,
                "`cet::{key}` is on a `{ty}`, whose items a reader cannot count: \
                 facet must see it as a list or a set, or it must be `#[facet(transparent)]` over one"
            ),
            Problem::Unreadable { key, ty } => write!(
                f,
                "`cet::{key}` is on a `{ty}`, whose text a reader cannot read: \
                 it must be a `String`, or `#[facet(transparent)]` over one"
            ),
        }
    }
}

impl std::error::Error for FieldDescriptorError {}

impl FieldDescriptor {
    /// Reads a field's `cet` keys.
    ///
    /// # Errors
    ///
    /// The keys that compiled but cannot all hold: one written twice, a lower
    /// bound above its upper one, a bound with no order. The first found.
    ///
    /// # Panics
    ///
    /// When a `cet` key was written by another version of `cet` than this
    /// one, which stores a different payload. Two versions of `cet` in one
    /// build, one used by the model and one by its reader, is the cause.
    pub fn of(field: &Field) -> Result<FieldDescriptor, FieldDescriptorError> {
        let refuse = |problem| FieldDescriptorError {
            field: field.name.to_string(),
            problem,
        };
        let mut keys = Keys::default();
        let mut seen: Vec<&'static str> = Vec::new();
        for attr in field
            .attributes
            .iter()
            .filter(|attr| attr.ns == Some("cet"))
        {
            if seen.contains(&attr.key) {
                return Err(refuse(Problem::Repeated { key: attr.key }));
            }
            seen.push(attr.key);
            keys.read(field, attr);
        }
        keys.descriptor(field.shape()).map_err(refuse)
    }

    /// The struct's `cet::unique_together` lists, in the order written, each
    /// the field names it covers. Every name is a field of the struct, two
    /// or more of them and none twice: all checked when the model compiled.
    pub fn of_struct(shape: &Shape) -> Vec<&'static [&'static str]> {
        shape
            .attributes
            .iter()
            .filter(|attr| attr.ns == Some("cet") && attr.key == "unique_together")
            .map(|attr| payload::<Fields>(&format!("`{shape}`"), attr).0)
            .collect()
    }

    /// Reads every field's `cet` keys in `shape` and every type it holds:
    /// struct fields, enum variants' fields, and what an `Option`, a list, a
    /// set, a map or a `Box` holds, each type once.
    ///
    /// Call it in a test, or at startup, to find a model's errors before a
    /// reader meets the field: a field inside an enum variant, or inside a
    /// list that is empty, may otherwise go unread for a long time.
    ///
    /// ```
    /// #[derive(facet::Facet)]
    /// struct Range {
    ///     #[facet(cet::min = 10, cet::max = 1)]
    ///     n: u8,
    /// }
    ///
    /// let errors = cet::FieldDescriptor::verify(<Range as facet::Facet>::SHAPE).unwrap_err();
    /// assert_eq!(
    ///     errors[0].to_string(),
    ///     "`Range.n`: `cet::min = 10` is above `cet::max = 1`, so no value can satisfy both",
    /// );
    /// ```
    ///
    /// # Errors
    ///
    /// Every field's error, not only the first.
    pub fn verify(shape: &'static Shape) -> Result<(), Vec<FieldDescriptorError>> {
        let mut walk = Walk::default();
        walk.shape(shape);
        if walk.errors.is_empty() {
            Ok(())
        } else {
            Err(walk.errors)
        }
    }
}

/// A field's keys as read, before they are checked against each other.
#[derive(Default)]
struct Keys {
    min: Option<Bound>,
    max: Option<Bound>,
    min_length: Option<usize>,
    max_length: Option<usize>,
    pattern: Option<&'static str>,
    min_items: Option<usize>,
    max_items: Option<usize>,
    validator: Option<Check>,
    unique: bool,
    readonly: bool,
    computed: bool,
}

impl Keys {
    fn read(&mut self, field: &Field, attr: &'static Attr) {
        let shape = format!("field `{}`", field.name);
        let shape = &shape;
        match attr.key {
            "min" => self.min = Some(*payload::<Bound>(shape, attr)),
            "max" => self.max = Some(*payload::<Bound>(shape, attr)),
            "min_length" => self.min_length = Some(*payload::<usize>(shape, attr)),
            "max_length" => self.max_length = Some(*payload::<usize>(shape, attr)),
            "pattern" => self.pattern = Some(*payload::<&'static str>(shape, attr)),
            "min_items" => self.min_items = Some(*payload::<usize>(shape, attr)),
            "max_items" => self.max_items = Some(*payload::<usize>(shape, attr)),
            "check" => self.validator = Some(*payload::<Check>(shape, attr)),
            "unique" => self.unique = true,
            "readonly" => self.readonly = true,
            "computed" => self.computed = true,
            other => panic!(
                "field `{}` has `cet::{other}`, which this version of `cet` does not know: \
                 is there more than one version of `cet` in the build?",
                field.name
            ),
        }
    }

    fn descriptor(self, shape: &'static Shape) -> Result<FieldDescriptor, Problem> {
        let constraints = self.constraints()?;
        readable(constraints.as_ref(), shape)?;
        Ok(FieldDescriptor {
            constraints,
            validator: self.validator,
            unique: self.unique,
            readonly: self.readonly,
            computed: self.computed,
        })
    }

    /// The one kind's constraints. The grammar refuses keys of two kinds on
    /// one field, since a type has one kind, so the first kind found with a
    /// key is the field's.
    fn constraints(&self) -> Result<Option<Constraints>, Problem> {
        if self.min.is_some() || self.max.is_some() {
            for (key, bound) in [("min", self.min), ("max", self.max)] {
                if let Some(bound) = bound
                    && bound.partial_cmp(bound.peek()).is_none()
                {
                    return Err(Problem::Unordered {
                        key,
                        value: format!("{:?}", bound.peek()),
                    });
                }
            }
            if let (Some(min), Some(max)) = (self.min, self.max)
                && min.partial_cmp(max.peek()) == Some(Ordering::Greater)
            {
                return Err(crossed(
                    "min",
                    format!("{:?}", min.peek()),
                    "max",
                    format!("{:?}", max.peek()),
                ));
            }
            return Ok(Some(Constraints::Ordered {
                min: self.min,
                max: self.max,
            }));
        }
        if self.min_length.is_some() || self.max_length.is_some() || self.pattern.is_some() {
            counts_in_order("min_length", self.min_length, "max_length", self.max_length)?;
            return Ok(Some(Constraints::Text {
                min_length: self.min_length,
                max_length: self.max_length,
                pattern: self.pattern,
            }));
        }
        if self.min_items.is_some() || self.max_items.is_some() {
            counts_in_order("min_items", self.min_items, "max_items", self.max_items)?;
            return Ok(Some(Constraints::Collection {
                min_items: self.min_items,
                max_items: self.max_items,
            }));
        }
        Ok(None)
    }
}

/// Whether a reader holding only `shape` can measure what `constraints`
/// constrain: a `String`'s characters, a list's or a set's items, after any
/// `Option`, `Box` or `#[facet(transparent)]` wrapper. A bound needs nothing:
/// `Bound` compares through the type's own `PartialOrd`.
fn readable(constraints: Option<&Constraints>, shape: &'static Shape) -> Result<(), Problem> {
    let unreadable = |key| {
        Err(Problem::Unreadable {
            key,
            ty: shape.to_string(),
        })
    };
    let inner = innermost(shape);
    match constraints {
        Some(Constraints::Text {
            min_length,
            max_length,
            ..
        }) if inner != String::SHAPE => unreadable(match (min_length, max_length) {
            (Some(_), _) => "min_length",
            (None, Some(_)) => "max_length",
            (None, None) => "pattern",
        }),
        Some(Constraints::Collection { min_items, .. })
            if !matches!(
                inner.def,
                Def::List(_) | Def::Set(_) | Def::Array(_) | Def::Slice(_)
            ) =>
        {
            unreadable(if min_items.is_some() {
                "min_items"
            } else {
                "max_items"
            })
        }
        _ => Ok(()),
    }
}

/// `shape` with every `Option`, pointer and `#[facet(transparent)]` wrapper
/// taken off, as `Peek::innermost_peek` takes them off a value.
///
/// A list's or a set's shape has an `inner` too, its item's, so a container
/// stops the unwrapping before `inner` is followed.
fn innermost(mut shape: &'static Shape) -> &'static Shape {
    loop {
        shape = match shape.def {
            Def::Option(def) => def.t,
            Def::Pointer(def) => match def.pointee {
                Some(pointee) => pointee,
                None => return shape,
            },
            Def::List(_) | Def::Set(_) | Def::Map(_) | Def::Array(_) | Def::Slice(_) => {
                return shape;
            }
            _ => match shape.inner {
                Some(inner) => inner,
                None => return shape,
            },
        };
    }
}

fn counts_in_order(
    low: &'static str,
    low_count: Option<usize>,
    high: &'static str,
    high_count: Option<usize>,
) -> Result<(), Problem> {
    match (low_count, high_count) {
        (Some(low_count), Some(high_count)) if low_count > high_count => Err(crossed(
            low,
            low_count.to_string(),
            high,
            high_count.to_string(),
        )),
        _ => Ok(()),
    }
}

fn crossed(
    low: &'static str,
    low_value: String,
    high: &'static str,
    high_value: String,
) -> Problem {
    Problem::Crossed {
        low,
        low_value,
        high,
        high_value,
    }
}

/// A `cet` key's payload, as the `__attr!` of this version of `cet` stores
/// it. `Attr::get_as` checks the stored shape, so a payload of another type
/// is `None` rather than a misread.
fn payload<T: Facet<'static>>(on: &str, attr: &'static Attr) -> &'static T {
    attr.get_as::<T>().unwrap_or_else(|| {
        panic!(
            "`cet::{}` on {on} holds a `{}` where this version of `cet` stores a `{}`: \
             is there more than one version of `cet` in the build?",
            attr.key,
            attr.data.shape(),
            T::SHAPE,
        )
    })
}

/// [`FieldDescriptor::verify`]'s walk.
#[derive(Default)]
struct Walk {
    seen: Vec<&'static Shape>,
    errors: Vec<FieldDescriptorError>,
}

impl Walk {
    fn shape(&mut self, shape: &'static Shape) {
        if self.seen.contains(&shape) {
            return;
        }
        self.seen.push(shape);
        match shape.ty {
            Type::User(UserType::Struct(st)) => self.fields(&shape.to_string(), st.fields),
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

    fn fields(&mut self, owner: &str, fields: &'static [Field]) {
        for field in fields {
            if let Err(error) = FieldDescriptor::of(field) {
                self.errors.push(FieldDescriptorError {
                    field: format!("{owner}.{}", field.name),
                    problem: error.problem,
                });
            }
            self.shape(field.shape());
        }
    }
}
