//! The `er7-redact` command: remove patient detail from HL7® v2 messages
//! in the ER7 encoding, and say what it removed.
//!
//! With no options it applies the curated policy of spec §5.1 and writes
//! the redacted messages. `--report` says what would change and writes
//! nothing else; `--uncovered` says what no rule named and writes nothing
//! else either; `--show-policy` writes the policy itself, which is how a
//! caller turns the built-in default into a file to edit.
//!
//! This binary adds no behaviour of its own: everything it writes is the
//! library's output, formatted, except the warnings of spec §10.4, such as
//! one about a rule that may be mistyped. It uses the published public API only, so
//! anything it needs, a downstream crate can have too.
//!
//! The input/output contract — options, formats, exit codes — is specified
//! by spec §10, and pinned by the `cli_*` tests in `tests/main.rs`.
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

use std::collections::HashSet;
use std::ffi::{OsStr, OsString};
use std::fmt::Write as _;
use std::fs::{File, OpenOptions, Permissions};
use std::io::{Read, Write};
use std::path::{Path as OsPath, PathBuf};
use std::process::ExitCode;

use er7::{Message, Path, RenderOptions, Terminator};
use er7_redact::{
    Action, Policy, Posture, Redactor, Report, Rule, Unrecognised, is_standard_segment_id,
};

const USAGE: &str = "\
Redact patient detail from HL7® v2 messages in the ER7 pipe-hat encoding.

Usage: er7-redact [OPTIONS] [FILE]

Arguments:
  [FILE]  Input holding one or more messages, or a batch file;
          \"-\" or omitted reads standard input

Options:
  -p, --policy <FILE>      Read rules from a policy file; may be repeated
  -r, --rule <RULE>        Add one rule, e.g. \"PID-5 replace REDACTED\";
                           may be repeated
      --accept-all         Accept every value no rule names; applied last,
                           this switches off a policy file's \"reject\"
      --reject-all         Reject every value no rule names, the MSH
                           header included
      --all-but-the-header Reject every value no rule names, but keep the
                           MSH header so the message stays routable
  -k, --key <KEY>          Pseudonym key, a number; default 0. Not secret
                           here: visible in ps and in shell history
      --key-file <FILE>    Read the pseudonym key from FILE instead
  -m, --message <N>        Use only the Nth message of the input
  -t, --terminator <KIND>  Segment terminator to write: cr (default), lf, crlf
      --max-bytes <BYTES>  Refuse input larger than BYTES bytes
  -o, --output <FILE>      Write to FILE instead of standard output; the file
                           is replaced in one step, or left as it was
      --report             Write what would change, and not the message
      --uncovered          Write the positions no rule names, and not the
                           message
      --show-policy        Write the policy that would be applied, and exit
  -h, --help               Print help
  -V, --version            Print version

With no --policy, --rule, or posture flag, the built-in policy of the
crate's spec section 5.1 is applied: the patient identifiers in PID, NK1,
PV1, GT1, IN1, IN2, and MRG. It is a starting point, not a compliance
certification.

A payload that is not ER7 fails the run, unless a policy file says to pass
it through or to mask it whole, or --reject-all masks it.

HL7®, and FHIR® are the registered trademarks of Health Level Seven
International and their use of these trademarks does not constitute an
endorsement by HL7.";

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(Exit::Failed(message)) => {
            eprintln!("er7-redact: error: {message}");
            ExitCode::FAILURE
        }
    }
}

enum Exit {
    Failed(String),
}

fn fail<T>(message: impl Into<String>) -> Result<T, Exit> {
    Err(Exit::Failed(message.into()))
}

struct Cli {
    policies: Vec<OsString>,
    rules: Vec<String>,
    start: Option<Start>,
    accept_all: bool,
    key: u64,
    mode: OutputMode,
    show_policy: bool,
    which: Option<usize>,
    terminator: Terminator,
    max_bytes: Option<u64>,
    input: Option<OsString>,
    output: Option<OsString>,
    /// Whether a key was given, by either option.
    key_given: bool,
    /// One warning for each option that another one makes useless.
    ignored: Vec<String>,
}

fn parse_which(value: OsString) -> Result<usize, Exit> {
    let text = utf8(value, "--message")?;
    match text.parse::<usize>() {
        Ok(n) if n >= 1 => Ok(n),
        _ => fail(format!("--message wants a number from 1, not {text:?}")),
    }
}

fn parse_max_bytes(value: OsString) -> Result<u64, Exit> {
    let text = utf8(value, "--max-bytes")?;
    match text.parse::<u64>() {
        Ok(n) if n >= 1 => Ok(n),
        _ => fail(format!(
            "--max-bytes wants a positive byte count, not {text:?}"
        )),
    }
}

/// The pseudonym key, from `--key` or `--key-file` (spec §10.1). No
/// diagnostic repeats what was given: it may be the key, mistyped.
fn parse_key(key: Option<u64>, file: Option<OsString>) -> Result<u64, Exit> {
    let (name, text) = match (key, file) {
        (None, None) => return Ok(0),
        (Some(_), Some(_)) => return fail("--key and --key-file both give the key; choose one"),
        (Some(value), None) => return Ok(value),
        (None, Some(path)) => match std::fs::read_to_string(&path) {
            Ok(text) => {
                let text = text.strip_prefix('\u{feff}').unwrap_or(&text);
                ("--key-file", text.trim().to_string())
            }
            Err(e) => return fail(format!("reading {}: {e}", shown(&path))),
        },
    };
    key_number(name, &text)
}

fn key_number(name: &str, text: &str) -> Result<u64, Exit> {
    match text.parse::<u64>() {
        Ok(key) => Ok(key),
        Err(_) => fail(format!("{name} wants a number from 0 to {}", u64::MAX)),
    }
}

fn parse_terminator(text: &str) -> Result<Terminator, Exit> {
    match text {
        "cr" => Ok(Terminator::Cr),
        "lf" => Ok(Terminator::Lf),
        "crlf" => Ok(Terminator::CrLf),
        _ => fail(format!("--terminator wants cr, lf, or crlf, not {text:?}")),
    }
}

/// An argument for a diagnostic, which is one line whatever the argument holds
/// (spec §10.4): a character that breaks a line, moves the cursor, or changes
/// the direction of the text is written as its escape.
fn shown(argument: &OsStr) -> String {
    let mut out = String::new();
    for c in argument.to_string_lossy().chars() {
        if c.is_control() || matches!(c, '\u{2028}'..='\u{202e}' | '\u{2066}'..='\u{2069}') {
            out.extend(c.escape_default());
        } else {
            out.push(c);
        }
    }
    out
}

/// An option's argument that must be text rather than a file name.
fn utf8(value: OsString, name: &str) -> Result<String, Exit> {
    match value.into_string() {
        Ok(text) => Ok(text),
        Err(_) => fail(format!("{name} wants UTF-8 text")),
    }
}

fn set_input(input: &mut Option<OsString>, path: OsString) -> Result<(), Exit> {
    if input.is_some() {
        return fail("more than one input file given");
    }
    *input = Some(path);
    Ok(())
}

enum Parsed {
    Print(String),
    Run(Cli),
}

/// What to write. `--uncovered` wins if both are given, the same tolerant
/// precedence the starting-posture flags already use.
fn output_mode(report_only: bool, uncovered_only: bool) -> OutputMode {
    if uncovered_only {
        OutputMode::Uncovered
    } else if report_only {
        OutputMode::Report
    } else {
        OutputMode::Redact
    }
}

fn parse_args() -> Result<Parsed, Exit> {
    let mut policies: Vec<OsString> = Vec::new();
    let mut rules: Vec<String> = Vec::new();
    let mut start: Option<Start> = None;
    let mut accept_all = false;
    let mut key = None;
    let mut key_file: Option<OsString> = None;
    let mut report_only = false;
    let mut uncovered_only = false;
    let mut show_policy = false;
    let mut which: Option<usize> = None;
    let mut terminator: Option<Terminator> = None;
    let mut max_bytes: Option<u64> = None;
    let mut input: Option<OsString> = None;
    let mut output: Option<OsString> = None;

    // Not `args`, which panics on a file name that is not UTF-8.
    let mut args = std::env::args_os().skip(1);
    let mut after_options = false;
    while let Some(arg) = args.next() {
        if after_options {
            set_input(&mut input, arg)?;
            continue;
        }
        let mut value = |name: &str| match args.next() {
            Some(value) => Ok(value),
            None => fail(format!("missing value for {name}")),
        };
        // Every option is UTF-8; anything else is a file name or a mistake.
        // What is not UTF-8 is no option's name, and "" matches none.
        match arg.to_str().unwrap_or("") {
            "--" => after_options = true,
            "-h" | "--help" => return Ok(Parsed::Print(format!("{USAGE}\n"))),
            "-V" | "--version" => {
                return Ok(Parsed::Print(format!(
                    "er7-redact {}\n",
                    env!("CARGO_PKG_VERSION")
                )));
            }
            // Removed in 0.2, and refused by name rather than as an
            // unknown option: `-a` meant *reject* everything, so a script
            // that kept running under a renamed flag could silently have
            // switched posture (spec §10.2).
            "-a" | "--all" => {
                return fail(
                    "--all is now --all-but-the-header \
                     (or --reject-all, which redacts the header too)",
                );
            }
            "--accept-all" => {
                set_start(&mut start, Start::Neutral)?;
                accept_all = true;
            }
            "--reject-all" => set_start(&mut start, Start::RejectAll)?,
            "--all-but-the-header" => set_start(&mut start, Start::AllButTheHeader)?,
            "--report" => report_only = true,
            "--uncovered" => uncovered_only = true,
            "--show-policy" => show_policy = true,
            "-p" | "--policy" => policies.push(value("--policy")?),
            "-r" | "--rule" => rules.push(utf8(value("--rule")?, "--rule")?),
            "-o" | "--output" => output = Some(value("--output")?),
            "-k" | "--key" => key = Some(key_number("--key", &utf8(value("--key")?, "--key")?)?),
            "--key-file" => key_file = Some(value("--key-file")?),
            "-m" | "--message" => which = Some(parse_which(value("--message")?)?),
            "-t" | "--terminator" => {
                let kind = utf8(value("--terminator")?, "--terminator")?;
                terminator = Some(parse_terminator(&kind)?);
            }
            "--max-bytes" => max_bytes = Some(parse_max_bytes(value("--max-bytes")?)?),
            // Guarded like any other input: without the check, a second
            // "-" would silently replace the first input with stdin.
            "-" => set_input(&mut input, arg)?,
            _ if arg.as_encoded_bytes().starts_with(b"-") => {
                return fail(format!("unknown option: {}", shown(&arg)));
            }
            _ => set_input(&mut input, arg)?,
        }
    }

    let mode = output_mode(report_only, uncovered_only);
    let key_given = key.is_some() || key_file.is_some();
    let ignored = ignored_options(
        &[
            ("--report", report_only),
            ("--uncovered", uncovered_only),
            ("--message", which.is_some()),
            ("--terminator", terminator.is_some()),
            ("--key", key_given),
            ("--max-bytes", max_bytes.is_some()),
            ("FILE", input.is_some()),
        ],
        show_policy,
    );

    Ok(Parsed::Run(Cli {
        policies,
        rules,
        start,
        accept_all,
        key: parse_key(key, key_file)?,
        mode,
        show_policy,
        which,
        terminator: terminator.unwrap_or(Terminator::Cr),
        max_bytes,
        input,
        output,
        key_given,
        ignored,
    }))
}

/// One warning for each option that was given and can do nothing, because of
/// another one (spec §10.4). `given` says which of them were.
fn ignored_options(given: &[(&str, bool)], show_policy: bool) -> Vec<String> {
    let has = |name: &str| given.iter().any(|&(option, was)| option == name && was);
    if show_policy {
        return given
            .iter()
            .filter(|&&(_, was)| was)
            .map(|(option, _)| format!("{option} does nothing with --show-policy"))
            .collect();
    }
    let mut ignored = Vec::new();
    if has("--report") && has("--uncovered") {
        ignored.push("--report does nothing with --uncovered".to_string());
    }
    if has("--terminator") && (has("--report") || has("--uncovered")) {
        ignored.push("--terminator does nothing with --report or --uncovered".to_string());
    }
    ignored
}

/// True when some action of `policy` is `pseudonym`, the one that reads the
/// key.
fn uses_the_key(policy: &Policy) -> bool {
    let is_pseudonym = |action: &Action| *action == Action::Pseudonym;
    policy.rules.iter().any(|rule| is_pseudonym(&rule.action))
        || matches!(&policy.posture, Posture::Reject(action) if is_pseudonym(action))
        || matches!(&policy.unrecognised, Unrecognised::Apply(action) if is_pseudonym(action))
}

fn warn(warnings: &[String]) {
    for warning in warnings {
        // The output is already written, so a closed standard error is no
        // reason to fail.
        let _ = writeln!(std::io::stderr(), "er7-redact: warning: {warning}");
    }
}

fn run() -> Result<(), Exit> {
    let cli = match parse_args()? {
        Parsed::Print(text) => return write_to(std::io::stdout(), &text),
        Parsed::Run(cli) => cli,
    };

    let (policy, built_in) = policy(cli.start, cli.accept_all, &cli.policies, &cli.rules)?;
    if cli.show_policy {
        // Deliberately before any input is read, so this works with no
        // FILE argument and never blocks on standard input (spec §10.3).
        write_output(cli.output.as_deref(), &policy.to_string())?;
        warn(&cli.ignored);
        return Ok(());
    }

    let text = read_input(cli.input.as_deref(), cli.max_bytes)?;
    let sources = split_input(&text, cli.which)?;

    let redactor = Redactor::new(policy).with_key(cli.key);
    let payloads = redact_payloads(&redactor, sources, cli.mode)?;

    let options = RenderOptions {
        terminator: cli.terminator,
        trailing_terminator: true,
    };
    let rendered = match cli.mode {
        OutputMode::Uncovered => uncovered_report(&payloads, redactor.policy()),
        OutputMode::Report => report(&payloads, redactor.policy()),
        OutputMode::Redact => payloads
            .iter()
            .map(|(_, payload)| payload.to_er7_with(options))
            .collect(),
    };
    write_output(cli.output.as_deref(), &rendered)?;

    let policy = redactor.policy();
    #[expect(
        clippy::indexing_slicing,
        reason = "RCA-EXC-2: rules are only appended to the ones the policy started with"
    )]
    let added = &policy.rules[built_in..];
    let mut warnings = cli.ignored;
    if cli.key_given && !uses_the_key(policy) {
        warnings
            .push("the policy has no \"pseudonym\" action, so the key was not used".to_string());
    }
    warnings.extend(absent_segments(added, &payloads));
    warnings.extend(misspelled_segments(policy, &payloads));
    if !cli.accept_all && cannot_redact(policy) {
        warnings.push(
            "the policy has no rule that redacts and no \"reject\", so nothing in an ER7 message was redacted"
                .to_string(),
        );
    }
    warn(&warnings);
    Ok(())
}

/// One warning for each segment that `rules` name and no message has, since
/// such a rule may be mistyped (D8, spec §10.4). Redaction changes no
/// segment name that a policy line can spell, so these messages will do.
///
/// A name the built-in policy uses is not mistyped, and most messages lack
/// some of those, so a file made from `--show-policy` would always warn.
fn absent_segments(rules: &[Rule], payloads: &[(usize, Payload)]) -> Vec<String> {
    let built_in = Policy::patient_identifiers().rules;
    let mut absent: Vec<(String, Vec<String>)> = Vec::new();
    for Rule { path, .. } in rules {
        if path.segment_occurrence.is_none()
            && built_in
                .iter()
                .any(|rule| rule.path.segment == path.segment)
        {
            continue;
        }
        let present = payloads.iter().any(|(_, payload)| match payload {
            Payload::Message(message, ..) => {
                let named = message.segments.iter().filter(|s| s.name == path.segment);
                named.count() >= path.segment_occurrence.unwrap_or(1)
            }
            Payload::Unrecognised(_) => false,
        });
        if present {
            continue;
        }
        let rule = path.to_string();
        let segment = match path.segment_occurrence {
            Some(n) => format!("{}[{n}]", path.segment),
            None => path.segment.clone(),
        };
        match absent.iter_mut().find(|(name, _)| *name == segment) {
            Some((_, named)) if named.contains(&rule) => {}
            Some((_, named)) => named.push(rule),
            None => absent.push((segment, vec![rule])),
        }
    }
    absent
        .into_iter()
        .map(|(segment, named)| {
            format!(
                "no {segment} segment in the input, so nothing was done for {}",
                named.join(", ")
            )
        })
        .collect()
}

/// One warning for each segment that `policy` redacts and a message spells
/// another way, such as ` PID` or `pid`: no rule reaches it, so under an
/// accepting posture it is written as it was (D8, spec §10.4). A rejecting
/// posture redacts an unnamed segment of that shape itself.
///
/// The warning names the policy's segment, never the sender's text (D26).
fn misspelled_segments(policy: &Policy, payloads: &[(usize, Payload)]) -> Vec<String> {
    if policy.posture != Posture::Accept {
        return Vec::new();
    }
    let found: HashSet<String> = payloads
        .iter()
        .filter_map(|(_, payload)| match payload {
            Payload::Message(message, ..) => Some(&message.segments),
            Payload::Unrecognised(_) => None,
        })
        .flatten()
        .filter(|segment| !is_standard_segment_id(&segment.name))
        .map(|segment| {
            segment
                .name
                .trim_matches(|c: char| c.is_whitespace() || c.is_control() || c == '\u{feff}')
                .to_ascii_uppercase()
        })
        .collect();
    let mut warned = HashSet::new();
    policy
        .rules
        .iter()
        .filter(|rule| rule.action != Action::Keep)
        .map(|rule| rule.path.segment.as_str())
        .filter(|name| found.contains(*name) && warned.insert(*name))
        .map(|name| {
            format!(
                "a segment name in the input differs from {name} only by case or surrounding \
                 space, so the {name} rules did not reach it"
            )
        })
        .collect()
}

/// Whether no message can be changed by `policy`, as with an empty policy
/// file (spec §10.4).
fn cannot_redact(policy: &Policy) -> bool {
    policy.posture == Posture::Accept && policy.rules.iter().all(|r| r.action == Action::Keep)
}

#[derive(Clone, Copy)]
enum OutputMode {
    Redact,
    Report,
    Uncovered,
}

/// Cut the input into payloads, and keep the one `--message` asked for
/// (spec §10.1).
fn split_input(
    text: &str,
    which: Option<usize>,
) -> Result<impl ExactSizeIterator<Item = (usize, &str)>, Exit> {
    let sources = er7::split_messages(text);
    if sources.is_empty() {
        return fail("input contains no HL7 segments");
    }
    match which {
        Some(n) if n > sources.len() => {
            return fail(format!(
                "--message {n}, but the input holds {}",
                sources.len()
            ));
        }
        _ => {}
    }
    let selected: Vec<(usize, &str)> = (1_usize..)
        .zip(sources)
        .filter(|(number, _)| which.is_none_or(|which| which == *number))
        .collect();
    Ok(selected.into_iter())
}

/// Redact every payload of the input (spec §10.1).
///
/// All of them are parsed before any is written, so one the policy refuses
/// fails the run rather than producing a half-redacted output, however
/// late in a batch it is.
fn redact_payloads<'a>(
    redactor: &Redactor,
    sources: impl ExactSizeIterator<Item = (usize, &'a str)>,
    mode: OutputMode,
) -> Result<Vec<(usize, Payload)>, Exit> {
    let mut payloads = Vec::with_capacity(sources.len());
    for (number, source) in sources {
        let payload = match er7::parse(source) {
            Ok(mut message) => match mode {
                // --uncovered inspects the input tree without mutating it or
                // running actions (D22, spec §2.9).
                OutputMode::Uncovered => {
                    let uncovered = redactor.shareable_uncovered(&message);
                    Payload::Message(Box::new(message), Report::default(), uncovered)
                }
                OutputMode::Report | OutputMode::Redact => {
                    let redacted = if matches!(mode, OutputMode::Report) {
                        // Its paths are written as they are (D26).
                        redactor.redact_with_shareable_report(&mut message)
                    } else {
                        // Nobody reads it, and it can be far larger than the
                        // message (spec §8.6).
                        redactor
                            .redact_without_report(&mut message)
                            .map(|()| Report::default())
                    };
                    // Fail closed: an action that wrote nothing for a leaf
                    // aborts the run before anything is written (spec §9.2).
                    let report = match redacted {
                        Ok(report) => report,
                        Err(e) => return fail(format!("message {number}: {e}")),
                    };
                    Payload::Message(Box::new(message), report, Vec::new())
                }
            },
            // D21: what a payload that is not ER7 gets is the policy's to
            // say, and only refusing it fails the run (spec §2.8).
            Err(e) => match redactor.unrecognised(source) {
                Ok(Some(text)) => Payload::Unrecognised(text),
                Ok(None) => {
                    return fail(format!("message {number}: {}", shareable_parse_error(&e)));
                }
                // Fail closed: nothing of the payload is written.
                Err(policy) => return fail(format!("message {number}: {policy}")),
            },
        };
        payloads.push((number, payload));
    }
    Ok(payloads)
}

/// Reject conflicting starting-posture flags instead of letting one
/// silently override another (fail closed).
fn set_start(slot: &mut Option<Start>, next: Start) -> Result<(), Exit> {
    if let Some(previous) = *slot
        && previous != next
    {
        return fail(
            "--accept-all, --reject-all, and --all-but-the-header choose different postures; \
             choose one",
        );
    }
    *slot = Some(next);
    Ok(())
}

/// Never copy the first word of an unrecognised payload into stderr
/// diagnostics: even one shaped like a segment name can be a patient's (D26).
fn shareable_parse_error(error: &er7::Error) -> String {
    match error {
        er7::Error::MissingHeader(_) => er7::Error::MissingHeader(String::new()).to_string(),
        other => other.to_string(),
    }
}

/// Which built-in policy the run starts from (spec §10.2).
#[derive(Clone, Copy, PartialEq, Eq)]
enum Start {
    /// An empty accepting policy that still refuses a payload it cannot
    /// read: what `--policy` and `--rule` are applied on top of, and what
    /// `--accept-all` starts from. The CLI keeps the fail-closed
    /// disposition here even though `Policy::accept_all` passes, because
    /// a run that was asked for no policy at all has been told nothing
    /// about what an unreadable payload is worth (spec §10.2).
    Neutral,
    /// `--reject-all`.
    RejectAll,
    /// `--all-but-the-header`.
    AllButTheHeader,
}

/// One payload of the input, after the policy has had its say.
enum Payload {
    /// It parsed: the redacted message, what changed in it, and the
    /// positions no rule named, computed before redaction changed
    /// anything (spec §2.9).
    Message(Box<Message>, Report, Vec<Path>),
    /// It did not parse and the policy did not refuse it: the text to
    /// write in its place (spec §2.8).
    Unrecognised(String),
}

impl Payload {
    /// What to write for this payload, terminated so that the next one
    /// starts on its own segment.
    fn to_er7_with(&self, options: RenderOptions) -> String {
        match self {
            Payload::Message(message, ..) => message.to_er7_with(options),
            Payload::Unrecognised(text) => {
                let mut text = text.clone();
                // A passed-through payload usually carries its own line
                // ending; a masked one has had every character of it
                // replaced, and without this would run into the payload
                // after it.
                if !text.ends_with(['\r', '\n']) {
                    text.push_str(match options.terminator {
                        Terminator::Cr => "\r",
                        Terminator::Lf => "\n",
                        Terminator::CrLf => "\r\n",
                    });
                }
                text
            }
        }
    }
}

/// Assemble the policy the run applies (spec §10.2), and count the rules at
/// its start that are built in rather than the caller's. The built-in default
/// is used only when nothing else is asked for, so that what runs can be
/// predicted from the arguments.
fn policy(
    start: Option<Start>,
    accept_all: bool,
    policies: &[OsString],
    rules: &[String],
) -> Result<(Policy, usize), Exit> {
    // The CLI's own empty policy still refuses a payload it cannot read,
    // where `Policy::accept_all` passes one: a run that was handed rules
    // and nothing else has been told nothing about what an unreadable
    // payload is worth, and refusing is the answer that loses no value
    // quietly (spec §10.2).
    let neutral = || Policy::accept_all().on_unrecognised(Unrecognised::Refuse);
    let named_nothing = start.is_none() && policies.is_empty() && rules.is_empty();
    let mut policy = match start {
        // The built-in default is used only when nothing else was asked
        // for, so that what runs can be predicted from the arguments.
        _ if named_nothing => Policy::patient_identifiers(),
        Some(Start::RejectAll) => Policy::reject_all(),
        Some(Start::AllButTheHeader) => Policy::all_but_the_header(),
        Some(Start::Neutral) | None => neutral(),
    };
    let built_in = policy.rules.len();
    // The neutral start has no sweep setting of its own to defend, so the
    // first policy file's `known-values` line decides it. Appending then
    // only ever turns it on (D20, spec §10.2). A built-in start keeps its
    // sweep on whatever a file says.
    if matches!(start, Some(Start::Neutral) | None) && !policies.is_empty() {
        policy.search_known_values = false;
    }
    for path in policies {
        let name = shown(path);
        let text = match std::fs::read_to_string(path) {
            Ok(text) => text,
            Err(e) => return fail(format!("reading {name}: {e}")),
        };
        match Policy::parse(&text) {
            Ok(parsed) => policy.append(parsed),
            Err(e) => return fail(format!("{name}: {e}")),
        }
    }
    for text in rules {
        match Rule::parse(text) {
            Ok(rule) => policy.rules.push(rule),
            Err(e) => return fail(e.to_string()),
        }
    }
    // Last, and so it wins: appending never weakens a posture (D20), which
    // would leave no way at all to run a policy file's rules without its
    // `reject` line (spec §10.2).
    if accept_all {
        policy = policy.posture(Posture::Accept);
    }
    Ok((policy, built_in))
}

fn read_bounded(mut reader: impl Read, max_bytes: Option<u64>) -> std::io::Result<String> {
    let mut bytes = Vec::new();
    if let Some(limit) = max_bytes {
        reader.by_ref().take(limit).read_to_end(&mut bytes)?;
        let mut extra = [0_u8; 1];
        if reader.read(&mut extra)? != 0 {
            return Err(std::io::Error::new(
                std::io::ErrorKind::InvalidData,
                format!("input exceeds --max-bytes {limit}"),
            ));
        }
    } else {
        reader.read_to_end(&mut bytes)?;
    }
    String::from_utf8(bytes).map_err(|e| std::io::Error::new(std::io::ErrorKind::InvalidData, e))
}

fn read_input(path: Option<&OsStr>, max_bytes: Option<u64>) -> Result<String, Exit> {
    match path {
        Some(path) if path != "-" => {
            match File::open(path).and_then(|file| read_bounded(file, max_bytes)) {
                Ok(text) => Ok(text),
                Err(e) => fail(format!("reading {}: {e}", shown(path))),
            }
        }
        _ => match read_bounded(std::io::stdin().lock(), max_bytes) {
            Ok(text) => Ok(text),
            Err(e) => fail(format!("reading standard input: {e}")),
        },
    }
}

fn write_output(path: Option<&OsStr>, text: &str) -> Result<(), Exit> {
    match path.map(OsPath::new) {
        Some(path) => match write_file(path, text) {
            Ok(()) => Ok(()),
            Err(e) => fail(format!("writing {}: {e}", shown(path.as_os_str()))),
        },
        None => write_to(std::io::stdout(), text),
    }
}

/// Write `--output` so that the destination holds its old text or the new,
/// never part of either (spec §10.3).
fn write_file(path: &OsPath, text: &str) -> std::io::Result<()> {
    // Resolving a link replaces the file it names and leaves the link.
    let target = std::fs::canonicalize(path).unwrap_or_else(|_| path.to_path_buf());
    match std::fs::symlink_metadata(&target) {
        // A device, a pipe, or a dangling link cannot be replaced by a
        // rename; nor can what `/dev` stands for, such as `/dev/stdout`.
        Ok(found) if !found.is_file() || target.starts_with("/dev") => {
            std::fs::write(&target, text)
        }
        Ok(found) => {
            // A rename would replace a read-only file, so ask first.
            OpenOptions::new().write(true).open(&target)?;
            replace_file(&target, Some(found.permissions()), text)
        }
        Err(_) => replace_file(&target, None, text),
    }
}

/// Write a temporary file beside `target`, then rename it over `target`.
fn replace_file(
    target: &OsPath,
    permissions: Option<Permissions>,
    text: &str,
) -> std::io::Result<()> {
    let (temporary, file) = create_temporary(directory_of(target))?;
    let replaced = fill(file, permissions, text).and_then(|()| std::fs::rename(&temporary, target));
    if replaced.is_err() {
        // The failure worth reporting is the one already in hand.
        let _ = std::fs::remove_file(&temporary);
    }
    replaced
}

fn directory_of(path: &OsPath) -> &OsPath {
    match path.parent() {
        Some(parent) if !parent.as_os_str().is_empty() => parent,
        _ => OsPath::new("."),
    }
}

/// A new file in `directory`, under a name nothing else holds.
fn create_temporary(directory: &OsPath) -> std::io::Result<(PathBuf, File)> {
    let mut attempt = 0_u8;
    loop {
        let name = format!(".er7-redact-{}-{attempt}.tmp", std::process::id());
        let candidate = directory.join(name);
        match (
            OpenOptions::new()
                .write(true)
                .create_new(true)
                .open(&candidate),
            attempt.checked_add(1),
        ) {
            (Ok(file), _) => return Ok((candidate, file)),
            (Err(e), Some(next)) if e.kind() == std::io::ErrorKind::AlreadyExists => {
                attempt = next;
            }
            (Err(e), _) => return Err(e),
        }
    }
}

fn fill(mut file: File, permissions: Option<Permissions>, text: &str) -> std::io::Result<()> {
    // Before the text goes in, so it is never more readable than before.
    if let Some(permissions) = permissions {
        file.set_permissions(permissions)?;
    }
    file.write_all(text.as_bytes())?;
    file.sync_all()
}

fn write_to(mut writer: impl Write, text: &str) -> Result<(), Exit> {
    match writer
        .write_all(text.as_bytes())
        .and_then(|()| writer.flush())
    {
        Ok(()) => Ok(()),
        // A closed pipe is how `head` says it has seen enough.
        Err(e) if e.kind() == std::io::ErrorKind::BrokenPipe => Ok(()),
        Err(e) => fail(format!("writing to standard output: {e}")),
    }
}

/// Lay every change out next to the path that names it (spec §10.3).
fn report(payloads: &[(usize, Payload)], policy: &Policy) -> String {
    let mut out = String::new();
    for (index, (number, payload)) in payloads.iter().enumerate() {
        if index > 0 {
            out.push('\n');
        }
        if payloads.len() > 1 {
            let _ = writeln!(out, "# message {number}");
        }
        let report = match payload {
            Payload::Message(_, report, _) => report,
            // A payload with no positions in it has no rows to write. It
            // gets a comment instead, which no reader can mistake for a
            // change (spec §10.3).
            Payload::Unrecognised(_) => {
                let what = match &policy.unrecognised {
                    Unrecognised::Pass => "passed through".to_string(),
                    Unrecognised::Apply(action) => action.to_string(),
                    // A refused payload normally fails before reporting, but
                    // keep this formatter total for callers and tests that
                    // assemble payloads directly.
                    Unrecognised::Refuse => "refused".to_string(),
                };
                let _ = writeln!(out, "# message {number}: unrecognised payload, {what}");
                continue;
            }
        };
        let paths: Vec<String> = report.changes.iter().map(|c| c.path.to_string()).collect();
        // The path column is 8 to 28 characters wide (spec §10.3).
        let width = match paths.iter().map(String::len).max() {
            None | Some(..8) => 8,
            Some(29..) => 28,
            Some(width) => width,
        };
        for (path, change) in paths.iter().zip(&report.changes) {
            let _ = writeln!(out, "{path:<width$}  {}", change.action);
        }
    }
    out
}

/// List every position no rule names, one per line (spec §10.3, §2.9).
fn uncovered_report(payloads: &[(usize, Payload)], policy: &Policy) -> String {
    let mut out = String::new();
    for (index, (number, payload)) in payloads.iter().enumerate() {
        if index > 0 {
            out.push('\n');
        }
        if payloads.len() > 1 {
            let _ = writeln!(out, "# message {number}");
        }
        let gaps = match payload {
            Payload::Message(_, _, gaps) => gaps,
            // Same reasoning as `report`: nothing parsed, so there are no
            // positions to name, and a comment says so instead.
            Payload::Unrecognised(_) => {
                let what = match &policy.unrecognised {
                    Unrecognised::Pass => "passed through".to_string(),
                    Unrecognised::Apply(action) => action.to_string(),
                    Unrecognised::Refuse => "refused".to_string(),
                };
                let _ = writeln!(out, "# message {number}: unrecognised payload, {what}");
                continue;
            }
        };
        for path in gaps {
            let _ = writeln!(out, "{path}");
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use er7_redact::Action;

    struct FailingWriter {
        on_write: Option<std::io::ErrorKind>,
        on_flush: Option<std::io::ErrorKind>,
    }

    impl Write for FailingWriter {
        fn write(&mut self, buffer: &[u8]) -> std::io::Result<usize> {
            match self.on_write {
                Some(kind) => Err(std::io::Error::from(kind)),
                None => Ok(buffer.len()),
            }
        }

        fn flush(&mut self) -> std::io::Result<()> {
            match self.on_flush {
                Some(kind) => Err(std::io::Error::from(kind)),
                None => Ok(()),
            }
        }
    }

    #[test]
    fn a_failed_replacement_leaves_no_temporary_file() {
        let directory =
            std::env::temp_dir().join(format!("er7-redact-atomic-{}", std::process::id()));
        let occupied = directory.join("occupied");
        std::fs::create_dir_all(occupied.join("child")).unwrap();
        // A name already taken is stepped over, not overwritten.
        let taken = directory.join(format!(".er7-redact-{}-0.tmp", std::process::id()));
        std::fs::write(&taken, "mine").unwrap();

        // A file cannot be renamed over a directory.
        assert!(replace_file(&occupied, None, "text").is_err());
        assert_eq!(std::fs::read_to_string(&taken).unwrap(), "mine");
        assert_eq!(std::fs::read_dir(&directory).unwrap().count(), 2);

        // With a usable destination the same step over the taken name works.
        let new = directory.join("new");
        replace_file(&new, None, "text").unwrap();
        assert_eq!(std::fs::read_to_string(&new).unwrap(), "text");
        assert_eq!(std::fs::read_to_string(&taken).unwrap(), "mine");

        // Writing to a directory fails as it always did.
        assert!(write_file(&occupied, "text").is_err());
        std::fs::remove_dir_all(&directory).unwrap();
    }

    #[test]
    fn a_bare_file_name_is_written_in_the_current_directory() {
        assert_eq!(directory_of(OsPath::new("out.er7")), OsPath::new("."));
        assert_eq!(directory_of(OsPath::new("a/out.er7")), OsPath::new("a"));
    }

    #[test]
    fn output_treats_closed_pipes_as_success() {
        assert!(
            write_to(
                FailingWriter {
                    on_write: Some(std::io::ErrorKind::BrokenPipe),
                    on_flush: None,
                },
                "text",
            )
            .is_ok()
        );
        assert!(
            write_to(
                FailingWriter {
                    on_write: None,
                    on_flush: Some(std::io::ErrorKind::BrokenPipe),
                },
                "text",
            )
            .is_ok()
        );
    }

    #[test]
    fn output_reports_other_write_and_flush_failures() {
        let error = write_to(
            FailingWriter {
                on_write: Some(std::io::ErrorKind::PermissionDenied),
                on_flush: None,
            },
            "text",
        )
        .expect_err("permission errors must be reported");
        assert!(matches!(error, Exit::Failed(message) if message.contains("standard output")));

        let error = write_to(
            FailingWriter {
                on_write: None,
                on_flush: Some(std::io::ErrorKind::WriteZero),
            },
            "text",
        )
        .expect_err("flush errors must be reported");
        assert!(matches!(error, Exit::Failed(message) if message.contains("standard output")));

        assert!(
            write_to(
                FailingWriter {
                    on_write: None,
                    on_flush: None,
                },
                "text",
            )
            .is_ok()
        );
    }

    #[test]
    fn an_action_that_writes_nothing_fails_the_run_with_no_output() {
        // RCA-TEST-8. The policy language cannot express such an action,
        // but a library caller embedding this code path can, and the run
        // must fail closed. The failure is in the *second* message, and
        // `redact_payloads` returns nothing for the first either: every
        // payload is redacted before any is written (spec §10.1).
        let first = "MSH|^~\\&|LAB\rPID|1||9||SMITH^JOHN";
        let second = "MSH|^~\\&|LAB\rPID|1||9||JONES^BARBARA";
        let policy = Policy::accept_all()
            .with(
                "PID-5",
                Action::custom(|v, _| (!v.starts_with("JON")).then(|| "X".into())),
            )
            .unwrap();
        let redactor = Redactor::new(policy);
        let result = redact_payloads(
            &redactor,
            [(1, first), (2, second)].into_iter(),
            OutputMode::Redact,
        );
        assert!(matches!(
            result,
            Err(Exit::Failed(message))
                if message == "message 2: the action \"<custom>\" writes nothing at \
                   PID[1]-5[1].1.1, so the value cannot be redacted"
                    && !message.contains("JONES")
                    && !message.contains("SMITH")
        ));
    }

    #[test]
    fn an_unrecognised_action_that_writes_nothing_fails_the_run() {
        // RCA-TEST-8. The payload is not ER7, and its action writes
        // nothing: the run fails closed rather than writing the payload.
        let mut policy = Policy::accept_all();
        policy.unrecognised = Unrecognised::Apply(Action::custom(|_, _| None));
        let redactor = Redactor::new(policy);
        let result = redact_payloads(
            &redactor,
            [(3, "SECRET-PAYLOAD")].into_iter(),
            OutputMode::Uncovered,
        );
        assert!(matches!(
            result,
            Err(Exit::Failed(message))
                if message == "message 3: the unrecognised-payload action \"<custom>\" \
                   writes nothing, so the payload cannot be redacted"
                    && !message.contains("SECRET")
        ));
    }

    #[test]
    fn unrecognised_rendering_preserves_existing_line_endings() {
        let payload = Payload::Unrecognised("already\n".into());
        let rendered = payload.to_er7_with(RenderOptions {
            terminator: Terminator::Cr,
            trailing_terminator: true,
        });
        assert_eq!(rendered, "already\n");
    }

    #[test]
    fn reports_describe_refused_payloads_totally() {
        let payloads = [(1, Payload::Unrecognised("payload".into()))];
        let policy = Policy::accept_all().on_unrecognised(Unrecognised::Refuse);
        assert!(report(&payloads, &policy).contains("refused"));
        assert!(uncovered_report(&payloads, &policy).contains("refused"));

        let policy = Policy::accept_all().on_unrecognised(Unrecognised::Pass);
        assert!(uncovered_report(&payloads, &policy).contains("passed through"));
    }

    #[test]
    fn read_bounded_enforces_limits_and_reports_io_errors() {
        struct FailingReader;
        impl Read for FailingReader {
            fn read(&mut self, _buf: &mut [u8]) -> std::io::Result<usize> {
                Err(std::io::Error::other("read failed"))
            }
        }

        assert_eq!(
            read_bounded(std::io::Cursor::new(b"MSH|"), Some(4)).unwrap(),
            "MSH|"
        );
        let err = read_bounded(std::io::Cursor::new(b"MSH||"), Some(4)).unwrap_err();
        assert!(err.to_string().contains("input exceeds --max-bytes 4"));
        assert!(read_bounded(FailingReader, None).is_err());
        assert!(read_bounded(FailingReader, Some(4)).is_err());
        assert!(read_bounded(b"MSH|".chain(FailingReader), Some(4)).is_err());
        assert!(read_bounded(std::io::Cursor::new(b"\xff"), None).is_err());
    }
}
