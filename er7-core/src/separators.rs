//! The ER7 delimiter set, read from a message's own header segment.
//!
//! ER7 hardcodes nothing: a message declares its delimiters in MSH-1 (the
//! field separator, which is literally the fourth character of the message)
//! and MSH-2 (the remaining encoding characters). Everything in this crate
//! therefore takes a [`Separators`] rather than assuming `|^~\&` (R1).
//!
//! Specified by spec §3.

use crate::Error;
use std::fmt;

/// The characters that end a segment when a message is written back out.
///
/// Parsing always accepts any of these (R4); this only chooses what
/// [`Message::to_er7_with`](crate::Message::to_er7_with) emits (spec §3.5).
///
/// Example:
///
/// ```
/// # fn main() -> Result<(), er7_core::Error> {
/// use er7_core::{RenderOptions, Terminator};
///
/// let message = er7_core::parse("MSH|^~\\&|LAB\rPID|1")?;
/// let options = RenderOptions { terminator: Terminator::Lf, ..Default::default() };
/// assert_eq!(message.to_er7_with(options), "MSH|^~\\&|LAB\nPID|1");
/// assert_eq!(Terminator::CrLf.as_str(), "\r\n");
/// # Ok(())
/// # }
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Terminator {
    /// A single carriage return, `\r` — the only terminator HL7® permits, and
    /// the default here.
    #[default]
    Cr,
    /// A single line feed, `\n` — common when messages are stored in text
    /// files rather than sent over the wire.
    Lf,
    /// A carriage return followed by a line feed, `\r\n`.
    CrLf,
}

impl Terminator {
    /// The characters this terminator writes.
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Terminator::Cr => "\r",
            Terminator::Lf => "\n",
            Terminator::CrLf => "\r\n",
        }
    }
}

/// The ER7 delimiter set: one field separator plus the encoding characters.
///
/// The HL7-recommended values are the [`Default`] (`|`, `^`, `~`, `\`, `&`,
/// and no truncation character). A real message may choose others, so parse
/// them from the message with [`Separators::from_header`] instead of
/// assuming (R1, spec §3.1).
///
/// Example:
///
/// ```
/// # fn main() -> Result<(), er7_core::Error> {
/// // A message that uses none of the usual characters parses just as well.
/// let message = er7_core::parse("MSH#*!?@#LAB#*ACME#SMITH*JOHN@JR")?;
/// assert_eq!(message.separators.field, '#');
/// assert_eq!(message.separators.subcomponent, '@');
/// assert_eq!(message.query("MSH-5.2.2")?.as_deref(), Some("JR"));
/// # Ok(())
/// # }
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Separators {
    /// Separates fields within a segment, and the segment name from the
    /// first field. Declared by MSH-1, i.e. the character right after `MSH`.
    /// Recommended `|`.
    pub field: char,
    /// Separates components within a field repetition. MSH-2 position 1.
    /// Recommended `^`.
    pub component: char,
    /// Separates repetitions within a field. MSH-2 position 2.
    /// Recommended `~`.
    pub repetition: char,
    /// Opens and closes an escape sequence (see [`crate::escape`]). MSH-2
    /// position 3. Recommended `\`.
    pub escape: char,
    /// Separates subcomponents within a component. MSH-2 position 4.
    /// Recommended `&`.
    pub subcomponent: char,
    /// Marks a value the sender truncated to fit a length limit. MSH-2
    /// position 5, added in HL7 v2.7 and absent from most messages, hence
    /// [`Option`]. Recommended `#`.
    pub truncation: Option<char>,
}

impl Default for Separators {
    /// The delimiters HL7 recommends, and that essentially every real
    /// message uses: `|^~\&`, with no truncation character.
    fn default() -> Self {
        Separators {
            field: '|',
            component: '^',
            repetition: '~',
            escape: '\\',
            subcomponent: '&',
            truncation: None,
        }
    }
}

impl Separators {
    /// Read the delimiter set from a header segment line — `MSH`, `FHS`, or
    /// `BHS`, all of which declare delimiters the same way.
    ///
    /// The character after the three-character segment name is the field
    /// separator; the characters from there to the next field separator are
    /// the encoding characters, taken positionally, at most five. Encoding
    /// characters the message omits fall back to their [`Default`] (R3).
    ///
    /// The result is checked with [`Separators::validate`], so a set that
    /// could not be parsed back unambiguously is an error rather than a
    /// source of confidently wrong values (spec §3.2).
    ///
    /// Example:
    ///
    /// ```
    /// # fn main() -> Result<(), er7_core::Error> {
    /// use er7_core::Separators;
    ///
    /// assert_eq!(Separators::from_header(r"MSH|^~\&|LAB")?, Separators::default());
    ///
    /// // A fifth encoding character is the HL7 v2.7 truncation character.
    /// assert_eq!(Separators::from_header(r"MSH|^~\&#|LAB")?.truncation, Some('#'));
    ///
    /// // Only three encoding characters were supplied, so the subcomponent
    /// // separator falls back: reading stops at the field separator.
    /// let partial = Separators::from_header(r"MSH|^~\|LAB")?;
    /// assert_eq!(partial.subcomponent, '&');
    ///
    /// // The same character cannot mean two things.
    /// assert!(Separators::from_header(r"MSH|^^\&|LAB").is_err());
    /// # Ok(())
    /// # }
    /// ```
    /// # Errors
    ///
    /// [`Error::BadHeader`] when the header carries no field separator, or
    /// when MSH-2 carries more than five characters, or when the set it
    /// declares fails [`Separators::validate`].
    pub fn from_header(line: &str) -> Result<Separators, Error> {
        let line = line.strip_prefix('\u{feff}').unwrap_or(line);
        let line = line.split(['\r', '\n']).next().unwrap_or("");
        let rest = line
            .strip_prefix("MSH")
            .or_else(|| line.strip_prefix("FHS"))
            .or_else(|| line.strip_prefix("BHS"))
            .ok_or_else(|| {
                Error::BadHeader("header line must start with MSH, FHS, or BHS".into())
            })?;
        let mut chars = rest.chars();
        let field = chars
            .next()
            .ok_or_else(|| Error::BadHeader("no field separator after the segment name".into()))?;
        let mut encoding = chars.take_while(|&c| c != field);
        let default = Separators::default();
        // RCA-IN-3: absent only. A delimiter missing from a short MSH-2 takes
        // the HL7 standard one (v2 ch. 2); a present one is used as given
        // and then checked by `validate`.
        let separators = Separators {
            field,
            component: encoding.next().unwrap_or(default.component),
            repetition: encoding.next().unwrap_or(default.repetition),
            escape: encoding.next().unwrap_or(default.escape),
            subcomponent: encoding.next().unwrap_or(default.subcomponent),
            truncation: encoding.next(),
        };
        let extra = encoding.count();
        if extra != 0 {
            #[expect(
                clippy::arithmetic_side_effects,
                reason = "RCA-EXC-2: extra counts characters of a str, at most isize::MAX"
            )]
            let carried = 5 + extra;
            return Err(Error::BadHeader(format!(
                "MSH-2 carries {carried} encoding characters; at most 5 are defined"
            )));
        }
        separators.validate()?;
        Ok(separators)
    }

    /// Check that this set can encode a message unambiguously: no delimiter
    /// may be alphanumeric, a carriage return, or a line feed, and no two
    /// delimiters may be the same character.
    ///
    /// [`Separators::from_header`] applies this to every message it reads,
    /// because a message that reuses one character for two roles cannot be
    /// parsed back into the values the sender meant (R2, spec §3.3).
    ///
    /// This is the crate's only strictness. Everywhere else, odd input is
    /// data rather than an error (R6) — but an ambiguous delimiter set would
    /// produce confidently wrong values rather than merely ugly ones.
    ///
    /// Example:
    ///
    /// ```
    /// use er7_core::Separators;
    ///
    /// assert!(Separators::default().validate().is_ok());
    ///
    /// // Unusual is fine; ambiguous is not.
    /// let unusual = Separators { field: '#', component: '*', repetition: '!',
    ///                            escape: '?', subcomponent: '@', truncation: None };
    /// assert!(unusual.validate().is_ok());
    ///
    /// let repeated = Separators { component: '&', ..Separators::default() };
    /// assert!(repeated.validate().is_err());
    ///
    /// let alphanumeric = Separators { field: 'X', ..Separators::default() };
    /// assert!(alphanumeric.validate().is_err());
    ///
    /// let terminator = Separators { repetition: '\r', ..Separators::default() };
    /// assert!(terminator.validate().is_err());
    /// ```
    /// # Errors
    ///
    /// [`Error::BadHeader`] naming the offending character, when a
    /// delimiter is alphanumeric, is a line ending, or is used for two
    /// roles at once (R2, spec §3.3).
    pub fn validate(&self) -> Result<(), Error> {
        for (role, c) in self.roles() {
            if c.is_alphanumeric() {
                return Err(Error::BadHeader(format!(
                    "{role} separator {c:?} is alphanumeric"
                )));
            }
            if c == '\r' || c == '\n' {
                return Err(Error::BadHeader(format!(
                    "{role} separator {c:?} would end a segment"
                )));
            }
        }
        for (i, (role, c)) in self.roles().enumerate() {
            if let Some((other, _)) = self.roles().take(i).find(|&(_, d)| d == c) {
                return Err(Error::BadHeader(format!(
                    "{other} and {role} separators are both {c:?}"
                )));
            }
        }
        Ok(())
    }

    /// True when `c` plays any structural role in this delimiter set.
    ///
    /// The truncation character counts, because a message may not reuse it
    /// for another role — but note it is *not* escaped when it appears in a
    /// value, since it is structural only inside MSH-2 (spec §6.3).
    ///
    /// Example:
    ///
    /// ```
    /// use er7_core::Separators;
    ///
    /// let separators = Separators::default();
    /// assert!(separators.is_delimiter('|'));
    /// assert!(separators.is_delimiter('&'));
    /// assert!(!separators.is_delimiter('#'));
    /// assert!(!separators.is_delimiter('A'));
    /// ```
    #[must_use]
    pub fn is_delimiter(&self, c: char) -> bool {
        self.roles().any(|(_, d)| d == c)
    }

    /// The encoding-characters string this set writes as MSH-2, e.g.
    /// `^~\&`. Note this excludes the field separator, which is MSH-1.
    ///
    /// Example:
    ///
    /// ```
    /// use er7_core::Separators;
    ///
    /// assert_eq!(Separators::default().encoding_characters(), r"^~\&");
    ///
    /// let v27 = Separators { truncation: Some('#'), ..Separators::default() };
    /// assert_eq!(v27.encoding_characters(), r"^~\&#");
    /// ```
    #[must_use]
    pub fn encoding_characters(&self) -> String {
        let mut s = String::with_capacity(5);
        s.push(self.component);
        s.push(self.repetition);
        s.push(self.escape);
        s.push(self.subcomponent);
        if let Some(truncation) = self.truncation {
            s.push(truncation);
        }
        s
    }

    /// Every delimiter with the name of the role it plays, in MSH-1/MSH-2
    /// order. Used by the checks above and by error messages.
    fn roles(&self) -> impl Iterator<Item = (&'static str, char)> {
        [
            ("field", self.field),
            ("component", self.component),
            ("repetition", self.repetition),
            ("escape", self.escape),
            ("subcomponent", self.subcomponent),
        ]
        .into_iter()
        .chain(self.truncation.map(|c| ("truncation", c)))
    }
}

impl fmt::Display for Separators {
    /// The delimiters as they appear at the start of a message: the field
    /// separator followed by the encoding characters, e.g. `|^~\&`.
    ///
    /// Example:
    ///
    /// ```
    /// assert_eq!(er7_core::Separators::default().to_string(), r"|^~\&");
    /// ```
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}{}", self.field, self.encoding_characters())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_recommended_delimiters() {
        let seps = Separators::from_header(r"MSH|^~\&|LAB|||20260815||ADT^A08").unwrap();
        assert_eq!(seps, Separators::default());
        assert_eq!(seps.encoding_characters(), r"^~\&");
        assert_eq!(seps.to_string(), r"|^~\&");
    }

    #[test]
    fn reads_custom_delimiters() {
        let seps = Separators::from_header("MSH#*!?@#LAB").unwrap();
        assert_eq!(
            seps,
            Separators {
                field: '#',
                component: '*',
                repetition: '!',
                escape: '?',
                subcomponent: '@',
                truncation: None,
            }
        );
    }

    #[test]
    fn reads_the_truncation_character() {
        let seps = Separators::from_header(r"MSH|^~\&#|LAB").unwrap();
        assert_eq!(seps.truncation, Some('#'));
        assert!(seps.is_delimiter('#'));
        assert_eq!(seps.encoding_characters(), r"^~\&#");
    }

    #[test]
    fn fills_in_omitted_encoding_characters() {
        let seps = Separators::from_header("MSH|^~|LAB").unwrap();
        assert_eq!(seps.escape, '\\');
        assert_eq!(seps.subcomponent, '&');
    }

    #[test]
    fn rejects_unusable_delimiters() {
        // No field separator at all.
        assert!(Separators::from_header("MSH").is_err());
        // Non-header segment names are rejected even when they look delimited.
        assert!(Separators::from_header("PID|^~\\&|1").is_err());
        // A leading BOM and trailing segments are handled safely.
        assert_eq!(
            Separators::from_header("\u{feff}MSH|^~\\&\rPID|1").unwrap(),
            Separators::default()
        );
        assert_eq!(
            Separators::from_header("FHS|^~\\&|FILE").unwrap(),
            Separators::default()
        );
        assert_eq!(
            Separators::from_header("BHS|^~\\&|BATCH").unwrap(),
            Separators::default()
        );
        // An alphanumeric field separator means this is not really a header.
        assert!(Separators::from_header("MSHX^~\\&").is_err());
        // The same character cannot mean two things.
        assert!(Separators::from_header(r"MSH|^^\&|LAB").is_err());
        assert!(Separators::from_header("MSH|^~&&|LAB").is_err());
        // RCA-TEST-8: more than five encoding characters is rejected, not truncated.
        for header in [r"MSH|^~\&#※☆", r"MSH|^~\&#※☆|LAB"] {
            assert_eq!(
                crate::parse(header).unwrap_err(),
                Error::BadHeader(
                    "MSH-2 carries 7 encoding characters; at most 5 are defined".into()
                )
            );
        }
        // A delimiter that ends a segment would make the message unreadable.
        assert!(
            Separators {
                component: '\r',
                ..Separators::default()
            }
            .validate()
            .is_err()
        );
    }

    #[test]
    fn stops_reading_encoding_characters_at_the_field_separator() {
        // A sender that writes only three encoding characters gets the
        // defaults for the rest, rather than swallowing the `|` that ends
        // the field.
        let seps = Separators::from_header(r"MSH|^~\|LAB").unwrap();
        assert_eq!(seps.escape, '\\');
        assert_eq!(seps.subcomponent, '&');
        assert_eq!(seps.truncation, None);
    }

    #[test]
    fn recognizes_its_own_delimiters() {
        let seps = Separators::default();
        assert!(seps.is_delimiter('|'));
        assert!(seps.is_delimiter('&'));
        assert!(!seps.is_delimiter('#'));
        assert!(!seps.is_delimiter('A'));
    }
}
