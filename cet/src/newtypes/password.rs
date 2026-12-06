use std::fmt::{Debug, Formatter, Result};

use facet::Facet;

/// A password, as a user typed it, kept out of logs.
///
/// Any text is a password: there is no rule for what one must look like, so
/// [`Password::new`] cannot fail and keeps the text exactly, whitespace
/// included. A strength rule is the app's call, written as a validator on
/// the field.
///
/// It is built so that reading the text is always visible in the code:
///
/// - `Debug` prints `Password("***")`, so a model that derives `Debug`
///   can be logged without leaking it.
/// - There is no `Display`, so it cannot end up in a `format!` by accident.
/// - There is no `Deref` and no `as_str`. The text is read with
///   [`Password::expose`], so a search for `expose` finds every place that
///   reads it.
///
/// `PartialEq` is plain string equality, which is not constant-time. It is
/// there so a form can tell whether a value changed. To check a login,
/// compare the stored hash with a hash of [`Password::expose`], never two
/// `Password`s.
///
/// Facet sees it as `transparent`, so it serializes as a plain string. That
/// is what a form needs to send it, and it means serializing a model sends
/// the password too: hash it before storing it.
///
/// With the `serde` feature, it is `Deserialize`, from a string, kept
/// exactly as given, so a server can read it from a form. It is not
/// `Serialize`: serde has no way to write it, so a password cannot be sent
/// on by mistake. A model that derives `Serialize` and holds a `Password`
/// does not compile. rustc's hint there, "check whether the crate offers a
/// `serde` feature flag", is misleading: the feature is on, and `Password`
/// is left out of it on purpose. Write a model without the password, or
/// mark the field `#[serde(skip_serializing)]`.
///
/// ```
/// use cet::Password;
///
/// let password = Password::new("correct horse".to_string());
/// assert_eq!(format!("{password:?}"), r#"Password("***")"#);
/// assert_eq!(password.expose(), "correct horse");
/// ```
#[derive(Clone, PartialEq, Facet)]
#[facet(transparent)]
pub struct Password(String);

impl Password {
    /// The password in `value`, exactly as given.
    pub fn new(value: String) -> Self {
        Self(value)
    }

    /// The password's text. The one way to read it.
    pub fn expose(&self) -> &str {
        &self.0
    }
}

/// `Password("***")`, whatever the password is.
impl Debug for Password {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        f.write_str("Password(\"***\")")
    }
}

#[cfg(feature = "serde")]
mod serde_impls {
    use super::Password;
    use serde::{Deserialize, Deserializer};

    impl<'de> Deserialize<'de> for Password {
        fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
        where
            D: Deserializer<'de>,
        {
            let val = String::deserialize(deserializer)?;

            Ok(Password::new(val))
        }
    }
}
