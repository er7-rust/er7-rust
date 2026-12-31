//! # serde-er7
//!
//! **[website](https://er7-rust.github.io/serde-er7/)**
//! •
//! **[documentation](https://docs.rs/serde-er7/)**
//! •
//! **[source](https://github.com/er7-rust/er7-rust/tree/main/serde-er7)**
//! •
//! **[crate](https://crates.io/crates/serde-er7)**
//! •
//! **[email](mailto:joel@joelparkerhenderson.com)**
//!
//! Serde support for [`er7`], the pipe-hat encoding that carries HL7® v2
//! messages between healthcare systems.
//!
//! [`er7`] parses, queries, edits, and writes ER7 text, deliberately with
//! no third-party dependencies by default. This crate is the bridge from that value
//! tree to the rest of the Serde ecosystem: wrap a parsed [`er7::Message`]
//! in [`Message`], and it can flow through `serde_json`, `serde_yaml`,
//! `postcard`, or any other Serde data format — for storing a parsed
//! message in a document database, logging it as structured JSON,
//! returning it from a web API, or testing it with `assert_eq!` against a
//! literal.
//!
//! Every impl in this crate is written by hand against the low-level
//! `Serializer`/`Deserializer`/`Visitor` traits, following the pattern
//! [serde's own documentation](https://docs.rs/serde/latest/serde/)
//! walks through for a manual implementation — no `#[derive(Serialize)]`
//! anywhere, because [`er7`]'s tree cannot derive its way to the shapes
//! below (a bare array for a field's repetitions, a bare string for a
//! leaf) without help.
//!
//! # Trademarks
//!
//! HL7®, and FHIR® are the registered trademarks of Health Level Seven
//! International and their use of these trademarks does not constitute an
//! endorsement by HL7.
//!
//! # Example
//!
//! ```
//! # fn main() -> Result<(), Box<dyn std::error::Error>> {
//! use serde_er7::Message;
//!
//! let text = "MSH|^~\\&|LAB|ACME|EHR|CLINIC|20260815120000||ORU^R01|MSG9|P|2.5\r\
//!             PID|1||12345^^^ACME^MR||SMITH^JOHN^Q||19800101|M\r\
//!             OBX|1|NM|2093-3^Cholesterol^LN||187|mg/dL|||||F";
//!
//! let message = Message::parse(text)?;
//!
//! // Out to JSON, and back — this crate never mentions JSON itself; any
//! // Serde format works the same way.
//! let json = serde_json::to_string(&message)?;
//! let back: Message = serde_json::from_str(&json)?;
//!
//! assert_eq!(back.to_er7(), text);
//! # Ok(())
//! # }
//! ```
//!
//! # The shape each level serializes as
//!
//! | Level | Wrapper | Serializes as |
//! |-------|---------|----------------|
//! | Message | [`Message`] | object: `{"separators": ..., "segments": [...]}` |
//! | Segment | [`Segment`] | object: `{"name": "PID", "fields": [...]}` |
//! | Field | [`Field`] | array of repetitions |
//! | Repetition | [`Repetition`] | array of components |
//! | Component | [`Component`] | array of subcomponent strings |
//! | Subcomponent | [`Subcomponent`] | a bare string, `raw` (not [`er7::Subcomponent::value`]-decoded) |
//! | Separators | [`Separators`] | object of six named fields, chars as one-character strings |
//! | Terminator | [`Terminator`] | one of the strings `"Cr"`, `"Lf"`, `"CrLf"` |
//!
//! Every level below [`Message`] is optional to reach for directly — most
//! callers only ever construct a [`Message`] and let its `Serialize` impl
//! walk the rest of the tree. The lower levels are `pub` so a caller who
//! only wants to serialize one segment, or one field, out of a larger
//! message can do that too.
//!
//! Deserializing any of the three object-shaped types above ([`Message`],
//! [`Segment`], [`Separators`]) ignores a key it does not recognize, by
//! default. A caller who wants a typo in a hand-written JSON fixture
//! reported instead deserializes into [`Strict<Message>`](Strict), which
//! rejects an unknown key — at the top level or nested inside a segment or
//! the separators object — rather than ignoring it.
//!
//! # What is deliberately not here
//!
//! This crate adds exactly one thing to [`er7`]: Serde support for its
//! existing value tree. It does not add a dictionary, a validator, or a
//! transport — [`er7`] does not have those either, and a bridge crate is
//! the wrong place to add what the crate it bridges declined to have. See
//! [`er7`]'s own documentation for what "encoding, not dictionary" means in
//! practice.
//!
//! It also does not pick a wire format. `serde_json` appears only as a
//! dev-dependency, to test and demonstrate against — the whole point of
//! building against `serde`'s traits rather than writing an ER7-to-JSON
//! converter directly is that the format is the caller's choice, not this
//! crate's.
//!
//! # Trust boundary when deserializing to ER7
//!
//! [`Separators`] validates its delimiter set on deserialize via
//! [`er7::Separators::validate`]. Beyond that, deserializing constructs
//! [`er7`] tree nodes directly without re-parsing ER7 text or escaping
//! [`er7::Subcomponent::raw`] or [`er7::Segment::name`]. Before rendering a
//! message deserialized from an untrusted source with [`er7::Message::to_er7`],
//! call [`er7::Message::validate`] (reachable directly on [`Message`] via
//! `Deref`) to verify segment names, header consistency (`MSH-1`/`MSH-2`
//! matching `separators`), and that non-header leaves contain no unescaped
//! delimiters or `\r`/`\n` characters (or write text through
//! [`er7::Subcomponent::set`]).
//!
//! # Documentation
//!
//! `spec/index.md` in the repository is this crate's specification —
//! what each wrapper type must serialize as and why, following the same
//! spec-driven process [`er7`] itself uses. A tutorial is in
//! `docs/usage/index.md`, and runnable programs are in `examples/`.
#![forbid(unsafe_code)]
// spec/rust-checked-arithmetic, RCA-ENF-1. Test code is exempt (RCA-EXC-5).
#![cfg_attr(
    not(test),
    deny(
        clippy::arithmetic_side_effects,
        clippy::integer_division,
        clippy::modulo_arithmetic,
        clippy::default_numeric_fallback,
        clippy::as_conversions,
        clippy::cast_lossless,
        clippy::cast_possible_truncation,
        clippy::cast_possible_wrap,
        clippy::cast_precision_loss,
        clippy::cast_sign_loss,
        clippy::checked_conversions,
        clippy::float_arithmetic,
        clippy::float_cmp,
        clippy::lossy_float_literal,
        clippy::unwrap_used,
        clippy::expect_used,
        clippy::panic,
        clippy::indexing_slicing,
        clippy::string_slice,
        clippy::unreachable,
        clippy::todo,
        clippy::unimplemented,
        clippy::allow_attributes,
        clippy::allow_attributes_without_reason
    )
)]
#![deny(missing_docs)]

mod borrow;
mod component;
mod field;
mod message;
mod repetition;
mod segment;
mod separators;
mod strict;
mod subcomponent;
mod terminator;

pub use component::Component;
pub use field::Field;
pub use message::Message;
pub use repetition::Repetition;
pub use segment::Segment;
pub use separators::Separators;
pub use strict::Strict;
pub use subcomponent::Subcomponent;
pub use terminator::Terminator;

// Re-exported so a caller can name `er7::Message`, `er7::Error`, and the
// rest without adding their own dependency on `er7` — the same convenience
// `hl7-2-from-er7-into-xml` and `hl7-2-from-er7-into-json` extend for
// the crates they build on top of.
pub use er7;

/// Cap preallocation from an untrusted `SeqAccess::size_hint()` to 4 KiB,
/// matching Serde's own `Vec` deserializer so a crafted binary length prefix
/// cannot panic or abort with OOM (spec §5.5).
pub(crate) fn cautious_capacity<T>(hint: Option<usize>) -> usize {
    const MAX_PREALLOC_BYTES: usize = 4096;
    let element = std::mem::size_of::<T>().max(1);
    // `element` is at least 1, so there is always a quotient.
    MAX_PREALLOC_BYTES
        .checked_div(element)
        .map_or(0, |most| hint.unwrap_or(0).min(most))
}

/// Zero-allocation map key identifier for struct deserialization (`Message`,
/// `Segment`, `Separators`). Maps known field names to their index in
/// `fields`, avoiding per-key `String` allocations on valid keys and unknown
/// keys in tolerant mode. A key may arrive as a string, bytes, or a field
/// index (spec §2.3).
pub(crate) struct FieldKeySeed {
    pub(crate) fields: &'static [&'static str],
    pub(crate) strict: bool,
}

impl<'de> serde::de::DeserializeSeed<'de> for FieldKeySeed {
    type Value = Option<usize>;

    fn deserialize<D>(self, deserializer: D) -> Result<Option<usize>, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        struct KeyVisitor {
            fields: &'static [&'static str],
            strict: bool,
        }

        impl serde::de::Visitor<'_> for KeyVisitor {
            type Value = Option<usize>;

            fn expecting(&self, formatter: &mut std::fmt::Formatter) -> std::fmt::Result {
                formatter.write_str("a field name or index")
            }

            fn visit_str<E>(self, value: &str) -> Result<Option<usize>, E>
            where
                E: serde::de::Error,
            {
                if let Some(index) = self.fields.iter().position(|&name| name == value) {
                    return Ok(Some(index));
                }
                if self.strict {
                    return Err(serde::de::Error::unknown_field(value, self.fields));
                }
                Ok(None)
            }

            fn visit_bytes<E>(self, value: &[u8]) -> Result<Option<usize>, E>
            where
                E: serde::de::Error,
            {
                let known = self.fields.iter().position(|name| name.as_bytes() == value);
                if known.is_some() || !self.strict {
                    return Ok(known);
                }
                Err(serde::de::Error::unknown_field(
                    &String::from_utf8_lossy(value),
                    self.fields,
                ))
            }

            // Narrower unsigned integers forward here.
            fn visit_u64<E>(self, value: u64) -> Result<Option<usize>, E>
            where
                E: serde::de::Error,
            {
                let known = usize::try_from(value)
                    .ok()
                    .filter(|&index| index < self.fields.len());
                if known.is_some() || !self.strict {
                    return Ok(known);
                }
                Err(serde::de::Error::unknown_field(
                    &value.to_string(),
                    self.fields,
                ))
            }
        }

        deserializer.deserialize_identifier(KeyVisitor {
            fields: self.fields,
            strict: self.strict,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::FieldKeySeed;
    use serde::de::DeserializeSeed;
    use serde::de::value::{BoolDeserializer, BytesDeserializer, Error, U32Deserializer};
    use serde::de::value::{StrDeserializer, U64Deserializer};

    const fn seed(strict: bool) -> FieldKeySeed {
        FieldKeySeed {
            fields: &["name", "fields"],
            strict,
        }
    }

    #[test]
    fn field_key_seed_accepts_names_bytes_and_indices() {
        for strict in [false, true] {
            let name = StrDeserializer::<Error>::new("fields");
            assert_eq!(seed(strict).deserialize(name).unwrap(), Some(1));
            let bytes = BytesDeserializer::<Error>::new(b"fields");
            assert_eq!(seed(strict).deserialize(bytes).unwrap(), Some(1));
            let wide = U64Deserializer::<Error>::new(1);
            assert_eq!(seed(strict).deserialize(wide).unwrap(), Some(1));
            let narrow = U32Deserializer::<Error>::new(0);
            assert_eq!(seed(strict).deserialize(narrow).unwrap(), Some(0));
        }
    }

    #[test]
    fn preallocation_follows_the_hint_up_to_four_kibibytes() {
        // Spec §5.5. A `u32` is 4 bytes, so 1024 of them fill the cap.
        assert_eq!(crate::cautious_capacity::<u32>(None), 0);
        assert_eq!(crate::cautious_capacity::<u32>(Some(3)), 3);
        assert_eq!(crate::cautious_capacity::<u32>(Some(1024)), 1024);
        assert_eq!(crate::cautious_capacity::<u32>(Some(1025)), 1024);
        assert_eq!(crate::cautious_capacity::<u32>(Some(usize::MAX)), 1024);
    }

    #[test]
    fn field_key_seed_ignores_or_rejects_unknown_bytes_and_indices() {
        for index in [2, u64::MAX] {
            let key = U64Deserializer::<Error>::new(index);
            assert_eq!(seed(false).deserialize(key).unwrap(), None);
            let key = U64Deserializer::<Error>::new(index);
            let error = seed(true).deserialize(key).unwrap_err();
            assert!(error.to_string().contains(&index.to_string()), "{error}");
        }
        let key = BytesDeserializer::<Error>::new(b"oops");
        assert_eq!(seed(false).deserialize(key).unwrap(), None);
        let key = BytesDeserializer::<Error>::new(b"oops");
        let error = seed(true).deserialize(key).unwrap_err();
        assert!(
            error.to_string().contains("unknown field `oops`"),
            "{error}"
        );
    }

    #[test]
    fn field_key_seed_reports_expected_shape_on_a_non_key() {
        let error = seed(false)
            .deserialize(BoolDeserializer::<Error>::new(true))
            .unwrap_err();
        assert!(
            error.to_string().contains("a field name or index"),
            "{error}"
        );
    }
}
