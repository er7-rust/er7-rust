//! The engine: applying a policy to a message, and reporting what changed.
//!
//! A [`Redactor`] is the only thing in this crate that edits a message. It
//! walks the tree once per rule, in order, and then once more where the
//! policy rejects by default, rewriting leaf text and leaving the shape
//! alone.
//!
//! Specified by spec §2 (the model), §4 (what is preserved), and §8 (the
//! report).

use std::borrow::Cow;
use std::collections::{HashMap, HashSet};
use std::fmt;

use er7::message::NULL;
use er7::{Component, Field, Message, Path, Repetition, Segment, Separators, Subcomponent};

use crate::{Action, Error, Policy, Posture, Unrecognised};

/// True when `id` has the standard segment-ID shape: an uppercase ASCII
/// letter, then two uppercase ASCII letters or digits (`PID`, `OBX`,
/// `ZP1`).
///
/// Any other ID is sender text, which `er7` keeps as data, so a crafted or
/// broken message can carry patient detail in it. [`shareable_path`]
/// uses this to decide which IDs it may copy (D26, spec §10.3).
///
/// Example:
///
/// ```
/// use er7_redact::is_standard_segment_id;
///
/// assert!(is_standard_segment_id("PID"));
/// assert!(is_standard_segment_id("ZP1"));
/// assert!(!is_standard_segment_id("ZSMITHJOHN"));
/// assert!(!is_standard_segment_id("pid"));
/// ```
#[must_use]
pub fn is_standard_segment_id(id: &str) -> bool {
    match id.as_bytes() {
        [first, rest @ ..] if rest.len() == 2 => {
            first.is_ascii_uppercase()
                && rest
                    .iter()
                    .all(|b| b.is_ascii_uppercase() || b.is_ascii_digit())
        }
        _ => false,
    }
}

/// `path`, written so that it is safe to share: a standard segment ID is
/// kept, and any other becomes `<segment-label-N>`, where `N` numbers the
/// distinct non-standard IDs of `message` in order of first appearance
/// (D26, spec §10.3).
///
/// Use this before putting a [`Change::path`] or a
/// [`Redactor::uncovered`] path into a ticket or a log. Those keep the ID
/// as sent, so that they name the segment the caller holds. A path whose
/// non-standard ID is not in `message` is written as `<segment-label>`.
///
/// Example:
///
/// ```
/// use er7::Path;
/// use er7_redact::shareable_path;
///
/// let message = er7::parse("MSH|^~\\&|LAB\rZSMITHJOHN|x\rPID|1")?;
/// let path = Path::parse("ZSMITHJOHN[1]-1[1].1.1")?;
/// assert_eq!(shareable_path(&path, &message), "<segment-label-1>[1]-1[1].1.1");
/// let path = Path::parse("PID[1]-1[1].1.1")?;
/// assert_eq!(shareable_path(&path, &message), "PID[1]-1[1].1.1");
/// # Ok::<(), er7::Error>(())
/// ```
#[must_use]
pub fn shareable_path(path: &Path, message: &Message) -> String {
    path_formatter(message)(path)
}

/// Format paths from one message using the labels defined by [`shareable_path`].
/// Paths are yielded in input order. The iterator scans the message for
/// labels at most once, when it first encounters a non-standard segment ID.
///
/// ```
/// # fn main() -> Result<(), er7::Error> {
/// let message = er7::parse("MSH|^~\\&|LAB\rZLOCAL|x\rZOTHER|y")?;
/// let paths = [er7::Path::parse("ZOTHER-1")?, er7::Path::parse("ZLOCAL-1")?];
/// let labels: Vec<_> = er7_redact::shareable_paths(&paths, &message).collect();
/// assert_eq!(labels, ["<segment-label-2>-1", "<segment-label-1>-1"]);
/// # Ok(())
/// # }
/// ```
pub fn shareable_paths<'a>(
    paths: impl IntoIterator<Item = &'a Path>,
    message: &Message,
) -> impl Iterator<Item = String> {
    paths.into_iter().map(path_formatter(message))
}

/// Assign ordinals in message order, including IDs absent from the report.
fn nonstandard_ids(message: &Message) -> HashMap<&str, usize> {
    let mut ids = HashMap::new();
    for segment in &message.segments {
        if !is_standard_segment_id(&segment.name) {
            #[expect(
                clippy::arithmetic_side_effects,
                reason = "RCA-EXC-2: a map holds far fewer than usize::MAX entries"
            )]
            let next = ids.len() + 1;
            ids.entry(segment.name.as_str()).or_insert(next);
        }
    }
    ids
}

/// The name a path gives each segment of `message`: the segment's own, or,
/// if `shareable`, the label [`shareable_path`] would put in its place.
fn segment_labels(message: &Message, shareable: bool) -> Vec<Cow<'_, str>> {
    let ids = if shareable {
        nonstandard_ids(message)
    } else {
        HashMap::new()
    };
    message
        .segments
        .iter()
        .map(|segment| match ids.get(segment.name.as_str()) {
            Some(number) => Cow::Owned(numbered_label(*number)),
            None => Cow::Borrowed(segment.name.as_str()),
        })
        .collect()
}

/// What stands for the `number`th distinct non-standard ID of a message.
fn numbered_label(number: usize) -> String {
    format!("<segment-label-{number}>")
}

fn path_formatter(message: &Message) -> impl FnMut(&Path) -> String {
    let mut ids = None;
    move |path| {
        if is_standard_segment_id(&path.segment) {
            return path.to_string();
        }
        let ids = ids.get_or_insert_with(|| nonstandard_ids(message));
        let segment = match ids.get(path.segment.as_str()) {
            Some(number) => numbered_label(*number),
            None => "<segment-label>".to_string(),
        };
        Path { segment, ..*path }.to_string()
    }
}

/// One leaf's coordinates: the segment's index in the message, then the
/// 1-based field, repetition, component, and subcomponent numbers.
type Position = (usize, usize, usize, usize, usize);

/// One position a redaction changed, and what changed it.
///
/// The path is fully qualified — every index present, even where it would
/// be unambiguous — so that a row is a valid `er7 --query` argument and an
/// audit trail nobody has to interpret (spec §8.3).
///
/// A change carries **no values** (D13): not the text that was there, and
/// not the text that replaced it. A log line quoting the old value puts
/// the patient's name into the log, the scrollback, and the CI transcript
/// (spec §8.2).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Change {
    /// Where it happened, e.g. `PID[1]-5[1].2.1`.
    pub path: Path,
    /// What happened there.
    pub action: Action,
}

impl fmt::Display for Change {
    /// The path and the action, separated by one space.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} {}", self.path, self.action)
    }
}

/// What a redaction did: one entry per position that changed.
///
/// Entries are in the order the changes were made — rule by rule, and in
/// message order within each rule (spec §8.4). A rule that matched nothing
/// contributes none, and neither does an [`Action::Keep`], an empty leaf,
/// or a null one.
///
/// Example:
///
/// ```
/// # fn main() -> Result<(), er7_redact::Error> {
/// use er7_redact::{Action, Policy, Redactor};
///
/// let mut message = er7::parse("MSH|^~\\&|LAB\rPID|1||9||SMITH^JOHN")?;
/// let policy = Policy::accept_all().with("PID-5", Action::redacted())?;
/// let report = Redactor::new(policy).redact(&mut message)?;
///
/// // One row per leaf that actually changed.
/// let rows: Vec<String> = report.changes.iter().map(|c| c.to_string()).collect();
/// assert_eq!(rows, [
///     "PID[1]-5[1].1.1 replace REDACTED",
///     "PID[1]-5[1].2.1 replace REDACTED",
/// ]);
/// # Ok(())
/// # }
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Report {
    /// The changes, in the order they were made.
    pub changes: Vec<Change>,
}

impl Report {
    /// True when nothing changed — which means either that the message
    /// carried none of the positions the policy names, or that the policy
    /// is wrong. The crate does not presume to say which (spec §2.5).
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.changes.is_empty()
    }

    /// How many positions changed.
    #[must_use]
    pub fn len(&self) -> usize {
        self.changes.len()
    }
}

impl fmt::Display for Report {
    /// One change per line. See [`Change`] for the row format.
    ///
    /// Note that `Change::path` preserves segment IDs as sent, including
    /// non-standard ones. Before pasting a report into a ticket or log, use
    /// [`shareable_paths`] or [`Redactor::redact_with_shareable_report`] so
    /// non-standard segment IDs are replaced with numbered placeholders (D26).
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for change in &self.changes {
            writeln!(f, "{change}")?;
        }
        Ok(())
    }
}

/// A policy, plus the key its pseudonyms are derived from.
///
/// Example:
///
/// ```
/// # fn main() -> Result<(), er7_redact::Error> {
/// use er7_redact::{Policy, Redactor};
///
/// let text = "MSH|^~\\&|LAB\rPID|1||PATID1234||EVERYWOMAN^EVE||19610615|F";
/// let mut message = er7::parse(text)?;
///
/// let redactor = Redactor::new(Policy::patient_identifiers()).with_key(42);
/// let report = redactor.redact(&mut message)?;
///
/// assert_eq!(message.query("PID-5")?.as_deref(), Some("REDACTED^REDACTED"));
/// assert_eq!(message.query("PID-7")?.as_deref(), Some("1961"));
/// assert_eq!(report.len(), 4);
///
/// // The same key maps the same identifier the same way, in every message.
/// let mut other = er7::parse("MSH|^~\\&|LAB\rPID|1||PATID1234")?;
/// redactor.redact(&mut other)?;
/// assert_eq!(other.query("PID-3")?, message.query("PID-3")?);
/// # Ok(())
/// # }
/// ```
#[derive(Clone, PartialEq, Eq)]
pub struct Redactor {
    policy: Policy,
    key: u64,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum ReportMode {
    Original,
    Shareable,
    Omit,
}

impl fmt::Debug for Redactor {
    /// Prints the policy while redacting `key` so debug logs never disclose
    /// a caller's pseudonym or custom-action key.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Redactor")
            .field("policy", &self.policy)
            .field("key", &"<redacted>")
            .finish()
    }
}

impl Redactor {
    /// A redactor for this policy, with the default pseudonym key `0`.
    #[must_use]
    pub fn new(policy: Policy) -> Redactor {
        Redactor { policy, key: 0 }
    }

    /// Set the pseudonym key (spec §7.2).
    ///
    /// Pseudonyms are deterministic for a given key and decoded value, so
    /// two data sets redacted under the same key can be joined on them. A
    /// different key changes every pseudonym, but that is no assurance the
    /// data sets cannot be linked through the fields left in place. The key is a
    /// number in a configuration file, not a managed secret — read spec
    /// §7.3 before treating it as one.
    #[must_use]
    pub fn with_key(mut self, key: u64) -> Redactor {
        self.key = key;
        self
    }

    /// The policy this redactor applies.
    #[must_use]
    pub fn policy(&self) -> &Policy {
        &self.policy
    }

    /// The pseudonym key.
    #[must_use]
    pub fn key(&self) -> u64 {
        self.key
    }

    /// What to write in place of `payload`, which did not parse as ER7
    /// (D21, spec §2.8).
    ///
    /// `Ok(None)` means the policy **refuses** it: nothing should be
    /// written, and the caller reports that the payload did not parse. That
    /// is not an error this crate raises, so the caller decides what a
    /// refusal costs. The CLI makes it a diagnostic and exit 1 (spec
    /// §10.4).
    ///
    /// # Errors
    ///
    /// [`Error::NoReplacement`] if the policy applies an action that
    /// writes nothing (`Keep`, `Null`, or a custom action returning
    /// `None`). [`Policy::on_unrecognised`] accepts `Null` and a custom
    /// action; `Keep` gets there only through the public `unrecognised`
    /// field. The payload is never returned in that case:
    /// writing it would be a silent fail-open (RCA-IN-2, RCA-IN-6).
    ///
    /// `Some(text)` is the payload itself where the policy passes it
    /// through, or the policy's action applied to the whole payload as if
    /// it were one value.
    ///
    /// Example:
    ///
    /// ```
    /// use er7_redact::{Action, Policy, Redactor, Unrecognised};
    ///
    /// let junk = "not a message";
    ///
    /// // The curated policies refuse a payload they cannot read.
    /// assert_eq!(Redactor::default().unrecognised(junk).unwrap(), None);
    ///
    /// // The bare postures each do what their name says.
    /// assert_eq!(
    ///     Redactor::new(Policy::accept_all()).unrecognised(junk).unwrap().as_deref(),
    ///     Some("not a message"),
    /// );
    /// assert_eq!(
    ///     Redactor::new(Policy::reject_all()).unrecognised(junk).unwrap().as_deref(),
    ///     Some("*************"),
    /// );
    ///
    /// // And any of it is overridable.
    /// let policy = Policy::accept_all().on_unrecognised(Unrecognised::Apply(Action::redacted()));
    /// assert_eq!(
    ///     Redactor::new(policy).unrecognised(junk).unwrap().as_deref(),
    ///     Some("REDACTED"),
    /// );
    /// ```
    pub fn unrecognised(&self, payload: &str) -> Result<Option<String>, Error> {
        match &self.policy.unrecognised {
            Unrecognised::Refuse => Ok(None),
            Unrecognised::Pass => Ok(Some(payload.to_string())),
            // An action that writes nothing cannot stand in for the
            // payload, and keeping the payload would leak it: fail
            // closed (RCA-IN-2, RCA-IN-6). `Policy::on_unrecognised`
            // normalises `Keep` to `Pass`, but leaves `Null` and custom
            // actions returning `None` as they are, to fail closed here.
            Unrecognised::Apply(action) => match action.apply(payload, self.key) {
                Some(text) => Ok(Some(text)),
                None => Err(Error::NoReplacement {
                    action: action.to_string(),
                }),
            },
        }
    }

    /// Redact `message` in place, and report what changed.
    ///
    /// A rule that matches nothing does nothing, a position that is not
    /// there is not created, and an empty or null leaf is left alone.
    ///
    /// # Errors
    ///
    /// [`Error::NoOutput`] if an action writes nothing for a leaf that
    /// carries text and is not a `Keep` (a custom action returning
    /// `None`). Leaving the text in place would be a silent fail-open, so
    /// the whole call fails closed (spec §9.2; RCA-IN-2, RCA-IN-6).
    ///
    /// [`Error::NullUnrepresentable`] if a `null` would be written into
    /// a message that uses `"` as a delimiter, where the two quotes would
    /// be structure and shift every later value (D25). On
    /// error `message` is left exactly as it was passed in: unredacted, so
    /// the caller must not write it out.
    pub fn redact(&self, message: &mut Message) -> Result<Report, Error> {
        self.apply_policy(message, ReportMode::Original)
    }

    /// Redact `message` in place, as [`Redactor::redact`] does, with a report
    /// that is safe to share as it stands (spec §8.6).
    ///
    /// Each path has what [`shareable_path`] would write: a segment ID that is
    /// not standard is replaced with a numbered label (D26). No row holds a
    /// copy of the sender's ID, so a long one cannot make the report far larger
    /// than the message.
    ///
    /// Such a path names no segment of the message. To look a position up, use
    /// [`Redactor::redact`].
    ///
    /// Example:
    ///
    /// ```
    /// # fn main() -> Result<(), er7_redact::Error> {
    /// use er7_redact::{Policy, Redactor};
    ///
    /// let redactor = Redactor::new(Policy::parse("reject clear")?);
    /// let mut message = er7::parse("MSH|^~\\&\rZSMITHJOHN|x")?;
    /// let report = redactor.redact_with_shareable_report(&mut message)?;
    /// assert_eq!(
    ///     report.to_string(),
    ///     "<segment-label-1>[1] clear\n<segment-label-1>[1]-1[1].1.1 clear\n",
    /// );
    /// # Ok(())
    /// # }
    /// ```
    ///
    /// # Errors
    ///
    /// As [`Redactor::redact`]. On error `message` is left exactly as it
    /// was passed in: unredacted, so the caller must not write it out.
    pub fn redact_with_shareable_report(&self, message: &mut Message) -> Result<Report, Error> {
        self.apply_policy(message, ReportMode::Shareable)
    }

    /// Redact `message` in place, as [`Redactor::redact`] does, without
    /// building the report (spec §8.6).
    ///
    /// Every row of a report owns a copy of its segment's name. A message
    /// whose sender put long text there can make the report far larger than
    /// the message, so use this when nobody will read it.
    ///
    /// Example:
    ///
    /// ```
    /// # fn main() -> Result<(), er7_redact::Error> {
    /// use er7_redact::{Policy, Redactor};
    ///
    /// let redactor = Redactor::new(Policy::patient_identifiers());
    /// let mut message = er7::parse("MSH|^~\\&|LAB\rPID|1||9||SMITH^JOHN")?;
    /// let mut same = message.clone();
    ///
    /// redactor.redact_without_report(&mut message)?;
    /// redactor.redact(&mut same)?;
    /// assert_eq!(message, same);
    /// # Ok(())
    /// # }
    /// ```
    ///
    /// # Errors
    ///
    /// As [`Redactor::redact`]. On error `message` is left exactly as it
    /// was passed in: unredacted, so the caller must not write it out.
    pub fn redact_without_report(&self, message: &mut Message) -> Result<(), Error> {
        self.apply_policy(message, ReportMode::Omit).map(drop)
    }

    // Only commit the copy once every action succeeds, in every report mode.
    fn apply_policy(&self, message: &mut Message, mode: ReportMode) -> Result<Report, Error> {
        let mut work = message.clone();
        let labels = segment_labels(message, mode == ReportMode::Shareable);
        let changes = (mode != ReportMode::Omit).then(Vec::new);
        let changes = self.redact_in_place(message, &mut work, &labels, changes)?;
        *message = work;
        Ok(Report {
            changes: changes.into_iter().flatten().collect(),
        })
    }

    /// The pass behind [`Redactor::redact`], which may leave `message`
    /// part-redacted when it fails. It adds a row to `changes` for each
    /// change, if the caller wants them, with the segment's name from `labels`.
    fn redact_in_place(
        &self,
        original: &Message,
        message: &mut Message,
        labels: &[Cow<'_, str>],
        changes: Option<Vec<Change>>,
    ) -> Result<Option<Vec<Change>>, Error> {
        // Each segment's name and occurrence as it arrived, so that a change
        // can be labelled with the path that names it.
        let counts = segment_occurrences(original);
        #[expect(
            clippy::indexing_slicing,
            reason = "RCA-EXC-2: the copy being redacted keeps the segments of the original, and labels and counts have one entry for each"
        )]
        let at = |index: usize| At {
            name: &original.segments[index].name,
            label: &labels[index],
            index,
            occurrence: counts[index],
        };

        // A policy built through its public fields can still spell the
        // accepting posture as Reject(Keep), which the builder normalises.
        let fallback = match &self.policy.posture {
            Posture::Accept | Posture::Reject(Action::Keep) => None,
            Posture::Reject(action) => Some(action),
        };
        let mut pass = Pass {
            key: self.key,
            separators: message.separators,
            named: HashSet::new(),
            named_segments: HashSet::new(),
            rule_segments: self
                .policy
                .rules
                .iter()
                .map(|rule| rule.path.segment.as_str())
                .collect(),
            original_segments: original.segments.iter().map(|s| s.name.as_str()).collect(),
            pending_names: Vec::new(),
            changes,
            known: KnownValues::default(),
            original,
            collect: fallback.is_none() && self.policy.search_known_values,
        };

        for rule in &self.policy.rules {
            for (index, segment) in message.segments.iter_mut().enumerate() {
                let at = at(index);
                if !matches_segment(&rule.path, at.name, at.occurrence) {
                    continue;
                }
                pass.named_segments.insert(index);
                pass.segment(segment, at, &rule.path, &rule.action)?;
            }
        }

        if let Some(action) = fallback {
            for (index, segment) in message.segments.iter_mut().enumerate() {
                pass.reject_the_rest(segment, at(index), action)?;
            }
        } else if pass.collect {
            // D23: only an accepting posture leaves unnamed text to sweep.
            for (index, segment) in message.segments.iter_mut().enumerate() {
                pass.sweep_known_values(segment, at(index))?;
            }
        }

        pass.finish_segment_names(message, at, fallback);
        Ok(pass.changes)
    }

    /// Every leaf that carries text, and every non-standard segment name,
    /// that is named by no rule in this
    /// policy — the inverse of redaction: not what changed, but what a
    /// rule never looked at (D22, spec §2.9).
    ///
    /// Independent of the policy's posture: this reports what no *rule*
    /// names, not what the policy will eventually do about it. Under an
    /// accepting default, text at these positions survives unless the
    /// known-value sweep finds a match.
    /// Under a rejecting default it is what the posture is about to blank
    /// on the caller's behalf; reporting it here is not a defect.
    ///
    /// Inspects the supplied message using rule paths alone. All original
    /// leaves beneath a field-level null rule count as covered. Custom
    /// actions run only when applying the policy.
    ///
    /// A leaf **carries text** when it is neither empty nor the explicit
    /// null (D3, D4) — the same test a rejecting posture already applies
    /// before it acts. Paths are fully qualified and in message order,
    /// the same convention [`Change::path`] uses.
    ///
    /// Example:
    ///
    /// ```
    /// # fn main() -> Result<(), er7_redact::Error> {
    /// use er7_redact::{Policy, Redactor};
    ///
    /// let message = er7::parse(
    ///     "MSH|^~\\&|LAB\rPID|1||9||SMITH^JOHN\rNTE|1||spoke with the patient",
    /// )?;
    /// let redactor = Redactor::new(Policy::patient_identifiers());
    ///
    /// let gaps: Vec<String> = redactor
    ///     .uncovered(&message)
    ///     .iter()
    ///     .map(std::string::ToString::to_string)
    ///     .collect();
    ///
    /// // The default policy names PID-5 (patient name) and PID-3.1
    /// // (patient ID) — neither is a gap.
    /// assert!(!gaps.iter().any(|path| path.starts_with("PID[1]-5")));
    /// assert!(!gaps.contains(&"PID[1]-3[1].1.1".to_string()));
    ///
    /// // It names no free text, and no set ID (spec §5.4) — both are gaps.
    /// assert!(gaps.contains(&"NTE[1]-3[1].1.1".to_string()));
    /// assert!(gaps.contains(&"PID[1]-1[1].1.1".to_string()));
    /// # Ok(())
    /// # }
    /// ```
    #[must_use]
    pub fn uncovered(&self, message: &Message) -> Vec<Path> {
        self.uncovered_as(message, &segment_labels(message, false))
    }

    /// The positions [`Redactor::uncovered`] gives, in paths that are safe to
    /// share and hold no copy of a non-standard segment ID, as in
    /// [`Redactor::redact_with_shareable_report`] (spec §8.6).
    ///
    /// Example:
    ///
    /// ```
    /// # fn main() -> Result<(), er7_redact::Error> {
    /// use er7_redact::{Policy, Redactor};
    ///
    /// let message = er7::parse("MSH|^~\\&\rZSMITHJOHN|x")?;
    /// let gaps = Redactor::new(Policy::accept_all()).shareable_uncovered(&message);
    /// assert_eq!(gaps[0].to_string(), "<segment-label-1>[1]");
    /// # Ok(())
    /// # }
    /// ```
    #[must_use]
    pub fn shareable_uncovered(&self, message: &Message) -> Vec<Path> {
        self.uncovered_as(message, &segment_labels(message, true))
    }

    /// The walk behind [`Redactor::uncovered`], with each segment's name from
    /// `labels`.
    fn uncovered_as(&self, message: &Message, labels: &[Cow<'_, str>]) -> Vec<Path> {
        let mut gaps = Vec::new();
        for (index, ((segment, occurrence), label)) in message
            .segments
            .iter()
            .zip(segment_occurrences(message))
            .zip(labels)
            .enumerate()
        {
            let rules: Vec<&Path> = self
                .policy
                .rules
                .iter()
                .map(|rule| &rule.path)
                .filter(|path| matches_segment(path, &segment.name, occurrence))
                .collect();
            // The name of a non-standard segment is sender text too, judged
            // as the rejecting pass judges it.
            if rules.is_empty()
                && !is_standard_segment_id(&segment.name)
                && !segment.name.is_empty()
                && !is_explicit_null(segment.name == NULL, &message.separators)
            {
                gaps.push(Path {
                    segment: label.to_string(),
                    segment_occurrence: Some(occurrence),
                    field: None,
                    repetition: None,
                    component: None,
                    subcomponent: None,
                });
            }
            let header = segment.is_header();
            for (field, node) in (1_usize..).zip(&segment.fields) {
                if is_delimiter_field(header, index, field) {
                    continue;
                }
                for (rep, node) in (1_usize..).zip(&node.repetitions) {
                    for (component, node) in (1_usize..).zip(&node.components) {
                        for (sub, leaf) in (1_usize..).zip(&node.subcomponents) {
                            if leaf.is_empty()
                                || is_explicit_null(leaf.is_null(), &message.separators)
                            {
                                continue;
                            }
                            let covered = rules.iter().any(|path| {
                                path.field.is_none_or(|n| n == field)
                                    && path.repetition.is_none_or(|n| n == rep)
                                    && path.component.is_none_or(|n| n == component)
                                    && path.subcomponent.is_none_or(|n| n == sub)
                            });
                            if !covered {
                                gaps.push(Path {
                                    segment: label.to_string(),
                                    segment_occurrence: Some(occurrence),
                                    field: Some(field),
                                    repetition: Some(rep),
                                    component: Some(component),
                                    subcomponent: Some(sub),
                                });
                            }
                        }
                    }
                }
            }
        }
        gaps
    }
}

/// What a segment name becomes when its replacement cannot be one (D24).
/// Letters are never delimiters, so it needs no escaping.
const REDACTED_NAME: &str = "REDACTED";

/// Pick `REDACTED`, or `REDACTED2`, `REDACTED3`, … when earlier names collide
/// with an existing or rule-named segment ID.
fn placeholder_segment_name(reserved: &HashSet<&str>) -> String {
    if !reserved.contains(REDACTED_NAME) {
        return REDACTED_NAME.to_string();
    }
    let mut suffix = 2usize;
    loop {
        let candidate = format!("{REDACTED_NAME}{suffix}");
        if !reserved.contains(candidate.as_str()) {
            return candidate;
        }
        #[expect(
            clippy::arithmetic_side_effects,
            reason = "RCA-EXC-2: at most one more suffix is tried than there are reserved names"
        )]
        {
            suffix += 1;
        }
    }
}

/// The name for a segment that `action` cannot name. Applying `action` to it
/// again changes nothing, so a second pass keeps it (D10, spec §4.4).
///
/// Only an action that reads the old text can disagree with `REDACTED`. A
/// custom action is not asked, since calling it may have effects.
fn placeholder_for(action: &Action, reserved: &HashSet<&str>, separators: &Separators) -> String {
    let spelled = |text: String| {
        let name = er7::escape::escape(&action.apply(&text, 0)?, separators).into_owned();
        can_name_a_segment(&name).then_some(name)
    };
    let free = |name: &String| !reserved.contains(name.as_str());
    let settled = match action {
        // Each length is a different name, so one of them is free. Only a
        // blank mask cannot be a name, and then none of them can.
        Action::Mask(_) => (0..=reserved.len())
            .map_while(|extra| spelled(format!("{REDACTED_NAME}{}", "D".repeat(extra))))
            .find(free),
        // Three characters of `REDACTED` would look like a standard name.
        Action::First(_) | Action::Last(_) => [REDACTED_NAME, "RE"]
            .into_iter()
            .map(str::to_string)
            .chain(('A'..='Z').map(String::from))
            .filter_map(spelled)
            .find(free),
        _ => None,
    };
    settled.unwrap_or_else(|| placeholder_segment_name(reserved))
}

/// Whether `name` stays an ordinary segment name when the message is read
/// again. A blank one would drop, one that starts with a byte order mark or a
/// header's name could become a header, and a standard one could be another
/// segment (D1, spec §4.4).
fn can_name_a_segment(name: &str) -> bool {
    let run = name.split(|c: char| !c.is_alphanumeric()).next();
    !name.trim().is_empty()
        && !name.starts_with('\u{feff}')
        && !matches!(run, Some("MSH" | "FHS" | "BHS" | "BTS" | "FTS"))
        && !is_standard_segment_id(name)
}

fn leaf_carries_text(leaf: &Subcomponent, separators: &Separators) -> bool {
    !leaf.is_empty() && !is_explicit_null(leaf.is_null(), separators)
}

fn component_carries_text(component: &Component, separators: &Separators) -> bool {
    component
        .subcomponents
        .iter()
        .any(|leaf| leaf_carries_text(leaf, separators))
}

fn repetition_carries_text(repetition: &Repetition, separators: &Separators) -> bool {
    repetition
        .components
        .iter()
        .any(|component| component_carries_text(component, separators))
}

fn field_carries_text(field: &Field, separators: &Separators) -> bool {
    field
        .repetitions
        .iter()
        .any(|repetition| repetition_carries_text(repetition, separators))
}

/// True when a node `er7` calls null really is the explicit null here. Where
/// `"` is one of the delimiters, `""` is ordinary sender text (spec §4.3).
fn is_explicit_null(is_null: bool, separators: &Separators) -> bool {
    is_null && !separators.is_delimiter('"')
}

fn matches_segment(path: &Path, name: &str, occurrence: usize) -> bool {
    path.segment == name && path.segment_occurrence.is_none_or(|n| n == occurrence)
}

/// True for delimiter positions that are structure rather than data (D5):
/// field 1 of any header segment (the field separator `er7` writes without a
/// leading delimiter) and field 2 of the first segment (the message's declared
/// encoding characters). Field 2 of a later header segment is unvalidated
/// sender text and remains redactable.
fn is_delimiter_field(header: bool, segment_index: usize, field: usize) -> bool {
    header && (field == 1 || (segment_index == 0 && field == 2))
}

/// One-based occurrence of each segment within those of the same name.
fn segment_occurrences(message: &Message) -> Vec<usize> {
    let mut counts = HashMap::new();
    message
        .segments
        .iter()
        .map(|segment| {
            let count = counts.entry(segment.name.as_str()).or_insert(0);
            #[expect(
                clippy::arithmetic_side_effects,
                reason = "RCA-EXC-2: it counts segments held in a Vec"
            )]
            {
                *count += 1;
            }
            *count
        })
        .collect()
}

impl Default for Redactor {
    /// The curated policy ([`Policy::patient_identifiers`]) with key `0` —
    /// the same thing the command line does when no policy is given.
    fn default() -> Redactor {
        Redactor::new(Policy::patient_identifiers())
    }
}

/// Which segment a walk is in: enough to label a change with its path.
#[derive(Debug, Clone, Copy)]
struct At<'a> {
    /// The segment's name as it arrived.
    name: &'a str,
    /// What a row of the report calls it.
    label: &'a str,
    index: usize,
    occurrence: usize,
}

/// A segment name that its action could not write.
struct PendingName {
    /// The segment.
    index: usize,
    /// Its row in the report, if there is one.
    row: Option<usize>,
    action: Action,
}

/// One run of a policy over one message: the state that outlives a single
/// rule, and the descent that every rule shares.
struct Pass<'m> {
    key: u64,
    separators: Separators,
    /// Every leaf position some rule named, so that a rejecting posture
    /// can skip them. A leaf a `Keep` rule named is in here too — that is
    /// what `Keep` is for, and it is why an accept naming a whole segment
    /// is not narrowed by the posture (spec §2.4, §2.6).
    named: HashSet<Position>,
    /// Segment indices matched by at least one rule, so a rejecting posture
    /// or known-value sweep leaves a policy-named non-standard segment ID
    /// intact while still redacting unnamed non-standard segment names.
    named_segments: HashSet<usize>,
    /// Segment IDs named by any rule in the policy.
    rule_segments: HashSet<&'m str>,
    /// Segment IDs present in the original message.
    original_segments: HashSet<&'m str>,
    /// The segments whose names await a safe placeholder.
    pending_names: Vec<PendingName>,
    /// One row for each change, or `None` when nobody will read them.
    changes: Option<Vec<Change>>,
    /// Every value a rule found at a named position, lowercase, paired
    /// with that rule's own action — first occurrence wins on a repeat.
    /// A `Keep` rule contributes none (D23, spec §2.10).
    known: KnownValues,
    /// The message as it arrived. Known values are collected from here,
    /// not from the copy being redacted, so a later rule never learns an
    /// earlier rule's replacement (D23, spec §2.10).
    original: &'m Message,
    /// Whether to collect known values at all: only when the sweep is on.
    collect: bool,
}

impl Pass<'_> {
    /// Choose the placeholders after all actions have run. Even a sweep hit
    /// or a custom action may have left a later label untouched (§4.4).
    fn finish_segment_names<'a>(
        &mut self,
        message: &mut Message,
        at: impl Fn(usize) -> At<'a>,
        fallback: Option<&Action>,
    ) {
        if self.pending_names.is_empty() && !self.separators.field.is_whitespace() {
            return;
        }
        let mut reserved = self.rule_segments.clone();
        reserved.extend(message.segments.iter().map(|segment| segment.name.as_str()));
        // Segments with the same action share one.
        let mut chosen: Vec<(&Action, String)> = Vec::new();
        for PendingName { action, .. } in &self.pending_names {
            if !chosen.iter().any(|(known, _)| *known == action) {
                let name = placeholder_for(action, &reserved, &self.separators);
                chosen.push((action, name));
            }
        }
        let blank_line = match fallback {
            Some(action) => placeholder_for(action, &reserved, &self.separators),
            None => placeholder_segment_name(&reserved),
        };

        // Drop the row of a segment that already had the chosen name, and
        // keep every other one where it was.
        let mut unchanged = HashSet::new();
        for pending in &self.pending_names {
            for (_, name) in chosen.iter().filter(|(a, _)| **a == pending.action) {
                #[expect(
                    clippy::indexing_slicing,
                    reason = "RCA-EXC-2: a pending index was read from these segments"
                )]
                let (segment, sent) = (
                    &mut message.segments[pending.index],
                    &self.original.segments[pending.index],
                );
                segment.name.clone_from(name);
                if sent.name == *name {
                    unchanged.extend(pending.row);
                }
            }
        }
        if let Some(changes) = &mut self.changes
            && !unchanged.is_empty()
        {
            let mut row = 0..;
            changes.retain(|_| row.next().is_none_or(|row| !unchanged.contains(&row)));
        }

        for (index, (segment, sent)) in message
            .segments
            .iter_mut()
            .zip(&self.original.segments)
            .enumerate()
        {
            if segment.name.trim().is_empty()
                && segment.to_er7(&self.separators).trim().is_empty()
                && !sent.to_er7(&self.separators).trim().is_empty()
            {
                segment.name.clone_from(&blank_line);
                if let Some(changes) = &mut self.changes {
                    changes.push(Change {
                        path: Path {
                            segment: at(index).label.to_string(),
                            segment_occurrence: Some(at(index).occurrence),
                            field: None,
                            repetition: None,
                            component: None,
                            subcomponent: None,
                        },
                        action: Action::Replace(blank_line.clone()),
                    });
                }
            }
        }
    }

    /// Apply one rule to one segment.
    fn segment(
        &mut self,
        segment: &mut Segment,
        at: At,
        path: &Path,
        action: &Action,
    ) -> Result<(), Error> {
        let header = segment.is_header();
        let numbers: Vec<usize> = match path.field {
            Some(number) => vec![number],
            None => (1..=segment.fields.len()).collect(),
        };
        for number in numbers {
            // D5: the header's delimiter fields are structure, not data.
            if is_delimiter_field(header, at.index, number) {
                continue;
            }
            // D2: a position the message does not carry is not created.
            let Some(field) = segment.field_mut(number) else {
                continue;
            };
            if action == &Action::Null && path.repetition.is_none() && path.component.is_none() {
                // D3, D4: nothing to write over, or already null / only nulls and empties.
                if field_carries_text(field, &self.separators) {
                    self.null_is_writable(at, number, 1, 1, 1)?;
                    self.learn_original(at.index, (number, None, None, None), action);
                    *field = null_field();
                    self.record(at, number, 1, 1, 1, action);
                }
                continue;
            }
            let repetitions: Vec<usize> = match path.repetition {
                Some(number) => vec![number],
                None => (1..=field.repetitions.len()).collect(),
            };
            for repetition in repetitions {
                let Some(node) = field.repetition_mut(repetition) else {
                    continue;
                };
                if action == &Action::Null && path.component.is_none() {
                    if repetition_carries_text(node, &self.separators) {
                        self.null_is_writable(at, number, repetition, 1, 1)?;
                        let place = (number, Some(repetition), None, None);
                        self.learn_original(at.index, place, action);
                        *node = null_repetition();
                        self.record(at, number, repetition, 1, 1, action);
                    }
                    continue;
                }
                self.repetition(node, at, (number, repetition), path, action)?;
            }
        }
        Ok(())
    }

    /// Apply one rule below a repetition.
    fn repetition(
        &mut self,
        repetition: &mut Repetition,
        at: At,
        (field, index): (usize, usize),
        path: &Path,
        action: &Action,
    ) -> Result<(), Error> {
        let numbers: Vec<usize> = match path.component {
            Some(number) => vec![number],
            None => (1..=repetition.components.len()).collect(),
        };
        for number in numbers {
            let Some(component) = repetition.component_mut(number) else {
                continue;
            };
            if action == &Action::Null && path.subcomponent.is_none() {
                if component_carries_text(component, &self.separators) {
                    self.null_is_writable(at, field, index, number, 1)?;
                    let place = (field, Some(index), Some(number), None);
                    self.learn_original(at.index, place, action);
                    *component = null_component();
                    self.record(at, field, index, number, 1, action);
                }
                continue;
            }
            let subcomponents: Vec<usize> = match path.subcomponent {
                Some(number) => vec![number],
                None => (1..=component.subcomponents.len()).collect(),
            };
            for subcomponent in subcomponents {
                let Some(leaf) = component.subcomponent_mut(subcomponent) else {
                    continue;
                };
                let position = (at.index, field, index, number, subcomponent);
                self.named.insert(position);
                if self.leaf(leaf, action, (at, field, index, number, subcomponent))? {
                    let place = (field, Some(index), Some(number), Some(subcomponent));
                    self.learn_original(at.index, place, action);
                    self.record(at, field, index, number, subcomponent, action);
                }
            }
        }
        Ok(())
    }

    /// Apply a rejecting posture's action to every leaf of one segment
    /// that no rule named (D9, spec §2.6), and to any unnamed non-standard
    /// segment name (such as a raw newline splitting a clinical note or a
    /// stray mid-batch line).
    fn reject_the_rest(
        &mut self,
        segment: &mut Segment,
        at: At,
        action: &Action,
    ) -> Result<(), Error> {
        // Taken before the name can change: the role is the sender's.
        let header = segment.is_header();
        if !is_standard_segment_id(&segment.name) && !self.named_segments.contains(&at.index) {
            self.redact_segment_name(segment, at, action)?;
        }
        for (field, node) in (1_usize..).zip(segment.fields.iter_mut()) {
            // D5 again: the posture reaches no further than a rule does.
            if is_delimiter_field(header, at.index, field) {
                continue;
            }
            for (repetition, node) in (1_usize..).zip(node.repetitions.iter_mut()) {
                for (component, node) in (1_usize..).zip(node.components.iter_mut()) {
                    for (subcomponent, leaf) in (1_usize..).zip(node.subcomponents.iter_mut()) {
                        let position = (at.index, field, repetition, component, subcomponent);
                        if self.named.contains(&position) {
                            continue;
                        }
                        let place = (at, field, repetition, component, subcomponent);
                        if self.leaf(leaf, action, place)? {
                            self.record(at, field, repetition, component, subcomponent, action);
                        }
                    }
                }
            }
        }
        Ok(())
    }

    /// Apply `action` to an unnamed non-standard `segment.name`, escaping any
    /// replacement so it cannot inject delimiters or line endings.
    fn redact_segment_name(
        &mut self,
        segment: &mut Segment,
        at: At,
        action: &Action,
    ) -> Result<(), Error> {
        if segment.name.is_empty() || is_explicit_null(segment.name == NULL, &self.separators) {
            return Ok(());
        }
        let path = Path {
            segment: at.name.to_string(),
            segment_occurrence: Some(at.occurrence),
            field: None,
            repetition: None,
            component: None,
            subcomponent: None,
        };
        let name = if action == &Action::Null {
            if self.separators.is_delimiter('"') {
                return Err(Error::NullUnrepresentable {
                    path: shareable_path(&path, self.original),
                });
            }
            NULL.to_string()
        } else {
            let decoded = er7::escape::unescape(&segment.name, &self.separators);
            let Some(replacement) = action.apply(&decoded, self.key) else {
                return Err(Error::NoOutput {
                    action: action.to_string(),
                    path: shareable_path(&path, self.original),
                });
            };
            if replacement == decoded {
                return Ok(());
            }
            er7::escape::escape(&replacement, &self.separators).into_owned()
        };

        // A rule-named or original segment name would shift occurrences or
        // activate rules on replay.
        if !can_name_a_segment(&name)
            || self.rule_segments.contains(name.as_str())
            || self.original_segments.contains(name.as_str())
        {
            // The original ID is free unless another occurrence survives.
            self.pending_names.push(PendingName {
                index: at.index,
                row: self.changes.as_ref().map(Vec::len),
                action: action.clone(),
            });
            segment.name.clear();
        } else {
            segment.name = name;
        }
        if let Some(changes) = &mut self.changes {
            changes.push(Change {
                path: Path {
                    segment: at.label.to_string(),
                    ..path
                },
                action: action.clone(),
            });
        }
        Ok(())
    }

    /// Apply an action to one leaf. Returns whether anything changed.
    ///
    /// A leaf is where the two skips live: an empty leaf has nothing to
    /// redact, and writing into it would invent a value; a null leaf is an
    /// instruction to the receiver rather than patient data, and
    /// overwriting it would turn "clear this" into a value (D3, D4).
    ///
    /// `Keep` is the one action that writes nothing on purpose. Any other
    /// action that writes nothing for a leaf with text (a custom action
    /// returning `None`) is an [`Error::NoOutput`]: leaving the text in
    /// place would keep possible PHI under a policy that asked for its
    /// redaction (RCA-IN-2, RCA-IN-6).
    fn leaf(
        &mut self,
        leaf: &mut Subcomponent,
        action: &Action,
        (at, field, repetition, component, subcomponent): (At, usize, usize, usize, usize),
    ) -> Result<bool, Error> {
        if leaf.is_empty()
            || is_explicit_null(leaf.is_null(), &self.separators)
            || action == &Action::Keep
        {
            return Ok(false);
        }
        if action == &Action::Null {
            self.null_is_writable(at, field, repetition, component, subcomponent)?;
            leaf.raw = NULL.to_string();
            return Ok(true);
        }
        let value = leaf.value(&self.separators).into_owned();
        let Some(replacement) = action.apply(&value, self.key) else {
            return Err(Error::NoOutput {
                action: action.to_string(),
                path: shareable_path(
                    &Path {
                        segment: at.name.to_string(),
                        segment_occurrence: Some(at.occurrence),
                        field: Some(field),
                        repetition: Some(repetition),
                        component: Some(component),
                        subcomponent: Some(subcomponent),
                    },
                    self.original,
                ),
            });
        };
        if replacement == value {
            // Nothing to do, and nothing to report — and leaving the raw
            // text alone keeps the sender's own spelling of it (D17).
            return Ok(false);
        }
        // `set` encodes any delimiter in the replacement, so a redaction
        // can never break the message (D11).
        leaf.set(&replacement, &self.separators);
        Ok(true)
    }

    /// Collect one original leaf's decoded value for a rule that changed
    /// the named position (D23, spec §2.10).
    ///
    /// `Keep` contributes nothing — a `keep`'d position is a declaration
    /// that the value there is not identifying, and the sweep does not
    /// second-guess it. Neither does an empty or null leaf (D3, D4): a
    /// rule found nothing there to begin with. A repeat of a value
    /// already known keeps the action that was collected first, matching
    /// the order [`Change`] rows already follow.
    fn learn(&mut self, leaf: &Subcomponent, action: &Action) {
        if leaf.is_empty() || is_explicit_null(leaf.is_null(), &self.separators) {
            return;
        }
        let value = comparison_key(&leaf.value(&self.separators));
        if value.chars().count() < MIN_KNOWN_VALUE_LENGTH {
            return;
        }
        // `Year` reads a date, so a note would be cleared whole. `First(n)` and
        // `Last(n)` are positional slices for fixed-format
        // fields; running them whole-leaf on an arbitrary free-text note can
        // preserve prefix/suffix PHI (e.g. "MARY called about DOB 19610615"
        // truncated to "MARY"). Use `REDACTED` for swept hits instead.
        let sweep_action = match action {
            Action::First(_) | Action::Last(_) | Action::Year => Action::redacted(),
            other => other.clone(),
        };
        self.known.insert(value, &sweep_action);
    }

    /// [`Pass::learn`] over the node at one position of the **original**
    /// message: the field, or the repetition, component, or leaf below it
    /// when those are given. Collecting from the original rather than the
    /// copy being redacted is what keeps a later rule from learning an
    /// earlier rule's replacement (D23, spec §2.10).
    ///
    /// Every position the copy still has exists in the original too, since
    /// redaction never creates one (D2) and a null collapse keeps the first
    /// position. A missing one is skipped all the same.
    fn learn_original(
        &mut self,
        segment: usize,
        (field, repetition, component, subcomponent): (
            usize,
            Option<usize>,
            Option<usize>,
            Option<usize>,
        ),
        action: &Action,
    ) -> Option<()> {
        if !self.collect {
            return None;
        }
        let original = self.original;
        let field = original.segments.get(segment)?.field(field)?;
        let Some(repetition) = repetition else {
            self.learn_field(field, action);
            return Some(());
        };
        let repetition = field.repetition(repetition)?;
        let Some(component) = component else {
            self.learn_repetition(repetition, action);
            return Some(());
        };
        let component = repetition.component(component)?;
        let Some(subcomponent) = subcomponent else {
            self.learn_component(component, action);
            return Some(());
        };
        self.learn(component.subcomponent(subcomponent)?, action);
        Some(())
    }

    /// [`Pass::learn`] over every leaf below a component.
    fn learn_component(&mut self, component: &Component, action: &Action) {
        for leaf in &component.subcomponents {
            self.learn(leaf, action);
        }
    }

    /// [`Pass::learn`] over every leaf below a repetition.
    fn learn_repetition(&mut self, repetition: &Repetition, action: &Action) {
        for component in &repetition.components {
            self.learn_component(component, action);
        }
    }

    /// [`Pass::learn`] over every leaf below a field.
    fn learn_field(&mut self, field: &Field, action: &Action) {
        for repetition in &field.repetitions {
            self.learn_repetition(repetition, action);
        }
    }

    /// Redact a known value wherever it appears in one segment that no
    /// rule or posture already touched (D23, spec §2.10).
    ///
    /// Walks exactly the leaves [`Redactor::uncovered`] would report — a
    /// leaf already in `named` is skipped, whichever rule or `keep` put it
    /// there — and, where a leaf's decoded text contains a known value as
    /// a whole word, case-insensitively, applies that value's own action
    /// to the **whole leaf**, through the same [`Pass::leaf`] every other
    /// action in this crate already goes through.
    fn sweep_known_values(&mut self, segment: &mut Segment, at: At) -> Result<(), Error> {
        if self.known.is_empty() {
            return Ok(());
        }
        // Taken before the name can change: the role is the sender's.
        let header = segment.is_header();
        if !is_standard_segment_id(&segment.name)
            && !self.named_segments.contains(&at.index)
            && !segment.name.is_empty()
            && !is_explicit_null(segment.name == NULL, &self.separators)
            && let Some(action) = self
                .known
                .find(&er7::escape::unescape(&segment.name, &self.separators))
                .cloned()
        {
            self.redact_segment_name(segment, at, &action)?;
        }
        for (field, node) in (1_usize..).zip(segment.fields.iter_mut()) {
            // D5 again: the sweep reaches no further than a rule does.
            if is_delimiter_field(header, at.index, field) {
                continue;
            }
            for (repetition, node) in (1_usize..).zip(node.repetitions.iter_mut()) {
                for (component, node) in (1_usize..).zip(node.components.iter_mut()) {
                    for (subcomponent, leaf) in (1_usize..).zip(node.subcomponents.iter_mut()) {
                        let position = (at.index, field, repetition, component, subcomponent);
                        if self.named.contains(&position) {
                            continue;
                        }
                        if leaf.is_empty() || is_explicit_null(leaf.is_null(), &self.separators) {
                            continue;
                        }
                        let found = self.known.find(&leaf.value(&self.separators)).cloned();
                        let Some(action) = found else {
                            continue;
                        };
                        let place = (at, field, repetition, component, subcomponent);
                        if self.leaf(leaf, &action, place)? {
                            self.record(at, field, repetition, component, subcomponent, &action);
                        }
                    }
                }
            }
        }
        Ok(())
    }

    /// Fail closed when the explicit null cannot be written: a message
    /// using `"` as a delimiter would read the two quotes as structure,
    /// splitting the position and shifting every value after it (D25,
    /// spec §9.2).
    fn null_is_writable(
        &self,
        at: At,
        field: usize,
        repetition: usize,
        component: usize,
        subcomponent: usize,
    ) -> Result<(), Error> {
        if !self.separators.is_delimiter('"') {
            return Ok(());
        }
        Err(Error::NullUnrepresentable {
            path: shareable_path(
                &Path {
                    segment: at.name.to_string(),
                    segment_occurrence: Some(at.occurrence),
                    field: Some(field),
                    repetition: Some(repetition),
                    component: Some(component),
                    subcomponent: Some(subcomponent),
                },
                self.original,
            ),
        })
    }

    /// Add a row to the report, with the path fully qualified (spec §8.3).
    fn record(
        &mut self,
        at: At,
        field: usize,
        repetition: usize,
        component: usize,
        subcomponent: usize,
        action: &Action,
    ) {
        let Some(changes) = &mut self.changes else {
            return;
        };
        changes.push(Change {
            path: Path {
                segment: at.label.to_string(),
                segment_occurrence: Some(at.occurrence),
                field: Some(field),
                repetition: Some(repetition),
                component: Some(component),
                subcomponent: Some(subcomponent),
            },
            action: action.clone(),
        });
    }
}

/// The explicit HL7® null, as a leaf.
fn null_subcomponent() -> Subcomponent {
    Subcomponent::new(NULL)
}

/// The explicit HL7 null, as a component.
fn null_component() -> Component {
    Component {
        subcomponents: vec![null_subcomponent()],
    }
}

/// The explicit HL7 null, as a repetition.
fn null_repetition() -> Repetition {
    Repetition {
        components: vec![null_component()],
    }
}

/// The explicit HL7 null, as a field.
fn null_field() -> Field {
    Field {
        repetitions: vec![null_repetition()],
    }
}

/// A value shorter than this is never collected or searched for by the
/// known-values sweep (D23, spec §2.10) — a middle initial or a sex code
/// would otherwise match constantly across ordinary clinical text.
const MIN_KNOWN_VALUE_LENGTH: usize = 3;

/// Whole-string lowercasing can change a final sigma based on letters
/// beyond a word boundary. Use the same key in isolation and in a note
/// (D23, spec §2.10), including when the sender already wrote ς.
fn comparison_key(text: &str) -> String {
    if text.is_ascii() {
        return text.to_ascii_lowercase();
    }
    text.chars()
        .flat_map(char::to_lowercase)
        .map(|c| if c == 'ς' { 'σ' } else { c })
        .collect()
}

/// A whole-word match contains every alphanumeric run of the value
/// intact (D23, spec §2.10). Indexing any one run is therefore sufficient,
/// even for a value that starts or ends with punctuation.
#[derive(Default)]
struct KnownValues {
    /// Every value and its action, first-collected first.
    values: Vec<(String, Action)>,
    /// The values already collected, so a repeat is found in O(1).
    seen: HashSet<String>,
    /// Each entry holds the value's collection index and the selected
    /// run's byte offset within that value, in collection order.
    by_word: HashMap<String, Vec<(usize, usize)>>,
    /// Indexes into `values` that contain no alphanumeric characters at all.
    unindexed: Vec<usize>,
}

impl KnownValues {
    fn is_empty(&self) -> bool {
        self.values.is_empty()
    }

    /// Add `value` with `action`, unless it is already known: then the
    /// action collected first is kept (spec §2.10).
    fn insert(&mut self, value: String, action: &Action) {
        if !self.seen.insert(value.clone()) {
            return;
        }
        let index = self.values.len();
        // A common title or area code should not bring every value
        // into the same bucket when a later word distinguishes them.
        let selected = alphanumeric_runs(&value)
            .min_by_key(|&(_, word)| self.by_word.get(word).map_or(0, Vec::len));
        if let Some((offset, word)) = selected {
            self.by_word
                .entry(word.to_string())
                .or_default()
                .push((index, offset));
        } else {
            self.unindexed.push(index);
        }
        self.values.push((value, action.clone()));
    }

    /// The action of the first-collected whole word in decoded text.
    fn find(&self, decoded: &str) -> Option<&Action> {
        let key = comparison_key(decoded);
        let leaf = key.as_str();
        let mut best: Option<usize> = None;
        for (run_start, word) in alphanumeric_runs(leaf) {
            for &(index, offset) in self.by_word.get(word).into_iter().flatten() {
                if best.is_some_and(|b| index >= b) {
                    break;
                }
                let Some(start) = run_start.checked_sub(offset) else {
                    continue;
                };
                #[expect(
                    clippy::indexing_slicing,
                    reason = "RCA-EXC-2: an indexed position is one that values holds"
                )]
                let value = &self.values[index].0;
                if matches_whole_word_at(leaf, start, value) {
                    best = Some(index);
                }
            }
        }
        for &index in &self.unindexed {
            // No alphanumeric edge, so no boundary to require (spec §2.10).
            #[expect(
                clippy::indexing_slicing,
                reason = "RCA-EXC-2: an indexed position is one that values holds"
            )]
            let value = &self.values[index].0;
            if best.is_none_or(|b| index < b) && leaf.contains(value) {
                best = Some(index);
            }
        }
        #[expect(
            clippy::indexing_slicing,
            reason = "RCA-EXC-2: an indexed position is one that values holds"
        )]
        let found = best.map(|index| &self.values[index].1);
        found
    }
}

/// Every maximal alphanumeric run in `text`, paired with its byte offset.
fn alphanumeric_runs(text: &str) -> impl Iterator<Item = (usize, &str)> {
    let mut rest = text;
    std::iter::from_fn(move || {
        let from = rest.trim_start_matches(|c: char| !c.is_alphanumeric());
        if from.is_empty() {
            return None;
        }
        let after = from.trim_start_matches(char::is_alphanumeric);
        let start = text.len().checked_sub(from.len())?;
        let run = from.get(..from.len().checked_sub(after.len())?)?;
        rest = after;
        Some((start, run))
    })
}

/// True when `needle` occurs at byte offset `start` in `haystack` as a whole
/// word: on each side where `needle` itself begins or ends with an
/// alphanumeric character, the neighbour is not one (spec §2.10).
fn matches_whole_word_at(haystack: &str, start: usize, needle: &str) -> bool {
    let Some((before, after)) = haystack.split_at_checked(start) else {
        return false;
    };
    let Some(rest) = after.strip_prefix(needle) else {
        return false;
    };
    let joined_before =
        needle.starts_with(char::is_alphanumeric) && before.ends_with(char::is_alphanumeric);
    let joined_after =
        needle.ends_with(char::is_alphanumeric) && rest.starts_with(char::is_alphanumeric);
    !joined_before && !joined_after
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Rule;

    const ADT: &str = "MSH|^~\\&|ADT1|MCM|LABADT|MCM|20260815140000||ADT^A08|MSG00001|P|2.5\r\
                       PID|1||PATID1234^5^M11^ADT1^MR~123456789^^^USSSA^SS||\
                       JONES^WILLIAM^A^III||19610615|M||C|1200 N ELM STREET^^GREENSBORO^NC\r\
                       NK1|1|JONES^BARBARA^K|SPO\r\
                       OBX|1|NM|2093-3^Cholesterol^LN||187|mg/dL";

    fn message() -> Message {
        er7::parse(ADT).expect("sample parses")
    }

    fn redact(policy: Policy, message: &mut Message) -> Report {
        Redactor::new(policy).redact(message).expect("redacts")
    }

    fn report_rows(report: &Report) -> Vec<String> {
        report
            .changes
            .iter()
            .map(|c| format!("{} {}", c.path, c.action))
            .collect()
    }

    fn policy(rules: &[&str]) -> Policy {
        let mut policy = Policy::accept_all();
        for rule in rules {
            policy.rules.push(Rule::parse(rule).expect("rule parses"));
        }
        policy
    }

    /// Every count in the tree, so that a test can assert the shape did
    /// not move.
    fn shape(message: &Message) -> Vec<usize> {
        let mut counts = vec![message.segments.len()];
        for segment in &message.segments {
            counts.push(segment.fields.len());
            for field in &segment.fields {
                counts.push(field.repetitions.len());
                for repetition in &field.repetitions {
                    counts.push(repetition.components.len());
                    for component in &repetition.components {
                        counts.push(component.subcomponents.len());
                    }
                }
            }
        }
        counts
    }

    #[test]
    fn preserves_the_shape() {
        // D1: these leaf edits preserve the number of nodes at each level.
        let before = shape(&message());
        for rules in [
            vec!["PID-5 replace REDACTED"],
            vec!["PID-3 pseudonym", "PID-7 first 4"],
            vec!["PID-11 clear"],
            vec!["OBX-5 mask *"],
        ] {
            let mut message = message();
            redact(policy(&rules), &mut message);
            assert_eq!(shape(&message), before, "{rules:?} changed the shape");
            // And what came out is still a message.
            assert!(er7::parse(&message.to_er7()).is_ok());
        }
    }

    #[test]
    fn does_not_create_a_position() {
        // D2: a rule for a field the segment does not have is a no-op, not
        // a reason to pad the segment out to reach it.
        let mut message = message();
        let report = redact(policy(&["PID-99 replace X", "ZZZ-1 clear"]), &mut message);
        assert!(report.is_empty());
        assert_eq!(message.to_er7(), ADT);
    }

    #[test]
    fn leaves_an_empty_leaf_empty() {
        // D3: writing REDACTED into an empty field would invent a value,
        // and would announce that one used to be there.
        let mut message = er7::parse("MSH|^~\\&|LAB\rPID|1||||^JOHN").unwrap();
        let report = redact(
            policy(&["PID-2 replace X", "PID-5 replace X"]),
            &mut message,
        );
        assert_eq!(message.to_er7(), "MSH|^~\\&|LAB\rPID|1||||^X");
        // One row: the empty positions contributed nothing.
        assert_eq!(report.len(), 1);
    }

    #[test]
    fn leaves_an_explicit_null_alone() {
        // D4: a null is an instruction to the receiver, not patient data.
        // Overwriting it would turn "clear this value" into a value.
        let mut message = er7::parse("MSH|^~\\&|LAB\rPID|1|\"\"|A").unwrap();
        let report = redact(
            policy(&["PID-2 replace X", "PID-3 replace X"]),
            &mut message,
        );
        assert_eq!(message.to_er7(), "MSH|^~\\&|LAB\rPID|1|\"\"|X");
        assert_eq!(report.len(), 1);
    }

    #[test]
    fn never_touches_the_delimiter_fields() {
        // D5: MSH-1 and MSH-2 are the delimiters. A rule naming them is
        // accepted and applied to nothing, and so is a rejecting posture.
        let mut message = message();
        let mut policy = policy(&["MSH-1 replace X", "MSH-2 clear", "MSH-3 replace X"]);
        policy = policy.posture(Posture::Reject(Action::Mask('#')));
        redact(policy, &mut message);
        assert!(message.to_er7().starts_with("MSH|^~\\&|X|"));
        assert!(er7::parse(&message.to_er7()).is_ok());
    }

    #[test]
    fn null_collapses_the_named_position() {
        // D6: the one action that changes shape, because an HL7 null is a
        // single `""` and not a `""` in every component (spec §3.4).
        let mut message = er7::parse("MSH|^~\\&|LAB\rPID|1||9||SMITH^JOHN").unwrap();
        let report = redact(policy(&["PID-5 null"]), &mut message);
        assert_eq!(message.to_er7(), "MSH|^~\\&|LAB\rPID|1||9||\"\"");
        assert_eq!(report.len(), 1);
        assert_eq!(report.changes[0].path.to_string(), "PID[1]-5[1].1.1");

        // A path that stops deeper nulls only what it names.
        let mut message = er7::parse("MSH|^~\\&|LAB\rPID|1||9||SMITH^JOHN").unwrap();
        redact(policy(&["PID-5.1 null"]), &mut message);
        assert_eq!(message.to_er7(), "MSH|^~\\&|LAB\rPID|1||9||\"\"^JOHN");

        // And nulling a null again changes nothing (D10).
        let mut message = er7::parse("MSH|^~\\&|LAB\rPID|1|\"\"").unwrap();
        assert!(redact(policy(&["PID-2 null"]), &mut message).is_empty());
    }

    #[test]
    fn applies_rules_in_order() {
        // D7: rules run one after another against the message as it
        // stands, so a later rule sees the earlier rule's output — and a
        // `Keep` cannot undo a redaction (spec §2.4).
        let mut message = er7::parse("MSH|^~\\&|LAB\rPID|1||PATID1234").unwrap();
        redact(
            policy(&["PID-3 replace SMITH", "PID-3 first 2"]),
            &mut message,
        );
        assert_eq!(message.query("PID-3").unwrap().as_deref(), Some("SM"));

        let mut message = er7::parse("MSH|^~\\&|LAB\rPID|1||PATID1234").unwrap();
        redact(
            policy(&["PID-3 replace REDACTED", "PID-3 keep"]),
            &mut message,
        );
        assert_eq!(message.query("PID-3").unwrap().as_deref(), Some("REDACTED"));
    }

    #[test]
    fn a_rule_that_matches_nothing_does_nothing() {
        // D8: a policy is written against a family of messages, not one,
        // so a segment this message does not have is not an error.
        let mut message = message();
        let report = redact(Policy::patient_identifiers(), &mut message);
        assert!(!report.is_empty());
        // No GT1 or IN1 in this message, so no rows name them.
        assert!(!report.changes.iter().any(|c| c.path.segment == "GT1"));
        assert!(!report.changes.iter().any(|c| c.path.segment == "IN1"));
    }

    #[test]
    fn rejecting_by_default_covers_what_no_rule_named() {
        // D9: rejecting by default inverts the model — redact everything
        // except what a rule named — and a `Keep` rule is how a position
        // is exempted (spec §2.6).
        let mut message = er7::parse("MSH|^~\\&|LAB\rOBX|1|NM|2093-3||187").unwrap();
        let policy =
            policy(&["MSH keep", "OBX-2 keep"]).posture(Posture::Reject(Action::redacted()));
        redact(policy, &mut message);
        assert_eq!(
            message.to_er7(),
            "MSH|^~\\&|LAB\rOBX|REDACTED|NM|REDACTED||REDACTED"
        );
    }

    #[test]
    fn a_segment_wide_accept_is_not_narrowed() {
        // D9, spec §2.4: an accept naming a whole segment exempts every
        // leaf of it from the posture — including the ones the policy's
        // author never saw, which is the point of writing `MSH keep`
        // rather than a rule per field.
        let text = "MSH|^~\\&|LAB|ACME|EHR|CLINIC|20260815120000\rOBX|1|NM|2093-3||187";
        let mut message = er7::parse(text).unwrap();
        let policy = policy(&["MSH keep"]).posture(Posture::Reject(Action::redacted()));
        redact(policy, &mut message);
        assert_eq!(
            message.to_er7(),
            "MSH|^~\\&|LAB|ACME|EHR|CLINIC|20260815120000\rOBX|REDACTED|REDACTED|REDACTED||REDACTED"
        );
    }

    #[test]
    fn reject_beats_accept_for_the_same_field() {
        // D19: a leaf named by an accept rule and a reject rule is a
        // policy somebody got wrong, and redacting it is the direction
        // that fails safely (spec §2.4, §1.5 priority 1). It does not
        // depend on the order the two were written in.
        for rules in [
            vec!["PID-5 keep", "PID-5 replace REDACTED"],
            vec!["PID-5 replace REDACTED", "PID-5 keep"],
        ] {
            let mut message = er7::parse("MSH|^~\\&|LAB\rPID|1||9||SMITH").unwrap();
            redact(policy(&rules), &mut message);
            assert_eq!(
                message.query("PID-5").unwrap().as_deref(),
                Some("REDACTED"),
                "{rules:?} let the name through"
            );
        }

        // And the accept still does its own job: exempting the position
        // from the posture, for every leaf no reject rule reached.
        let mut message = er7::parse("MSH|^~\\&|LAB\rPID|1||9||SMITH^JOHN").unwrap();
        let policy = policy(&["MSH keep", "PID-5 keep", "PID-5.1 replace REDACTED"])
            .posture(Posture::Reject(Action::Clear));
        redact(policy, &mut message);
        assert_eq!(
            message.query("PID-5").unwrap().as_deref(),
            Some("REDACTED^JOHN")
        );
    }

    #[test]
    fn reject_segment_beats_a_narrower_accept() {
        // D19 across depths: a reject naming a whole segment beats an
        // accept naming one field inside it, and the other way round —
        // neither order carves the field back out (spec §2.4).
        for rules in [
            vec!["PID replace REDACTED", "PID-5 keep"],
            vec!["PID-5 keep", "PID replace REDACTED"],
        ] {
            let mut message = er7::parse("MSH|^~\\&|LAB\rPID|1||9||SMITH").unwrap();
            redact(policy(&rules), &mut message);
            assert_eq!(
                message.query("PID-5").unwrap().as_deref(),
                Some("REDACTED"),
                "{rules:?} carved the name out of a rejected segment"
            );
        }
    }

    #[test]
    fn an_unrecognised_payload_follows_the_policy() {
        // D21: a payload with no positions in it is the one thing rules
        // and the posture cannot speak to, so the policy says outright
        // what happens to it (spec §2.8).
        let junk = "{\"name\": \"EVERYWOMAN\"}";

        // The curated policies refuse: nothing is written, and the caller
        // decides what that costs.
        assert_eq!(
            Redactor::new(Policy::patient_identifiers())
                .unrecognised(junk)
                .unwrap(),
            None
        );
        assert_eq!(
            Redactor::new(Policy::all_but_the_header())
                .unrecognised(junk)
                .unwrap(),
            None
        );

        // The bare postures each do what their name claims.
        assert_eq!(
            Redactor::new(Policy::accept_all())
                .unrecognised(junk)
                .unwrap()
                .as_deref(),
            Some(junk)
        );
        let masked = Redactor::new(Policy::reject_all())
            .unrecognised(junk)
            .unwrap()
            .expect("reject_all writes something");
        assert_eq!(masked, "*".repeat(junk.chars().count()));
        assert!(!masked.contains("EVERYWOMAN"));

        // And every one of them is overridable, in either direction.
        let policy = Policy::patient_identifiers().on_unrecognised(Unrecognised::Pass);
        assert_eq!(
            Redactor::new(policy).unrecognised(junk).unwrap().as_deref(),
            Some(junk)
        );
        let policy = Policy::accept_all().on_unrecognised(Unrecognised::Refuse);
        assert_eq!(Redactor::new(policy).unrecognised(junk).unwrap(), None);
        let policy = Policy::accept_all().on_unrecognised(Unrecognised::Apply(Action::Clear));
        assert_eq!(
            Redactor::new(policy).unrecognised(junk).unwrap().as_deref(),
            Some("")
        );
    }

    #[test]
    fn a_report_carries_no_values() {
        // D13: a report is meant to be pasted into a ticket, so it holds
        // the path and the action and nothing else (spec §8.2).
        let mut message = message();
        let report = redact(Policy::patient_identifiers(), &mut message);
        let text = report.to_string();
        for value in ["JONES", "WILLIAM", "PATID1234", "19610615", "GREENSBORO"] {
            assert!(!text.contains(value), "the report leaked {value}");
        }
        // Every row is a fully qualified path and an action.
        assert!(text.contains("PID[1]-5[1].1.1 replace REDACTED"));
        assert!(text.contains("NK1[1]-2[1].1.1 replace REDACTED"));
    }

    #[test]
    fn covers_every_repetition_and_occurrence() {
        // A rule that leaves an occurrence open covers all of them, which
        // is `er7`'s R19 doing the work here (spec §2.2).
        let mut message =
            er7::parse("MSH|^~\\&|LAB\rPID|1|555-1111~555-2222\rOBX|1|NM|A\rOBX|2|NM|B").unwrap();
        redact(policy(&["PID-2 clear", "OBX-3 replace X"]), &mut message);
        assert_eq!(message.query("PID-2").unwrap().as_deref(), Some("~"));
        assert_eq!(message.query_all("OBX-3").unwrap(), vec!["X", "X"]);

        // And an occurrence index pins one down.
        let mut message = er7::parse("MSH|^~\\&|LAB\rOBX|1|NM|A\rOBX|2|NM|B").unwrap();
        redact(policy(&["OBX[2]-3 replace X"]), &mut message);
        assert_eq!(message.query_all("OBX-3").unwrap(), vec!["A", "X"]);
    }

    #[test]
    fn uncovered_lists_every_position_no_rule_names() {
        // D22: the inverse of redaction — every leaf with text that no
        // rule in the policy names, regardless of what the posture would
        // eventually do about it (spec §2.9).
        let mut message =
            er7::parse("MSH|^~\\&|LAB\rPID|1||9||SMITH^JOHN\rNTE|1||free text").unwrap();
        let redactor = Redactor::new(policy(&["PID-5 replace REDACTED"]));
        let gaps: Vec<String> = redactor
            .uncovered(&message)
            .iter()
            .map(std::string::ToString::to_string)
            .collect();

        // Named by the rule: not a gap.
        assert!(!gaps.contains(&"PID[1]-5[1].1.1".to_string()));
        assert!(!gaps.contains(&"PID[1]-5[1].2.1".to_string()));
        // Named by nothing: a gap.
        assert!(gaps.contains(&"PID[1]-1[1].1.1".to_string()));
        assert!(gaps.contains(&"PID[1]-3[1].1.1".to_string()));
        assert!(gaps.contains(&"NTE[1]-3[1].1.1".to_string()));

        // Read-only: redact() still finds PID-5 to change afterward, so
        // uncovered() did not consume or alter anything.
        let report = redactor.redact(&mut message).unwrap();
        assert!(!report.is_empty());
    }

    #[test]
    fn uncovered_uses_original_paths_for_null_rules() {
        let message = er7::parse("MSH|^~\\&\rZTX|甲&乙^丙~丁\rZTX|A&B^C~D").unwrap();
        let redactor = Redactor::new(policy(&["ZTX[1]-1 null", "ZTX[2]-1[1].1 null"]));
        let gaps: Vec<_> = redactor
            .uncovered(&message)
            .iter()
            .map(Path::to_string)
            .collect();
        assert_eq!(gaps, ["ZTX[2]-1[1].2.1", "ZTX[2]-1[2].1.1"]);
    }

    #[test]
    fn uncovered_never_calls_custom_actions() {
        use std::sync::atomic::{AtomicBool, Ordering};

        let flag = std::sync::Arc::new(AtomicBool::new(false));
        let probe = std::sync::Arc::clone(&flag);
        let message = er7::parse("MSH|^~\\&\rZTX|例文").unwrap();
        let policy = Policy::accept_all()
            .with(
                "ZTX-1",
                Action::custom(move |_, _| {
                    probe.store(true, Ordering::Relaxed);
                    Some("X".into())
                }),
            )
            .unwrap();
        assert_eq!(
            Redactor::new(policy.clone()).uncovered(&message),
            Vec::<Path>::new()
        );
        assert!(
            !flag.load(Ordering::Relaxed),
            "action ran during inspection"
        );
        // Confirm the probe itself fires when the action actually runs.
        assert_eq!(policy.rules[0].action.apply("x", 0).as_deref(), Some("X"));
        assert!(flag.load(Ordering::Relaxed));
    }

    #[test]
    fn uncovered_ignores_empty_and_null_leaves() {
        // D3, D4: an empty or null leaf is not a gap — a rule would find
        // nothing to redact there either way (spec §2.9).
        let message = er7::parse("MSH|^~\\&|LAB\rPID|1||\"\"").unwrap();
        let redactor = Redactor::new(Policy::accept_all());
        let gaps: Vec<String> = redactor
            .uncovered(&message)
            .iter()
            .map(std::string::ToString::to_string)
            .collect();

        // PID-1 carries "1": a real gap under a policy naming nothing.
        assert!(gaps.contains(&"PID[1]-1[1].1.1".to_string()));
        // PID-2 is empty, and PID-3 is the explicit null: neither is one.
        assert!(!gaps.contains(&"PID[1]-2[1].1.1".to_string()));
        assert!(!gaps.contains(&"PID[1]-3[1].1.1".to_string()));
    }

    #[test]
    fn known_values_are_redacted_wherever_they_appear() {
        // T1's own done-when: a message where the name appears in both
        // PID-5 and NTE-3 comes back with neither, and the report names
        // both positions (D23, spec §2.10).
        let mut message = er7::parse(
            "MSH|^~\\&|LAB\rPID|1||9||SMITH^JOHN\rNTE|1||spoke with SMITH about the results",
        )
        .unwrap();
        let report = redact(policy(&["PID-5 replace REDACTED"]), &mut message);

        assert!(!message.to_er7().contains("SMITH"), "{}", message.to_er7());
        let paths: Vec<String> = report.changes.iter().map(|c| c.path.to_string()).collect();
        assert!(paths.contains(&"PID[1]-5[1].1.1".to_string()), "{paths:?}");
        assert!(paths.contains(&"NTE[1]-3[1].1.1".to_string()), "{paths:?}");
    }

    #[test]
    fn known_values_matching_is_case_insensitive() {
        let mut message = er7::parse(
            "MSH|^~\\&|LAB\rPID|1||9||SMITH^JOHN\rNTE|1||spoke with mrs smith about the results",
        )
        .unwrap();
        redact(policy(&["PID-5 replace REDACTED"]), &mut message);
        let out = message.to_er7().to_lowercase();
        assert!(!out.contains("smith"), "{out}");
    }

    #[test]
    fn known_values_matching_is_whole_word_only() {
        // A surname `Wood` must not match the `Wood` inside `Woodward`
        // (spec §2.10).
        let mut message = er7::parse(
            "MSH|^~\\&|LAB\rPID|1||9||WOOD^JANE\rNTE|1||seen by Dr Woodward this morning",
        )
        .unwrap();
        redact(policy(&["PID-5 replace REDACTED"]), &mut message);
        assert!(
            message.to_er7().contains("Woodward"),
            "{}",
            message.to_er7()
        );
    }

    #[test]
    fn the_sweep_checks_overlapping_occurrences_at_word_boundaries() {
        for token in ["AB", "é", "東京", "!"] {
            let short = format!("{token}-{token}");
            let long = format!("{short}-{token}");
            // The first occurrence of short has a letter on its left.
            // The second is bounded on both sides, except in field 4.
            let input = format!("MSH|^~\\&\rZXX|{short}|{long}|X{long}|X{long}Y|{long}");
            let mut message = er7::parse(&input).unwrap();
            let report = redact(policy(&["ZXX-1 clear", "ZXX-2 replace LONG"]), &mut message);
            // Both values match field 5. The first rule wins. Field 4 has a
            // letter on each side, which matters only to a value that has an
            // alphanumeric edge (spec §2.10).
            let bounded = token.starts_with(char::is_alphanumeric);
            let fourth = if bounded {
                format!("X{long}Y")
            } else {
                String::new()
            };
            assert_eq!(message.to_er7(), format!("MSH|^~\\&\rZXX||LONG||{fourth}|"));
            let mut rows = vec![
                "ZXX[1]-1[1].1.1 clear",
                "ZXX[1]-2[1].1.1 replace LONG",
                "ZXX[1]-3[1].1.1 clear",
            ];
            if !bounded {
                rows.push("ZXX[1]-4[1].1.1 clear");
            }
            rows.push("ZXX[1]-5[1].1.1 clear");
            assert_eq!(report_rows(&report), rows);
        }
    }

    #[test]
    fn the_sweep_leaves_the_rejecting_postures_output_alone() {
        let mut message = er7::parse("MSH|^~\\&\rZXX|REDACTED|OTHER|REDACTED").unwrap();
        let policy = Policy::reject_all().with("ZXX-1", Action::Clear).unwrap();
        let report = redact(policy, &mut message);
        assert_eq!(message.to_er7(), "MSH|^~\\&\rZXX||REDACTED|REDACTED");
        assert_eq!(
            report_rows(&report),
            ["ZXX[1]-1[1].1.1 clear", "ZXX[1]-2[1].1.1 replace REDACTED",]
        );
    }

    #[test]
    fn a_directly_assigned_reject_keep_posture_still_sweeps() {
        let mut policy = policy(&["ZXX-1 clear"]);
        policy.posture = Posture::Reject(Action::Keep);
        let mut message = er7::parse("MSH|^~\\&\rZXX|TOKEN|TOKEN again").unwrap();
        let report = redact(policy, &mut message);
        assert_eq!(message.to_er7(), "MSH|^~\\&\rZXX||");
        assert_eq!(
            report_rows(&report),
            ["ZXX[1]-1[1].1.1 clear", "ZXX[1]-2[1].1.1 clear",]
        );
    }

    #[test]
    fn known_values_below_the_minimum_length_are_ignored() {
        // A value shorter than three characters is never collected, so it
        // cannot blank an ordinary word that merely contains it.
        let mut message = er7::parse(
            "MSH|^~\\&|LAB\rPID|1||9||JO^Q\rNTE|1||discussed the joint with the patient",
        )
        .unwrap();
        redact(policy(&["PID-5 replace REDACTED"]), &mut message);
        assert!(message.to_er7().contains("joint"), "{}", message.to_er7());
    }

    #[test]
    fn keep_never_becomes_a_known_value() {
        // `keep` accepts a position; it does not offer its value as
        // something to hunt for elsewhere (D23, spec §2.10).
        let mut message = er7::parse(
            "MSH|^~\\&|LAB\rPID|1||9||SMITH^JOHN\rNTE|1||spoke with SMITH about the results",
        )
        .unwrap();
        redact(policy(&["PID-5 keep"]), &mut message);
        assert!(
            message
                .to_er7()
                .contains("spoke with SMITH about the results"),
            "{}",
            message.to_er7()
        );
    }

    #[test]
    fn known_values_from_a_null_collapsed_field_are_still_learned() {
        // A field-level `null` collapses PID-5 to `""` through the
        // shortcut in `Pass::segment`, before the subcomponent loop ever
        // runs — the sweep must still have learned "SMITH" from it.
        let mut message = er7::parse(
            "MSH|^~\\&|LAB\rPID|1||9||\"\"^^SMITH^JOHN\rNTE|1||spoke with SMITH about the results",
        )
        .unwrap();
        let report = redact(policy(&["PID-5 null"]), &mut message);

        assert_eq!(
            message.to_er7(),
            "MSH|^~\\&|LAB\rPID|1||9||\"\"\rNTE|1||\"\""
        );
        assert_eq!(
            report_rows(&report),
            ["PID[1]-5[1].1.1 null", "NTE[1]-3[1].1.1 null"]
        );
    }

    #[test]
    fn search_known_values_off_disables_the_sweep() {
        let mut message = er7::parse(
            "MSH|^~\\&|LAB\rPID|1||9||SMITH^JOHN\rNTE|1||spoke with SMITH about the results",
        )
        .unwrap();
        let mut off = policy(&["PID-5 replace REDACTED"]);
        off.search_known_values = false;
        redact(off, &mut message);
        assert!(
            message
                .to_er7()
                .contains("spoke with SMITH about the results"),
            "{}",
            message.to_er7()
        );
    }

    #[test]
    fn a_policy_mixing_built_in_and_custom_actions_redacts_correctly() {
        // D24, T2's own done-when: both kinds of action run correctly in
        // the same pass.
        let mut message = message();
        let mut mixed = Policy::accept_all();
        mixed = mixed.with("PID-5", Action::redacted()).unwrap();
        mixed = mixed
            .with(
                "PID-7",
                Action::custom(|value, _key| Some(value.chars().rev().collect())),
            )
            .unwrap();

        let report = redact(mixed, &mut message);

        assert_eq!(
            message.query("PID-5.1").unwrap().as_deref(),
            Some("REDACTED")
        );
        // PID-7 was "19610615"; a custom action reversed it.
        assert_eq!(message.query("PID-7").unwrap().as_deref(), Some("51601691"));
        let paths: Vec<String> = report.changes.iter().map(|c| c.path.to_string()).collect();
        assert!(paths.iter().any(|p| p.starts_with("PID[1]-5")), "{paths:?}");
        assert!(paths.iter().any(|p| p.starts_with("PID[1]-7")), "{paths:?}");
    }

    #[test]
    fn a_custom_action_runs_once_for_each_named_or_swept_leaf_it_handles() {
        use std::sync::atomic::{AtomicUsize, Ordering};

        let next = AtomicUsize::new(1);
        let action = Action::custom(move |value, _| {
            let n = next.fetch_add(1, Ordering::Relaxed);
            Some(if value == "STAYS" {
                value.to_owned()
            } else {
                format!("TOKEN{n}")
            })
        });
        let mut message = er7::parse("MSH|^~\\&|A\rZXX|SEED~STAYS|note SEED|note STAYS").unwrap();
        let report = redact(
            Policy::accept_all().with("ZXX-1", action).unwrap(),
            &mut message,
        );
        assert_eq!(
            message.to_er7(),
            "MSH|^~\\&|A\rZXX|TOKEN1~STAYS|TOKEN3|note STAYS"
        );
        assert_eq!(
            report_rows(&report),
            ["ZXX[1]-1[1].1.1 <custom>", "ZXX[1]-2[1].1.1 <custom>"]
        );
    }

    #[test]
    fn a_custom_action_reports_instead_of_panicking() {
        // D24, spec §6.5: writing a policy holding a Custom rule to a file
        // does not panic — it writes the fixed placeholder.
        let policy = Policy::accept_all()
            .with("PID-5", Action::custom(|v, _k| Some(v.to_string())))
            .unwrap();
        assert_eq!(policy.rules[0].action.apply("x", 0).as_deref(), Some("x"));
        let text = policy.to_string();
        assert!(text.contains("<custom>"), "{text}");

        // And the placeholder is honest: it does not read back as itself.
        assert!(Policy::parse(&text).is_err());
    }

    #[test]
    fn accessors_report_the_configured_policy_and_key() {
        let policy = Policy::accept_all();
        let redactor = Redactor::new(policy.clone()).with_key(42);
        assert_eq!(redactor.policy(), &policy);
        assert_eq!(redactor.key(), 42);
    }

    #[test]
    fn unrecognised_action_that_writes_nothing_is_an_error_not_the_payload() {
        // RCA-TEST-8. Public fields allow callers to construct this state
        // directly even though the builder normalises no-op actions to
        // `Pass`. It must fail closed: the payload is never returned.
        let payload = "SECRET-PAYLOAD";
        let cases = [
            (Action::Keep, "keep"),
            (Action::Null, "null"),
            (Action::custom(|_, _| None), "<custom>"),
        ];
        for (action, name) in cases {
            let mut policy = Policy::accept_all();
            policy.unrecognised = Unrecognised::Apply(action);
            let result = Redactor::new(policy).unrecognised(payload);
            assert_eq!(
                result,
                Err(Error::NoReplacement {
                    action: name.to_string()
                })
            );
            let message = result.unwrap_err().to_string();
            assert_eq!(
                message,
                format!(
                    "the unrecognised-payload action \"{name}\" writes nothing, \
                     so the payload cannot be redacted"
                )
            );
            assert!(!message.contains(payload));
        }
    }

    /// A message whose PID-5 and PID-7 carry text, for the no-output tests.
    const SECRET: &str = "MSH|^~\\&|LAB\rPID|1||9||SMITH^JOHN||19610615\rNK1|1|JONES^BARBARA";

    #[test]
    fn leaf_action_that_writes_nothing_is_an_error_not_the_original_text() {
        use std::sync::atomic::{AtomicBool, Ordering};
        // RCA-TEST-8. A custom action returning `None` used to leave the
        // leaf, and so possible PHI, in the message. It must fail closed,
        // name the position, and leave the message exactly as passed in.
        let mut message = er7::parse(SECRET).unwrap();
        let before = message.clone();
        // A later call could succeed. The first failure must reach the caller.
        let called = AtomicBool::new(false);
        let policy = Policy::accept_all()
            .with("NK1-2", Action::Clear)
            .unwrap()
            .with(
                "PID-5",
                Action::custom(move |_, _| {
                    if called.swap(true, Ordering::Relaxed) {
                        Some("X".into())
                    } else {
                        None
                    }
                }),
            )
            .unwrap();
        let error = Redactor::new(policy.clone())
            .redact(&mut message)
            .unwrap_err();
        assert_eq!(policy.rules[1].action.apply("x", 0).as_deref(), Some("X"));
        assert_eq!(
            error,
            Error::NoOutput {
                action: "<custom>".into(),
                path: "PID[1]-5[1].1.1".into(),
            }
        );
        let text = error.to_string();
        assert!(!text.contains("SMITH") && !text.contains("JOHN"));
        // Atomic: not even the earlier, well-behaved NK1 rule is applied
        // to the caller's message, so nothing half-redacted can be written.
        assert_eq!(message, before);
    }

    #[test]
    fn rejecting_posture_action_that_writes_nothing_is_an_error() {
        // RCA-TEST-8, through `reject_the_rest` rather than a named rule.
        let mut message = er7::parse(SECRET).unwrap();
        let before = message.clone();
        let policy = Policy::reject_all();
        let mut policy = policy;
        policy.posture = Posture::Reject(Action::custom(|_, _| None));
        let error = Redactor::new(policy).redact(&mut message).unwrap_err();
        assert!(matches!(error, Error::NoOutput { .. }));
        assert_eq!(message, before);
    }

    #[test]
    fn known_value_sweep_action_that_writes_nothing_is_an_error() {
        // RCA-TEST-8, through the sweep: a custom action that handles the
        // named leaf but returns `None` for the value elsewhere.
        let text = "MSH|^~\\&|LAB\rPID|1||9||SMITHSON\rNTE|1||SMITHSON was here";
        let mut message = er7::parse(text).unwrap();
        let before = message.clone();
        let action = Action::custom(|value, _| (value == "SMITHSON").then(|| "X".to_string()));
        let mut policy = Policy::accept_all().with("PID-5", action).unwrap();
        policy.search_known_values = true;
        let error = Redactor::new(policy).redact(&mut message).unwrap_err();
        assert!(matches!(error, Error::NoOutput { ref path, .. } if path == "NTE[1]-3[1].1.1"));
        assert_eq!(message, before);
    }

    #[test]
    fn a_null_fails_closed_when_quote_is_a_delimiter() {
        // D25. With `"` as the field separator, writing `""` would add two
        // field breaks: `ZXX"X"Y` would become `ZXX""""Y`, moving `Y` from
        // field 2 to field 4. Every level a null can be written at must
        // refuse, name the position, and leave the message as passed in.
        let text = "MSH\"^~\\&\"A\rZXX\"X^Y&W~Z\"Q";
        for (path, at) in [
            ("ZXX-1", "ZXX[1]-1[1].1.1"),
            ("ZXX-1[2]", "ZXX[1]-1[2].1.1"),
            ("ZXX-1.2", "ZXX[1]-1[1].2.1"),
            ("ZXX-1.2.2", "ZXX[1]-1[1].2.2"),
        ] {
            let mut message = er7::parse(text).unwrap();
            let before = message.clone();
            let policy = Policy::accept_all().with(path, Action::Null).unwrap();
            let error = Redactor::new(policy).redact(&mut message).unwrap_err();
            assert_eq!(
                error,
                Error::NullUnrepresentable { path: at.into() },
                "{path}"
            );
            assert_eq!(message, before, "{path}");
        }
        // A null rule that finds nothing to write is still not an error (D8).
        let mut message = er7::parse(text).unwrap();
        let policy = Policy::accept_all().with("ZXX-9", Action::Null).unwrap();
        let report = Redactor::new(policy).redact(&mut message).unwrap();
        assert_eq!(report.changes.len(), 0);
    }

    #[test]
    fn masking_with_quotes_never_writes_an_explicit_null() {
        // D25, D4: `mask "` on a two-character value used to write `""`,
        // which a receiver reads as "clear this value". After a full wire
        // round trip the field must hold two quote characters, not a null,
        // with the default escape character and a custom one.
        for (header, escaped) in [("MSH|^~\\&|A", r"\X2222\"), ("MSH|^~?&|A", "?X2222?")] {
            let mut message = er7::parse(&format!("{header}\rZXX|AB")).unwrap();
            let policy = Policy::accept_all()
                .with("ZXX-1", Action::Mask('"'))
                .unwrap();
            Redactor::new(policy).redact(&mut message).unwrap();
            let wire = message.to_er7();
            assert_eq!(wire, format!("{header}\rZXX|{escaped}"));
            let reread = er7::parse(&wire).unwrap();
            let field = reread.segment("ZXX").unwrap().field(1).unwrap();
            assert!(!field.is_null());
            let value = reread
                .segment("ZXX")
                .unwrap()
                .first_value(1, 1, &reread.separators);
            assert_eq!(value.as_deref(), Some(NULL));
        }
    }

    #[test]
    fn known_values_are_learned_from_the_original_message() {
        // D23, spec §2.10: collecting happens against the message as it
        // arrived. A later rule on the same position must not learn an
        // earlier rule's replacement: `TOKEN` in field 2 is unrelated and
        // stays, while the second `ORIGINAL` gets the first-collected
        // action.
        let mut message = er7::parse("MSH|^~\\&|A\rZXX|ORIGINAL|TOKEN|ORIGINAL").unwrap();
        let policy = Policy::accept_all()
            .with("ZXX-1", Action::Replace("TOKEN".into()))
            .unwrap()
            .with("ZXX-1", Action::Clear)
            .unwrap();
        let report = Redactor::new(policy).redact(&mut message).unwrap();
        assert_eq!(message.to_er7(), "MSH|^~\\&|A\rZXX||TOKEN|TOKEN");
        assert_eq!(
            report_rows(&report),
            [
                "ZXX[1]-1[1].1.1 replace TOKEN",
                "ZXX[1]-1[1].1.1 clear",
                "ZXX[1]-3[1].1.1 replace TOKEN",
            ]
        );

        // The same through a null collapse: a field-level null learns the
        // field's original leaves, not an earlier rule's replacement.
        let mut message = er7::parse("MSH|^~\\&|A\rZXX|ORIGINAL^ALPHA|TOKEN|ALPHA").unwrap();
        let policy = Policy::accept_all()
            .with("ZXX-1.2", Action::Replace("TOKEN".into()))
            .unwrap()
            .with("ZXX-1", Action::Null)
            .unwrap();
        Redactor::new(policy).redact(&mut message).unwrap();
        assert_eq!(message.to_er7(), "MSH|^~\\&|A\rZXX|\"\"|TOKEN|TOKEN");
    }

    #[test]
    fn a_second_pass_changes_nothing_with_the_sweep_on() {
        // D10 with D23: replaying a policy on its own output must be a
        // no-op. The second pass used to learn the first pass's output
        // (`ABCD`) as a known value and truncate field 2 as well.
        let input = "MSH|^~\\&|A\rZXX|ABCDEFGH|ABCD WXYZ|abcdefgh note";
        for action in [
            Action::Clear,
            Action::redacted(),
            Action::Mask('*'),
            Action::First(4),
            Action::Last(4),
            Action::Null,
        ] {
            let policy = Policy::accept_all().with("ZXX-1", action.clone()).unwrap();
            let redactor = Redactor::new(policy);
            let mut once = er7::parse(input).unwrap();
            redactor.redact(&mut once).unwrap();
            // Field 2 never held the original value, so it is untouched.
            assert_eq!(
                once.segment("ZXX")
                    .unwrap()
                    .first_value(2, 1, &once.separators)
                    .as_deref(),
                Some("ABCD WXYZ"),
                "{action}"
            );
            let mut twice = once.clone();
            let report = redactor.redact(&mut twice).unwrap();
            assert_eq!(twice, once, "{action} changed a redacted message");
            assert_eq!(report.changes.len(), 0, "{action}");
        }
    }

    #[test]
    fn a_swept_leaf_its_action_leaves_unchanged_is_not_reported() {
        // D23 with D17: the sweep found the known value, but the action
        // writes the leaf back as it was, so there is no change and no row.
        let action = Action::custom(|value, _| {
            Some(if value == "SECRET" {
                "X".into()
            } else {
                value.into()
            })
        });
        let mut message = er7::parse("MSH|^~\\&|A\rZXX|SECRET|SECRET here").unwrap();
        let policy = Policy::accept_all().with("ZXX-1", action).unwrap();
        let report = Redactor::new(policy).redact(&mut message).unwrap();
        assert_eq!(message.to_er7(), "MSH|^~\\&|A\rZXX|X|SECRET here");
        assert_eq!(report.changes.len(), 1);
    }

    #[test]
    fn the_swept_positions_depend_only_on_original_named_values() {
        // D23 property: what an earlier rule writes at a named position
        // must not change which unnamed leaves the sweep reaches. Vary the
        // earlier rule's replacement over every word the unnamed leaves
        // hold (and some that no leaf holds), with a small deterministic
        // generator for the combinations, and require the same swept rows.
        let text =
            "MSH|^~\\&|A\rZXX|ORIGINAL|TOKEN alpha|beta ORIGINAL|gamma\rNTE|1||delta TOKEN beta";
        let words = [
            "TOKEN", "alpha", "beta", "gamma", "delta", "ORIGINAL", "unused", "zeta",
        ];
        let swept = |first: &str, second: &str| -> Vec<String> {
            let mut message = er7::parse(text).unwrap();
            let policy = Policy::accept_all()
                .with("ZXX-1", Action::Replace(first.into()))
                .unwrap()
                .with("ZXX-1", Action::Replace(second.into()))
                .unwrap()
                .with("ZXX-1", Action::Clear)
                .unwrap();
            let report = Redactor::new(policy).redact(&mut message).unwrap();
            report
                .changes
                .iter()
                .map(|change| change.path.to_string())
                .filter(|path| !path.starts_with("ZXX[1]-1["))
                .collect()
        };
        let expected = swept("X", "Y");
        assert_eq!(expected, ["ZXX[1]-3[1].1.1"]);
        let mut state: u32 = 0x2545_f491;
        for _ in 0..64 {
            state = state.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            let first = words[(state >> 8) as usize % words.len()];
            let second = words[(state >> 20) as usize % words.len()];
            assert_eq!(swept(first, second), expected, "{first} then {second}");
        }
    }

    #[test]
    fn shared_first_words_do_not_crowd_one_bucket() {
        let mut known = KnownValues::default();
        for i in 0..1024 {
            known.insert(format!("示例 {i}"), &Action::Replace(i.to_string()));
        }
        assert!(known.by_word.values().all(|bucket| bucket.len() == 1));
        assert_eq!(known.find("示例 missing"), None);
        assert_eq!(known.find("示例 10230"), None);
        assert_eq!(known.find("x示例 1023"), None);
        assert_eq!(known.find("1023"), None);
        assert_eq!(
            known.find("«示例 1023»"),
            Some(&Action::Replace("1023".into()))
        );
        assert_eq!(
            known.find("示例 1023, 示例 7"),
            Some(&Action::Replace("7".into()))
        );
    }

    #[test]
    fn the_known_value_index_matches_what_a_full_scan_would() {
        // D23: the index is an optimisation, so it must find exactly what
        // checking every known value would. A value starting with a
        // non-alphanumeric character, a multi-word value, a value sharing
        // its first word with another, and first-collected precedence
        // across two buckets.
        let mut known = KnownValues::default();
        for value in [
            "#4471",
            "mrs smith",
            "mrs jones",
            "jones",
            "o'brien",
            "smith",
        ] {
            known.insert(value.to_string(), &Action::Replace(value.to_uppercase()));
        }
        // A repeat keeps the first action.
        known.insert("jones".into(), &Action::Clear);
        let found = |leaf: &str| known.find(leaf).map(ToString::to_string);
        assert_eq!(found("ref #4471 seen"), Some("replace #4471".into()));
        // `#` is not alphanumeric, so nothing is needed before it.
        assert_eq!(found("ref x#4471"), Some("replace #4471".into()));
        assert_eq!(
            found("spoke with mrs smith today"),
            Some("replace MRS SMITH".into())
        );
        assert_eq!(
            found("mrs jones and smith"),
            Some("replace MRS JONES".into())
        );
        assert_eq!(found("jones"), Some("replace JONES".into()));
        assert_eq!(found("dear o'brien,"), Some("replace O'BRIEN".into()));
        assert_eq!(found("smithson and mrs"), None);
        assert_eq!(found(""), None);
        // Precedence across buckets: "mrs smith" was collected before
        // "smith", whichever word of the leaf is looked at first.
        assert_eq!(found("smith, mrs smith"), Some("replace MRS SMITH".into()));
        // The naive reference: try every start.
        let contains_whole_word = |leaf: &str, value: &str| {
            leaf.char_indices()
                .any(|(start, _)| matches_whole_word_at(leaf, start, value))
        };
        let scan = |leaf: &str| {
            known
                .values
                .iter()
                .find(|(value, _)| contains_whole_word(leaf, value))
                .map(|(_, action)| action.to_string())
        };
        for leaf in [
            "a mrs smith b",
            "jones",
            "#4471",
            "x o'brien y",
            "nothing here",
            "smith jones",
        ] {
            assert_eq!(found(leaf), scan(leaf), "{leaf}");
        }
    }

    #[test]
    fn uncovered_reaches_the_header_after_msh_2_and_single_subcomponents() {
        // D22: MSH-3 onward is data like any other field, and a rule naming
        // one subcomponent covers only that one (found by cargo-mutants,
        // 2026-11-26).
        let message = er7::parse("MSH|^~\\&|LAB\rZXX|A&B&C").unwrap();
        let policy = Policy::accept_all()
            .with("ZXX-1.1.2", Action::Clear)
            .unwrap();
        let gaps: Vec<String> = Redactor::new(policy)
            .uncovered(&message)
            .iter()
            .map(ToString::to_string)
            .collect();
        assert_eq!(
            gaps,
            ["MSH[1]-3[1].1.1", "ZXX[1]-1[1].1.1", "ZXX[1]-1[1].1.3"]
        );
    }

    #[test]
    fn the_sweep_reaches_the_header_after_msh_2() {
        // D23 with D5: the sweep skips only MSH-1 and MSH-2, not the rest of
        // the header (found by cargo-mutants, 2026-11-26).
        let mut message = er7::parse("MSH|^~\\&|SMITHSON\rPID|1||9||SMITHSON").unwrap();
        let policy = Policy::accept_all().with("PID-5", Action::Clear).unwrap();
        Redactor::new(policy).redact(&mut message).unwrap();
        assert_eq!(message.to_er7(), "MSH|^~\\&|\rPID|1||9||");
    }

    #[test]
    fn shareable_paths_copy_only_standard_segment_ids() {
        // D26: only the standard shape is copied; every other ID gets a
        // placeholder numbered by first appearance in the message.
        for id in ["PID", "OBX", "ZP1", "Z99"] {
            assert!(is_standard_segment_id(id), "{id}");
        }
        for id in ["", "PI", "PIDX", "pid", "1AB", "ZP-", "ZÉ1", "ZSMITHJOHN"] {
            assert!(!is_standard_segment_id(id), "{id}");
        }
        let message = er7::parse("MSH|^~\\&|A\rzjones|1\rZSMITH|2\rzjones|3\rPID|4").unwrap();
        let shared = |text: &str| shareable_path(&Path::parse(text).unwrap(), &message);
        assert_eq!(shared("PID[1]-1[1].1.1"), "PID[1]-1[1].1.1");
        assert_eq!(
            shared("zjones[2]-1[1].1.1"),
            "<segment-label-1>[2]-1[1].1.1"
        );
        assert_eq!(
            shared("ZSMITH[1]-1[1].1.1"),
            "<segment-label-2>[1]-1[1].1.1"
        );
        // A non-standard ID the message does not hold is still not copied.
        assert_eq!(shared("ZOTHER[1]-1"), "<segment-label>[1]-1");
    }

    #[test]
    fn errors_never_copy_a_nonstandard_segment_id() {
        // D26 for errors: their text reaches stderr, logs, and tickets.
        let mut message = er7::parse("MSH\"^~\\&\"A\rZSMITHJOHN\"X").unwrap();
        let policy = Policy::accept_all()
            .with("ZSMITHJOHN-1", Action::Null)
            .unwrap();
        let error = Redactor::new(policy).redact(&mut message).unwrap_err();
        assert_eq!(
            error,
            Error::NullUnrepresentable {
                path: "<segment-label-1>[1]-1[1].1.1".into()
            }
        );
        let mut message = er7::parse("MSH|^~\\&|A\rZSMITHJOHN|X").unwrap();
        let policy = Policy::accept_all()
            .with("ZSMITHJOHN-1", Action::custom(|_, _| None))
            .unwrap();
        let error = Redactor::new(policy).redact(&mut message).unwrap_err();
        assert!(!error.to_string().contains("SMITHJOHN"), "{error}");
        assert!(
            matches!(error, Error::NoOutput { ref path, .. } if path == "<segment-label-1>[1]-1[1].1.1")
        );
    }

    #[test]
    fn keep_and_empty_and_null_leaves_are_still_not_errors() {
        // The fail-closed rule is for text an action was asked to redact
        // and did not: `Keep` is deliberate, and an empty or null leaf has
        // nothing to redact (D3, D4), whatever the action.
        let text = "MSH|^~\\&|LAB\rPID|1||9||SMITH||\"\"";
        let mut message = er7::parse(text).unwrap();
        let policy = Policy::accept_all()
            .with("PID-5", Action::Keep)
            .unwrap()
            .with("PID-6", Action::custom(|_, _| None))
            .unwrap()
            .with("PID-7", Action::custom(|_, _| None))
            .unwrap();
        let report = Redactor::new(policy).redact(&mut message).unwrap();
        assert!(report.is_empty());
        assert_eq!(message.to_er7(), text);
    }

    #[test]
    fn builder_still_normalises_no_op_actions_to_pass() {
        let policy = Policy::accept_all().on_unrecognised(Unrecognised::Apply(Action::Keep));
        assert_eq!(
            Redactor::new(policy).unrecognised("payload"),
            Ok(Some("payload".to_string()))
        );
    }

    #[test]
    fn out_of_range_nested_positions_are_no_ops() {
        let text = "MSH|^~\\&|LAB\rPID|1||9||SMITH^JOHN";
        let mut message = er7::parse(text).unwrap();
        let report = redact(
            policy(&["PID-5[9] clear", "PID-5[1].9 clear", "PID-5[1].1.9 clear"]),
            &mut message,
        );
        assert!(report.is_empty());
        assert_eq!(message.to_er7(), text);
    }

    #[test]
    fn null_handles_repetition_component_and_leaf_states() {
        let mut message = er7::parse("MSH|^~\\&|LAB\rPID|1|\"\"|9||SMITH^JOHN~JONES^MARY").unwrap();
        let report = redact(
            policy(&[
                "PID-2.1.1 null",
                "PID-5[1] null",
                "PID-5[1] null",
                "PID-5[2].1 null",
                "PID-5[2].1 null",
            ]),
            &mut message,
        );
        assert_eq!(
            message.to_er7(),
            "MSH|^~\\&|LAB\rPID|1|\"\"|9||\"\"~\"\"^MARY"
        );
        assert_eq!(report.len(), 2);
    }

    #[test]
    fn identity_replacements_are_not_reported_or_reencoded() {
        let text = "MSH|^~\\&|LAB\rPID|Smith \\T\\ Jones\rNTE|1||Smith \\T\\ Jones";
        let mut message = er7::parse(text).unwrap();
        let identity = Action::custom(|value, _| Some(value.to_string()));
        let report = redact(
            Policy::accept_all().with("PID-1", identity).unwrap(),
            &mut message,
        );
        assert!(report.is_empty());
        assert_eq!(message.to_er7(), text);
    }

    #[test]
    fn reject_posture_and_sweep_redact_unnamed_nonstandard_segment_names() {
        // C-2: a raw newline inside a note or stray mid-batch JSON lands in
        // `segment.name`; a rejecting posture must redact it rather than
        // letting plaintext PHI survive.
        let text = "MSH|^~\\&|LAB\r\
                    PID|1||9||SMITH^JOHN\r\
                    John Smith SSN 444-33-2222\r\
                    |leading-pipe\r\
                    \"\"|null-name\r\
                    ZLOCAL|kept-name";
        let mut message = er7::parse(text).unwrap();
        let policy = Policy::reject_all().with("ZLOCAL-1", Action::Keep).unwrap();
        let report = Redactor::new(policy).redact(&mut message).unwrap();
        let out = message.to_er7();
        assert!(!out.contains("John Smith"), "{out}");
        assert!(!out.contains("444-33-2222"), "{out}");
        assert!(out.contains("\rREDACTED\r"), "{out}");
        assert!(out.contains("\r|REDACTED\r"), "{out}");
        assert!(out.contains("\r\"\"|REDACTED\r"), "{out}");
        assert!(out.contains("\rZLOCAL|kept-name"), "{out}");
        assert!(
            shareable_paths(
                report.changes.iter().map(|c| &c.path),
                &er7::parse(text).unwrap()
            )
            .any(|p| p == "<segment-label-1>[1]"),
            "{report:?}"
        );

        // Under an accepting default with known-value sweep, a spilled line
        // mentioning a redacted name is also swept.
        let mut spilled = er7::parse(
            "MSH|^~\\&|LAB\rPID|1||9||SMITH^JOHN\rNTE|1||Called patient.\rJohn Smith confirmed",
        )
        .unwrap();
        redact(Policy::patient_identifiers(), &mut spilled);
        assert!(!spilled.to_er7().contains("Smith"), "{}", spilled.to_er7());

        // Null, identity, NullUnrepresentable, and NoOutput on non-standard segment names.
        let mut nulled = er7::parse("MSH|^~\\&|LAB\rZPHI|x").unwrap();
        redact(
            Policy::accept_all().posture(Posture::Reject(Action::Null)),
            &mut nulled,
        );
        assert_eq!(nulled.to_er7(), "MSH|^~\\&|\"\"\r\"\"|\"\"");

        let mut same = er7::parse("MSH|^~\\&|LAB\rZPHI|x").unwrap();
        redact(
            Policy::accept_all().posture(Posture::Reject(Action::Replace("ZPHI".into()))),
            &mut same,
        );
        assert_eq!(same.to_er7(), "MSH|^~\\&|ZPHI\rZPHI|ZPHI");

        let mut quoted = er7::parse("MSH\"^~\\&\"\rZPHI\"x").unwrap();
        let err = Redactor::new(Policy::accept_all().posture(Posture::Reject(Action::Null)))
            .redact(&mut quoted)
            .unwrap_err();
        assert_eq!(
            err,
            Error::NullUnrepresentable {
                path: "<segment-label-1>[1]".into()
            }
        );

        let mut failing = er7::parse("MSH|^~\\&\rZPHI|x").unwrap();
        let err = Redactor::new(
            Policy::accept_all().posture(Posture::Reject(Action::custom(|_, _| None))),
        )
        .redact(&mut failing)
        .unwrap_err();
        assert!(matches!(err, Error::NoOutput { ref path, .. } if path == "<segment-label-1>[1]"));
    }

    #[test]
    fn sweep_does_not_leak_prefix_phi_when_first_or_last_matches_a_note() {
        // H-1: a PID-7 rule that precedes NK1-2 `replace REDACTED` must not
        // have its own action run on NTE-3: `first 4` there would leave
        // "MARY" verbatim. The built-in policy says `year`, and a file
        // written from an earlier release says `first 4`.
        for older in [false, true] {
            let mut message = er7::parse(
                "MSH|^~\\&|LAB\r\
                 PID|1||PATID1234||EVERYWOMAN^EVE||19610615\r\
                 NK1|1|MARY^JONES|SPO\r\
                 NTE|1||MARY called about DOB 19610615",
            )
            .unwrap();
            let policy = if older {
                Policy::parse("PID-7 first 4\nNK1-2 replace REDACTED").unwrap()
            } else {
                Policy::patient_identifiers()
            };
            redact(policy, &mut message);
            let out = message.to_er7();
            assert!(!out.contains("MARY"), "{out}");
            assert!(!out.contains("19610615"), "{out}");
            assert!(out.ends_with("NTE|1||REDACTED"), "{out}");
        }
    }

    #[test]
    fn sweep_indexes_punctuation_prefixed_phone_numbers_and_avoids_quadratic_rescan() {
        // H-4: phone numbers starting with `(` are indexed by an
        // alphanumeric run rather than falling into `unindexed`.
        let mut message = er7::parse(
            "MSH|^~\\&|LAB\r\
             PID|1||9||SMITH^JOHN||||||||(919)379-1212\r\
             NTE|1||919 §919 call (919)379-1212 today",
        )
        .unwrap();
        redact(Policy::patient_identifiers(), &mut message);
        assert!(
            !message.to_er7().contains("379-1212"),
            "{}",
            message.to_er7()
        );

        // Multi-word value against many repetitions of its first word stays fast
        // and exercises `checked_sub` and multi-occurrence skipping.
        let mut note = "919 ".repeat(500);
        note.push_str("919-555-0100");
        let mut repeated = er7::parse(&format!(
            "MSH|^~\\&|LAB\rZXX|(919)379-1212|919-555-0100|{note}"
        ))
        .unwrap();
        redact(
            policy(&["ZXX-1 clear", "ZXX-2 replace HIDDEN"]),
            &mut repeated,
        );
        assert!(
            repeated.to_er7().ends_with("|HIDDEN"),
            "{}",
            repeated.to_er7()
        );
    }

    #[test]
    fn reject_null_leaves_empty_components_empty_and_redacts_nonfirst_header_field_2() {
        // H-6: `reject null` skips empty leaves (D3), rather than writing `""`.
        let mut message = er7::parse("MSH|^~\\&|LAB\rPID|1||||^JOHN").unwrap();
        redact(
            Policy::accept_all().posture(Posture::Reject(Action::Null)),
            &mut message,
        );
        assert_eq!(message.to_er7(), "MSH|^~\\&|\"\"\rPID|\"\"||||^\"\"");

        // M-9: only segment 0 declares message delimiters; a later BHS's field 2
        // is ordinary data and must be redacted under reject_all.
        let mut multi = er7::parse("MSH|^~\\&|LAB\rBHS|EVERYWOMAN_SECRET|X").unwrap();
        redact(Policy::reject_all(), &mut multi);
        assert_eq!(multi.to_er7(), "MSH|^~\\&|REDACTED\rBHS|REDACTED|REDACTED");

        let debug = format!(
            "{:?}",
            Redactor::new(Policy::accept_all()).with_key(987_654)
        );
        assert!(!debug.contains("987654"), "{debug}");
        assert!(debug.contains("<redacted>"), "{debug}");

        // H-5: `Unrecognised::Apply(Action::Null)` must fail closed rather than
        // normalising to `Unrecognised::Pass` and leaking raw payloads.
        let null_unrecognised =
            Policy::accept_all().on_unrecognised(Unrecognised::Apply(Action::Null));
        let err = Redactor::new(null_unrecognised)
            .unrecognised("PATIENT_SECRET_PAYLOAD")
            .unwrap_err();
        assert_eq!(
            err,
            Error::NoReplacement {
                action: "null".to_string()
            }
        );

        // M-10: expanded default policy covers PID-40, NK1 contact fields, IN2, and MRG.
        let mut merge = er7::parse(
            "MSH|^~\\&|ADT1|MCM|LABADT|MCM|20260815140000||ADT^A40|MSG9|P|2.7\r\
             PID|1||CUR123^^^MCM^MR||CURRENT^PAT|||||||||||||||||||||||||||||||||||pat@example.test\r\
             NK1|1|KIN^PAT||||||||||||||19700102||||||||||||||CONTACT^NAME|555-0100|10 OAK ST|||||999-00-1111\r\
             IN2|EMP777|888-00-2222|||||||||||||||||||||||||||||||||||||||||||||||||||||||||||MEM555||555-0199\r\
             MRG|OLD123^^^MCM^MR|OLDALT|OLDACCT|OLDPID|OLDVIS|OLDALTVIS|PRIOR^PAT",
        )
        .unwrap();
        redact(Policy::patient_identifiers(), &mut merge);
        let wire = merge.to_er7();
        for leaked in [
            "pat@example.test",
            "19700102",
            "CONTACT",
            "555-0100",
            "10 OAK ST",
            "999-00-1111",
            "EMP777",
            "888-00-2222",
            "MEM555",
            "555-0199",
            "OLD123",
            "OLDALT",
            "OLDACCT",
            "OLDPID",
            "OLDVIS",
            "OLDALTVIS",
            "PRIOR",
        ] {
            assert!(!wire.contains(leaked), "leaked {leaked:?} in {wire}");
        }
        assert_eq!(merge.query("NK1-16").unwrap().as_deref(), Some("1970"));
        assert_eq!(merge.query("MRG-7.1").unwrap().as_deref(), Some("REDACTED"));
    }

    #[test]
    fn a_boundary_is_needed_only_beside_an_alphanumeric_edge() {
        // Spec §2.10: each side is judged by the value's own edge character.
        let mut known = KnownValues::default();
        for value in ["(919)379-1212", "acme inc.", "---"] {
            known.insert(value.to_string(), &Action::redacted());
        }
        for leaf in ["tel(919)379-1212", "acme inc.west", "a---b", "---"] {
            assert!(known.find(leaf).is_some(), "{leaf}");
        }
        for leaf in ["(919)379-12125", "xacme inc.", "--"] {
            assert!(known.find(leaf).is_none(), "{leaf}");
        }

        let mut message =
            er7::parse("MSH|^~\\&|LAB\rPID|1||||||||||||(919)379-1212\rNTE|1||Tel(919)379-1212")
                .unwrap();
        redact(Policy::patient_identifiers(), &mut message);
        assert!(
            !message.to_er7().contains("379-1212"),
            "{}",
            message.to_er7()
        );
    }

    #[test]
    fn a_null_rule_leaves_empty_positions_empty() {
        // D3, spec §4.3: `""` in an empty position would tell a receiver to
        // delete a value the sender never mentioned.
        let text = "MSH|^~\\&|LAB\rPID|1||9||^JOHN~|^^|a&^b";
        for rule in [
            "PID-2 null",
            "PID-5[1].1 null",
            "PID-5[2] null",
            "PID-6 null",
            "PID-6[1] null",
            "PID-6.2 null",
            "PID-7.1.2 null",
        ] {
            let mut message = er7::parse(text).unwrap();
            let report = redact(policy(&[rule]), &mut message);
            assert!(report.is_empty(), "{rule}: {report}");
            assert_eq!(message.to_er7(), text, "{rule}");
        }

        let mut message = er7::parse(text).unwrap();
        redact(policy(&["PID null"]), &mut message);
        assert_eq!(
            message.to_er7(),
            "MSH|^~\\&|LAB\rPID|\"\"||\"\"||\"\"|^^|\"\""
        );
    }

    #[test]
    fn two_quotes_are_text_when_quote_is_a_delimiter() {
        // Spec §4.3: with `"` as the escape character, `""` is not a null.
        let text = "MSH|^~\"&|LAB\rPID|\"\"\r\"\"|x";
        let message = er7::parse(text).unwrap();
        let gaps = Redactor::new(Policy::accept_all()).uncovered(&message);
        assert!(gaps.iter().any(|p| p.to_string() == "PID[1]-1[1].1.1"));

        for (policy, written) in [
            (policy(&["PID-1 replace X"]), "X"),
            (Policy::reject_all(), "REDACTED"),
        ] {
            let mut message = er7::parse(text).unwrap();
            redact(policy, &mut message);
            assert_eq!(message.query("PID-1").unwrap().as_deref(), Some(written));
        }

        for rule in [
            "PID-1 null",
            "PID-1[1] null",
            "PID-1.1 null",
            "PID-1.1.1 null",
        ] {
            let mut message = er7::parse(text).unwrap();
            let result = Redactor::new(policy(&[rule])).redact(&mut message);
            assert!(
                matches!(result, Err(Error::NullUnrepresentable { .. })),
                "{rule}"
            );
        }
    }

    #[test]
    fn report_display_and_swept_segment_name_propagate_errors() {
        struct AlwaysFail;
        impl fmt::Write for AlwaysFail {
            fn write_str(&mut self, _s: &str) -> fmt::Result {
                Err(fmt::Error)
            }
        }
        let mut msg = er7::parse("MSH|^~\\&|LAB\rPID|1||||SMITH").unwrap();
        let report = redact(Policy::patient_identifiers(), &mut msg);
        assert!(fmt::Write::write_fmt(&mut AlwaysFail, format_args!("{report}")).is_err());

        let fail_on_second = std::sync::atomic::AtomicBool::new(false);
        let policy = Policy::accept_all()
            .with(
                "PID-5",
                Action::custom(move |_, _| {
                    if fail_on_second.swap(true, std::sync::atomic::Ordering::Relaxed) {
                        None
                    } else {
                        Some("X".to_string())
                    }
                }),
            )
            .unwrap();
        let mut leaked_seg = er7::parse("MSH|^~\\&|LAB\rPID|1||||SMITH\rZ-SMITH|1").unwrap();
        assert!(matches!(
            Redactor::new(policy).redact(&mut leaked_seg),
            Err(Error::NoOutput { .. })
        ));
    }
}
