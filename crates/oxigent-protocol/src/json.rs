//! Hand-written JSON conversion shared by every protocol type (C001-IF-002 §1, C001-IF-003).
//!
//! Each type converts to and from a [`serde_json::Value`] through the private [`ToJson`] and
//! [`FromJson`] traits; [`serde_via_json!`] then derives the public `serde` implementations from
//! them. Reading goes through [`Reader`], which removes the fields it knows from the object so that
//! the remaining (unknown) fields can be kept for a lossless round trip (C001-REQ-0118).

use std::collections::BTreeMap;
use std::path::PathBuf;

use serde_json::{Map, Value};

use crate::ProtocolError;

/// Conversion of a protocol value to its JSON form.
pub(crate) trait ToJson {
    /// The JSON form of `self`.
    fn to_json_value(&self) -> Value;
}

/// Conversion of a JSON value to a protocol value.
pub(crate) trait FromJson: Sized {
    /// Reads `value`; the error text names what was expected.
    fn from_json_value(value: Value) -> Result<Self, ProtocolError>;
}

/// Implements `serde::Serialize` and `serde::Deserialize` through [`ToJson`] and [`FromJson`].
macro_rules! serde_via_json {
    ($($ty:ty),+ $(,)?) => {$(
        impl ::serde::Serialize for $ty {
            fn serialize<S: ::serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
                ::serde::Serialize::serialize(
                    &$crate::json::ToJson::to_json_value(self),
                    serializer,
                )
            }
        }

        impl<'de> ::serde::Deserialize<'de> for $ty {
            fn deserialize<D: ::serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
                let value = <::serde_json::Value as ::serde::Deserialize>::deserialize(deserializer)?;
                <$ty as $crate::json::FromJson>::from_json_value(value)
                    .map_err(|e| <D::Error as ::serde::de::Error>::custom(e.reason))
            }
        }
    )+};
}
pub(crate) use serde_via_json;

/// Implements the JSON form of an open string enum: each known variant maps to one string, any
/// other string reads as `Other(String)` (C001-REQ-0117).
macro_rules! open_string_enum {
    ($ty:ident, $what:literal { $($variant:ident => $text:literal),+ $(,)? }) => {
        impl $ty {
            /// The JSON string of this value.
            pub(crate) fn as_json_str(&self) -> &str {
                match self {
                    $(Self::$variant => $text,)+
                    Self::Other(text) => text,
                }
            }

            /// The value of a JSON string; unknown strings give `Other`.
            pub(crate) fn from_json_str(text: &str) -> Self {
                match text {
                    $($text => Self::$variant,)+
                    other => Self::Other(other.to_owned()),
                }
            }
        }

        impl $crate::json::ToJson for $ty {
            fn to_json_value(&self) -> ::serde_json::Value {
                ::serde_json::Value::String(self.as_json_str().to_owned())
            }
        }

        impl $crate::json::FromJson for $ty {
            fn from_json_value(value: ::serde_json::Value) -> Result<Self, $crate::ProtocolError> {
                match value {
                    ::serde_json::Value::String(text) => Ok(Self::from_json_str(&text)),
                    other => Err($crate::ProtocolError::new(format!(
                        "{}: expected a string, found {}",
                        $what,
                        $crate::json::kind(&other)
                    ))),
                }
            }
        }

        $crate::json::serde_via_json!($ty);
    };
}
pub(crate) use open_string_enum;

/// Implements the JSON form of a closed string enum: each variant maps to one string, any other
/// string is an error naming the expected values.
macro_rules! closed_string_enum {
    ($ty:ident, $what:literal { $($variant:ident => $text:literal),+ $(,)? }) => {
        impl $ty {
            /// The JSON string of this value.
            pub(crate) fn as_json_str(&self) -> &'static str {
                match self {
                    $(Self::$variant => $text,)+
                }
            }
        }

        impl $crate::json::ToJson for $ty {
            fn to_json_value(&self) -> ::serde_json::Value {
                ::serde_json::Value::String(self.as_json_str().to_owned())
            }
        }

        impl $crate::json::FromJson for $ty {
            fn from_json_value(value: ::serde_json::Value) -> Result<Self, $crate::ProtocolError> {
                match value {
                    $(::serde_json::Value::String(text) if text == $text => Ok(Self::$variant),)+
                    other => Err($crate::ProtocolError::new(format!(
                        "{}: expected one of {}, found {}",
                        $what,
                        [$(concat!("\"", $text, "\"")),+].join(", "),
                        other
                    ))),
                }
            }
        }

        $crate::json::serde_via_json!($ty);
    };
}
pub(crate) use closed_string_enum;

/// A short name of the JSON kind of `value`, for error messages.
pub(crate) fn kind(value: &Value) -> &'static str {
    match value {
        Value::Null => "null",
        Value::Bool(_) => "a boolean",
        Value::Number(_) => "a number",
        Value::String(_) => "a string",
        Value::Array(_) => "an array",
        Value::Object(_) => "an object",
    }
}

/// The string value of the `key` field of `value`, when `value` is an object holding one.
pub(crate) fn str_field<'a>(value: &'a Value, key: &str) -> Option<&'a str> {
    value.get(key).and_then(Value::as_str)
}

/// Reads the fields of one JSON object; what is left over are the unknown fields.
pub(crate) struct Reader {
    object: Map<String, Value>,
    context: &'static str,
}

impl Reader {
    /// Starts reading `value`, which must be an object; `context` names the type in errors.
    pub(crate) fn new(value: Value, context: &'static str) -> Result<Self, ProtocolError> {
        match value {
            Value::Object(object) => Ok(Self { object, context }),
            other => Err(ProtocolError::new(format!(
                "{context}: expected an object, found {}",
                kind(&other)
            ))),
        }
    }

    fn field_error(&self, key: &str, error: ProtocolError) -> ProtocolError {
        ProtocolError::new(format!("{}: field `{key}`: {}", self.context, error.reason))
    }

    /// Removes the tag field `key`; when present it must be the string `expected`.
    pub(crate) fn tag(&mut self, key: &str, expected: &str) -> Result<(), ProtocolError> {
        match self.object.remove(key) {
            None => Ok(()),
            Some(Value::String(text)) if text == expected => Ok(()),
            Some(other) => Err(self.field_error(
                key,
                ProtocolError::new(format!("expected \"{expected}\", found {other}")),
            )),
        }
    }

    /// Removes and reads the required field `key`.
    pub(crate) fn req<T: FromJson>(&mut self, key: &str) -> Result<T, ProtocolError> {
        match self.object.remove(key) {
            None => Err(self.field_error(key, ProtocolError::new("missing".to_owned()))),
            Some(value) => T::from_json_value(value).map_err(|e| self.field_error(key, e)),
        }
    }

    /// Removes and reads the optional field `key`; absent and `null` read as `None`.
    pub(crate) fn opt<T: FromJson>(&mut self, key: &str) -> Result<Option<T>, ProtocolError> {
        match self.object.remove(key) {
            None | Some(Value::Null) => Ok(None),
            Some(value) => T::from_json_value(value)
                .map(Some)
                .map_err(|e| self.field_error(key, e)),
        }
    }

    /// Removes and reads the field `key`; absent and `null` read as the default value.
    pub(crate) fn or_default<T: FromJson + Default>(
        &mut self,
        key: &str,
    ) -> Result<T, ProtocolError> {
        self.opt(key).map(Option::unwrap_or_default)
    }

    /// Ends reading and returns the unknown fields.
    pub(crate) fn rest(self) -> Map<String, Value> {
        self.object
    }
}

/// Builds the JSON object of one value.
pub(crate) struct Writer {
    object: Map<String, Value>,
}

impl Writer {
    /// Starts an empty object.
    pub(crate) fn new() -> Self {
        Self { object: Map::new() }
    }

    /// Writes the string field `key`.
    pub(crate) fn tag(mut self, key: &str, text: &str) -> Self {
        self.object
            .insert(key.to_owned(), Value::String(text.to_owned()));
        self
    }

    /// Writes the field `key`.
    pub(crate) fn put<T: ToJson + ?Sized>(mut self, key: &str, value: &T) -> Self {
        self.object.insert(key.to_owned(), value.to_json_value());
        self
    }

    /// Writes the field `key` when `value` is `Some`; omits it otherwise (C001-IF-002 §1).
    pub(crate) fn opt<T: ToJson>(self, key: &str, value: &Option<T>) -> Self {
        match value {
            Some(value) => self.put(key, value),
            None => self,
        }
    }

    /// Writes the field `key` unless `value` is empty.
    pub(crate) fn non_empty<T: ToJson>(self, key: &str, value: &[T]) -> Self {
        if value.is_empty() {
            self
        } else {
            self.put(key, value)
        }
    }

    /// Ends the object, adding the unknown fields `rest` kept from reading.
    pub(crate) fn finish(mut self, rest: &Map<String, Value>) -> Value {
        for (key, value) in rest {
            if !self.object.contains_key(key) {
                self.object.insert(key.clone(), value.clone());
            }
        }
        Value::Object(self.object)
    }
}

impl ToJson for str {
    fn to_json_value(&self) -> Value {
        Value::String(self.to_owned())
    }
}

impl ToJson for String {
    fn to_json_value(&self) -> Value {
        Value::String(self.clone())
    }
}

impl FromJson for String {
    fn from_json_value(value: Value) -> Result<Self, ProtocolError> {
        match value {
            Value::String(text) => Ok(text),
            other => Err(ProtocolError::new(format!(
                "expected a string, found {}",
                kind(&other)
            ))),
        }
    }
}

impl ToJson for bool {
    fn to_json_value(&self) -> Value {
        Value::Bool(*self)
    }
}

impl FromJson for bool {
    fn from_json_value(value: Value) -> Result<Self, ProtocolError> {
        match value {
            Value::Bool(flag) => Ok(flag),
            other => Err(ProtocolError::new(format!(
                "expected a boolean, found {}",
                kind(&other)
            ))),
        }
    }
}

impl ToJson for u64 {
    fn to_json_value(&self) -> Value {
        Value::from(*self)
    }
}

impl FromJson for u64 {
    fn from_json_value(value: Value) -> Result<Self, ProtocolError> {
        value.as_u64().ok_or_else(|| {
            ProtocolError::new(format!(
                "expected a non-negative integer, found {}",
                if value.is_number() {
                    value.to_string()
                } else {
                    kind(&value).to_owned()
                }
            ))
        })
    }
}

macro_rules! narrow_unsigned {
    ($($ty:ty),+) => {$(
        impl ToJson for $ty {
            fn to_json_value(&self) -> Value {
                Value::from(*self)
            }
        }

        impl FromJson for $ty {
            fn from_json_value(value: Value) -> Result<Self, ProtocolError> {
                let wide = u64::from_json_value(value)?;
                <$ty>::try_from(wide).map_err(|_| {
                    ProtocolError::new(format!(
                        "expected an integer of at most {}, found {wide}",
                        <$ty>::MAX
                    ))
                })
            }
        }
    )+};
}
narrow_unsigned!(u16, u32);

impl ToJson for f64 {
    /// A non-finite number has no JSON form and is written as `null`.
    fn to_json_value(&self) -> Value {
        serde_json::Number::from_f64(*self).map_or(Value::Null, Value::Number)
    }
}

impl FromJson for f64 {
    fn from_json_value(value: Value) -> Result<Self, ProtocolError> {
        value
            .as_f64()
            .ok_or_else(|| ProtocolError::new(format!("expected a number, found {}", kind(&value))))
    }
}

impl ToJson for PathBuf {
    /// A path is written as a JSON string; a path that is not valid Unicode is written with its
    /// invalid sequences replaced by U+FFFD.
    fn to_json_value(&self) -> Value {
        Value::String(self.to_string_lossy().into_owned())
    }
}

impl FromJson for PathBuf {
    fn from_json_value(value: Value) -> Result<Self, ProtocolError> {
        String::from_json_value(value).map(PathBuf::from)
    }
}

impl ToJson for Value {
    fn to_json_value(&self) -> Value {
        self.clone()
    }
}

impl FromJson for Value {
    fn from_json_value(value: Value) -> Result<Self, ProtocolError> {
        Ok(value)
    }
}

impl<T: ToJson> ToJson for [T] {
    fn to_json_value(&self) -> Value {
        Value::Array(self.iter().map(ToJson::to_json_value).collect())
    }
}

impl<T: ToJson> ToJson for Vec<T> {
    fn to_json_value(&self) -> Value {
        self.as_slice().to_json_value()
    }
}

impl<T: FromJson> FromJson for Vec<T> {
    fn from_json_value(value: Value) -> Result<Self, ProtocolError> {
        match value {
            Value::Array(items) => items
                .into_iter()
                .enumerate()
                .map(|(index, item)| {
                    T::from_json_value(item)
                        .map_err(|e| ProtocolError::new(format!("item {index}: {}", e.reason)))
                })
                .collect(),
            other => Err(ProtocolError::new(format!(
                "expected an array, found {}",
                kind(&other)
            ))),
        }
    }
}

impl<T: ToJson> ToJson for BTreeMap<String, T> {
    fn to_json_value(&self) -> Value {
        Value::Object(
            self.iter()
                .map(|(key, value)| (key.clone(), value.to_json_value()))
                .collect(),
        )
    }
}

impl<T: FromJson> FromJson for BTreeMap<String, T> {
    fn from_json_value(value: Value) -> Result<Self, ProtocolError> {
        match value {
            Value::Object(entries) => entries
                .into_iter()
                .map(|(key, item)| match T::from_json_value(item) {
                    Ok(item) => Ok((key, item)),
                    Err(e) => Err(ProtocolError::new(format!("key `{key}`: {}", e.reason))),
                })
                .collect(),
            other => Err(ProtocolError::new(format!(
                "expected an object, found {}",
                kind(&other)
            ))),
        }
    }
}

/// `Option<T>` written as the value or `null` (for fields the schema requires but allows `null`).
pub(crate) struct Nullable<'a, T>(pub(crate) &'a Option<T>);

impl<T: ToJson> ToJson for Nullable<'_, T> {
    fn to_json_value(&self) -> Value {
        self.0.as_ref().map_or(Value::Null, ToJson::to_json_value)
    }
}
