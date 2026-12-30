//! Options that are written as JSON: `inky.config.json`, and the options
//! that the C library and the WebAssembly module take. One reader, so a key
//! means the same thing and gives the same error in each place.
//!
//! A value of the wrong kind is an error and not a default: an option that
//! was meant to be set must not stay unset without a word.

use serde_json::{Map, Value};

/// Parse the text of the options. No text, or only spaces, is no options.
#[cfg(feature = "serialize")]
pub(crate) fn parse(text: Option<&str>) -> Result<Value, String> {
    match text.filter(|text| !text.trim().is_empty()) {
        Some(text) => serde_json::from_str(text).map_err(|e| format!("Invalid options JSON: {e}")),
        None => Ok(Value::Null),
    }
}

/// The keys of a JSON object of options.
pub(crate) struct Fields<'a>(Option<&'a Map<String, Value>>);

impl<'a> Fields<'a> {
    /// `null` and an empty list are an object without keys: a language with
    /// one array type writes an empty list for "nothing".
    pub(crate) fn of(value: &'a Value) -> Result<Self, String> {
        match value {
            Value::Object(map) => Ok(Self(Some(map))),
            Value::Null => Ok(Self(None)),
            Value::Array(list) if list.is_empty() => Ok(Self(None)),
            _ => Err("The options must be a JSON object".to_string()),
        }
    }

    /// The keys that are not in `known`, in the order of the object.
    #[cfg(feature = "pipeline")]
    pub(crate) fn unknown(&self, known: &[&str]) -> Vec<&'a str> {
        self.0
            .into_iter()
            .flat_map(|map| map.keys())
            .map(String::as_str)
            .filter(|key| !known.contains(key))
            .collect()
    }

    /// The value of a key. A key that is `null` is a key that is not there.
    pub(crate) fn value(&self, key: &str) -> Option<&'a Value> {
        self.0?.get(key).filter(|value| !value.is_null())
    }

    pub(crate) fn flag(&self, key: &str) -> Result<Option<bool>, String> {
        match self.value(key) {
            None => Ok(None),
            Some(Value::Bool(on)) => Ok(Some(*on)),
            Some(_) => Err(format!("{key} takes true or false")),
        }
    }

    #[cfg(feature = "pipeline")]
    pub(crate) fn text(&self, key: &str) -> Result<Option<String>, String> {
        match self.value(key) {
            None => Ok(None),
            Some(Value::String(text)) => Ok(Some(text.clone())),
            Some(_) => Err(format!("{key} takes text")),
        }
    }

    /// A whole number, 1 or more: a count of columns.
    pub(crate) fn count(&self, key: &str) -> Result<Option<u32>, String> {
        let Some(value) = self.value(key) else {
            return Ok(None);
        };
        match value.as_u64().and_then(|n| u32::try_from(n).ok()) {
            Some(n) if n > 0 => Ok(Some(n)),
            _ => Err(format!("{key} takes a whole number, 1 or more")),
        }
    }

    /// A list of text values. `of` says what they are, for the error.
    pub(crate) fn list(&self, key: &str, of: &str) -> Result<Option<Vec<String>>, String> {
        let wrong = || format!("{key} takes a list of {of}");
        match self.value(key) {
            None => Ok(None),
            Some(Value::Array(list)) => list
                .iter()
                .map(|item| item.as_str().map(str::to_string).ok_or_else(wrong))
                .collect::<Result<Vec<_>, _>>()
                .map(Some),
            Some(_) => Err(wrong()),
        }
    }
}
