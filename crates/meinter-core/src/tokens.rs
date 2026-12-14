use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::Error;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum TokenOr<T> {
    Literal(T),
    Reference(TokenReference),
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TokenReference {
    #[serde(rename = "$token")]
    pub key: String,
}

impl<T> TokenOr<T> {
    pub fn reference(key: impl Into<String>) -> Self {
        Self::Reference(TokenReference { key: key.into() })
    }
}

impl<T: Default> Default for TokenOr<T> {
    fn default() -> Self {
        Self::Literal(T::default())
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum TokenValue {
    Color(String),
    Number(f32),
}

#[derive(Debug, Default, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default, deny_unknown_fields)]
pub struct TokenRegistry {
    pub color: BTreeMap<String, String>,
    pub spacing: BTreeMap<String, f32>,
    pub radius: BTreeMap<String, f32>,
    pub font_size: BTreeMap<String, f32>,
}

impl TokenRegistry {
    pub fn set(&mut self, key: &str, value: TokenValue) -> Result<(), Error> {
        if let Some((group, name)) = key.split_once('.') {
            if !name.trim().is_empty() {
                match (group, value) {
                    ("color", TokenValue::Color(value)) if !value.trim().is_empty() => {
                        self.color.insert(name.to_owned(), value);
                        return Ok(());
                    }
                    (group, TokenValue::Number(value)) if value.is_finite() && value >= 0.0 => {
                        if let Some(tokens) = self.numeric_mut(group) {
                            tokens.insert(name.to_owned(), value);
                            return Ok(());
                        }
                    }
                    _ => {}
                }
            }
        }
        Err(Error::Invalid(format!("invalid token key or value: {key}")))
    }

    pub fn resolve_color<'a>(&'a self, value: &'a TokenOr<String>) -> Result<&'a str, Error> {
        resolve(&self.color, "color", value).map(String::as_str)
    }

    pub fn resolve_spacing(&self, value: &TokenOr<f32>) -> Result<f32, Error> {
        resolve(&self.spacing, "spacing", value).copied()
    }

    pub fn resolve_radius(&self, value: &TokenOr<f32>) -> Result<f32, Error> {
        resolve(&self.radius, "radius", value).copied()
    }

    pub fn resolve_font_size(&self, value: &TokenOr<f32>) -> Result<f32, Error> {
        resolve(&self.font_size, "fontSize", value).copied()
    }

    fn numeric_mut(&mut self, group: &str) -> Option<&mut BTreeMap<String, f32>> {
        match group {
            "spacing" => Some(&mut self.spacing),
            "radius" => Some(&mut self.radius),
            "fontSize" => Some(&mut self.font_size),
            _ => None,
        }
    }
}

fn resolve<'a, T>(
    tokens: &'a BTreeMap<String, T>,
    group: &str,
    value: &'a TokenOr<T>,
) -> Result<&'a T, Error> {
    match value {
        TokenOr::Literal(value) => Ok(value),
        TokenOr::Reference(reference) => reference
            .key
            .split_once('.')
            .filter(|(prefix, _)| *prefix == group)
            .and_then(|(_, name)| tokens.get(name))
            .ok_or_else(|| {
                Error::Invalid(format!("expected a {group} token, got {}", reference.key))
            }),
    }
}
