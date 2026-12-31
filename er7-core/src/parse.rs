//! Reading ER7 text into the value tree.
//!
//! Parsing is deliberately forgiving below the header: unknown segments,
//! ragged field counts, and stray empty positions are all data, not errors
//! (R6). The only thing that can fail is the header itself, because without
//! its delimiters there is no way to read anything that follows.
//!
//! Specified by spec §4 (parsing) and §9 (batch input).

use std::io::{self, BufRead};

use crate::message::is_header_name;
use crate::{Component, Error, Field, Message, Repetition, Segment, Separators, Subcomponent};

/// The most characters of a non-header segment name that
/// [`Error::MissingHeader`] carries (spec §4.2). The name is whatever
/// alphanumeric run the sender wrote, so it is not bounded by the input.
const MAX_FOUND_NAME_CHARS: usize = 8;

/// Parse one ER7 message, taking its delimiters from its own header.
///
/// The first segment must be `MSH`, or the `FHS`/`BHS` header of a batch
/// (R5); everything after it parses without ever failing (R6).
///
/// Segments are divided at `\r`, `\n`, or `\r\n`, and blank lines are
/// dropped. Nothing else is trimmed, because a value that really ended in a
/// space might be data and the crate cannot tell (R4, spec §4.1).
///
/// Example:
///
/// ```
/// # fn main() -> Result<(), er7_core::Error> {
/// let message = er7_core::parse("MSH|^~\\&|LAB|ACME\rPID|1||9^^^ACME^MR")?;
/// assert_eq!(message.segments.len(), 2);
/// assert_eq!(message.query("PID-3.5")?.as_deref(), Some("MR"));
///
/// // Any terminator, and blank lines are dropped.
/// assert_eq!(er7_core::parse("MSH|^~\\&|LAB\r\n\r\nPID|1\n")?.segments.len(), 2);
///
/// // Unknown segments and ragged fields are data, not errors.
/// assert!(er7_core::parse("MSH|^~\\&|LAB\rZPD|1|LOCAL\rXYZ").is_ok());
///
/// // Only a missing or unusable header fails.
/// assert!(er7_core::parse("PID|1").is_err());
/// # Ok(())
/// # }
/// ```
///
/// See also [`parse_with`] for a fragment with no header of its own, and
/// [`split_messages`] for input holding more than one message.
///
/// # Errors
///
/// One of the three header failures, and nothing else (R6):
/// [`Error::Empty`] when the input holds no segments,
/// [`Error::MissingHeader`] when the first segment is not `MSH`, `FHS`, or
/// `BHS`, and [`Error::BadHeader`] when that header declares a delimiter
/// set that cannot be used. Everything below the header is data.
pub fn parse(text: &str) -> Result<Message, Error> {
    let text = strip_bom(text);
    let mut lines = segment_lines(text).peekable();
    let &(_, first) = lines.peek().ok_or(Error::Empty)?;
    let name = segment_name(first);
    if !is_header_name(name) {
        return Err(Error::MissingHeader(
            name.chars().take(MAX_FOUND_NAME_CHARS).collect(),
        ));
    }
    let separators = Separators::from_header(first)?;
    Ok(Message {
        separators,
        segments: lines
            .map(|(_, line)| parse_segment(line, &separators))
            .collect(),
    })
}

/// Parse ER7 text with delimiters supplied by the caller, for a fragment
/// that has no header of its own — a single segment pulled from a log, or
/// the body of a message whose `MSH` was read separately.
///
/// This cannot fail — whatever the text is, it becomes some tree — which is
/// why it returns [`Message`] rather than `Result` (spec §4.3).
///
/// Example:
///
/// ```
/// # fn main() -> Result<(), er7_core::Error> {
/// use er7_core::Separators;
///
/// let fragment = er7_core::parse_with("PID|1||9|4|SMITH^JOHN", Separators::default());
/// assert_eq!(fragment.query("PID-5.1")?.as_deref(), Some("SMITH"));
///
/// // Several segments work too, and so does text that is not really ER7.
/// let lines = er7_core::parse_with("NTE|1||note\rNTE|2||more", Separators::default());
/// assert_eq!(lines.query_all("NTE-3")?, ["note", "more"]);
/// assert_eq!(er7_core::parse_with("anything at all", Separators::default()).segments.len(), 1);
/// # Ok(())
/// # }
/// ```
///
/// See also [`parse()`] when the text carries its own header.
#[must_use]
pub fn parse_with(text: &str, separators: Separators) -> Message {
    Message {
        separators,
        segments: segment_lines(strip_bom(text))
            .map(|(_, line)| parse_segment(line, &separators))
            .collect(),
    }
}

/// Split input holding several messages, or a whole batch file, into the
/// individual messages — one per `MSH` segment.
///
/// The returned slices borrow from `text` and keep its original segment
/// terminators, so each one can be handed straight to [`parse()`] with no
/// copy. Batch envelope segments (`FHS`, `BHS`, `BTS`, `FTS`) are left out:
/// they describe the file, not a message (R21, spec §9).
///
/// A first line that is not an `MSH` still starts a message, which `parse`
/// then rejects — better than silently dropping it, since a caller
/// reconciling against a `BTS` count needs to know it was there
/// (spec §9.3).
///
/// Example:
///
/// ```
/// let batch = "FHS|^~\\&|SENDER\rMSH|^~\\&|A\rMSA|AA|1\rMSH|^~\\&|B\rMSA|AA|2\rFTS|2";
/// let messages = er7_core::split_messages(batch);
/// assert_eq!(messages, ["MSH|^~\\&|A\rMSA|AA|1", "MSH|^~\\&|B\rMSA|AA|2"]);
///
/// // Handle each independently, so one bad message does not lose the rest.
/// for source in er7_core::split_messages(batch) {
///     match er7_core::parse(source) {
///         Ok(message) => assert!(message.header().is_some()),
///         Err(e) => eprintln!("skipping malformed message: {e}"),
///     }
/// }
///
/// // Envelope names are matched exactly, so a local `BTSX` is not a trailer.
/// assert_eq!(er7_core::split_messages("MSH|^~\\&|A\rBTSX|1"), ["MSH|^~\\&|A\rBTSX|1"]);
/// ```
///
/// This does not unframe MLLP: transport is out of scope, so strip the
/// 0x0B / 0x1C 0x0D bytes before calling this.
#[must_use]
pub fn split_messages(text: &str) -> Vec<&str> {
    let text = strip_bom(text);
    let mut messages = Vec::new();
    let mut current = None;
    let mut boundaries = Boundaries::default();
    for (start, line) in segment_lines(text) {
        let kind = boundaries.classify(line);
        let envelope = kind == Line::Envelope;
        if kind != Line::Body
            && let Some(span) = current.take()
        {
            #[expect(
                clippy::string_slice,
                reason = "RCA-EXC-2: a span runs from the start of a line of text to the end of one"
            )]
            messages.push(&text[span]);
        }
        if !envelope {
            #[expect(
                clippy::arithmetic_side_effects,
                reason = "RCA-EXC-2: a line at start lies inside text"
            )]
            let end = start + line.len();
            current.get_or_insert(start..end).end = end;
        }
    }
    #[expect(
        clippy::string_slice,
        reason = "RCA-EXC-2: a span runs from the start of a line of text to the end of one"
    )]
    {
        messages.extend(current.map(|span| &text[span]));
    }
    messages
}

/// What one line does to the message being assembled (spec §9.1).
#[derive(Clone, Copy, PartialEq, Eq)]
enum Line {
    /// An `MSH` header: a new message begins.
    Message,
    /// A batch envelope segment: the message in progress ends.
    Envelope,
    /// Anything else, including a local segment that only starts like one
    /// of the names above.
    Body,
}

/// True when a line that begins like a header, but is not followed by the
/// field separator in use, is a local segment rather than a header declaring
/// a new set (spec §9.2).
fn is_local(line: &str, latest: char) -> bool {
    let mut rest = after_segment_name(line).chars();
    let Some(separator) = rest.next() else {
        return false;
    };
    // Encoding characters are never alphanumeric.
    let first = rest.next();
    if first.is_some_and(char::is_alphanumeric) {
        return true;
    }
    // A line that also splits on the separator in use is a segment of this
    // message unless it declares a usable set of its own.
    line.contains(latest) && (first == Some(separator) || Separators::from_header(line).is_err())
}

/// The field separators declared so far, which decide where a segment name
/// ends. Both batch readers classify lines through this.
#[derive(Default)]
struct Boundaries {
    /// From the currently open `FHS`, which its `FTS` is written with.
    file: Option<char>,
    /// From the currently open `BHS`, which its `BTS` is written with.
    batch: Option<char>,
    /// From the currently open `MSH`.
    message: Option<char>,
}

impl Boundaries {
    fn active(&self) -> Option<char> {
        self.message.or(self.batch).or(self.file)
    }

    fn classify(&mut self, line: &str) -> Line {
        let name = segment_name(line);
        let mut after = after_segment_name(line).chars();
        let separator = after.next();
        let active = self.active();
        match name {
            "MSH" | "FHS" | "BHS" => {
                if active
                    .is_some_and(|current| separator != Some(current) && is_local(line, current))
                {
                    return Line::Body;
                }
                match name {
                    "FHS" => {
                        self.file = separator;
                        self.batch = None;
                        self.message = None;
                        Line::Envelope
                    }
                    "BHS" => {
                        self.batch = separator;
                        self.message = None;
                        Line::Envelope
                    }
                    _ => {
                        self.message = separator;
                        Line::Message
                    }
                }
            }
            "BTS" => {
                // A bare trailer, or no header yet to say what separates.
                if after_segment_name(line).trim().is_empty()
                    || active.is_none()
                    || separator == active
                    || separator == self.batch
                {
                    self.batch = None;
                    self.message = None;
                    Line::Envelope
                } else {
                    Line::Body
                }
            }
            "FTS" => {
                if after_segment_name(line).trim().is_empty()
                    || active.is_none()
                    || separator == active
                    || separator == self.file
                {
                    self.file = None;
                    self.batch = None;
                    self.message = None;
                    Line::Envelope
                } else {
                    Line::Body
                }
            }
            _ => Line::Body,
        }
    }
}

/// Read messages one at a time from `reader`, without holding the whole
/// input in memory — the streaming counterpart to [`split_messages`] for a
/// batch file too large to load as one `String` (R27, spec §9.5).
///
/// Applies the same rules as `split_messages`: a line named `MSH` starts a
/// new message, `FHS`/`BHS`/`BTS`/`FTS` end the message in progress and
/// start none, and the first surviving line starts a message whatever it
/// is. Unlike `split_messages`, each message comes back as an owned
/// `String` rather than a borrowed slice, because nothing here holds onto
/// the original bytes to slice — see [`MessageReader`] for why that
/// trade-off is unavoidable.
///
/// Example:
///
/// ```
/// # fn main() -> Result<(), Box<dyn std::error::Error>> {
/// use std::io::Cursor;
///
/// let batch = "FHS|^~\\&|SENDER\rMSH|^~\\&|A\rMSA|AA|1\rMSH|^~\\&|B\rMSA|AA|2\rFTS|2";
/// let mut messages = er7_core::read_messages(Cursor::new(batch));
/// assert_eq!(messages.next().transpose()?.as_deref(), Some("MSH|^~\\&|A\rMSA|AA|1"));
/// assert_eq!(messages.next().transpose()?.as_deref(), Some("MSH|^~\\&|B\rMSA|AA|2"));
/// assert!(messages.next().is_none());
/// # Ok(())
/// # }
/// ```
#[must_use]
pub fn read_messages<R: BufRead>(reader: R) -> MessageReader<R> {
    MessageReader::new(reader)
}

/// Iterator returned by [`read_messages`]; see its documentation.
///
/// Interrupted reads are retried. Other I/O errors and invalid UTF-8
/// discard the partial message and yield one `Err`. At EOF the iterator
/// delivers any buffered message. Once exhausted, it stays exhausted.
pub struct MessageReader<R> {
    reader: R,
    /// A line already read from `reader` that starts the *next* message,
    /// buffered because reading it was what revealed the current message
    /// had ended. Always `None` or an `MSH` line.
    pending: Option<String>,
    /// Whether the next line read is the first of the whole stream, so a
    /// leading byte-order mark is stripped exactly once (spec §9.1).
    first_line: bool,
    /// EOF or a terminal error has been observed. A final header may
    /// still be pending when EOF ends its unterminated line.
    done_reading: bool,
    /// Optional upper bound on the byte length of any single line or
    /// buffered message, preventing unbounded memory growth on hostile
    /// streams.
    max_message_bytes: Option<usize>,
    /// The field separators seen so far.
    boundaries: Boundaries,
}

impl<R: BufRead> MessageReader<R> {
    /// Wrap `reader`; see [`read_messages`].
    #[must_use]
    pub fn new(reader: R) -> Self {
        Self {
            reader,
            pending: None,
            first_line: true,
            done_reading: false,
            max_message_bytes: None,
            boundaries: Boundaries::default(),
        }
    }

    /// Reject any single line or message longer than `max_bytes` with an
    /// [`io::ErrorKind::InvalidData`] error, bounding memory use on
    /// untrusted streams.
    ///
    /// Example:
    ///
    /// ```
    /// use std::io::Cursor;
    ///
    /// let mut reader = er7_core::read_messages(Cursor::new("MSH|^~\\&|LAB\rPID|1"))
    ///     .with_max_message_bytes(16);
    /// assert!(reader.next().unwrap().is_err());
    /// ```
    #[must_use]
    pub fn with_max_message_bytes(mut self, max_bytes: usize) -> Self {
        self.max_message_bytes = Some(max_bytes);
        self
    }

    /// The next non-blank segment line, terminator stripped, or `Ok(None)`
    /// at end of input. Blank lines are dropped exactly as in
    /// [`segment_lines`], and the leading byte-order mark, if any, is
    /// stripped once from the very first line ever read.
    fn next_line(&mut self) -> io::Result<Option<String>> {
        while !self.done_reading {
            let mut raw = Vec::new();
            self.done_reading = !read_raw_line(&mut self.reader, &mut raw, self.max_message_bytes)?;
            let mut line = String::from_utf8(raw)
                .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))?;
            if self.first_line {
                self.first_line = false;
                if let Some(stripped) = line.strip_prefix('\u{feff}') {
                    line = stripped.to_string();
                }
            }
            if line.trim().is_empty() {
                continue;
            }
            return Ok(Some(line));
        }
        Ok(None)
    }
}

impl<R: BufRead> Iterator for MessageReader<R> {
    type Item = io::Result<String>;

    fn next(&mut self) -> Option<Self::Item> {
        let mut current = self.pending.take();
        loop {
            let line = match self.next_line() {
                Ok(Some(line)) => line,
                Ok(None) => return current.map(Ok),
                Err(e) => {
                    self.done_reading = true;
                    return Some(Err(e));
                }
            };
            let kind = self.boundaries.classify(&line);
            match current.take() {
                // An envelope segment ends whatever came before it and
                // starts nothing, so the next MSH opens a fresh message.
                Some(finished) if kind == Line::Envelope => return Some(Ok(finished)),
                None if kind == Line::Envelope => {}
                // Start a message at each MSH, and at the first segment of
                // the input even when it is not an MSH — `parse` rejects
                // that one on its own, which is a better report than
                // silently dropping it here (spec §9.3).
                Some(finished) if kind == Line::Message => {
                    self.pending = Some(line);
                    return Some(Ok(finished));
                }
                None => current = Some(line),
                Some(mut acc) => {
                    if self.max_message_bytes.is_some_and(|max| {
                        // A total too large to count is over the limit.
                        acc.len()
                            .checked_add(line.len())
                            .and_then(|total| total.checked_add(1))
                            .is_none_or(|total| total > max)
                    }) {
                        self.done_reading = true;
                        return Some(Err(message_too_large()));
                    }
                    acc.push('\r');
                    acc.push_str(&line);
                    current = Some(acc);
                }
            }
        }
    }
}

impl<R: BufRead> std::iter::FusedIterator for MessageReader<R> {}

fn message_too_large() -> io::Error {
    io::Error::new(
        io::ErrorKind::InvalidData,
        "message exceeds the configured byte limit",
    )
}

/// Append one line to `buf`. Return true when a CR or LF ended it and
/// false when EOF ended it. In either case `buf` holds the line's bytes.
fn read_raw_line<R: BufRead>(
    reader: &mut R,
    buf: &mut Vec<u8>,
    max_bytes: Option<usize>,
) -> io::Result<bool> {
    loop {
        let available = match reader.fill_buf() {
            Err(e) if e.kind() == io::ErrorKind::Interrupted => continue,
            result => result?,
        };
        if available.is_empty() {
            return Ok(false);
        }
        let found = available.iter().position(|&b| b == b'\r' || b == b'\n');
        let take = found.unwrap_or(available.len());
        // A total too large to count is over the limit.
        if max_bytes.is_some_and(|max| buf.len().checked_add(take).is_none_or(|total| total > max))
        {
            return Err(message_too_large());
        }
        #[expect(
            clippy::indexing_slicing,
            reason = "RCA-EXC-2: take is a position in available, or its length"
        )]
        buf.extend_from_slice(&available[..take]);
        if found.is_some() {
            #[expect(
                clippy::arithmetic_side_effects,
                reason = "RCA-EXC-2: take is a position in available here"
            )]
            reader.consume(take + 1);
            return Ok(true);
        }
        reader.consume(take);
    }
}

/// Remove a leading byte-order mark, which text editors add to files and
/// which is not part of the message.
fn strip_bom(text: &str) -> &str {
    text.strip_prefix('\u{feff}').unwrap_or(text)
}

/// The segment name of a line, read without knowing the delimiters yet: the
/// leading run of letters and digits.
///
/// This is exact rather than a guess, because a field separator is never
/// alphanumeric — so the run ends precisely where the name does. It also
/// keeps a local segment such as `BTSX` from being read as the batch
/// trailer `BTS`.
fn segment_name(line: &str) -> &str {
    line.split_once(|c: char| !c.is_alphanumeric())
        .map_or(line, |(name, _)| name)
}

/// What follows the [`segment_name`] of a line: the field separator, if the
/// line has one, and the fields.
fn after_segment_name(line: &str) -> &str {
    line.trim_start_matches(char::is_alphanumeric)
}

/// Every non-blank line of `text`, as (byte offset, line).
///
/// Lines end at `\r`, `\n`, or `\r\n`, which covers messages taken off the
/// wire and messages saved to a file. Blank lines are dropped; nothing else
/// is trimmed, so a value that really did have a trailing space keeps it.
fn segment_lines(text: &str) -> impl Iterator<Item = (usize, &str)> {
    let mut offset = 0;
    text.split(['\r', '\n']).filter_map(move |line| {
        let start = offset;
        // Each separator is one byte. The empty line between CR and LF
        // advances the offset too, keeping slices aligned with the input.
        #[expect(
            clippy::arithmetic_side_effects,
            reason = "RCA-EXC-2: offsets run to one past the end of text at most"
        )]
        {
            offset += line.len() + 1;
        }
        (!line.trim().is_empty()).then_some((start, line))
    })
}

fn parse_segment(line: &str, separators: &Separators) -> Segment {
    let mut tokens = line.split(separators.field);
    let name = tokens.next().unwrap_or("").to_string();
    let mut fields = Vec::new();
    if is_header_name(&name)
        && let Some(encoding) = tokens.next()
    {
        // Field 1 of a header is the field separator itself, and field 2 is
        // the encoding characters. Splitting or unescaping them would be
        // circular, so they are kept whole.
        fields.push(literal_field(separators.field.to_string()));
        fields.push(literal_field(encoding.to_string()));
    }
    fields.extend(tokens.map(|raw| parse_field(raw, separators)));
    Segment { name, fields }
}

/// A field holding one exact string, used for the delimiter fields of a
/// header segment.
fn literal_field(raw: String) -> Field {
    Field {
        repetitions: vec![Repetition {
            components: vec![Component {
                subcomponents: vec![Subcomponent::new(raw)],
            }],
        }],
    }
}

fn parse_field(raw: &str, separators: &Separators) -> Field {
    // A field the sender left out has no repetitions at all, which is what
    // distinguishes it from a repetition that is present but blank.
    if raw.is_empty() {
        return Field::default();
    }
    Field {
        repetitions: raw
            .split(separators.repetition)
            .map(|repetition| parse_repetition(repetition, separators))
            .collect(),
    }
}

fn parse_repetition(raw: &str, separators: &Separators) -> Repetition {
    Repetition {
        components: raw
            .split(separators.component)
            .map(|component| parse_component(component, separators))
            .collect(),
    }
}

fn parse_component(raw: &str, separators: &Separators) -> Component {
    Component {
        subcomponents: raw
            .split(separators.subcomponent)
            .map(Subcomponent::new)
            .collect(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_the_hierarchy() {
        let message = parse("MSH|^~\\&|LAB\rPID|1||A^B&C~D").unwrap();
        assert_eq!(message.separators, Separators::default());
        let pid = message.segment("PID").unwrap();
        assert_eq!(pid.fields.len(), 3);
        let field = pid.field(3).unwrap();
        assert_eq!(field.repetitions.len(), 2);
        assert_eq!(field.repetition(1).unwrap().components.len(), 2);
        assert_eq!(
            field
                .repetition(1)
                .unwrap()
                .component(2)
                .unwrap()
                .subcomponents
                .len(),
            2
        );
        assert_eq!(
            field
                .repetition(2)
                .unwrap()
                .component(1)
                .unwrap()
                .subcomponent(1)
                .unwrap()
                .raw,
            "D"
        );
    }

    #[test]
    fn numbers_header_fields_the_way_hl7_does() {
        let message = parse("MSH|^~\\&|LAB|ACME").unwrap();
        let msh = message.header().unwrap();
        assert_eq!(msh.field(1).unwrap().to_er7(&message.separators), "|");
        assert_eq!(msh.field(2).unwrap().to_er7(&message.separators), "^~\\&");
        assert_eq!(msh.field(3).unwrap().to_er7(&message.separators), "LAB");
        assert_eq!(msh.field(4).unwrap().to_er7(&message.separators), "ACME");
    }

    #[test]
    fn accepts_every_terminator_and_drops_blank_lines() {
        for text in [
            "MSH|^~\\&|LAB\rPID|1",
            "MSH|^~\\&|LAB\nPID|1",
            "MSH|^~\\&|LAB\r\nPID|1",
            "MSH|^~\\&|LAB\r\n\r\nPID|1\r\n",
            "\u{feff}MSH|^~\\&|LAB\rPID|1",
        ] {
            let message = parse(text).unwrap();
            assert_eq!(message.segments.len(), 2, "for {text:?}");
            assert_eq!(message.segments[1].name, "PID");
        }
    }

    #[test]
    fn rejects_input_without_a_header() {
        assert!(matches!(parse(""), Err(Error::Empty)));
        assert!(matches!(parse("  \r\n  "), Err(Error::Empty)));
        let error = parse("PID|1").expect_err("PID cannot declare the separators");
        assert_eq!(error, Error::MissingHeader("PID".into()));
        assert!(matches!(parse("MSH"), Err(Error::BadHeader(_))));
    }

    #[test]
    fn caps_the_name_carried_by_a_missing_header() {
        for (text, found) in [
            ("ABCDEFGH|1", "ABCDEFGH"),
            ("EVERYWOMAN19610615|1", "EVERYWOM"),
            // Characters, not bytes: the cut never splits one.
            ("ééééééééé|1", "éééééééé"),
        ] {
            assert_eq!(
                parse(text),
                Err(Error::MissingHeader(found.into())),
                "{text:?}"
            );
        }
        let long = "A".repeat(100_000);
        assert_eq!(parse(&long), Err(Error::MissingHeader("AAAAAAAA".into())));
    }

    #[test]
    fn parses_a_fragment_with_given_delimiters() {
        let fragment = parse_with("PID|1||A^B\rNTE|1||note", Separators::default());
        assert_eq!(fragment.segments.len(), 2);
        assert_eq!(fragment.query("PID-3.2").unwrap().as_deref(), Some("B"));
    }

    #[test]
    fn splits_a_batch_file() {
        let batch = "FHS|^~\\&|F\rBHS|^~\\&|B\r\
                     MSH|^~\\&|A\rMSA|AA|1\r\
                     MSH|^~\\&|B\rMSA|AA|2\r\
                     BTS|2\rFTS|1";
        assert_eq!(
            split_messages(batch),
            vec!["MSH|^~\\&|A\rMSA|AA|1", "MSH|^~\\&|B\rMSA|AA|2"]
        );
    }

    #[test]
    fn an_empty_field_has_no_repetitions() {
        // R7: a field the sender left empty has zero repetitions, which is
        // what separates "not sent" from a repetition that is present and
        // blank. Empty positions below the field level are always kept,
        // because position is what gives a value meaning.
        let message = parse("MSH|^~\\&|LAB\rPID||A|A~~B|~|^^C|A&&B").unwrap();
        let pid = message.segment("PID").unwrap();

        assert_eq!(pid.field(1).unwrap().repetitions.len(), 0); // `||`
        assert_eq!(pid.field(2).unwrap().repetitions.len(), 1); // `A`
        assert_eq!(pid.field(3).unwrap().repetitions.len(), 3); // `A~~B`
        assert_eq!(pid.field(4).unwrap().repetitions.len(), 2); // `~`
        assert_eq!(
            pid.field(5)
                .unwrap()
                .repetition(1)
                .unwrap()
                .components
                .len(),
            3 // `^^C`
        );
        assert_eq!(
            pid.field(6)
                .unwrap()
                .component(1)
                .unwrap()
                .subcomponents
                .len(),
            3 // `A&&B`
        );

        // An empty field is empty but not null, and it still writes back as
        // the empty position it was.
        assert!(pid.field(1).unwrap().is_empty());
        assert!(!pid.field(1).unwrap().is_null());
        assert_eq!(message.to_er7(), "MSH|^~\\&|LAB\rPID||A|A~~B|~|^^C|A&&B");
    }

    #[test]
    fn splits_plain_concatenated_messages() {
        let text = "MSH|^~\\&|A\rMSH|^~\\&|B\n";
        assert_eq!(split_messages(text), vec!["MSH|^~\\&|A", "MSH|^~\\&|B"]);
        assert_eq!(split_messages(""), Vec::<&str>::new());
    }

    #[test]
    fn batch_slices_preserve_the_bytes_between_surviving_segments() {
        let first = "MSH|^~\\&|α\r\n\u{2003}\nNTE|café ";
        let second = "MSH|^~\\&|β\nNTE|東京";
        let batch = format!("\u{feff}\r\nFHS|^~\\&\r{first}\r\n \n{second}\rBTS|2");
        assert_eq!(split_messages(&batch), [first, second]);
    }

    #[test]
    fn keeps_a_headerless_first_message_for_parse_to_reject() {
        let text = "PID|1\rMSH|^~\\&|A";
        assert_eq!(split_messages(text), vec!["PID|1", "MSH|^~\\&|A"]);
        assert!(parse(split_messages(text)[0]).is_err());
    }

    #[test]
    fn does_not_mistake_a_local_segment_for_an_envelope() {
        let text = "MSH|^~\\&|A\rBTSX|1";
        assert_eq!(split_messages(text), vec![text]);
    }

    #[test]
    fn reads_messages_one_at_a_time_from_a_bufread() {
        use std::io::Cursor;

        let batch = "FHS|^~\\&|F\rBHS|^~\\&|B\r\
                     MSH|^~\\&|A\rMSA|AA|1\r\
                     MSH|^~\\&|B\rMSA|AA|2\r\
                     BTS|2\rFTS|1";
        let mut messages = read_messages(Cursor::new(batch));
        assert_eq!(messages.next().unwrap().unwrap(), "MSH|^~\\&|A\rMSA|AA|1");
        assert_eq!(messages.next().unwrap().unwrap(), "MSH|^~\\&|B\rMSA|AA|2");
        assert!(messages.next().is_none());
        // Exhausted stays exhausted, rather than trying the underlying
        // reader again.
        assert!(messages.next().is_none());
    }

    #[test]
    fn read_messages_matches_split_messages_on_every_batch_shape() {
        use std::io::Cursor;

        // R27: same rules as R21, so the same batch shapes other tests in
        // this file already exercise for `split_messages` must parse to the
        // same trees here — modulo which byte sits between segments, which
        // `parse` never sees since it is a terminator either way.
        let batches = [
            "FHS|^~\\&|F\rBHS|^~\\&|B\rMSH|^~\\&|A\rMSA|AA|1\rMSH|^~\\&|B\rMSA|AA|2\rBTS|2\rFTS|1",
            "MSH|^~\\&|A\rMSH|^~\\&|B\n",
            "PID|1\rMSH|^~\\&|A",
            "MSH|^~\\&|A\rBTSX|1",
            "MSH|^~\\&|A\nPID|1\r\nOBX|1\rMSH|^~\\&|B\r\nPID|2",
            "MSH|^~\\&|A\rPID|1",
            "\u{feff}MSH|^~\\&|A\rPID|1",
        ];

        for batch in batches {
            let expected: Vec<Result<Message, Error>> =
                split_messages(batch).into_iter().map(parse).collect();
            let actual: Vec<Result<Message, Error>> = read_messages(Cursor::new(batch))
                .map(|source| parse(&source.expect("no I/O error over an in-memory buffer")))
                .collect();
            assert_eq!(actual, expected, "for {batch:?}");
        }
    }

    #[test]
    fn interrupted_reads_preserve_the_partial_message() {
        use std::io::{BufReader, Read};

        struct InterruptOnce(bool);
        impl Read for InterruptOnce {
            fn read(&mut self, _: &mut [u8]) -> io::Result<usize> {
                if std::mem::take(&mut self.0) {
                    Err(io::ErrorKind::Interrupted.into())
                } else {
                    Ok(0)
                }
            }
        }

        let batch = "\u{feff}MSH|^~\\&|A\r\nNTE|東京\rMSH|^~\\&|B";
        for offset in 0..=batch.len() {
            let (before, after) = batch.as_bytes().split_at(offset);
            let source = before.chain(InterruptOnce(true)).chain(after);
            let messages = read_messages(BufReader::new(source)).collect::<io::Result<Vec<_>>>();
            assert_eq!(
                messages.unwrap(),
                ["MSH|^~\\&|A\rNTE|東京", "MSH|^~\\&|B"],
                "offset {offset}"
            );
        }
    }

    #[test]
    fn the_first_eof_finishes_the_batch() {
        use std::io::{BufReader, Read};

        struct EofOnce(bool);
        impl Read for EofOnce {
            fn read(&mut self, _: &mut [u8]) -> io::Result<usize> {
                assert!(std::mem::take(&mut self.0), "read again after EOF");
                Ok(0)
            }
        }

        for batch in [
            "",
            "FTS|1",
            "MSH|^~\\&|A\r",
            "MSH|^~\\&|A\rNTE|last",
            "MSH|^~\\&|A\rMSH|^~\\&|B",
        ] {
            let source = batch.as_bytes().chain(EofOnce(true));
            let mut messages = read_messages(BufReader::new(source));
            let actual = messages.by_ref().collect::<io::Result<Vec<_>>>().unwrap();
            assert_eq!(actual, split_messages(batch));
            assert!(messages.next().is_none());
        }
    }

    #[test]
    fn an_io_error_ends_the_iteration_for_good() {
        use std::io::{BufReader, Read};

        /// A `Read` that yields real bytes once, then fails forever —
        /// standing in for a socket that drops mid-message.
        struct FailAfter {
            data: Vec<u8>,
            pos: usize,
        }
        impl Read for FailAfter {
            fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
                if self.pos >= self.data.len() {
                    return Err(io::Error::other("boom"));
                }
                let n = buf.len().min(self.data.len() - self.pos);
                buf[..n].copy_from_slice(&self.data[self.pos..self.pos + n]);
                self.pos += n;
                Ok(n)
            }
        }

        let reader = BufReader::new(FailAfter {
            data: b"MSH|^~\\&|A\r".to_vec(),
            pos: 0,
        });
        let mut messages = read_messages(reader);
        assert!(messages.next().unwrap().is_err());
        assert!(messages.next().is_none());
    }

    #[test]
    fn invalid_utf8_is_reported_as_an_io_error() {
        use std::io::Cursor;

        let mut bytes = b"MSH|^~\\&|A\r".to_vec();
        bytes.push(0xFF); // not a valid UTF-8 sequence on its own
        bytes.push(b'\r');
        let mut messages = read_messages(Cursor::new(bytes));
        let error = messages
            .next()
            .expect("one message result")
            .expect_err("the message contains invalid UTF-8");
        assert_eq!(error.kind(), io::ErrorKind::InvalidData);
        assert!(messages.next().is_none());
    }

    #[test]
    fn max_message_bytes_bounds_lines_and_messages() {
        use std::io::Cursor;

        // Exact limit succeeds.
        let one = "MSH|^~\\&|A\rPID|1";
        let ok: Vec<_> = read_messages(Cursor::new(one))
            .with_max_message_bytes(one.len())
            .collect::<io::Result<Vec<_>>>()
            .unwrap();
        assert_eq!(ok, [one]);

        // Multi-line message exceeding limit fails and fuses.
        let mut multi = read_messages(Cursor::new(one)).with_max_message_bytes(one.len() - 1);
        assert_eq!(
            multi.next().unwrap().unwrap_err().kind(),
            io::ErrorKind::InvalidData
        );
        assert!(multi.next().is_none());

        // Single unterminated line exceeding limit fails without reading further.
        let mut single =
            read_messages(Cursor::new("MSH|^~\\&|ABCDEFGHIJKLMNOP")).with_max_message_bytes(10);
        assert_eq!(
            single.next().unwrap().unwrap_err().kind(),
            io::ErrorKind::InvalidData
        );
        assert!(single.next().is_none());
    }

    #[test]
    fn non_ascii_local_segment_is_not_treated_as_batch_envelope() {
        let wire = "MSH|^~\\&|A\rBTSé|1\rPID|1";
        assert_eq!(split_messages(wire), [wire]);
    }
}
