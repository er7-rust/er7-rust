//! [`Separators`]: the delimiter set, serialized as an object of
//! single-character strings.

use std::fmt;
use std::ops::{Deref, DerefMut};

use serde::de::{self, MapAccess, SeqAccess, Visitor};
use serde::ser::SerializeStruct;
use serde::{Deserialize, Deserializer, Serialize, Serializer};

use crate::Strict;

/// A Serde-enabled [`er7::Separators`].
///
/// This is the plainest wrapper in the crate: six named, scalar fields, no
/// recursion — the same shape as the `Point { x, y }` example in
/// [serde's own manual-implementation
/// guide](https://docs.rs/serde/latest/serde/), just with six fields
/// instead of two. Each `char` serializes through
/// [`Serializer::serialize_char`], which every common format maps to a
/// one-character string.
///
/// Example:
///
/// ```
/// # fn main() -> Result<(), Box<dyn std::error::Error>> {
/// use serde_er7::Separators;
///
/// let wrapped = Separators(er7::Separators::default());
/// let json = serde_json::to_string(&wrapped)?;
/// assert_eq!(
///     json,
///     r#"{"field":"|","component":"^","repetition":"~","escape":"\\","subcomponent":"&","truncation":null}"#
/// );
///
/// let back: Separators = serde_json::from_str(&json)?;
/// assert_eq!(back.0, er7::Separators::default());
/// # Ok(())
/// # }
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Separators(pub er7::Separators);

impl From<er7::Separators> for Separators {
    fn from(inner: er7::Separators) -> Separators {
        Separators(inner)
    }
}

impl From<Separators> for er7::Separators {
    fn from(outer: Separators) -> er7::Separators {
        outer.0
    }
}

impl Deref for Separators {
    type Target = er7::Separators;

    fn deref(&self) -> &er7::Separators {
        &self.0
    }
}

impl DerefMut for Separators {
    fn deref_mut(&mut self) -> &mut er7::Separators {
        &mut self.0
    }
}

impl fmt::Display for Separators {
    /// The delimiter set as ER7 (`MSH-1` + `MSH-2`); see [`er7::Separators`].
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Display::fmt(&self.0, f)
    }
}

impl Serialize for Separators {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        let mut state = serializer.serialize_struct("Separators", 6)?;
        state.serialize_field("field", &self.0.field)?;
        state.serialize_field("component", &self.0.component)?;
        state.serialize_field("repetition", &self.0.repetition)?;
        state.serialize_field("escape", &self.0.escape)?;
        state.serialize_field("subcomponent", &self.0.subcomponent)?;
        state.serialize_field("truncation", &self.0.truncation)?;
        state.end()
    }
}

pub(crate) const FIELDS: &[&str] = &[
    "field",
    "component",
    "repetition",
    "escape",
    "subcomponent",
    "truncation",
];

/// `strict` distinguishes the ordinary tolerant `Deserialize` entry point
/// (`strict: false`, rule S8) from [`Strict`]`<Separators>`'s (`strict:
/// true`, rule S13, spec §11). `message.rs` also constructs this visitor
/// directly with `strict` carried down from `Strict<Message>`'s own
/// deserialization.
pub(crate) struct SeparatorsVisitor {
    pub(crate) strict: bool,
}

/// What a positional input of the wrong length is told it should have been
/// (spec §5.1).
const SEQUENCE: &str = "a Separators sequence of 6 elements: field, component, repetition, escape, subcomponent, truncation";

impl<'de> Visitor<'de> for SeparatorsVisitor {
    type Value = Separators;

    fn expecting(&self, formatter: &mut fmt::Formatter) -> fmt::Result {
        formatter.write_str(
            "a Separators object with \"field\", \"component\", \"repetition\", \"escape\", \
             \"subcomponent\", and \"truncation\"",
        )
    }

    fn visit_map<V>(self, mut map: V) -> Result<Separators, V::Error>
    where
        V: MapAccess<'de>,
    {
        let mut field = None;
        let mut component = None;
        let mut repetition = None;
        let mut escape = None;
        let mut subcomponent = None;
        let mut truncation: Option<Option<char>> = None;

        while let Some(key) = map.next_key_seed(crate::FieldKeySeed {
            fields: FIELDS,
            strict: self.strict,
        })? {
            match key {
                Some(0) => set_once(&mut field, &mut map, "field")?,
                Some(1) => set_once(&mut component, &mut map, "component")?,
                Some(2) => set_once(&mut repetition, &mut map, "repetition")?,
                Some(3) => set_once(&mut escape, &mut map, "escape")?,
                Some(4) => set_once(&mut subcomponent, &mut map, "subcomponent")?,
                Some(5) => {
                    if truncation.is_some() {
                        return Err(de::Error::duplicate_field("truncation"));
                    }
                    truncation = Some(map.next_value()?);
                }
                _ => {
                    let _ = map.next_value::<de::IgnoredAny>()?;
                }
            }
        }

        let field = field.ok_or_else(|| de::Error::missing_field("field"))?;
        let component = component.ok_or_else(|| de::Error::missing_field("component"))?;
        let repetition = repetition.ok_or_else(|| de::Error::missing_field("repetition"))?;
        let escape = escape.ok_or_else(|| de::Error::missing_field("escape"))?;
        let subcomponent = subcomponent.ok_or_else(|| de::Error::missing_field("subcomponent"))?;
        // `truncation` is genuinely optional in ER7 itself (spec: v2.7+
        // only), so a message that omits the key gets `None` rather than an
        // error — unlike the five delimiters above, which every message has.
        // RCA-IN-3: absent only (key missing; a present value is used as given).
        let truncation = truncation.unwrap_or(None);

        build_separators(er7::Separators {
            field,
            component,
            repetition,
            escape,
            subcomponent,
            truncation,
        })
    }

    /// The positional form: all six fields in serialization order. Unlike
    /// the map form, `truncation` is required here, because a positional
    /// format has no way to omit one (S14, spec §2.3).
    fn visit_seq<A>(self, mut seq: A) -> Result<Separators, A::Error>
    where
        A: SeqAccess<'de>,
    {
        let mut delimiters = ['\0'; 5];
        for (index, slot) in delimiters.iter_mut().enumerate() {
            let Some(c) = seq.next_element()? else {
                return Err(de::Error::invalid_length(index, &SEQUENCE));
            };
            *slot = c;
        }
        let Some(truncation) = seq.next_element()? else {
            return Err(de::Error::invalid_length(5, &SEQUENCE));
        };
        if seq.next_element::<de::IgnoredAny>()?.is_some() {
            const ONE_TOO_MANY: usize = FIELDS.len() + 1;
            return Err(de::Error::invalid_length(ONE_TOO_MANY, &SEQUENCE));
        }
        let [field, component, repetition, escape, subcomponent] = delimiters;
        build_separators(er7::Separators {
            field,
            component,
            repetition,
            escape,
            subcomponent,
            truncation,
        })
    }
}

/// Validate delimiters (`er7` R2) before wrapping them so neither map nor
/// positional input can construct an unusable delimiter set.
fn build_separators<E: de::Error>(separators: er7::Separators) -> Result<Separators, E> {
    separators.validate().map_err(de::Error::custom)?;
    Ok(Separators(separators))
}

/// Read one `char` field from the map, rejecting a second occurrence of the
/// same key.
fn set_once<'de, V>(
    slot: &mut Option<char>,
    map: &mut V,
    name: &'static str,
) -> Result<(), V::Error>
where
    V: MapAccess<'de>,
{
    if slot.is_some() {
        return Err(de::Error::duplicate_field(name));
    }
    *slot = Some(map.next_value()?);
    Ok(())
}

impl<'de> Deserialize<'de> for Separators {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        deserializer.deserialize_struct("Separators", FIELDS, SeparatorsVisitor { strict: false })
    }
}

impl<'de> Deserialize<'de> for Strict<Separators> {
    /// See [`Strict`] (rule S13, [§11](https://github.com/er7-rust/er7-rust/blob/serde-er7-v0.7.1/serde-er7/spec/11-strict-mode/index.md)):
    /// an unrecognized key is a `serde::de::Error::unknown_field` rather
    /// than being ignored.
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        deserializer
            .deserialize_struct("Separators", FIELDS, SeparatorsVisitor { strict: true })
            .map(Strict)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trips_the_default_delimiters() {
        let separators = Separators::default();
        let json = serde_json::to_string(&separators).unwrap();
        let back: Separators = serde_json::from_str(&json).unwrap();
        assert_eq!(back, separators);
    }

    #[test]
    fn round_trips_custom_delimiters_and_truncation() {
        let separators = Separators(er7::Separators {
            field: '#',
            component: '*',
            repetition: '!',
            escape: '?',
            subcomponent: '@',
            truncation: Some('%'),
        });
        let json = serde_json::to_string(&separators).unwrap();
        let back: Separators = serde_json::from_str(&json).unwrap();
        assert_eq!(back, separators);
    }

    #[test]
    fn treats_a_missing_truncation_key_as_none() {
        let json =
            r#"{"field":"|","component":"^","repetition":"~","escape":"\\","subcomponent":"&"}"#;
        let back: Separators = serde_json::from_str(json).unwrap();
        assert_eq!(back.truncation, None);
    }

    #[test]
    fn plain_mode_ignores_unknown_fields() {
        let json = r#"{"field":"|","component":"^","repetition":"~","escape":"\\",
            "subcomponent":"&","extra":{"nested":true}}"#;
        let back: Separators = serde_json::from_str(json).unwrap();
        assert_eq!(back.0, er7::Separators::default());
    }

    #[test]
    fn rejects_every_duplicate_field() {
        for (name, value) in [
            ("field", r#""|""#),
            ("component", r#""^""#),
            ("repetition", r#""~""#),
            ("escape", r#""\\""#),
            ("subcomponent", r#""&""#),
            ("truncation", "null"),
        ] {
            let json = format!(
                r#"{{"field":"|","component":"^","repetition":"~","escape":"\\","subcomponent":"&","truncation":null,"{name}":{value}}}"#
            );
            let error = serde_json::from_str::<Separators>(&json).unwrap_err();
            assert!(
                error
                    .to_string()
                    .contains(&format!("duplicate field `{name}`")),
                "{name}: {error}"
            );
        }
    }

    #[test]
    fn rejects_a_missing_required_field() {
        let complete = [
            ("field", r#""|""#),
            ("component", r#""^""#),
            ("repetition", r#""~""#),
            ("escape", r#""\\""#),
            ("subcomponent", r#""&""#),
        ];

        for missing in complete.map(|(name, _)| name) {
            let members = complete
                .iter()
                .filter(|(name, _)| *name != missing)
                .map(|(name, value)| format!(r#""{name}":{value}"#))
                .collect::<Vec<_>>()
                .join(",");
            let error = serde_json::from_str::<Separators>(&format!("{{{members}}}"))
                .expect_err("every required delimiter must be present");
            assert!(error.to_string().contains(missing), "{missing}: {error}");
        }
    }

    #[test]
    fn strict_rejects_an_unknown_field() {
        let json = r#"{"field":"|","component":"^","repetition":"~","escape":"\\",
            "subcomponent":"&","extra":true}"#;
        let err = serde_json::from_str::<Strict<Separators>>(json).unwrap_err();
        assert!(err.to_string().contains("extra"));
    }

    #[test]
    fn strict_still_treats_a_missing_truncation_key_as_none() {
        let json =
            r#"{"field":"|","component":"^","repetition":"~","escape":"\\","subcomponent":"&"}"#;
        let back = serde_json::from_str::<Strict<Separators>>(json).unwrap();
        assert_eq!(back.0.truncation, None);
    }
}
