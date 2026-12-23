//! The ER7 value tree: message, segment, field, repetition, component,
//! subcomponent.
//!
//! Text is held exactly as it arrived — escape sequences and all — and
//! decoded on demand. That is what lets a message survive a round trip
//! through this crate unchanged, and it keeps the two questions a receiver
//! asks separate: what did the sender write (`raw`), and what does it mean
//! ([`Subcomponent::value`]).
//!
//! Specified by spec §5 (the tree), §8 (queries), and §10 (the MSH
//! accessors). A tutorial is in `docs/usage/index.md`.

use crate::escape::unescape;
use crate::{Error, Path, Separators, ValidationError};
use std::borrow::Cow;

/// The literal text HL7® uses for an explicit null: a value the sender is
/// deliberately clearing, as opposed to one they simply did not send.
///
/// Write a null by assigning this to [`Subcomponent::raw`], and only when
/// `"` is not one of the message's delimiters: when it is, the two quotes
/// would be structure and the null cannot be represented (spec §5.3).
/// [`Subcomponent::set`] never writes a null; it encodes the text `""` as
/// `\X2222\` so that a value stays a value.
pub const NULL: &str = "\"\"";

/// One ER7 message: the delimiters it declared, and its segments in order.
///
/// The first segment is the header (`MSH`, or `FHS`/`BHS` in a batch) and
/// is where [`Message::separators`] came from.
///
/// Every field is `pub`, so a message can be built from literals as well as
/// parsed (spec §5.1). Note that [`Message::separators`] and the first header
/// segment's delimiter fields (`MSH-1` and `MSH-2`) are stored separately: if
/// you change [`Message::separators`], update `MSH-1` and `MSH-2` (and any
/// escaped leaves) to match so the rendered message stays self-consistent.
///
/// Example:
///
/// ```
/// # fn main() -> Result<(), er7_core::Error> {
/// let message = er7_core::parse("MSH|^~\\&|LAB\rPID|1||9|4|SMITH^JOHN")?;
///
/// // By path...
/// assert_eq!(message.query("PID-5.1")?.as_deref(), Some("SMITH"));
/// // ...or by walking the tree.
/// assert_eq!(message.segment("PID").unwrap().fields.len(), 5);
/// // And back out again, unchanged.
/// assert_eq!(message.to_er7(), "MSH|^~\\&|LAB\rPID|1||9|4|SMITH^JOHN");
/// # Ok(())
/// # }
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Message {
    /// The delimiter set this message declared in MSH-1 and MSH-2.
    pub separators: Separators,
    /// Every segment, in the order it appeared.
    pub segments: Vec<Segment>,
}

/// One segment: a three-character name and its fields.
///
/// Fields are stored 1-based-in-spirit: `fields[0]` is field 1. For a
/// header segment, field 1 is the field separator itself and field 2 is the
/// encoding characters, exactly as HL7 numbers them.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Segment {
    /// The segment name, e.g. `PID`. Names beginning with `Z` are local
    /// extensions; this crate treats them like any other.
    pub name: String,
    /// The fields, in order; `fields[n - 1]` is field `n`.
    pub fields: Vec<Field>,
}

/// One field: its repetitions, split on the repetition separator.
///
/// A field that was sent empty (`||`) has no repetitions at all, which is
/// how "not sent" is distinguished from a repetition that is present but
/// blank (R7, spec §4.4.1).
///
/// Example:
///
/// ```
/// # fn main() -> Result<(), er7_core::Error> {
/// let message = er7_core::parse("MSH|^~\\&|LAB\rPID||A~~B")?;
/// let pid = message.segment("PID").unwrap();
///
/// assert_eq!(pid.field(1).unwrap().repetitions.len(), 0);  // `||`
/// assert_eq!(pid.field(2).unwrap().repetitions.len(), 3);  // `A~~B`
/// # Ok(())
/// # }
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Field {
    /// The repetitions, in order.
    pub repetitions: Vec<Repetition>,
}

/// One repetition of a field: its components, split on the component
/// separator.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Repetition {
    /// The components, in order.
    pub components: Vec<Component>,
}

/// One component: its subcomponents, split on the subcomponent separator.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Component {
    /// The subcomponents, in order.
    pub subcomponents: Vec<Subcomponent>,
}

/// One subcomponent: the leaf of the tree, and the only place text lives.
///
/// Text is stored exactly as it arrived and decoded on demand, which is
/// what makes the round-trip guarantee possible (R9, spec §5.2).
///
/// Example:
///
/// ```
/// use er7_core::{Separators, Subcomponent};
///
/// let separators = Separators::default();
/// let mut leaf = Subcomponent::new(r"Smith \T\ Jones");
///
/// assert_eq!(leaf.raw, r"Smith \T\ Jones");        // what the sender wrote
/// assert_eq!(leaf.value(&separators), "Smith & Jones"); // what it means
///
/// leaf.set("O'Brien & Sons", &separators);
/// assert_eq!(leaf.raw, r"O'Brien \T\ Sons");       // encoded on the way in
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Subcomponent {
    /// The text exactly as it appeared in the message, escape sequences
    /// included. Use [`Subcomponent::value`] to read it decoded, and
    /// [`Subcomponent::set`] to write a value that needs encoding.
    pub raw: String,
}

impl Subcomponent {
    /// Wrap already-encoded ER7 text. The text must not contain unescaped
    /// delimiters; [`Subcomponent::set`] handles that for you.
    pub fn new(raw: impl Into<String>) -> Subcomponent {
        Subcomponent { raw: raw.into() }
    }

    /// The decoded text: escape sequences that stand for characters are
    /// resolved, and the explicit null `""` reads as the empty string.
    ///
    /// Because null and empty both read as empty here, ask
    /// [`Subcomponent::is_null`] when the difference matters — for a
    /// database write, it always does (spec §5.3).
    ///
    /// Example:
    ///
    /// ```
    /// use er7_core::{Separators, Subcomponent};
    ///
    /// let separators = Separators::default();
    ///
    /// assert_eq!(Subcomponent::new(r"a\T\b").value(&separators), "a&b");
    /// // A sequence with no plain-text meaning is kept as written.
    /// assert_eq!(Subcomponent::new(r"a\.br\b").value(&separators), r"a\.br\b");
    /// // The explicit null reads as empty; ask `is_null` to tell them apart.
    /// assert_eq!(Subcomponent::new(r#""""#).value(&separators), "");
    /// ```
    #[must_use]
    pub fn value(&self, separators: &Separators) -> Cow<'_, str> {
        if self.is_null() && !separators.is_delimiter('"') {
            return Cow::Borrowed("");
        }
        unescape(&self.raw, separators)
    }

    /// Replace the text with `value`, encoding any delimiters it contains.
    ///
    /// This is the recommended way to write a value. Assigning
    /// [`Subcomponent::raw`] directly is allowed, but then the escaping is
    /// yours to get right: an unescaped `&` would split the component in two
    /// the next time the message was parsed, shifting every value after it
    /// (spec §5.5).
    ///
    /// Example:
    ///
    /// ```
    /// use er7_core::{Separators, Subcomponent};
    ///
    /// let separators = Separators::default();
    /// let mut leaf = Subcomponent::default();
    ///
    /// leaf.set("Smith & Jones", &separators);
    /// assert_eq!(leaf.raw, r"Smith \T\ Jones");
    /// assert_eq!(leaf.value(&separators), "Smith & Jones");
    /// ```
    ///
    /// # This takes text, not ER7
    ///
    /// Everything handed to `set` is data, so every delimiter in it is
    /// encoded — including `~`. Passing a whole field's ER7 through here
    /// therefore *collapses* it: three repetitions arrive as one value
    /// holding two `\R\` sequences. That is `set` doing its job, and the
    /// wrong tool for moving a value that is more than one leaf.
    ///
    /// For the same reason `set` never writes the explicit null: the text
    /// `""` is stored as `\X2222\`, which reads back as two quote
    /// characters rather than "clear this". To write a null, assign
    /// [`NULL`] to `raw` (spec §5.3).
    ///
    /// Copy the structure instead. Every level of the tree is a public
    /// `Vec` and every node is `Clone`, so a repeating field moves as
    /// itself (spec §5.5):
    ///
    /// ```
    /// # fn main() -> Result<(), er7_core::Error> {
    /// use er7_core::Field;
    ///
    /// let source = er7_core::parse("MSH|^~\\&|LAB\rPID|1||A~B~C")?;
    /// let mut target = er7_core::parse("MSH|^~\\&|LAB\rPID|1")?;
    ///
    /// let ids = source.segment("PID").unwrap().field(3).unwrap().clone();
    /// let pid = target.segment_at_mut("PID", 1).unwrap();
    /// if pid.fields.len() < 3 {
    ///     pid.fields.resize(3, Field::default());   // 1-based position 3
    /// }
    /// pid.fields[2] = ids;
    ///
    /// // All three repetitions are still repetitions.
    /// assert_eq!(target.to_er7(), "MSH|^~\\&|LAB\rPID|1||A~B~C");
    /// assert_eq!(target.query("PID-3[2]")?.as_deref(), Some("B"));
    /// # Ok(())
    /// # }
    /// ```
    pub fn set(&mut self, value: &str, separators: &Separators) {
        self.raw = crate::escape::escape(value, separators).into_owned();
    }

    /// True when this is the explicit HL7 null `""`, meaning "the sender is
    /// clearing this value", not "the sender had nothing to say".
    ///
    /// Getting this wrong is a patient-safety bug: treating a null as empty
    /// leaves a withdrawn allergy on the record (spec §5.3, R10).
    ///
    /// # Check the delimiters too
    ///
    /// This compares text only. When a message uses `"` as a delimiter (as
    /// its escape character, say), `""` is not a null there, yet this still
    /// returns `true`. A caller that may see such input must also check
    /// [`Separators::is_delimiter`]:
    ///
    /// ```
    /// # fn main() -> Result<(), er7_core::Error> {
    /// let message = er7_core::parse("MSH|^~\"&|LAB\rPID|\"\"")?;
    /// let field = message.segment("PID").unwrap().field(1).unwrap();
    ///
    /// let null = field.is_null() && !message.separators.is_delimiter('"');
    /// assert!(field.is_null());
    /// assert!(!null);
    /// # Ok(())
    /// # }
    /// ```
    ///
    /// The same applies to [`Component::is_null`], [`Repetition::is_null`],
    /// and [`Field::is_null`].
    ///
    /// Example:
    ///
    /// ```
    /// use er7_core::Subcomponent;
    ///
    /// let null = Subcomponent::new(r#""""#);
    /// assert!(null.is_null());
    /// assert!(!null.is_empty());   // the null is text, so never both
    ///
    /// let empty = Subcomponent::new("");
    /// assert!(empty.is_empty());
    /// assert!(!empty.is_null());
    /// ```
    #[must_use]
    pub fn is_null(&self) -> bool {
        self.raw == NULL
    }

    /// True when no text was sent here at all. The explicit null is text,
    /// so `is_empty` and [`Subcomponent::is_null`] are never both true —
    /// together they separate "nothing to say" from "clear this" (R11).
    ///
    /// See [`Subcomponent::is_null`] for a worked example of both.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.raw.is_empty()
    }
}

impl From<&str> for Subcomponent {
    fn from(raw: &str) -> Subcomponent {
        Subcomponent::new(raw)
    }
}

impl Component {
    /// The 1-based subcomponent `n`, if the message carried one.
    ///
    /// Index `0` returns `None` rather than element 1: HL7 numbering starts
    /// at 1, so a `0` is a caller's off-by-one and must not read as a valid
    /// position (spec §5.4).
    ///
    /// Example:
    ///
    /// ```
    /// # fn main() -> Result<(), er7_core::Error> {
    /// let message = er7_core::parse("MSH|^~\\&|LAB\rPID|1||9^^^ACME&1.2.3&ISO")?;
    /// let assigning = message.segment("PID").unwrap().component(3, 4).unwrap();
    ///
    /// assert_eq!(assigning.subcomponent(1).unwrap().raw, "ACME");
    /// assert_eq!(assigning.subcomponent(2).unwrap().raw, "1.2.3");
    /// assert!(assigning.subcomponent(9).is_none());
    /// assert!(assigning.subcomponent(0).is_none());
    /// # Ok(())
    /// # }
    /// ```
    ///
    /// See also [`Component::subcomponent_mut`] to edit one.
    #[must_use]
    pub fn subcomponent(&self, n: usize) -> Option<&Subcomponent> {
        self.subcomponents.get(n.checked_sub(1)?)
    }

    /// Mutable access to the 1-based subcomponent `n`, for editing it with
    /// [`Subcomponent::set`].
    pub fn subcomponent_mut(&mut self, n: usize) -> Option<&mut Subcomponent> {
        self.subcomponents.get_mut(n.checked_sub(1)?)
    }

    /// True when every subcomponent is empty. See [`Component::is_null`]
    /// for the distinction that matters.
    pub fn is_empty(&self) -> bool {
        self.subcomponents.iter().all(Subcomponent::is_empty)
    }

    /// True when this component is exactly the explicit null `""` — one
    /// subcomponent, and that subcomponent null.
    ///
    /// Text only: see [`Subcomponent::is_null`] for messages that use `"` as
    /// a delimiter.
    ///
    /// Example:
    ///
    /// ```
    /// # fn main() -> Result<(), er7_core::Error> {
    /// let message = er7_core::parse("MSH|^~\\&|LAB\rPID|\"\"^X")?;
    /// let repetition = message.segment("PID").unwrap()
    ///     .field(1).unwrap().repetition(1).unwrap();
    ///
    /// assert!(repetition.component(1).unwrap().is_null());
    /// assert!(!repetition.component(2).unwrap().is_null());
    /// # Ok(())
    /// # }
    /// ```
    #[must_use]
    pub fn is_null(&self) -> bool {
        matches!(self.subcomponents.as_slice(), [only] if only.is_null())
    }
}

impl Repetition {
    /// The 1-based component `n`, if the message carried one.
    ///
    /// Example:
    ///
    /// ```
    /// # fn main() -> Result<(), er7_core::Error> {
    /// let message = er7_core::parse("MSH|^~\\&|LAB\rPID|1||9|4|SMITH^JOHN")?;
    /// let name = message.segment("PID").unwrap()
    ///     .field(5).unwrap().repetition(1).unwrap();
    ///
    /// assert_eq!(name.component(1).unwrap().to_er7(&message.separators), "SMITH");
    /// assert_eq!(name.component(2).unwrap().to_er7(&message.separators), "JOHN");
    /// assert!(name.component(3).is_none());
    /// # Ok(())
    /// # }
    /// ```
    #[must_use]
    pub fn component(&self, n: usize) -> Option<&Component> {
        self.components.get(n.checked_sub(1)?)
    }

    /// Mutable access to the 1-based component `n`.
    pub fn component_mut(&mut self, n: usize) -> Option<&mut Component> {
        self.components.get_mut(n.checked_sub(1)?)
    }

    /// True when every component is empty. See [`Repetition::is_null`] for
    /// the distinction that matters.
    pub fn is_empty(&self) -> bool {
        self.components.iter().all(Component::is_empty)
    }

    /// True when this repetition is exactly the explicit null `""` — one
    /// component, and that component null.
    ///
    /// Text only: see [`Subcomponent::is_null`] for messages that use `"` as
    /// a delimiter.
    #[must_use]
    pub fn is_null(&self) -> bool {
        matches!(self.components.as_slice(), [only] if only.is_null())
    }
}

impl Field {
    /// The 1-based repetition `n`, if the message carried one.
    ///
    /// Example:
    ///
    /// ```
    /// # fn main() -> Result<(), er7_core::Error> {
    /// let message = er7_core::parse("MSH|^~\\&|LAB\rPID|555-1111~555-2222")?;
    /// let phones = message.segment("PID").unwrap().field(1).unwrap();
    ///
    /// assert_eq!(phones.repetitions.len(), 2);
    /// assert_eq!(phones.repetition(2).unwrap().to_er7(&message.separators), "555-2222");
    /// assert!(phones.repetition(3).is_none());
    /// # Ok(())
    /// # }
    /// ```
    #[must_use]
    pub fn repetition(&self, n: usize) -> Option<&Repetition> {
        self.repetitions.get(n.checked_sub(1)?)
    }

    /// Mutable access to the 1-based repetition `n`.
    pub fn repetition_mut(&mut self, n: usize) -> Option<&mut Repetition> {
        self.repetitions.get_mut(n.checked_sub(1)?)
    }

    /// The 1-based component `n` of the first repetition — the common case,
    /// since most fields do not repeat.
    ///
    /// Example:
    ///
    /// ```
    /// # fn main() -> Result<(), er7_core::Error> {
    /// let message = er7_core::parse("MSH|^~\\&|LAB\rPID|SMITH^JOHN")?;
    /// let name = message.segment("PID").unwrap().field(1).unwrap();
    ///
    /// assert_eq!(name.component(1).unwrap().to_er7(&message.separators), "SMITH");
    /// # Ok(())
    /// # }
    /// ```
    #[must_use]
    pub fn component(&self, n: usize) -> Option<&Component> {
        self.repetitions.first()?.component(n)
    }

    /// True when the field was sent with no repetitions, or with only empty
    /// ones. A field holding the explicit null is not empty; see
    /// [`Field::is_null`].
    pub fn is_empty(&self) -> bool {
        self.repetitions.iter().all(Repetition::is_empty)
    }

    /// True when this field is exactly the explicit null `""`, meaning the
    /// sender is clearing the stored value.
    ///
    /// Text only: see [`Subcomponent::is_null`] for messages that use `"` as
    /// a delimiter.
    ///
    /// This is the level the distinction is usually asked at, and getting
    /// it wrong is a patient-safety bug: an absent or empty field means
    /// "leave the stored value alone", while a null means "clear it"
    /// (R10, R11, spec §5.3).
    ///
    /// Example:
    ///
    /// ```
    /// # fn main() -> Result<(), er7_core::Error> {
    /// let message = er7_core::parse("MSH|^~\\&|LAB\rPID|1||\"\"|X")?;
    /// let pid = message.segment("PID").unwrap();
    ///
    /// // Absent: never sent.
    /// assert!(pid.field(9).is_none());
    /// // Empty: sent as `||`, no value.
    /// assert!(pid.field(2).unwrap().is_empty() && !pid.field(2).unwrap().is_null());
    /// // Null: sent as `""`, clear the stored value.
    /// assert!(pid.field(3).unwrap().is_null() && !pid.field(3).unwrap().is_empty());
    /// # Ok(())
    /// # }
    /// ```
    #[must_use]
    pub fn is_null(&self) -> bool {
        matches!(self.repetitions.as_slice(), [only] if only.is_null())
    }
}

impl Segment {
    /// The 1-based field `n`, if the segment carried one.
    ///
    /// For a header segment this follows HL7's own numbering, so
    /// `msh.field(1)` is the field separator and `msh.field(9)` is the
    /// message type (R8, spec §4.4.2).
    ///
    /// Example:
    ///
    /// ```
    /// # fn main() -> Result<(), er7_core::Error> {
    /// let message = er7_core::parse("MSH|^~\\&|LAB|ACME|||||ADT^A08|MSG1|P|2.5")?;
    /// let msh = message.header().unwrap();
    /// let separators = &message.separators;
    ///
    /// assert_eq!(msh.field(1).unwrap().to_er7(separators), "|");      // MSH-1
    /// assert_eq!(msh.field(2).unwrap().to_er7(separators), r"^~\&");  // MSH-2
    /// assert_eq!(msh.field(3).unwrap().to_er7(separators), "LAB");
    /// assert_eq!(msh.field(9).unwrap().to_er7(separators), "ADT^A08");
    /// assert!(msh.field(99).is_none());
    /// # Ok(())
    /// # }
    /// ```
    #[must_use]
    pub fn field(&self, n: usize) -> Option<&Field> {
        self.fields.get(n.checked_sub(1)?)
    }

    /// Mutable access to the 1-based field `n`.
    pub fn field_mut(&mut self, n: usize) -> Option<&mut Field> {
        self.fields.get_mut(n.checked_sub(1)?)
    }

    /// The 1-based component `component` of the 1-based field `field`,
    /// taking the first repetition — the shape most lookups want.
    ///
    /// Example:
    ///
    /// ```
    /// # fn main() -> Result<(), er7_core::Error> {
    /// let message = er7_core::parse("MSH|^~\\&|LAB\rPID|1||9|4|SMITH^JOHN")?;
    /// let pid = message.segment("PID").unwrap();
    ///
    /// assert_eq!(pid.component(5, 2).unwrap().to_text(&message.separators), "JOHN");
    /// # Ok(())
    /// # }
    /// ```
    #[must_use]
    pub fn component(&self, field: usize, component: usize) -> Option<&Component> {
        self.field(field)?.component(component)
    }

    /// The decoded text of `field.component` (first repetition, first
    /// subcomponent), treating an empty result as absent (R26).
    /// Header fields 1 and 2 are read literally (R8).
    ///
    /// The scoped sibling of [`Message::query`]: a query searches the whole
    /// message for the first matching segment, and this is the same lookup
    /// when the segment is already in hand — reading `OBX-2` while iterating
    /// a message's `OBX` segments, for instance, without a path parse or a
    /// second walk from the top for each one.
    ///
    /// Example:
    ///
    /// ```
    /// # fn main() -> Result<(), er7_core::Error> {
    /// let message = er7_core::parse("MSH|^~\\&|LAB\rOBX|1|NM|2093-3^Cholesterol^LN||187")?;
    /// let obx = message.segment("OBX").unwrap();
    /// let separators = &message.separators;
    ///
    /// assert_eq!(obx.first_value(2, 1, separators).as_deref(), Some("NM"));
    /// assert_eq!(obx.first_value(3, 2, separators).as_deref(), Some("Cholesterol"));
    ///
    /// // A field the segment does not carry, and one sent empty, read the same.
    /// assert_eq!(obx.first_value(99, 1, separators), None);
    /// assert_eq!(
    ///     er7_core::parse("MSH|^~\\&|LAB\rOBX|1||||")?
    ///         .segment("OBX")
    ///         .unwrap()
    ///         .first_value(4, 1, &Default::default()),
    ///     None,
    /// );
    /// # Ok(())
    /// # }
    /// ```
    #[must_use]
    pub fn first_value(
        &self,
        field: usize,
        component: usize,
        separators: &Separators,
    ) -> Option<String> {
        let leaf = self.component(field, component)?.subcomponent(1)?;
        let text = if self.is_delimiter_field(field) {
            Cow::Borrowed(leaf.raw.as_str())
        } else {
            leaf.value(separators)
        };
        (!text.is_empty()).then(|| text.into_owned())
    }

    /// True when this segment declares the message's delimiters, i.e. it is
    /// an `MSH` header or one of the `FHS`/`BHS` batch headers. Fields 1
    /// and 2 of such a segment are the delimiters themselves and are never
    /// split or escape-decoded.
    ///
    /// Example:
    ///
    /// ```
    /// # fn main() -> Result<(), er7_core::Error> {
    /// let message = er7_core::parse("MSH|^~\\&|LAB\rPID|1")?;
    /// assert!(message.segment("MSH").unwrap().is_header());
    /// assert!(!message.segment("PID").unwrap().is_header());
    /// # Ok(())
    /// # }
    /// ```
    #[must_use]
    pub fn is_header(&self) -> bool {
        is_header_name(&self.name)
    }

    fn is_delimiter_field(&self, field: usize) -> bool {
        (1..=2).contains(&field) && self.is_header()
    }
}

/// True for the three segment names that declare a delimiter set.
pub(crate) fn is_header_name(name: &str) -> bool {
    matches!(name, "MSH" | "FHS" | "BHS")
}

/// Pick between a node's `to_er7` and its `to_text`, so that a query can be
/// answered either as sent or decoded without writing the descent twice.
fn write<T>(
    node: &T,
    separators: &Separators,
    decode: bool,
    to_er7: fn(&T, &Separators) -> String,
    to_text: fn(&T, &Separators) -> String,
) -> String {
    if decode {
        to_text(node, separators)
    } else {
        to_er7(node, separators)
    }
}

impl Message {
    /// Every segment with this name, in message order.
    ///
    /// Example:
    ///
    /// ```
    /// # fn main() -> Result<(), er7_core::Error> {
    /// let message = er7_core::parse("MSH|^~\\&|LAB\rOBX|1\rOBX|2\rNTE|1")?;
    ///
    /// assert_eq!(message.segments_named("OBX").count(), 2);
    /// assert_eq!(message.segments_named("ZZZ").count(), 0);
    /// # Ok(())
    /// # }
    /// ```
    pub fn segments_named<'a>(&'a self, name: &'a str) -> impl Iterator<Item = &'a Segment> {
        self.segments.iter().filter(move |s| s.name == name)
    }

    /// The first segment with this name.
    ///
    /// Example:
    ///
    /// ```
    /// # fn main() -> Result<(), er7_core::Error> {
    /// let message = er7_core::parse("MSH|^~\\&|LAB\rPID|1\rOBX|1\rOBX|2")?;
    ///
    /// assert_eq!(message.segment("OBX").unwrap().field(1).unwrap()
    ///            .to_er7(&message.separators), "1");
    /// assert!(message.segment("ZZZ").is_none());
    /// # Ok(())
    /// # }
    /// ```
    #[must_use]
    pub fn segment(&self, name: &str) -> Option<&Segment> {
        self.segments.iter().find(|s| s.name == name)
    }

    /// The 1-based `occurrence`th segment with this name, e.g. the second
    /// `OBX` of a result.
    ///
    /// Example:
    ///
    /// ```
    /// # fn main() -> Result<(), er7_core::Error> {
    /// let message = er7_core::parse("MSH|^~\\&|LAB\rOBX|1\rOBX|2")?;
    ///
    /// let second = message.segment_at("OBX", 2).unwrap();
    /// assert_eq!(second.field(1).unwrap().to_er7(&message.separators), "2");
    /// assert!(message.segment_at("OBX", 3).is_none());
    /// # Ok(())
    /// # }
    /// ```
    #[must_use]
    pub fn segment_at(&self, name: &str, occurrence: usize) -> Option<&Segment> {
        self.segments
            .iter()
            .filter(|s| s.name == name)
            .nth(occurrence.checked_sub(1)?)
    }

    /// Mutable access to the 1-based `occurrence`th segment with this name.
    pub fn segment_at_mut(&mut self, name: &str, occurrence: usize) -> Option<&mut Segment> {
        self.segments
            .iter_mut()
            .filter(|s| s.name == name)
            .nth(occurrence.checked_sub(1)?)
    }

    /// The first segment, which in a parsed message is the header that
    /// declared the delimiters. `None` only when there are no segments.
    ///
    /// This does **not** check that the segment is a header: a message from
    /// [`crate::parse_with`], or one built by hand, may start with `PID`, and
    /// that segment is returned. Where it matters, filter with
    /// [`Segment::is_header`].
    ///
    /// Example:
    ///
    /// ```
    /// # fn main() -> Result<(), er7_core::Error> {
    /// let message = er7_core::parse("MSH|^~\\&|LAB\rPID|1")?;
    /// assert_eq!(message.header().unwrap().name, "MSH");
    ///
    /// // A batch envelope header works the same way.
    /// let batch = er7_core::parse("BHS|^~\\&|SENDER")?;
    /// assert_eq!(batch.header().unwrap().name, "BHS");
    ///
    /// // A fragment has a first segment, but no header.
    /// let fragment = er7_core::parse_with("PID|1", er7_core::Separators::default());
    /// assert_eq!(fragment.header().unwrap().name, "PID");
    /// assert!(fragment.header().filter(|s| s.is_header()).is_none());
    /// # Ok(())
    /// # }
    /// ```
    #[must_use]
    pub fn header(&self) -> Option<&Segment> {
        self.segments.first()
    }

    /// The decoded text at `path`, or `None` if the message has nothing
    /// there.
    ///
    /// A path that names a level above a subcomponent returns that whole
    /// subtree written back as ER7, with only the leaf text decoded — so
    /// `PID-5` on `SMITH^JOHN` gives `SMITH^JOHN` and `PID-5.1` gives
    /// `SMITH`. Where the path leaves an occurrence open, the first is
    /// taken; use [`Message::query_all`] to get them all.
    ///
    /// A position the message does not carry gives `None` rather than an
    /// error or an empty string (R20, spec §8.2). The `Err` case is only a
    /// malformed path.
    ///
    /// Example:
    ///
    /// ```
    /// # fn main() -> Result<(), er7_core::Error> {
    /// let message = er7_core::parse("MSH|^~\\&|LAB\rPID|1||9|4|SMITH^JOHN")?;
    ///
    /// assert_eq!(message.query("PID-5")?.as_deref(), Some("SMITH^JOHN"));
    /// assert_eq!(message.query("PID-5.2")?.as_deref(), Some("JOHN"));
    /// assert_eq!(message.query("PID-99")?, None);
    /// assert_eq!(message.query("ZZZ-1")?, None);
    /// assert!(message.query("PID-0").is_err());
    /// # Ok(())
    /// # }
    /// ```
    /// # Errors
    ///
    /// [`Error::BadPath`] only — and only for a malformed path. A position
    /// the message does not carry is `Ok(None)`, never an error (R20).
    pub fn query(&self, path: &str) -> Result<Option<String>, Error> {
        // `stop_after_first`, rather than taking the head of
        // `query_path`: a path that matches every `OBX` of a result
        // otherwise builds one string per segment and drops all but one,
        // which made this call cost grow with the length of the message it
        // was reading a single value out of.
        Ok(self
            .query_path_mode(&Path::parse(path)?, true, true)
            .into_iter()
            .next())
    }

    /// Every value matching `path`, in message order: one per matching
    /// segment, and one per repetition where the path does not pin one
    /// down. Repeated `OBX-5` across a result is the motivating case.
    ///
    /// Example:
    ///
    /// ```
    /// # fn main() -> Result<(), er7_core::Error> {
    /// let message = er7_core::parse(
    ///     "MSH|^~\\&|LAB\r\
    ///      PID|555-1111~555-2222\r\
    ///      OBX|1|NM|2093-3^Cholesterol^LN||187\r\
    ///      OBX|2|NM|2571-8^Triglycerides^LN||102\r\
    ///      OBX|3|ST|X^Note^L",
    /// )?;
    ///
    /// // One value per matching segment.
    /// assert_eq!(message.query_all("OBX-3.2")?, ["Cholesterol", "Triglycerides", "Note"]);
    /// // The third OBX carried no fifth field, so it contributes nothing.
    /// assert_eq!(message.query_all("OBX-5")?, ["187", "102"]);
    /// // Stopping at the field keeps the repetition separator...
    /// assert_eq!(message.query_all("PID-1")?, ["555-1111~555-2222"]);
    /// // ...going deeper splits it.
    /// assert_eq!(message.query_all("PID-1.1")?, ["555-1111", "555-2222"]);
    /// # Ok(())
    /// # }
    /// ```
    /// # Errors
    ///
    /// [`Error::BadPath`] only; see [`Message::query`]. A path that matches
    /// nothing gives an empty `Vec`.
    pub fn query_all(&self, path: &str) -> Result<Vec<String>, Error> {
        Ok(self.query_path(&Path::parse(path)?))
    }

    /// [`Message::query_all`] against an already-parsed [`Path`], which
    /// saves re-parsing when the same path is applied to many messages.
    ///
    /// Example:
    ///
    /// ```
    /// # fn main() -> Result<(), er7_core::Error> {
    /// let path: er7_core::Path = "PID-5.1".parse()?;
    /// let messages = [
    ///     er7_core::parse("MSH|^~\\&|LAB\rPID|1||9|4|SMITH^JOHN")?,
    ///     er7_core::parse("MSH|^~\\&|LAB\rPID|1||9|4|JONES^MARY")?,
    /// ];
    ///
    /// let names: Vec<String> = messages
    ///     .iter()
    ///     .flat_map(|message| message.query_path(&path))
    ///     .collect();
    /// assert_eq!(names, ["SMITH", "JONES"]);
    /// # Ok(())
    /// # }
    /// ```
    #[must_use]
    pub fn query_path(&self, path: &Path) -> Vec<String> {
        self.query_path_mode(path, true, false)
    }

    /// [`Message::query_path`] without decoding: every value comes back
    /// exactly as the sender wrote it, escape sequences included.
    ///
    /// Use this when you are going to put the text back into a message
    /// rather than read it, or when you need to tell an explicit null from
    /// an empty value without reaching for the node (spec §8.2.1).
    ///
    /// Example:
    ///
    /// ```
    /// # fn main() -> Result<(), er7_core::Error> {
    /// let message = er7_core::parse("MSH|^~\\&|LAB\rPID|Smith \\T\\ Jones|\"\"|")?;
    ///
    /// let name: er7_core::Path = "PID-1".parse()?;
    /// assert_eq!(message.query_path(&name), ["Smith & Jones"]);
    /// assert_eq!(message.query_path_raw(&name), [r"Smith \T\ Jones"]);
    ///
    /// // Decoded, a null and an empty field look the same; raw, they do not.
    /// let null: er7_core::Path = "PID-2".parse()?;
    /// let empty: er7_core::Path = "PID-3".parse()?;
    /// assert_eq!(message.query_path(&null), message.query_path(&empty));
    /// assert_eq!(message.query_path_raw(&null), [r#""""#]);
    /// assert_eq!(message.query_path_raw(&empty), [""]);
    /// # Ok(())
    /// # }
    /// ```
    #[must_use]
    pub fn query_path_raw(&self, path: &Path) -> Vec<String> {
        self.query_path_mode(path, false, false)
    }

    /// The shared walk behind [`Message::query`], [`Message::query_path`]
    /// and [`Message::query_path_raw`]. `decode` chooses text or raw;
    /// `stop_after_first` returns as soon as one value has been collected,
    /// which is all [`Message::query`] ever looks at.
    fn query_path_mode(&self, path: &Path, decode: bool, stop_after_first: bool) -> Vec<String> {
        let mut out = Vec::new();
        match path.segment_occurrence {
            Some(occurrence) => {
                if let Some(segment) = self.segment_at(&path.segment, occurrence) {
                    self.push_from_segment(&mut out, segment, path, decode, stop_after_first);
                }
            }
            None => {
                // The check sits after the body rather than before it, so a
                // path that has what it came for stops without walking the
                // rest of the message looking for segments it will not use.
                for segment in self.segments_named(&path.segment) {
                    self.push_from_segment(&mut out, segment, path, decode, stop_after_first);
                    if stop_after_first && !out.is_empty() {
                        break;
                    }
                }
            }
        }
        out
    }

    /// Check the structural invariants that [`Message::to_er7`] relies on to
    /// emit well-formed, round-trippable ER7 (spec §5.6).
    ///
    /// Useful after editing public tree fields directly or deserializing an
    /// untrusted message tree (for example through `serde-er7`).
    ///
    /// A message from [`crate::parse()`] passes, with one exception: a line
    /// that starts with the field separator, such as `|X`, parses into a
    /// segment with an empty name. It is written back unchanged, but this
    /// check rejects it.
    ///
    /// Checks:
    /// - [`Separators::validate`] succeeds.
    /// - The message has at least one segment, and the first segment is a
    ///   header (`MSH`, `FHS`, or `BHS`).
    /// - The header's field 1 matches `separators.field`, and field 2 (when
    ///   present and non-empty) is a prefix of `separators.encoding_characters()`.
    /// - Reading the delimiters back from the rendered header segment gives
    ///   exactly `separators`, so a short MSH-2 is accepted only when every
    ///   omitted character is the default.
    /// - Every segment name is non-empty and holds no `\r`, `\n`, or field
    ///   separator; any non-first header segment with fields keeps
    ///   `separators.field` in field 1.
    /// - No non-delimiter [`Subcomponent::raw`] holds `\r`, `\n`, or an
    ///   unescaped structural delimiter (`field`, `component`, `repetition`,
    ///   or `subcomponent`).
    ///
    /// # Errors
    ///
    /// Returns [`ValidationError`] describing the first structural violation
    /// found.
    pub fn validate(&self) -> Result<(), ValidationError> {
        self.separators
            .validate()
            .map_err(|e| ValidationError::new(e.to_string()))?;

        let Some(first) = self.segments.first() else {
            return Err(ValidationError::new("message has no segments"));
        };
        if !first.is_header() {
            return Err(ValidationError::new(format!(
                "first segment is {:?}, not MSH, FHS, or BHS",
                first.name
            )));
        }

        let mut field_buf = [0u8; 4];
        let field_sep = self.separators.field.encode_utf8(&mut field_buf);
        let Some(first_field) = first.fields.first() else {
            return Err(ValidationError::new(
                "header segment is missing field 1 (the field separator)",
            ));
        };
        if single_raw(first_field) != Some(field_sep) {
            return Err(ValidationError::new(
                "header field 1 does not match message.separators.field",
            ));
        }
        if let Some(second_field) = first.fields.get(1)
            && !second_field.is_empty()
        {
            let expected = self.separators.encoding_characters();
            if !single_raw(second_field).is_some_and(|raw| expected.starts_with(raw)) {
                return Err(ValidationError::new(
                    "header field 2 does not match message.separators encoding characters",
                ));
            }
        }
        // A prefix is not enough: omitted characters are read back as the
        // defaults, which may not be what `separators` holds (spec §5.6).
        if Separators::from_header(&first.to_er7(&self.separators)).ok() != Some(self.separators) {
            return Err(ValidationError::new(
                "the header would reparse with delimiters other than message.separators",
            ));
        }

        for (seg_index, segment) in self.segments.iter().enumerate() {
            check_not_blank(segment, seg_index, &self.separators)?;
            if segment.name.is_empty()
                || segment
                    .name
                    .chars()
                    .any(|c| c == '\r' || c == '\n' || c == self.separators.field)
            {
                return Err(ValidationError::new(format!(
                    "segment {} has an invalid name {:?}",
                    seg_index + 1,
                    segment.name
                )));
            }
            // Checked above for the first segment, so this finds later ones.
            if segment.is_header()
                && let Some(field) = segment.fields.first()
                && single_raw(field) != Some(field_sep)
            {
                return Err(ValidationError::new(format!(
                    "header segment {} field 1 does not match message.separators.field",
                    seg_index + 1
                )));
            }
            for (field_index, field) in segment.fields.iter().enumerate() {
                // Fields 1 and 2 of the first header, and field 1 of a
                // later one, were checked above.
                let checked = (seg_index == 0 && field_index < 2)
                    || (segment.is_header() && field_index == 0);
                if checked {
                    continue;
                }
                if segment.is_header() && field_index == 1 {
                    check_later_header_encoding(field, seg_index, &self.separators)?;
                    continue;
                }
                for repetition in &field.repetitions {
                    for component in &repetition.components {
                        for subcomponent in &component.subcomponents {
                            if let Some(bad) = subcomponent.raw.chars().find(|&c| {
                                c == '\r'
                                    || c == '\n'
                                    || c == self.separators.field
                                    || c == self.separators.component
                                    || c == self.separators.repetition
                                    || c == self.separators.subcomponent
                            }) {
                                return Err(ValidationError::new(format!(
                                    "subcomponent at {}-{} contains unescaped structural character {:?}",
                                    segment.name,
                                    field_index + 1,
                                    bad
                                )));
                            }
                        }
                    }
                }
            }
        }
        Ok(())
    }
}

/// Refuse a segment whose line `parse` would drop as blank (spec §4.1).
fn check_not_blank(
    segment: &Segment,
    seg_index: usize,
    separators: &Separators,
) -> Result<(), ValidationError> {
    // An empty name is reported as an invalid name instead. The name starts
    // the line, so only a blank name can start a blank line; testing it first
    // avoids writing out every other segment.
    let blank_name = !segment.name.is_empty() && segment.name.trim().is_empty();
    if blank_name && segment.to_er7(separators).trim().is_empty() {
        return Err(ValidationError::new(format!(
            "segment {} would be dropped as a blank line",
            seg_index + 1
        )));
    }
    Ok(())
}

/// Field 2 of a later header is kept whole by `parse`, so it may hold
/// delimiters but must be absent or one string on one line.
fn check_later_header_encoding(
    field: &Field,
    seg_index: usize,
    separators: &Separators,
) -> Result<(), ValidationError> {
    let breaks = |c| c == '\r' || c == '\n' || c == separators.field;
    if !field.repetitions.is_empty() && single_raw(field).is_none_or(|raw| raw.contains(breaks)) {
        return Err(ValidationError::new(format!(
            "header segment {} field 2 is not one literal value",
            seg_index + 1
        )));
    }
    Ok(())
}

/// If `field` holds exactly one repetition, one component, and one
/// subcomponent, return that subcomponent's raw text.
fn single_raw(field: &Field) -> Option<&str> {
    let [repetition] = field.repetitions.as_slice() else {
        return None;
    };
    let [component] = repetition.components.as_slice() else {
        return None;
    };
    let [subcomponent] = component.subcomponents.as_slice() else {
        return None;
    };
    Some(&subcomponent.raw)
}

impl Message {
    /// Descend from one matching segment into the field, repetition,
    /// component and subcomponent the path asks for, appending whatever it
    /// lands on.
    fn push_from_segment(
        &self,
        out: &mut Vec<String>,
        segment: &Segment,
        path: &Path,
        decode: bool,
        stop_after_first: bool,
    ) {
        let separators = &self.separators;
        let Some(number) = path.field else {
            out.push(write(
                segment,
                separators,
                decode,
                Segment::to_er7,
                Segment::to_text,
            ));
            return;
        };
        let Some(field) = segment.field(number) else {
            return;
        };
        // Header delimiters are literal at every depth (R8). Resolve the
        // requested position just as in any other field (R20).
        let decode = decode && !segment.is_delimiter_field(number);
        if path.repetition.is_none() && path.component.is_none() {
            out.push(write(
                field,
                separators,
                decode,
                Field::to_er7,
                Field::to_text,
            ));
            return;
        }
        match path.repetition {
            Some(n) => {
                if let Some(repetition) = field.repetition(n) {
                    self.push_below_repetition(out, repetition, path, decode);
                }
            }
            None => {
                for repetition in &field.repetitions {
                    self.push_below_repetition(out, repetition, path, decode);
                    if stop_after_first && !out.is_empty() {
                        break;
                    }
                }
            }
        }
    }

    /// Descend from a repetition into the component and subcomponent the
    /// path asks for, appending whatever it lands on.
    fn push_below_repetition(
        &self,
        out: &mut Vec<String>,
        repetition: &Repetition,
        path: &Path,
        decode: bool,
    ) {
        let separators = &self.separators;
        let Some(number) = path.component else {
            out.push(write(
                repetition,
                separators,
                decode,
                Repetition::to_er7,
                Repetition::to_text,
            ));
            return;
        };
        let Some(component) = repetition.component(number) else {
            return;
        };
        let Some(number) = path.subcomponent else {
            out.push(write(
                component,
                separators,
                decode,
                Component::to_er7,
                Component::to_text,
            ));
            return;
        };
        if let Some(subcomponent) = component.subcomponent(number) {
            out.push(if decode {
                subcomponent.value(separators).into_owned()
            } else {
                subcomponent.raw.clone()
            });
        }
    }

    /// MSH-9.1, the message code, e.g. `ADT`.
    ///
    /// This and the four accessors below are the only HL7 semantics this
    /// crate knows, and they are the documented exception to R24. They earn
    /// their place on two grounds that both have to hold: every tool that
    /// touches a message needs them to route or log it, and these positions
    /// have not moved in any v2 release, so reading them requires no
    /// version knowledge (spec §10.2).
    ///
    /// Each returns `None` when the position is absent *or* empty, because
    /// for these five "sent blank" and "not sent" mean the same thing to a
    /// caller (R22).
    ///
    /// Example:
    ///
    /// ```
    /// # fn main() -> Result<(), er7_core::Error> {
    /// let message = er7_core::parse(
    ///     "MSH|^~\\&|LAB|ACME|EHR|CLINIC|20260815120000||ADT^A08^ADT_A01|MSG9|P|2.5",
    /// )?;
    ///
    /// assert_eq!(message.message_code().as_deref(), Some("ADT"));
    /// assert_eq!(message.trigger_event().as_deref(), Some("A08"));
    /// assert_eq!(message.message_structure().as_deref(), Some("ADT_A01"));
    /// assert_eq!(message.control_id().as_deref(), Some("MSG9"));
    /// assert_eq!(message.version().as_deref(), Some("2.5"));
    ///
    /// // Absent or empty both read as None.
    /// let sparse = er7_core::parse("MSH|^~\\&|LAB")?;
    /// assert_eq!(sparse.message_code(), None);
    /// assert_eq!(sparse.control_id(), None);
    /// # Ok(())
    /// # }
    /// ```
    #[must_use]
    pub fn message_code(&self) -> Option<String> {
        self.msh_component(9, 1)
    }

    /// MSH-9.2, the trigger event, e.g. `A08` — what happened that caused
    /// the message. See [`Message::message_code`] for an example.
    #[must_use]
    pub fn trigger_event(&self) -> Option<String> {
        self.msh_component(9, 2)
    }

    /// MSH-9.3, the message structure, e.g. `ADT_A01` — which segments the
    /// message may hold.
    ///
    /// Older senders often omit it, in which case the structure has to be
    /// derived from the code and trigger event. This crate deliberately
    /// does not do that: the mapping differs between HL7 versions, and a
    /// wrong answer routes a message to the wrong handler (spec §10.3).
    /// Derive it in the dictionary layer that knows the version.
    ///
    /// See [`Message::message_code`] for an example.
    #[must_use]
    pub fn message_structure(&self) -> Option<String> {
        self.msh_component(9, 3)
    }

    /// MSH-10, the message control ID: the sender's unique identifier for
    /// this message, and what an acknowledgement quotes back in MSA-2.
    ///
    /// See [`Message::message_code`] for an example.
    #[must_use]
    pub fn control_id(&self) -> Option<String> {
        let field = self.segment("MSH")?.field(10)?;
        if field.is_empty() {
            return None;
        }
        let text = field.to_text(&self.separators);
        (!text.is_empty()).then_some(text)
    }

    /// MSH-12.1, the HL7 version ID, e.g. `2.5`.
    ///
    /// This reads the first component rather than the whole field, because
    /// a v2.5.1-and-later sender may write `2.5.1^AUS^2.5.1` and only the
    /// first component is the version ID (spec §10.1).
    ///
    /// See [`Message::message_code`] for an example.
    #[must_use]
    pub fn version(&self) -> Option<String> {
        self.msh_component(12, 1)
    }

    /// Read one component from the first `MSH` segment without scanning
    /// later segments, treating empty delimiters and explicit nulls as absent.
    fn msh_component(&self, field: usize, component: usize) -> Option<String> {
        let node = self.segment("MSH")?.component(field, component)?;
        if node.is_empty() {
            return None;
        }
        let text = node.to_text(&self.separators);
        (!text.is_empty()).then_some(text)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::parse;

    const ADT: &str = "MSH|^~\\&|LAB|ACME|EHR|CLINIC|20260815120000||ADT^A08^ADT_A01|MSG9|P|2.5\r\
                       PID|1||12345^^^ACME&1.2.3&ISO^MR||SMITH^JOHN^Q||19800101|M|||||\
                       555-1111~555-2222\r\
                       OBX|1|NM|2093-3^Cholesterol^LN||187|mg/dL\r\
                       OBX|2|ST|X^Note^L||\"\"";

    fn message() -> Message {
        parse(ADT).unwrap()
    }

    #[test]
    fn query_looks_past_a_position_that_lacks_the_value() {
        // `query` stops early once it has a value, but only once it has
        // one. A first segment or repetition without the asked-for position
        // must not end the search (found by cargo-mutants, 2026-11-26).
        let message = crate::parse(
            "MSH|^~\\&|LAB\rOBX|1|NM\rOBX|2|NM|X||187\rPID|1||||||||||||555-1111~555-2222^HOME",
        )
        .unwrap();
        assert_eq!(message.query("OBX-5").unwrap().as_deref(), Some("187"));
        assert_eq!(message.query("PID-13.2").unwrap().as_deref(), Some("HOME"));
    }

    #[test]
    fn index_zero_and_bad_paths_find_nothing() {
        let mut message = message();
        assert!(message.segment_at("OBX", 0).is_none());
        assert!(message.segment_at_mut("OBX", 0).is_none());
        let separators = message.separators;
        let pid = message.segment_at_mut("PID", 1).unwrap();
        assert!(pid.first_value(5, 0, &separators).is_none());
        assert!(pid.field(0).is_none());
        assert!(pid.field_mut(0).is_none());
        let field = pid.field_mut(5).unwrap();
        assert!(field.repetition(0).is_none());
        assert!(field.repetition_mut(0).is_none());
        let rep = field.repetition_mut(1).unwrap();
        assert!(rep.component(0).is_none());
        assert!(rep.component_mut(0).is_none());
        let comp = rep.component_mut(1).unwrap();
        assert!(comp.subcomponent(0).is_none());
        assert!(comp.subcomponent_mut(0).is_none());
        assert!(message.query("not a path").is_err());
        assert!(message.query_all("not a path").is_err());
    }

    #[test]
    fn reads_the_msh_conveniences() {
        let message = message();
        assert_eq!(message.message_code().as_deref(), Some("ADT"));
        assert_eq!(message.trigger_event().as_deref(), Some("A08"));
        assert_eq!(message.message_structure().as_deref(), Some("ADT_A01"));
        assert_eq!(message.control_id().as_deref(), Some("MSG9"));
        assert_eq!(message.version().as_deref(), Some("2.5"));
    }

    #[test]
    fn queries_each_depth() {
        let message = message();
        assert_eq!(
            message.query("PID-5").unwrap().as_deref(),
            Some("SMITH^JOHN^Q")
        );
        assert_eq!(message.query("PID-5.1").unwrap().as_deref(), Some("SMITH"));
        assert_eq!(
            message.query("PID-3.4.2").unwrap().as_deref(),
            Some("1.2.3")
        );
        assert_eq!(message.query("PID-99").unwrap(), None);
        assert_eq!(message.query("ZZZ-1").unwrap(), None);
    }

    #[test]
    fn queries_repetitions_and_occurrences() {
        let message = message();
        assert_eq!(
            message.query_all("PID-13").unwrap(),
            vec!["555-1111~555-2222"]
        );
        assert_eq!(message.query_all("PID-13[2].1").unwrap(), vec!["555-2222"]);
        assert_eq!(message.query_all("OBX-5").unwrap(), vec!["187", ""]);
        assert_eq!(
            message.query_all("OBX[1]-3.2").unwrap(),
            vec!["Cholesterol"]
        );
    }

    #[test]
    fn queries_header_delimiters_literally() {
        let message = message();
        assert_eq!(message.query("MSH-1").unwrap().as_deref(), Some("|"));
        assert_eq!(message.query("MSH-2").unwrap().as_deref(), Some("^~\\&"));
    }

    #[test]
    fn header_queries_respect_every_position() {
        for header in ["MSH", "FHS", "BHS"] {
            let message = parse(&format!("{header}#*!?@#LAB")).unwrap();
            for (suffix, expected) in [
                ("1[1].1.1", Some("#")),
                ("2[1].1.1", Some("*!?@")),
                ("1[2]", None),
                ("2[2]", None),
                ("1.2", None),
                ("2.1.2", None),
            ] {
                let path = format!("{header}-{suffix}");
                let parsed = Path::parse(&path).unwrap();
                assert_eq!(message.query(&path).unwrap().as_deref(), expected, "{path}");
                assert_eq!(message.query_path(&parsed), expected.as_slice(), "{path}");
                assert_eq!(
                    message.query_path_raw(&parsed),
                    expected.as_slice(),
                    "{path}"
                );
            }
        }
    }

    #[test]
    fn header_leaves_remain_literal_even_when_they_resemble_escapes() {
        // A later header is carried as sent (R6). The same text in an
        // ordinary field still decodes according to the first header.
        let message = parse("MSH|^~\\&|LAB\rBHS|\\F\\|\\F\\").unwrap();
        let header = message.segment("BHS").unwrap();
        for (field, expected) in [(2, r"\F\"), (3, "|")] {
            let path = format!("BHS-{field}[1].1.1");
            assert_eq!(message.query(&path).unwrap().as_deref(), Some(expected));
            assert_eq!(
                header.first_value(field, 1, &message.separators).as_deref(),
                Some(expected)
            );
        }
    }

    #[test]
    fn distinguishes_absent_empty_and_null() {
        let message = message();
        let pid = message.segment("PID").unwrap();
        // Field 2 was sent as `||`: present in the message, but with no value.
        assert!(pid.field(2).unwrap().is_empty());
        assert!(!pid.field(2).unwrap().is_null());
        // Field 99 was never sent at all.
        assert!(pid.field(99).is_none());
        // OBX-5 of the second OBX is the explicit null: text was sent, and
        // it says "clear this", so it is null rather than empty.
        let obx = message.segment_at("OBX", 2).unwrap();
        assert!(obx.field(5).unwrap().is_null());
        assert!(!obx.field(5).unwrap().is_empty());
    }

    #[test]
    fn a_missing_position_yields_no_value() {
        // R20: a position the message does not have contributes nothing —
        // not an error, and not an empty string. So the count of results
        // reflects the positions that were actually carried.
        let message = message();
        assert_eq!(message.query("PID-99").unwrap(), None);
        assert_eq!(message.query("PID-5.9").unwrap(), None);
        assert_eq!(message.query("PID-5.1.9").unwrap(), None);
        assert_eq!(message.query("ZZZ-1").unwrap(), None);
        assert_eq!(message.query("OBX[9]-1").unwrap(), None);
        assert_eq!(
            message.query_all("PID-99").unwrap(),
            [] as [std::string::String; 0]
        );
        // Two OBX segments, but only one carried a sixth field.
        assert_eq!(message.segments_named("OBX").count(), 2);
        assert_eq!(message.query_all("OBX-6").unwrap(), vec!["mg/dL"]);
    }

    #[test]
    fn msh_conveniences_are_none_when_absent() {
        // R22: absent and empty both read as None, because for these five
        // fields "sent blank" and "not sent" mean the same to a caller.
        let absent = parse("MSH|^~\\&|LAB").unwrap();
        assert_eq!(absent.message_code(), None);
        assert_eq!(absent.trigger_event(), None);
        assert_eq!(absent.message_structure(), None);
        assert_eq!(absent.control_id(), None);
        assert_eq!(absent.version(), None);

        // Present but empty reads the same way.
        let empty = parse("MSH|^~\\&|LAB|||||||||").unwrap();
        assert_eq!(empty.message_code(), None);
        assert_eq!(empty.control_id(), None);

        // A trigger event without a structure gives two of three, which is
        // the common shape from a pre-2.3.1 sender.
        let partial = parse("MSH|^~\\&|LAB||||||ADT^A08|MSG1|P|2.3").unwrap();
        assert_eq!(partial.message_code().as_deref(), Some("ADT"));
        assert_eq!(partial.trigger_event().as_deref(), Some("A08"));
        assert_eq!(partial.message_structure(), None);
        assert_eq!(partial.version().as_deref(), Some("2.3"));

        // A versioned MSH-12 reports only its first component.
        let versioned = parse("MSH|^~\\&|LAB|||||||||2.5.1^AUS^2.5.1").unwrap();
        assert_eq!(versioned.version().as_deref(), Some("2.5.1"));
    }

    #[test]
    fn first_value_reads_a_leaf_scoped_to_one_segment() {
        // R26: the same lookup Message::query does, but on a segment
        // already in hand, decoded, with empty and null both absent.
        let message = message();
        let separators = &message.separators;
        let results = message.segment("OBX").unwrap();
        let comment = message.segments_named("OBX").nth(1).unwrap();

        assert_eq!(results.first_value(2, 1, separators).as_deref(), Some("NM"));
        assert_eq!(
            results.first_value(3, 2, separators).as_deref(),
            Some("Cholesterol")
        );
        // OBX-4 was sent empty, and OBX-99 was not sent at all: both absent.
        assert_eq!(results.first_value(4, 1, separators), None);
        assert_eq!(results.first_value(99, 1, separators), None);
        // The second OBX's fifth field is the explicit null, which decodes
        // to empty and so reads as absent here too.
        assert_eq!(comment.first_value(5, 1, separators), None);

        // Decodes, rather than reading raw text.
        let escaped = parse("MSH|^~\\&|LAB\rOBX|1|ST|X^Note^L||Smith \\T\\ Jones").unwrap();
        let obx = escaped.segment("OBX").unwrap();
        assert_eq!(
            obx.first_value(5, 1, &escaped.separators).as_deref(),
            Some("Smith & Jones")
        );
    }

    #[test]
    fn sets_a_value_with_encoding() {
        let separators = Separators::default();
        let mut subcomponent = Subcomponent::default();
        subcomponent.set("Smith & Jones", &separators);
        assert_eq!(subcomponent.raw, r"Smith \T\ Jones");
        assert_eq!(subcomponent.value(&separators), "Smith & Jones");
    }

    #[test]
    fn str_converts_to_a_subcomponent() {
        let subcomponent = Subcomponent::from("VALUE");
        assert_eq!(subcomponent.raw, "VALUE");
    }

    #[test]
    fn raw_paths_cover_every_tree_depth() {
        let message = message();
        let segment: Path = "PID".parse().unwrap();
        assert_eq!(
            message.query_path_raw(&segment),
            [message.segment("PID").unwrap().to_er7(&message.separators)]
        );

        let repetition: Path = "PID-5[1]".parse().unwrap();
        assert_eq!(message.query_path_raw(&repetition), ["SMITH^JOHN^Q"]);
        let absent_repetition: Path = "PID-5[9]".parse().unwrap();
        assert_eq!(
            message.query_path_raw(&absent_repetition),
            Vec::<String>::new()
        );

        let subcomponent: Path = "PID-5.1.1".parse().unwrap();
        assert_eq!(message.query_path_raw(&subcomponent), ["SMITH"]);
    }

    #[test]
    fn msh_conveniences_treat_empty_delimiters_and_nulls_as_none() {
        let delimiters_only = parse("MSH|^~\\&|||||||&^|~~||&").unwrap();
        assert_eq!(delimiters_only.message_code(), None);
        assert_eq!(delimiters_only.control_id(), None);
        assert_eq!(delimiters_only.version(), None);

        let nulled = parse("MSH|^~\\&|||||||\"\"|\"\"||\"\"").unwrap();
        assert_eq!(nulled.message_code(), None);
        assert_eq!(nulled.control_id(), None);
        assert_eq!(nulled.version(), None);

        // Messages without an MSH segment (e.g. FHS) return None for MSH conveniences.
        let fhs = parse("FHS|^~\\&|LAB").unwrap();
        assert_eq!(fhs.control_id(), None);
        assert_eq!(fhs.message_code(), None);
        assert_eq!(fhs.version(), None);

        // A component with zero subcomponents returns None from first_value.
        let seg = Segment {
            name: "PID".to_string(),
            fields: vec![Field {
                repetitions: vec![Repetition {
                    components: vec![Component::default()],
                }],
            }],
        };
        assert_eq!(seg.first_value(1, 1, &Separators::default()), None);
    }

    #[test]
    fn quote_escape_character_keeps_double_quotes_literal_in_value() {
        let message = parse("MSH|^~\"&|LAB\rPID|\"\"").unwrap();
        let leaf = message
            .segment("PID")
            .unwrap()
            .component(1, 1)
            .unwrap()
            .subcomponent(1)
            .unwrap();
        assert_eq!(leaf.value(&message.separators), "\"\"");
    }

    #[test]
    fn validate_requires_separators_that_survive_a_reparse() {
        // A short MSH-2 is a prefix of the custom set, but reading it back
        // fills the omitted characters with the defaults.
        for change in [
            (|s: &mut Separators| s.repetition = '*') as fn(&mut Separators),
            |s| s.escape = '*',
            |s| s.subcomponent = '*',
            |s| s.truncation = Some('#'),
        ] {
            let mut message = parse("MSH|^").unwrap();
            change(&mut message.separators);
            assert!(
                message.validate().unwrap_err().detail().contains("reparse"),
                "{:?}",
                message.separators
            );
        }

        // Omitted characters that are the defaults reparse the same.
        parse("MSH|^~|LAB").unwrap().validate().unwrap();

        // A header whose rendering cannot be read back at all also fails.
        let mut too_long = parse("MSH|^~\\&#|LAB").unwrap();
        too_long.segments[0].fields[1]
            .repetitions
            .push(Repetition::default());
        too_long.segments[0].fields[1].repetitions[0] = Repetition::default();
        assert!(too_long.validate().is_err());
    }

    #[test]
    fn header_is_the_first_segment_even_when_it_is_not_a_header() {
        let fragment = crate::parse_with("PID|1", Separators::default());
        assert_eq!(fragment.header().map(|s| s.name.as_str()), Some("PID"));
        assert!(!fragment.header().is_some_and(crate::Segment::is_header));
    }

    #[test]
    fn is_null_cannot_see_that_a_quote_is_a_delimiter() {
        let message = parse("MSH|^~\"&|LAB\rPID|\"\"").unwrap();
        let field = message.segment("PID").unwrap().field(1).unwrap();
        assert!(field.is_null());
        assert!(message.separators.is_delimiter('"'));
    }

    #[test]
    fn validate_checks_structural_invariants() {
        // Valid parsed messages (including minimal header and secondary BHS) pass.
        for text in [
            "MSH|^~\\&|LAB\rPID|1||PAT",
            "MSH|",
            "MSH|^",
            "MSH|^~\\&|LAB\rBHS",
            "MSH|^~\\&|LAB\rBHS|X",
            // A blank name on a line that is not blank is kept by `parse`.
            "MSH|^~\\&|LAB\r |X",
        ] {
            parse(text).unwrap().validate().unwrap();
        }

        // The one parsed message that fails: a line with no segment name,
        // which is still written back unchanged (spec §5.6).
        let nameless = parse("MSH|^~\\&|LAB\r|X").unwrap();
        assert_eq!(nameless.to_er7(), "MSH|^~\\&|LAB\r|X");
        assert_eq!(nameless.segments[1].name, "");
        assert!(nameless.validate().is_err());

        // Invalid separators fail.
        let mut bad_sep = parse("MSH|^~\\&|LAB").unwrap();
        bad_sep.separators.component = bad_sep.separators.field;
        let err = bad_sep.validate().unwrap_err();
        assert_ne!(err.detail(), "");
        assert_eq!(err.to_string(), err.detail());

        // Empty message fails.
        let empty = Message {
            separators: Separators::default(),
            segments: Vec::new(),
        };
        assert_eq!(
            empty.validate().unwrap_err().detail(),
            "message has no segments"
        );

        // Non-header first segment fails.
        let mut no_header = parse("MSH|^~\\&|LAB").unwrap();
        no_header.segments[0].name = "PID".to_string();
        assert!(
            no_header
                .validate()
                .unwrap_err()
                .detail()
                .contains("first segment")
        );

        // Missing header field 1 fails.
        let mut bare_msh = parse("MSH|^~\\&|LAB").unwrap();
        bare_msh.segments[0].fields.clear();
        assert!(
            bare_msh
                .validate()
                .unwrap_err()
                .detail()
                .contains("missing field 1")
        );

        // Desynced MSH-1 fails (including empty/multi-child shapes).
        for bad_field in [
            Field::default(),
            Field {
                repetitions: vec![Repetition::default()],
            },
            Field {
                repetitions: vec![Repetition {
                    components: vec![Component::default()],
                }],
            },
            Field {
                repetitions: vec![Repetition {
                    components: vec![Component {
                        subcomponents: vec![Subcomponent::new("!")],
                    }],
                }],
            },
        ] {
            let mut bad_msh1 = parse("MSH|^~\\&|LAB").unwrap();
            bad_msh1.segments[0].fields[0] = bad_field;
            assert!(
                bad_msh1
                    .validate()
                    .unwrap_err()
                    .detail()
                    .contains("header field 1")
            );
        }

        // Desynced MSH-2 fails.
        let mut bad_msh2 = parse("MSH|^~\\&|LAB").unwrap();
        bad_msh2.segments[0].fields[1] = Field {
            repetitions: vec![Repetition {
                components: vec![Component {
                    subcomponents: vec![Subcomponent::new("!@#$")],
                }],
            }],
        };
        assert!(
            bad_msh2
                .validate()
                .unwrap_err()
                .detail()
                .contains("header field 2")
        );
    }

    #[test]
    fn validate_checks_segment_and_leaf_invariants() {
        // Invalid segment name (empty, newline, or field separator) fails.
        for bad_name in ["", "PI\rD", "PI|D"] {
            let mut msg = parse("MSH|^~\\&|LAB\rPID|1").unwrap();
            msg.segments[1].name = bad_name.to_string();
            assert!(
                msg.validate()
                    .unwrap_err()
                    .detail()
                    .contains("invalid name")
            );
        }

        // An empty name is the problem to report, even on an empty segment.
        let mut nameless = parse("MSH|^~\\&|LAB\rPID").unwrap();
        nameless.segments[1].name.clear();
        let error = nameless.validate().unwrap_err();
        assert!(error.detail().contains("invalid name"), "{error}");

        // Non-first header segment with mismatched field 1 fails.
        let mut bad_bhs = parse("MSH|^~\\&|LAB\rBHS|X").unwrap();
        bad_bhs.segments[1].fields[0] = Field {
            repetitions: vec![Repetition {
                components: vec![Component {
                    subcomponents: vec![Subcomponent::new("NOTPIPE")],
                }],
            }],
        };
        assert!(
            bad_bhs
                .validate()
                .unwrap_err()
                .detail()
                .contains("header segment 2")
        );

        // So does one in the first header, from its third field on.
        for index in [2, 3] {
            let mut msg = parse("MSH|^~\\&|LAB|ACME").unwrap();
            let leaf = &mut msg.segments[0].fields[index].repetitions[0].components[0];
            leaf.subcomponents[0].raw = "A|B".to_string();
            let error = msg.validate().unwrap_err();
            let expected = format!("MSH-{}", index + 1);
            assert!(error.detail().contains(&expected), "{error}");
        }

        // Unescaped structural character or line ending in a leaf fails.
        for bad_raw in ["A\rB", "A\nB", "A|B", "A^B", "A~B", "A&B"] {
            let mut msg = parse("MSH|^~\\&|LAB\rPID|1").unwrap();
            msg.segments[1].fields[0].repetitions[0].components[0].subcomponents[0].raw =
                bad_raw.to_string();
            assert!(
                msg.validate()
                    .unwrap_err()
                    .detail()
                    .contains("unescaped structural character")
            );
        }
    }
}
