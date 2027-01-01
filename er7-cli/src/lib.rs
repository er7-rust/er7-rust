//! The `er7` command: read HL7® v2 messages in ER7 encoding and show what
//! is in them.
//!
//! Install with `cargo install er7-cli`. Try a query on a synthetic message.
//!
//! ```sh
//! er7 fake --seed 7 | er7 -q PID-5.1
//! ```
//!
//! The default output is an outline — one line per value, labelled with the
//! HL7 path that names it — because the hardest thing about a pipe-hat
//! message is working out which position a value is actually in. Every
//! label is a valid `--query` argument, so a path read off the outline can
//! be pasted straight back in. The exception, a segment name no path can
//! spell, is marked with `!`.
//!
//! The command adds no behaviour of its own: everything it prints is the
//! output of the `er7-core` and `er7-fake` libraries, formatted. It uses their
//! published public APIs only. The binary calls [`run`]; so can a program
//! that depends on `er7` with its `cli` feature.
//!
//! The input/output contract — options, outline format, exit codes — is
//! specified by `spec/index.md`, and pinned by the `cli_*` tests in
//! `tests/main.rs`.
//!
//! HL7®, and FHIR® are the registered trademarks of Health Level Seven
//! International and their use of these trademarks does not constitute an
//! endorsement by HL7.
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

use std::collections::HashMap;
use std::ffi::{OsStr, OsString};
use std::fmt::Write as _;
use std::fs::{File, OpenOptions, Permissions};
use std::hash::{BuildHasher, Hasher, RandomState};
use std::io::{IsTerminal, Read, Write};
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use clap::error::{ContextKind, ErrorKind};
use clap::{Parser, Subcommand, ValueEnum};
use er7::{Message, RenderOptions, Subcomponent, Terminator};
use er7_fake::{Faker, Kind};

const USAGE: &str = "\
Read HL7® v2 messages in the ER7 pipe-hat encoding.

Usage: er7 [OPTIONS] [FILE]
       er7 fake [OPTIONS] [KIND]

Commands:
  fake  Write synthetic messages; see `er7 fake --help`

Arguments:
  [FILE]  Input holding one or more messages, or a batch file;
          \"-\" or omitted reads standard input. With no
          arguments at a terminal, print this help

Options:
  -q, --query <PATH>       Print the values at an HL7 path such as PID-5.1
                           or OBX[2]-5; may be given more than once
  -n, --normalize          Rewrite the input as canonical ER7
  -m, --message <N>        Use only the Nth message of the input
  -r, --raw                Show text as sent, without decoding escapes;
                           not with --normalize. With --query, control
                           characters are written as they are
  -t, --terminator <KIND>  Segment terminator for --normalize to write:
                           cr (default), lf, crlf
      --max-bytes <BYTES>  Refuse input larger than BYTES bytes
      --max-outline-bytes <BYTES>
                           Limit outline output (default 67108864 bytes)
  -o, --output <FILE>      Write to FILE instead of standard output
  -h, --help               Print help
  -V, --version            Print version

With neither --query nor --normalize, print an outline of every value in
the input, labelled with the HL7 path that names it.

HL7®, and FHIR® are the registered trademarks of Health Level Seven
International and their use of these trademarks does not constitute an
endorsement by HL7.";

/// What the command was asked to produce.
enum Action {
    /// Label every value with its path.
    Outline,
    /// Print the values found at each of these paths.
    Query(Vec<er7::Path>),
    /// Write the messages back out as canonical ER7.
    Normalize,
}

/// Runs the `er7` command with this process's arguments, reading standard
/// input and writing standard output, and returns its exit code.
pub fn run() -> ExitCode {
    match execute() {
        Ok(()) => ExitCode::SUCCESS,
        Err(Exit::Failed(message)) => {
            eprintln!("er7: error: {message}");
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

/// The command line as clap reads it. Values are kept as the operating system
/// gave them and checked afterwards, so that each diagnostic names its option.
#[derive(Parser)]
#[command(
    name = "er7",
    // Not the file name, which is `er7.exe` on Windows.
    bin_name = "er7",
    version,
    override_help = USAGE,
    args_conflicts_with_subcommands = true,
    args_override_self = true,
    disable_help_subcommand = true
)]
struct Arguments {
    #[command(subcommand)]
    command: Option<Command>,
    #[arg(short, long, allow_hyphen_values = true)]
    query: Vec<OsString>,
    #[arg(short, long)]
    normalize: bool,
    #[arg(short, long)]
    raw: bool,
    #[arg(short, long, allow_hyphen_values = true)]
    message: Vec<OsString>,
    #[arg(short, long, allow_hyphen_values = true)]
    terminator: Vec<OsString>,
    #[arg(long, allow_hyphen_values = true)]
    max_bytes: Vec<OsString>,
    #[arg(long, allow_hyphen_values = true)]
    max_outline_bytes: Vec<OsString>,
    #[arg(short, long, allow_hyphen_values = true)]
    output: Option<OsString>,
    // A list, so that a second input gets this command's own diagnostic.
    file: Vec<OsString>,
}

#[derive(Subcommand)]
enum Command {
    #[command(
        about = "Write synthetic HL7® v2 messages; every value is invented",
        after_help = "HL7®, and FHIR® are the registered trademarks of Health Level Seven\n\
                      International and their use of these trademarks does not constitute an\n\
                      endorsement by HL7."
    )]
    Fake(FakeArguments),
}

#[derive(clap::Args)]
#[command(args_override_self = true)]
struct FakeArguments {
    /// The kind of message to write
    #[arg(value_enum, default_value_t = FakeKind::AdtA01)]
    kind: FakeKind,
    /// How many messages to write, 1 to 10000
    #[arg(short, long, default_value_t = 1, value_parser = clap::value_parser!(u16).range(1..=10_000))]
    count: u16,
    /// Repeat a run exactly, by its seed [default: random, named on stderr]
    #[arg(short, long)]
    seed: Option<u64>,
    /// Segment terminator [default: cr, or lf on a terminal]
    #[arg(short, long, value_enum)]
    terminator: Option<FakeTerminator>,
    /// Write to FILE instead of standard output
    #[arg(short, long)]
    output: Option<OsString>,
}

#[derive(Clone, Copy, ValueEnum)]
enum FakeKind {
    AdtA01,
    AdtA08,
    OruR01,
}

#[derive(Clone, Copy, ValueEnum)]
enum FakeTerminator {
    Cr,
    Lf,
    Crlf,
}

struct Cli {
    action: Action,
    raw: bool,
    which: Option<usize>,
    terminator: Terminator,
    max_bytes: Option<u64>,
    max_outline_bytes: u64,
    input: Option<OsString>,
    output: Option<OsString>,
}

const DEFAULT_OUTLINE_BYTES: u64 = 64 * 1024 * 1024;

fn byte_limit(name: &str, values: Vec<OsString>) -> Result<Option<u64>, Exit> {
    let mut limit = None;
    for value in values {
        let text = utf8(name, value)?;
        match text.parse::<u64>() {
            Ok(n) if n >= 1 => limit = Some(n),
            _ => return fail(format!("{name} wants a positive byte count, not {text:?}")),
        }
    }
    Ok(limit)
}

enum Parsed {
    Print(String),
    Run(Cli),
    Fake(FakeArguments),
}

/// One of clap's errors as this command's one-line diagnostic.
fn usage_error(error: &clap::Error) -> Exit {
    let context = |kind| error.get(kind).map(ToString::to_string);
    let argument = context(ContextKind::InvalidArg);
    let message = match (error.kind(), argument.as_deref()) {
        (ErrorKind::UnknownArgument, Some(argument)) if argument.starts_with('-') => {
            format!("unknown option: {argument}")
        }
        (ErrorKind::InvalidValue, Some(argument))
            if context(ContextKind::InvalidValue).as_deref() == Some("") =>
        {
            let name = argument.split(' ').next().unwrap_or(argument);
            format!("missing value for {name}")
        }
        _ => {
            let text = error.render().to_string();
            let first = text.split("\n\n").next().unwrap_or(&text);
            let words: Vec<&str> = first.split_whitespace().collect();
            words.join(" ").trim_start_matches("error: ").to_string()
        }
    };
    Exit::Failed(for_display(&message))
}

/// The value of an option that has to be text.
fn utf8(name: &str, value: OsString) -> Result<String, Exit> {
    value
        .into_string()
        .or_else(|_| fail(format!("{name} wants UTF-8 text")))
}

/// A command typed with no arguments at a terminal has no input to read, so it
/// asks for help (spec §12.1).
fn help_if_bare(mut arguments: Vec<OsString>, terminal: bool) -> Vec<OsString> {
    if arguments.len() <= 1 && terminal {
        arguments.push("--help".into());
    }
    arguments
}

fn parse_args() -> Result<Parsed, Exit> {
    // `args_os`, because a file name need not be UTF-8 (spec C2).
    let arguments = help_if_bare(
        std::env::args_os().collect(),
        std::io::stdin().is_terminal(),
    );
    let arguments = match Arguments::try_parse_from(arguments) {
        Ok(arguments) => arguments,
        Err(e) if matches!(e.kind(), ErrorKind::DisplayHelp | ErrorKind::DisplayVersion) => {
            return Ok(Parsed::Print(e.render().to_string()));
        }
        Err(e) => return Err(usage_error(&e)),
    };
    if let Some(Command::Fake(fake)) = arguments.command {
        return Ok(Parsed::Fake(fake));
    }

    let mut which = None;
    for value in arguments.message {
        let text = utf8("--message", value)?;
        match text.parse::<usize>() {
            Ok(n) if n >= 1 => which = Some(n),
            _ => return fail(format!("--message wants a number from 1, not {text:?}")),
        }
    }
    let terminator_given = !arguments.terminator.is_empty();
    let mut terminator = Terminator::Cr;
    for value in arguments.terminator {
        let text = utf8("--terminator", value)?;
        terminator = match text.as_str() {
            "cr" => Terminator::Cr,
            "lf" => Terminator::Lf,
            "crlf" => Terminator::CrLf,
            _ => return fail(format!("--terminator wants cr, lf, or crlf, not {text:?}")),
        };
    }
    let max_bytes = byte_limit("--max-bytes", arguments.max_bytes)?;
    let max_outline_bytes = byte_limit("--max-outline-bytes", arguments.max_outline_bytes)?;
    if max_outline_bytes.is_some() && (arguments.normalize || !arguments.query.is_empty()) {
        return fail("--max-outline-bytes applies only to an outline");
    }
    let mut files = arguments.file.into_iter();
    let input = files.next();
    if files.next().is_some() {
        return fail("more than one input file given");
    }

    let mut queries = Vec::with_capacity(arguments.query.len());
    for value in arguments.query {
        queries.push(utf8("--query", value)?);
    }
    if arguments.normalize && !queries.is_empty() {
        return fail("--normalize and --query ask for different output; choose one");
    }
    // An ignored option would hide a mistake in a script (spec C6).
    if arguments.normalize && arguments.raw {
        return fail(
            "--raw has no effect with --normalize, which always writes text as sent; remove --raw",
        );
    }
    if terminator_given && !arguments.normalize {
        return fail(
            "--terminator has no effect without --normalize; add --normalize or remove --terminator",
        );
    }
    let action = if arguments.normalize {
        Action::Normalize
    } else if queries.is_empty() {
        Action::Outline
    } else {
        let mut parsed = Vec::with_capacity(queries.len());
        for path in &queries {
            match path.parse::<er7::Path>() {
                Ok(path) => parsed.push(path),
                Err(e) => return fail(e.to_string()),
            }
        }
        Action::Query(parsed)
    };

    Ok(Parsed::Run(Cli {
        action,
        raw: arguments.raw,
        which,
        terminator,
        max_bytes,
        max_outline_bytes: max_outline_bytes.unwrap_or(DEFAULT_OUTLINE_BYTES),
        input,
        output: arguments.output,
    }))
}

/// What ends each synthetic segment (spec §12.6). A carriage return alone
/// makes a terminal overwrite each segment with the next, so what a person
/// reads there ends in line feeds.
fn segment_ending(chosen: Option<FakeTerminator>, terminal: bool) -> &'static str {
    match chosen {
        Some(FakeTerminator::Lf) => "\n",
        Some(FakeTerminator::Crlf) => "\r\n",
        None if terminal => "\n",
        Some(FakeTerminator::Cr) | None => "\r",
    }
}

/// Write synthetic messages (spec C5).
fn fake(arguments: &FakeArguments) -> Result<(), Exit> {
    let kind = match arguments.kind {
        FakeKind::AdtA01 => Kind::AdtA01,
        FakeKind::AdtA08 => Kind::AdtA08,
        FakeKind::OruR01 => Kind::OruR01,
    };
    let terminal = arguments.output.is_none() && std::io::stdout().is_terminal();
    let ending = segment_ending(arguments.terminator, terminal);
    let seed = arguments.seed.unwrap_or_else(random_seed);
    let mut faker = Faker::with_seed(seed);
    let mut out = String::new();
    for _ in 0..arguments.count {
        out.push_str(&faker.message_er7(kind).replace('\r', ending));
    }
    write_output(arguments.output.as_deref(), &out)?;
    if arguments.seed.is_none() {
        // The messages are written, so a closed standard error is no reason
        // to fail.
        let _ = writeln!(
            std::io::stderr(),
            "er7: note: repeat this run with --seed {seed}"
        );
    }
    Ok(())
}

/// A seed that differs from run to run (spec §12.6), from the random keys that
/// the standard library gives its hash maps.
fn random_seed() -> u64 {
    RandomState::new().build_hasher().finish()
}

fn execute() -> Result<(), Exit> {
    let cli = match parse_args()? {
        Parsed::Print(text) => return write_to(std::io::stdout(), &text),
        Parsed::Run(cli) => cli,
        Parsed::Fake(arguments) => return fake(&arguments),
    };

    let text = read_input(cli.input.as_deref(), cli.max_bytes)?;
    let sources = er7::split_messages(&text);
    if sources.is_empty() {
        return fail("input contains no HL7 segments");
    }
    match cli.which {
        Some(n) if n > sources.len() => {
            return fail(format!(
                "--message {n}, but the input holds {}",
                sources.len()
            ));
        }
        _ => {}
    }

    let mut messages = Vec::new();
    for (number, source) in (1_usize..).zip(&sources) {
        if cli.which.is_some_and(|which| which != number) {
            continue;
        }
        match er7::parse(source) {
            Ok(message) => messages.push(message),
            Err(e) => return fail(format!("message {number}: {e}")),
        }
    }

    let options = RenderOptions {
        terminator: cli.terminator,
        trailing_terminator: true,
    };
    let rendered = match cli.action {
        Action::Normalize => messages.iter().map(|m| m.to_er7_with(options)).collect(),
        Action::Query(paths) => query(&messages, &paths, cli.raw),
        Action::Outline => outline(&messages, cli.raw, cli.max_outline_bytes)?,
    };

    write_output(cli.output.as_deref(), &rendered)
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
    match path.filter(|&path| path != "-") {
        None => match read_bounded(std::io::stdin().lock(), max_bytes) {
            Ok(text) => Ok(text),
            Err(e) => fail(format!("reading standard input: {e}")),
        },
        Some(path) => match File::open(path).and_then(|file| read_bounded(file, max_bytes)) {
            Ok(text) => Ok(text),
            Err(e) => fail(format!(
                "reading {}: {e}",
                for_display(&path.to_string_lossy())
            )),
        },
    }
}

fn write_output(path: Option<&OsStr>, text: &str) -> Result<(), Exit> {
    match path {
        Some(path) => match write_file(Path::new(path), text) {
            Ok(()) => Ok(()),
            Err(e) => fail(format!(
                "writing {}: {e}",
                for_display(&path.to_string_lossy())
            )),
        },
        None => write_to(std::io::stdout(), text),
    }
}

/// Write `--output` so that the destination holds its old text or the new,
/// never part of either (spec §12.4).
fn write_file(path: &Path, text: &str) -> std::io::Result<()> {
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
    target: &Path,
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

fn directory_of(path: &Path) -> &Path {
    match path.parent() {
        Some(parent) if !parent.as_os_str().is_empty() => parent,
        _ => Path::new("."),
    }
}

/// A new file in `directory`, under a name nothing else holds.
fn create_temporary(directory: &Path) -> std::io::Result<(PathBuf, File)> {
    let mut attempt = 0_u8;
    loop {
        let name = format!(".er7-{}-{attempt}.tmp", std::process::id());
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

/// Print every value found at each path, one per line, across every
/// message. A path that matches nothing contributes nothing.
fn query(messages: &[Message], paths: &[er7::Path], raw: bool) -> String {
    let mut out = String::new();
    for path in paths {
        for message in messages {
            let values = if raw {
                message.query_path_raw(path)
            } else {
                message.query_path(path)
            };
            for value in values {
                if raw {
                    out.push_str(&value);
                } else {
                    out.push_str(&for_display(&value));
                }
                out.push('\n');
            }
        }
    }
    out
}

/// Lay out every value in every message next to the HL7 path that names it.
fn outline(messages: &[Message], raw: bool, limit: u64) -> Result<String, Exit> {
    let mut out = String::new();
    let mut remaining = limit;
    let mut charge = |bytes: usize| {
        remaining = u64::try_from(bytes)
            .ok()
            .and_then(|bytes| remaining.checked_sub(bytes))
            .ok_or_else(|| Exit::Failed(format!("outline exceeds --max-outline-bytes {limit}")))?;
        Ok::<(), Exit>(())
    };
    for (number, message) in (1_usize..).zip(messages) {
        if messages.len() > 1 {
            let gap = if number == 1 { "" } else { "\n" };
            let heading = format!("{gap}# message {number}{}\n", describe(message));
            charge(heading.len())?;
            out.push_str(&heading);
        }
        let segments = rows(message, raw);
        let widest = segments
            .iter()
            .flat_map(|segment| {
                segment.fields.iter().map(|(suffix, _)| {
                    #[expect(
                        clippy::arithmetic_side_effects,
                        reason = "RCA-EXC-2: both are lengths of strings held in memory"
                    )]
                    let width = segment.width + suffix.len();
                    width
                })
            })
            .max();
        // The column is 8 to 28 characters wide (spec §12.3).
        let width = match widest {
            None | Some(..8) => 8,
            Some(29..) => 28,
            Some(width) => width,
        };

        for segment in segments {
            // The suffix is ASCII. Alignment counts characters, the budget counts bytes.
            // A label wider than the clamped column gets no padding.
            let padding = width.max(segment.width).abs_diff(segment.width);
            for (suffix, value) in &segment.fields {
                charge(segment.prefix.len())?;
                charge(suffix.len().max(padding))?;
                charge(value.len())?;
                charge(3)?; // Two spaces and a newline.
            }
            for (suffix, value) in segment.fields {
                let _ = writeln!(out, "{}{suffix:<padding$}  {value}", segment.prefix);
            }
        }
    }
    Ok(out)
}

/// A short summary of a message for the outline's heading, e.g.
/// ": ORU^R01 MSG9 (HL7 2.5)". Every part is optional, because a message
/// that omits them still has to be readable.
fn describe(message: &Message) -> String {
    let mut parts = Vec::new();
    if let Some(code) = message.message_code() {
        match message.trigger_event() {
            Some(trigger) => parts.push(format!("{code}^{trigger}")),
            None => parts.push(code),
        }
    }
    parts.extend(message.control_id());
    parts.extend(message.version().map(|v| format!("(HL7 {v})")));
    if parts.is_empty() {
        return String::new();
    }
    format!(": {}", for_display(&parts.join(" ")))
}

// Store a sender-supplied segment name once, however many leaves it has.
struct SegmentRows {
    prefix: String,
    width: usize,
    fields: Vec<(String, String)>,
}

fn rows(message: &Message, raw: bool) -> Vec<SegmentRows> {
    // A repeated name needs an index even on its first occurrence.
    let mut counts = HashMap::new();
    for segment in &message.segments {
        let (total, _) = counts
            .entry(segment.name.as_str())
            .or_insert((0usize, 0usize));
        #[expect(
            clippy::arithmetic_side_effects,
            reason = "RCA-EXC-2: it counts segments held in a Vec"
        )]
        {
            *total += 1;
        }
    }
    let mut segments = Vec::new();
    for segment in &message.segments {
        // Every name was counted above, so this finds its entry.
        let (total, occurrence) = counts
            .entry(segment.name.as_str())
            .or_insert((0usize, 0usize));
        let name = label_name(&segment.name);
        let prefix = if *total > 1 {
            #[expect(
                clippy::arithmetic_side_effects,
                reason = "RCA-EXC-2: it counts segments held in a Vec"
            )]
            {
                *occurrence += 1;
            }
            format!("{name}[{occurrence}]")
        } else {
            name
        };
        let mut rows = Vec::new();
        for (number, field) in (1_usize..).zip(&segment.fields) {
            let label = format!("-{number}");
            // A header's first two fields are the delimiters themselves.
            if segment.is_header() && number <= 2 {
                let text = field.to_er7(&message.separators);
                if !text.is_empty() {
                    rows.push((label, for_display(&text)));
                }
                continue;
            }
            if field.is_empty() {
                continue;
            }
            match field.repetitions.as_slice() {
                [only] => push_repetition(&mut rows, label, only, message, raw),
                many => {
                    for (number, repetition) in (1_usize..).zip(many) {
                        if repetition.is_empty() {
                            continue;
                        }
                        let label = format!("{label}[{number}]");
                        push_repetition(&mut rows, label, repetition, message, raw);
                    }
                }
            }
        }
        segments.push(SegmentRows {
            width: prefix.chars().count(),
            prefix,
            fields: rows,
        });
    }
    segments
}

/// A segment name as an outline label writes it. A name a path cannot spell
/// (spec §8.1) is marked with `!`, so that `--query` refuses the label rather
/// than selecting some other segment (spec §12.3).
fn label_name(name: &str) -> String {
    if !name.is_empty() && name.chars().all(|c| c.is_ascii_alphanumeric()) {
        name.to_string()
    } else {
        format!("!{}", for_display(name))
    }
}

fn push_repetition(
    rows: &mut Vec<(String, String)>,
    label: String,
    repetition: &er7::Repetition,
    message: &Message,
    raw: bool,
) {
    match repetition.components.as_slice() {
        [only] if only.subcomponents.len() <= 1 => push_component(rows, label, only, message, raw),
        many => {
            for (number, component) in (1_usize..).zip(many) {
                if component.is_empty() {
                    continue;
                }
                let label = format!("{label}.{number}");
                push_component(rows, label, component, message, raw);
            }
        }
    }
}

fn push_component(
    rows: &mut Vec<(String, String)>,
    label: String,
    component: &er7::Component,
    message: &Message,
    raw: bool,
) {
    match component.subcomponents.as_slice() {
        [only] => rows.push((label, leaf(only, message, raw))),
        many => {
            for (number, subcomponent) in (1_usize..).zip(many) {
                if subcomponent.is_empty() {
                    continue;
                }
                let label = format!("{label}.{number}");
                rows.push((label, leaf(subcomponent, message, raw)));
            }
        }
    }
}

fn leaf(subcomponent: &Subcomponent, message: &Message, raw: bool) -> String {
    // Show the explicit null as it was sent. It decodes to the empty
    // string, and printing nothing here would hide the very thing that
    // makes it different from a field the sender left out.
    if subcomponent.is_null() {
        return subcomponent.raw.clone();
    }
    let value = if raw {
        subcomponent.raw.clone()
    } else {
        subcomponent.value(&message.separators).into_owned()
    };
    for_display(&value)
}

/// Make a value safe to print on one line: a decoded `\X0D\` really is a
/// carriage return and `\X1B\` is a terminal escape, so escape all control
/// characters, and those that reorder text, before printing.
fn for_display(value: &str) -> String {
    let unsafe_to_print =
        |c: char| c.is_control() || matches!(c, '\u{2028}' | '\u{2029}') || reorders_text(c);
    if !value.chars().any(unsafe_to_print) {
        return value.to_string();
    }
    let mut out = String::with_capacity(value.len());
    for c in value.chars() {
        match c {
            '\r' => out.push_str("\\r"),
            '\n' => out.push_str("\\n"),
            '\t' => out.push_str("\\t"),
            c if unsafe_to_print(c) => {
                let _ = write!(out, "{}", c.escape_default());
            }
            c => out.push(c),
        }
    }
    out
}

/// The Unicode embeddings, overrides, and isolates, which can make a terminal
/// show a value in a false order (spec §12.3).
fn reorders_text(c: char) -> bool {
    matches!(c, '\u{202a}'..='\u{202e}' | '\u{2066}'..='\u{2069}')
}

#[cfg(test)]
mod tests {
    #[test]
    fn a_bare_command_at_a_terminal_asks_for_help() {
        let arguments = |list: &[&str]| {
            list.iter()
                .map(std::ffi::OsString::from)
                .collect::<Vec<_>>()
        };
        let help = super::help_if_bare(arguments(&["er7"]), true);
        assert_eq!(help, arguments(&["er7", "--help"]));
        // Piped input is read, and any argument is taken as given.
        for (list, terminal) in [
            (&["er7"][..], false),
            (&["er7", "-"], true),
            (&["er7", "-n"], true),
        ] {
            assert_eq!(
                super::help_if_bare(arguments(list), terminal),
                arguments(list)
            );
        }
    }

    use super::*;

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
    fn a_failed_replacement_leaves_no_temporary_file() {
        let directory = std::env::temp_dir().join(format!("er7-atomic-{}", std::process::id()));
        let occupied = directory.join("occupied");
        std::fs::create_dir_all(occupied.join("child")).unwrap();
        // A name already taken is stepped over, not overwritten.
        let taken = directory.join(format!(".er7-{}-0.tmp", std::process::id()));
        std::fs::write(&taken, "mine").unwrap();

        // A file cannot be renamed over a directory.
        assert!(replace_file(&occupied, None, "text").is_err());
        assert_eq!(std::fs::read_to_string(&taken).unwrap(), "mine");
        assert_eq!(std::fs::read_dir(&directory).unwrap().count(), 2);

        // Writing to a directory fails as it always did.
        assert!(write_file(&occupied, "text").is_err());
        // A new file is created, and an existing one replaced.
        let file = directory.join("out.er7");
        for text in ["first", "second"] {
            write_file(&file, text).unwrap();
            assert_eq!(std::fs::read_to_string(&file).unwrap(), text);
        }
        std::fs::remove_dir_all(&directory).unwrap();
    }

    #[test]
    fn a_bare_file_name_is_written_in_the_current_directory() {
        assert_eq!(directory_of(Path::new("out.er7")), Path::new("."));
        assert_eq!(directory_of(Path::new("a/out.er7")), Path::new("a"));
    }

    #[cfg(unix)]
    #[test]
    fn a_read_only_file_is_refused_and_a_device_is_written_to() {
        use std::os::unix::fs::PermissionsExt;

        assert!(write_file(Path::new("/dev/null"), "text").is_ok());
        let locked = std::env::temp_dir().join(format!("er7-locked-{}", std::process::id()));
        std::fs::write(&locked, "old").unwrap();
        std::fs::set_permissions(&locked, std::fs::Permissions::from_mode(0o400)).unwrap();
        // A privileged user can write it anyway, and then it is replaced.
        let writable = OpenOptions::new().write(true).open(&locked).is_ok();
        assert_eq!(write_file(&locked, "new").is_ok(), writable);
        let expected = if writable { "new" } else { "old" };
        assert_eq!(std::fs::read_to_string(&locked).unwrap(), expected);
        std::fs::remove_file(&locked).unwrap();
    }

    #[test]
    fn describe_handles_a_message_code_without_a_trigger() {
        let message = er7::parse("MSH|^~\\&|||||||ADT").unwrap();
        assert_eq!(describe(&message), ": ADT");
    }

    #[test]
    fn describe_and_for_display_escape_control_and_ansi_characters() {
        let message =
            er7::parse("MSH|^~\\&|||||||ADT^A08|MSG1\\X0A\\PID-5.1 FAKE\\X1B\\[2K|P|2.5").unwrap();
        let heading = describe(&message);
        assert!(!heading.contains('\n'), "{heading:?}");
        assert!(!heading.contains('\x1b'), "{heading:?}");
        assert!(heading.contains("\\nPID-5.1 FAKE\\u{1b}[2K"), "{heading:?}");
        assert_eq!(for_display("a\rb\nc\td\x1b"), "a\\rb\\nc\\td\\u{1b}");
        // Characters that reorder text are escaped; the marks that ordinary
        // right-to-left text uses are not.
        for c in ['\u{202a}', '\u{202e}', '\u{2066}', '\u{2069}'] {
            assert_eq!(
                for_display(&format!("A{c}B")),
                format!("A{}B", c.escape_unicode())
            );
        }
        assert_eq!(for_display("A\u{200f}B"), "A\u{200f}B");
    }

    #[test]
    fn synthetic_segments_end_in_line_feeds_only_on_a_terminal() {
        assert_eq!(segment_ending(None, true), "\n");
        assert_eq!(segment_ending(None, false), "\r");
        // What the caller asked for wins on a terminal too.
        assert_eq!(segment_ending(Some(FakeTerminator::Cr), true), "\r");
        assert_eq!(segment_ending(Some(FakeTerminator::Crlf), true), "\r\n");
        assert_eq!(segment_ending(Some(FakeTerminator::Lf), false), "\n");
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
