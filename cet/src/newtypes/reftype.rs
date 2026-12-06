use std::{
    cmp::Ordering,
    convert::Infallible,
    fmt::{Debug, Display},
    hash::Hash,
    marker::PhantomData,
    str::FromStr,
};

use facet::Facet;

/// A reference from one model to another: a `T`, named by its key.
///
/// It is how a model holds its own id and points at other models, without
/// naming a database:
///
/// ```
/// use cet::Ref;
/// use facet::Facet;
///
/// #[derive(Facet)]
/// struct Person {
///     id: Ref<Person>,
///     name: String,
/// }
///
/// #[derive(Facet)]
/// struct Question {
///     id: Ref<Question>,
///     author: Ref<Person>,
///     parent: Option<Ref<Question>>,
/// }
///
/// let question = Question {
///     id: Ref::default(),
///     author: Ref::new("ada"),
///     parent: None,
/// };
/// assert!(!question.id.has_key());
/// assert_eq!(question.author.key(), "ada");
/// ```
///
/// # The key
///
/// The key is any `String`, the empty one included, and what it means is up
/// to whoever reads the model. To a storage layer it is the record's
/// primary key, which the database makes: a new model's id is
/// [`Ref::default()`], with no key, until the model is saved. An app with no
/// storage might use the key as some other way to find the `T`. So `cet`
/// refuses no key, and [`Ref::has_key`] tells an empty one apart.
///
/// # Equality
///
/// `==`, `Hash` and `Ord` look at the key alone. Two `Ref`s of different
/// `T`s cannot be compared at all, since they are different types. One
/// consequence: two models that are not saved yet have equal ids, both
/// empty, so a `HashSet` of their ids keeps one. To tell two new models
/// apart, compare the models themselves (through facet, say), not their ids.
///
/// # `T`
///
/// `T` is the model the key belongs to, and must derive `Facet`: [`Ref::new`],
/// `Default` and `FromStr` ask for it, so a `Ref` to something that is not a
/// model is a compile error where it is made. Only facet sees `T`: a reader
/// finds it as the first of the `Ref`'s shape's `type_params`, and the key in
/// its field `key`. `Ref<Self>` is fine, as a model's own id.
///
/// A `Ref` holds no `T`, so it is `Send`, `Sync`, `Clone` and the rest
/// whatever `T` is.
///
/// # With the `serde` feature
///
/// It is written as an object with the name of `T` and the key:
///
/// ```json
/// { "type": "apcsp::models::Question", "key": "q1" }
/// ```
///
/// and read back only from that object, with the same `"type"`: a `Ref` to
/// another type, a bare key, a missing or an extra field are all refused.
///
/// The name is [`std::any::type_name`], the type's full path as the
/// compiler that built the app spells it. That name changes when the model
/// is renamed or moved, or the app is built with another version of Rust,
/// so **a `Ref`'s serde form is only safe within one build of an app**, for
/// instance between a browser and a server built together. Never keep it:
/// to store a reference, turn it into something stable, a primary key for a
/// database, or whatever recreates the `T` in an app with no storage.
#[derive(Facet)]
pub struct Ref<T> {
    key: String,
    _data: PhantomData<fn() -> T>,
}

impl<T: for<'f> Facet<'f>> Ref<T> {
    /// A reference to the `T` whose key is `key`. Any key is accepted, the
    /// empty one included; `Ref::new("")` is the same as
    /// [`Ref::default()`].
    pub fn new(key: impl Into<String>) -> Self {
        Self {
            key: key.into(),
            _data: PhantomData,
        }
    }
}

impl<T> Ref<T> {
    /// The key, exactly as given.
    pub fn key(&self) -> &str {
        &self.key
    }

    /// Whether the key is not empty. False for [`Ref::default()`], so for
    /// the id of a model that a database has not saved yet.
    pub fn has_key(&self) -> bool {
        !self.key.is_empty()
    }
}

/// A `Ref` with no key: the id of a new model, before it is saved.
impl<T: for<'f> Facet<'f>> Default for Ref<T> {
    fn default() -> Self {
        Self::new(String::default())
    }
}

/// `Ref<Question>("q1")`: the name of `T`, as facet gives it, and the key.
impl<T: for<'f> Facet<'f>> Debug for Ref<T> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Ref<{}>({:?})", T::SHAPE.type_name(), self.key)
    }
}

/// The key alone, so that `ref.to_string().parse()` gives the same `Ref`
/// back. It does not say what `T` is; use `Debug` for that.
impl<T> Display for Ref<T> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.key)
    }
}

/// The text is the key. Never fails, since any text is a key.
impl<T: for<'f> Facet<'f>> FromStr for Ref<T> {
    type Err = Infallible;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Ok(Self::new(s))
    }
}

impl<T> Clone for Ref<T> {
    fn clone(&self) -> Self {
        Self {
            key: self.key.clone(),
            _data: PhantomData,
        }
    }
}

/// The key's hash, as `==` compares the key.
impl<T> Hash for Ref<T> {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        self.key.hash(state);
    }
}

/// Equal when the keys are, so two `Ref::default()`s are equal.
impl<T> PartialEq for Ref<T> {
    fn eq(&self, other: &Self) -> bool {
        self.key == other.key
    }
}

impl<T> Eq for Ref<T> {}

impl<T> PartialOrd for Ref<T> {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

/// The keys' order, so the empty key comes first.
impl<T> Ord for Ref<T> {
    fn cmp(&self, other: &Self) -> Ordering {
        self.key.cmp(&other.key)
    }
}

#[cfg(feature = "serde")]
mod serde_impls {
    use super::{Facet, PhantomData, Ref};
    use std::any::type_name;
    use std::fmt::Formatter;

    use serde::de::{self, Deserialize, Deserializer, MapAccess, Visitor};
    use serde::ser::{Serialize, SerializeStruct, Serializer};

    impl<T> Serialize for Ref<T> {
        fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
        where
            S: Serializer,
        {
            let mut state = serializer.serialize_struct("Ref", 2)?;
            state.serialize_field("type", type_name::<T>())?;
            state.serialize_field("key", &self.key)?;
            state.end()
        }
    }

    impl<'de, T: for<'f> Facet<'f>> Deserialize<'de> for Ref<T> {
        fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
        where
            D: Deserializer<'de>,
        {
            struct RefVisitor<T> {
                _data: PhantomData<fn() -> T>,
            }

            impl<'de, T: for<'f> Facet<'f>> Visitor<'de> for RefVisitor<T> {
                type Value = Ref<T>;

                fn expecting(&self, formatter: &mut Formatter<'_>) -> std::fmt::Result {
                    formatter.write_str(r#"a `cet::Ref`, an object with "type" and "key""#)
                }

                fn visit_map<V>(self, mut map: V) -> Result<Ref<T>, V::Error>
                where
                    V: MapAccess<'de>,
                {
                    let mut ty: Option<String> = None;
                    let mut key: Option<String> = None;
                    while let Some(k) = map.next_key::<String>()? {
                        match k.as_str() {
                            "type" => match ty {
                                Some(_) => return Err(de::Error::duplicate_field("type")),
                                None => {
                                    ty = Some(map.next_value()?);
                                }
                            },
                            "key" => match key {
                                Some(_) => return Err(de::Error::duplicate_field("key")),
                                None => {
                                    key = Some(map.next_value()?);
                                }
                            },
                            other => return Err(de::Error::unknown_field(other, FIELDS)),
                        }
                    }
                    let ty = ty.ok_or_else(|| de::Error::missing_field("type"))?;
                    let key = key.ok_or_else(|| de::Error::missing_field("key"))?;
                    if ty != type_name::<T>() {
                        return Err(de::Error::custom(format!(
                            "expected a `Ref<{}>`, found a `Ref<{}>` with key {:?}; a `Ref` is \
                            read back only by the same build of the app that wrote it",
                            type_name::<T>(),
                            ty,
                            key
                        )));
                    }
                    Ok(Ref::new(key))
                }
            }

            const FIELDS: &[&str] = &["type", "key"];
            deserializer.deserialize_struct("Ref", FIELDS, RefVisitor { _data: PhantomData })
        }
    }
}
