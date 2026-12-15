//! Black-box tests: the public API as a caller sees it, and the command's
//! input/output contract. Rules about one module's internals are tested
//! next to that module instead.

#[path = "support/cli.rs"]
mod cli_support;

use er7::{Message, RenderOptions, Separators, Terminator};

const ORU: &str = include_str!("../samples/oru_r01.er7");
const ADT: &str = include_str!("../samples/adt_a08.er7");
const BATCH: &str = include_str!("../samples/batch.er7");
const MULTILINGUAL: &str = include_str!("../samples/multilingual.er7");

fn parse(text: &str) -> Message {
    er7::parse(text).expect("sample parses")
}

#[test]
fn every_sample_round_trips_byte_for_byte() {
    for sample in [ORU, ADT, MULTILINGUAL] {
        let options = RenderOptions {
            terminator: Terminator::Cr,
            trailing_terminator: true,
        };
        assert_eq!(parse(sample).to_er7_with(options), sample);
    }
}

#[test]
fn preserves_absent_and_empty_header_fields() {
    for first in [r"MSH|^~\&|LAB", "MSH§*!?@§LAB"] {
        let separators = parse(first).separators;
        for name in ["MSH", "FHS", "BHS"] {
            let empty = format!("{name}{}", separators.field);
            let body = format!("{name}\r{empty}");
            let wire = format!("{first}\r{body}");
            assert_eq!(parse(&wire).to_er7(), wire);

            let fragment = er7::parse_with(&body, separators);
            assert_eq!(fragment.to_er7(), body);
            assert_eq!(fragment.segments[0].field(1), None);
            let header = &fragment.segments[1];
            assert_eq!(header.fields.len(), 2);
            assert_eq!(
                header.field(1).unwrap().to_er7(&separators),
                separators.field.to_string()
            );
            assert!(header.field(2).unwrap().is_empty());
            assert!(matches!(er7::parse(name), Err(er7::Error::BadHeader(_))));
        }
    }
}

#[test]
fn reads_values_by_path() {
    let message = parse(ORU);
    assert_eq!(
        message.query("PID-5.1").unwrap().as_deref(),
        Some("EVERYWOMAN")
    );
    assert_eq!(
        message.query("PID-3.4.2").unwrap().as_deref(),
        Some("1.2.840.114398.1.100")
    );
    assert_eq!(
        message.query("OBR-4.2").unwrap().as_deref(),
        Some("Lipid Panel")
    );
    assert_eq!(
        message.query_all("OBX-3.2").unwrap(),
        vec!["Cholesterol", "Triglycerides", "Comment"]
    );
    assert_eq!(message.query_all("OBX[2]-5").unwrap(), vec!["102"]);
    assert_eq!(
        message.query_all("PID-13").unwrap(),
        vec!["555-555-1111~555-555-2222"]
    );
    assert_eq!(
        message.query_all("PID-13[2]").unwrap(),
        vec!["555-555-2222"]
    );
}

#[test]
fn decodes_escape_sequences_only_on_request() {
    let message = parse(ORU);
    assert_eq!(
        message.query("OBX[3]-5").unwrap().as_deref(),
        Some("Fasting sample & hemolysed")
    );
    let path = "OBX[3]-5".parse::<er7::Path>().unwrap();
    assert_eq!(
        message.query_path_raw(&path),
        vec![r"Fasting sample \T\ hemolysed"]
    );
}

#[test]
fn reads_the_msh_routing_fields() {
    let message = parse(ADT);
    assert_eq!(message.message_code().as_deref(), Some("ADT"));
    assert_eq!(message.trigger_event().as_deref(), Some("A08"));
    assert_eq!(message.message_structure().as_deref(), Some("ADT_A01"));
    assert_eq!(message.control_id().as_deref(), Some("MSG00001"));
    assert_eq!(message.version().as_deref(), Some("2.5"));
}

#[test]
fn treats_a_local_segment_like_any_other() {
    // A Z-segment has no definition anywhere, which is exactly why an
    // encoding-level crate has to carry it through unchanged.
    let message = parse(ADT);
    assert_eq!(
        message.query("ZPD-2.2").unwrap().as_deref(),
        Some("EXTENSION")
    );
    assert!(message.to_er7().contains("ZPD|1|LOCAL^EXTENSION^SEGMENT"));
}

#[test]
fn splits_a_batch_into_messages_that_parse() {
    let messages = er7::split_messages(BATCH);
    assert_eq!(messages.len(), 2);
    let ids: Vec<Option<String>> = messages.iter().map(|m| parse(m).control_id()).collect();
    assert_eq!(ids, vec![Some("B1".into()), Some("B2".into())]);
    let second = parse(messages[1]);
    assert_eq!(second.query("MSA-1").unwrap().as_deref(), Some("AE"));
    assert_eq!(second.query("ERR-2.1").unwrap().as_deref(), Some("PID"));
}

#[test]
fn edits_a_value_and_writes_the_message_back() {
    let mut message = parse(ORU);
    let separators = message.separators;
    message
        .segment_at_mut("PID", 1)
        .and_then(|pid| pid.field_mut(5))
        .and_then(|field| field.repetition_mut(1))
        .and_then(|repetition| repetition.component_mut(1))
        .and_then(|component| component.subcomponent_mut(1))
        .expect("PID-5.1 exists")
        .set("O'BRIEN & SONS", &separators);
    // The value is encoded on the way in, so the structure still holds.
    assert!(message.to_er7().contains(r"O'BRIEN \T\ SONS^EVE^E^^MS"));
    // And reading it back gives what was written.
    assert_eq!(
        message.query("PID-5.1").unwrap().as_deref(),
        Some("O'BRIEN & SONS")
    );
    assert_eq!(er7::parse(&message.to_er7()).unwrap(), message);
}

#[test]
fn only_a_missing_or_broken_header_is_an_error() {
    assert!(er7::parse("").is_err());
    assert!(er7::parse("PID|1").is_err());
    assert!(er7::parse("MSH").is_err());
    // Everything below the header parses, however odd it is.
    let odd = "MSH|^~\\&|LAB\rZZZ\rPID|||||||||||||||||||||||||||||||\rNTE|1||\r\r";
    assert_eq!(er7::parse(odd).unwrap().segments.len(), 4);
}

#[test]
fn honors_a_message_that_chooses_its_own_delimiters() {
    let text = "MSH#*!?@#LAB#*ACME#SMITH*JOHN@JR!DOE*JANE";
    let message = er7::parse(text).unwrap();
    assert_eq!(message.separators.field, '#');
    assert_eq!(message.separators.subcomponent, '@');
    assert_eq!(message.query("MSH-5.2.2").unwrap().as_deref(), Some("JR"));
    assert_eq!(message.query_all("MSH-5[2].1").unwrap(), vec!["DOE"]);
    assert_eq!(message.to_er7(), text);
}

#[test]
fn parses_a_fragment_that_has_no_header() {
    let fragment = er7::parse_with("OBX|1|NM|2093-3^Cholesterol^LN||187", Separators::default());
    assert_eq!(fragment.query("OBX-5").unwrap().as_deref(), Some("187"));
}

#[test]
fn the_crate_has_no_runtime_dependencies() {
    // R25: the `[dependencies]` table is empty, and stays empty. Healthcare
    // integration code gets audited, this crate is meant to sit at the
    // bottom of a stack of HL7 crates, and nothing in ER7 needs a
    // dependency. Asserting it here makes the rule fail loudly rather than
    // drift (spec §15.1).
    let manifest = include_str!("../Cargo.toml");

    // Collect the body of every dependency table: runtime, dev, and build.
    let mut in_dependencies = false;
    for line in manifest.lines() {
        let line = line.trim();
        if line.starts_with('[') {
            in_dependencies = line.contains("dependencies");
            continue;
        }
        if !in_dependencies || line.is_empty() || line.starts_with('#') {
            continue;
        }
        panic!("expected no dependencies, found {line:?} in Cargo.toml");
    }

    // The lock file is the second witness. er7 now shares a workspace lock
    // with its siblings, so the whole-file package count no longer proves
    // anything — instead, find er7's own [[package]] entry and check that
    // entry carries no `dependencies` key.
    let lock = include_str!("../../Cargo.lock");
    let entry = lock
        .split("[[package]]")
        .find(|entry| entry.lines().any(|line| line == r#"name = "er7""#))
        .expect("expected Cargo.lock to contain an er7 package entry");
    assert!(
        !entry.contains("dependencies"),
        "expected er7's Cargo.lock entry to have no dependencies, found: {entry:?}"
    );
}

/// A message exercising the corners: a v2.7 truncation character, an
/// explicit null, a formatting escape, a decoded delimiter, and hex data.
const EDGES: &str = "MSH|^~\\&#|LAB|ACME|EHR|CLINIC|20260815120000||ADT^A08^ADT_A01|N1|P|2.7\r\
                     PID|1||9^^^ACME^MR||\"\"||19800101|M\r\
                     NTE|1||Line one\\.br\\Line two \\S\\ more\\X0D\\tail#";

#[test]
fn carries_the_corners_through_unchanged() {
    let message = parse(EDGES);
    assert_eq!(message.separators.truncation, Some('#'));
    // The explicit null survives as itself, not as an empty field.
    let pid = message.segment("PID").unwrap();
    assert!(pid.field(5).unwrap().is_null());
    assert!(!pid.field(5).unwrap().is_empty());
    assert_eq!(message.query("PID-5").unwrap().as_deref(), Some(""));
    // Sequences that stand for characters decode; the rest stay as sent.
    assert_eq!(
        message.query("NTE-3").unwrap().as_deref(),
        Some("Line one\\.br\\Line two ^ more\rtail#")
    );
    assert_eq!(message.to_er7(), EDGES);
}

/// Run the command with `args`, feeding it `stdin`, and return
/// (exit status success, stdout, stderr).
fn cli(args: &[&str], stdin: &str) -> (bool, String, String) {
    cli_support::cli(env!("CARGO_BIN_EXE_er7"), args, stdin)
}

#[test]
fn cli_preserves_utf8_and_output_bytes() {
    cli_support::check_utf8_io(env!("CARGO_BIN_EXE_er7"), &["--normalize"], "ZTX|示例^例文");
}

#[test]
fn cli_outlines_stdin_by_default() {
    let (ok, stdout, _) = cli(&[], ORU);
    assert!(ok);
    assert!(stdout.contains("PID-5.1     EVERYWOMAN"), "{stdout}");
    assert!(stdout.contains("MSH-2       ^~\\&"), "{stdout}");
    // A repeated segment is labelled so its paths can be reused verbatim.
    assert!(stdout.contains("OBX[2]-3.2  Triglycerides"), "{stdout}");
}

#[test]
fn cli_shows_nulls_and_control_characters_legibly() {
    let (ok, stdout, _) = cli(&[], EDGES);
    assert!(ok);
    assert!(stdout.contains("PID-5     \"\"\n"), "{stdout}");
    assert!(
        stdout.contains("NTE-3     Line one\\.br\\Line two ^ more\\rtail#\n"),
        "{stdout}"
    );
    // --raw shows the same value exactly as the sender wrote it.
    let (ok, stdout, _) = cli(&["--raw", "-q", "NTE-3"], EDGES);
    assert!(ok);
    assert_eq!(stdout, "Line one\\.br\\Line two \\S\\ more\\X0D\\tail#\n");
}

#[test]
fn cli_queries_paths_in_order() {
    let (ok, stdout, _) = cli(&["-q", "PID-5.1", "-q", "OBX-3.2"], ORU);
    assert!(ok);
    assert_eq!(stdout, "EVERYWOMAN\nCholesterol\nTriglycerides\nComment\n");
}

#[test]
fn cli_normalizes_to_the_chosen_terminator() {
    let (ok, stdout, _) = cli(
        &["--normalize", "--terminator", "lf"],
        "MSH|^~\\&|A\r\n\r\nPID|1",
    );
    assert!(ok);
    assert_eq!(stdout, "MSH|^~\\&|A\nPID|1\n");

    for (name, ending) in [("cr", "\r"), ("crlf", "\r\n")] {
        let (ok, stdout, _) = cli(&["--normalize", "--terminator", name], "MSH|^~\\&|A");
        assert!(ok);
        assert_eq!(stdout, format!("MSH|^~\\&|A{ending}"));
    }
}

#[test]
fn cli_outlines_multiple_sparse_messages() {
    let input = "MSH|^~\\&|||||||ADT^A08\rPID|A~~B|A&&B\rMSH|^~\\&";
    let (ok, stdout, stderr) = cli(&[], input);
    assert!(ok, "{stderr}");
    assert!(stdout.contains("# message 1: ADT^A08"), "{stdout}");
    assert!(stdout.contains("# message 2\n"), "{stdout}");
    assert!(stdout.contains("PID-1[1]"), "{stdout}");
    assert!(stdout.contains("PID-1[3]"), "{stdout}");
    assert!(!stdout.contains("PID-1[2]"), "{stdout}");
    assert!(stdout.contains("PID-2.1.1"), "{stdout}");
    assert!(stdout.contains("PID-2.1.3"), "{stdout}");
    assert!(!stdout.contains("PID-2.1.2"), "{stdout}");

    let (ok, stdout, stderr) = cli(&["--raw"], "MSH|^~\\&|LAB\rPID|Smith \\T\\ Jones");
    assert!(ok, "{stderr}");
    assert!(stdout.contains(r"Smith \T\ Jones"), "{stdout}");
}

#[test]
fn cli_outline_labels_query_the_displayed_values() {
    let input = "MSH|^~\\&|LAB\rZXX|A&&B~C&D\rNTE|note\rZXX\rZXX|E^F&G";
    let (ok, outline, stderr) = cli(&[], input);
    assert!(ok, "{stderr}");
    let mut args = Vec::new();
    let mut values = Vec::new();
    for row in outline.lines() {
        let (path, value) = row.split_once(' ').unwrap();
        args.extend(["--query", path]);
        values.push(value.trim_start());
    }
    assert!(args.contains(&"ZXX[3]-1.2.2"), "{outline}");
    assert!(args.contains(&"NTE-1"), "{outline}");
    let (ok, queried, stderr) = cli(&args, input);
    assert!(ok, "{stderr}");
    assert_eq!(queried.lines().collect::<Vec<_>>(), values);
}

#[test]
fn cli_outline_is_exact() {
    // Exact output, not `contains`: a mutation pass (cargo-mutants,
    // 2026-11-26) showed that extra rows or a missing separator went
    // unnoticed. A single message has no heading; header fields after MSH-2
    // split into components like any other; empty fields and empty
    // components are omitted; two messages are separated by a blank line.
    let single = "MSH|^~\\&|LAB||||||ORU^R01\rPID|1||A^^B||X";
    let body = "MSH-1     |\nMSH-2     ^~\\&\nMSH-3     LAB\nMSH-9.1   ORU\nMSH-9.2   R01\n\
                PID-1     1\nPID-3.1   A\nPID-3.3   B\nPID-5     X\n";
    let (ok, stdout, stderr) = cli(&[], single);
    assert!(ok, "{stderr}");
    assert_eq!(stdout, body);

    let pair = format!("{single}\rMSH|^~\\&|LAB2\rZZZ|1");
    let (ok, stdout, stderr) = cli(&[], &pair);
    assert!(ok, "{stderr}");
    assert_eq!(
        stdout,
        format!(
            "# message 1: ORU^R01\n{body}\n# message 2\n\
             MSH-1     |\nMSH-2     ^~\\&\nMSH-3     LAB2\nZZZ-1     1\n"
        )
    );
}

#[test]
fn cli_errors_keep_the_input_message_number() {
    let batch = "FHS|^~\\&|FILE\rMSH|^~\\&|A\rMSH|^~\\&|B\rMSH";
    for args in [&[][..], &["--message", "3"][..]] {
        let (ok, stdout, stderr) = cli(args, batch);
        assert!(!ok);
        assert_eq!(stdout, "");
        assert!(stderr.starts_with("er7: error: message 3:"), "{stderr}");
    }
}

#[test]
fn cli_selects_one_message_of_a_batch() {
    let (ok, stdout, _) = cli(&["--message", "2", "-q", "MSH-10"], BATCH);
    assert!(ok);
    assert_eq!(stdout, "B2\n");
    let (ok, _, stderr) = cli(&["--message", "9"], BATCH);
    assert!(!ok);
    assert!(stderr.contains("the input holds 2"), "{stderr}");
}

#[test]
fn cli_reports_errors_on_stderr() {
    for (args, input, expected) in [
        (vec![], "PID|1", "not the MSH, FHS, or BHS header"),
        (vec![], "", "no HL7 segments"),
        (vec!["-q", "PID-0"], ORU, "invalid HL7 path"),
        (vec!["--nope"], ORU, "unknown option"),
        (vec!["-q", "PID-5", "-n"], ORU, "choose one"),
    ] {
        let (ok, stdout, stderr) = cli(&args, input);
        assert!(!ok, "expected {args:?} to fail");
        assert!(stdout.is_empty(), "{stdout}");
        assert!(stderr.contains(expected), "{args:?}: {stderr}");
        assert!(stderr.starts_with("er7: error: "), "{stderr}");
    }
}

#[test]
fn cli_rejects_invalid_and_incomplete_arguments() {
    for (args, expected) in [
        (vec!["--query"], "missing value for --query"),
        (vec!["--output"], "missing value for --output"),
        (vec!["--message"], "missing value for --message"),
        (vec!["--message", "0"], "wants a number from 1"),
        (vec!["--message", "many"], "wants a number from 1"),
        (vec!["--terminator"], "missing value for --terminator"),
        (vec!["--terminator", "line"], "wants cr, lf, or crlf"),
        (vec!["-", "-"], "more than one input file"),
        (vec!["first.er7", "second.er7"], "more than one input file"),
    ] {
        let (ok, stdout, stderr) = cli(&args, ORU);
        assert!(!ok, "expected {args:?} to fail");
        assert!(stdout.is_empty(), "{args:?}: {stdout}");
        assert!(stderr.contains(expected), "{args:?}: {stderr}");
    }
}

#[test]
fn cli_outline_marks_segment_names_that_cannot_be_queried() {
    let input = "MSH|^~\\&\rZ_1|a\r  PID|b\r|c\rBTSé|d\rZ\x1b|e\rPID|f";
    let (ok, outline, stderr) = cli(&[], input);
    assert!(ok, "{stderr}");
    for row in [
        "!Z_1-1",
        "!  PID-1",
        "!-1",
        "!BTSé-1",
        "!Z\\u{1b}-1",
        "\nPID-1",
    ] {
        assert!(outline.contains(row), "{row:?}: {outline}");
    }
    assert!(!outline.contains('\x1b'), "{outline:?}");
    // A marked label is refused rather than selecting some other segment.
    for label in ["!Z_1-1", "!  PID-1", "!-1"] {
        let (ok, stdout, stderr) = cli(&["--query", label], input);
        assert!(!ok, "{label}: {stdout}");
        assert!(stderr.contains("invalid HL7 path"), "{stderr}");
    }
}

#[cfg(unix)]
#[test]
fn cli_accepts_non_utf8_arguments_without_panicking() {
    use std::ffi::OsStr;
    use std::os::unix::ffi::OsStrExt;
    use std::process::{Command, Stdio};

    let bad = OsStr::from_bytes(b"/a/path/that/does/not/exist/\xff");
    let dashed = OsStr::from_bytes(b"-\xff");
    let flag = OsStr::new;
    for (args, expected) in [
        (vec![bad], "reading"),
        (vec![flag("--"), bad], "reading"),
        (vec![flag("--output"), bad, flag("-n")], "writing"),
        (vec![flag("--query"), bad], "--query wants UTF-8"),
        (vec![flag("--message"), bad], "--message wants UTF-8"),
        (vec![flag("--terminator"), bad], "--terminator wants UTF-8"),
        (vec![flag("--max-bytes"), bad], "--max-bytes wants UTF-8"),
        (vec![dashed], "unknown option"),
    ] {
        let mut child = Command::new(env!("CARGO_BIN_EXE_er7"))
            .args(&args)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .expect("the command builds");
        // Only the --output case reads standard input; the others may exit
        // before this write, so its result does not matter.
        let _ = std::io::Write::write_all(
            &mut child.stdin.take().expect("stdin is piped"),
            b"MSH|^~\\&|LAB",
        );
        let output = child.wait_with_output().expect("the command finishes");
        let stderr = String::from_utf8_lossy(&output.stderr);
        assert_eq!(output.status.code(), Some(1), "{args:?}: {stderr}");
        assert!(stderr.starts_with("er7: error: "), "{stderr}");
        assert!(stderr.contains(expected), "{args:?}: {stderr}");
    }
}

#[test]
fn cli_reports_input_and_output_file_errors() {
    let missing = "/a/path/that/does/not/exist/er7-input";
    let (ok, _, stderr) = cli(&[missing], "");
    assert!(!ok);
    assert!(stderr.contains("reading"), "{stderr}");

    let unwritable = "/a/path/that/does/not/exist/er7-output";
    let (ok, _, stderr) = cli(&["--normalize", "--output", unwritable], ORU);
    assert!(!ok);
    assert!(stderr.contains("writing"), "{stderr}");
}

#[test]
fn cli_prints_help_and_version() {
    for flag in ["-h", "--help"] {
        let (ok, stdout, _) = cli(&[flag], "");
        assert!(ok);
        assert!(stdout.contains("Usage: er7 [OPTIONS] [FILE]"), "{stdout}");
    }
    let (ok, stdout, _) = cli(&["--version"], "");
    assert!(ok);
    assert!(stdout.starts_with("er7 "), "{stdout}");
}

/// Every `| R<n> |` cell at the start of a table row in `text`.
fn rule_ids(text: &str) -> Vec<String> {
    text.lines()
        .filter_map(|line| line.strip_prefix("| R"))
        .filter_map(|rest| rest.split_once(" |"))
        .map(|(number, _)| format!("R{number}"))
        .filter(|id| id[1..].chars().all(|c| c.is_ascii_digit()))
        .collect()
}

#[test]
fn every_rule_has_a_coverage_row() {
    // Spec-driven development only works if the spec is the single source
    // of truth. A rule in the §1.4 index with no row in the §13.1 coverage
    // table is a rule nobody agreed to test, and a row in §13.1 for a rule
    // that no longer exists is a table nobody re-read. Both used to be
    // caught by review; this catches them by `cargo test`
    // (AGENTS/spec-driven-development.md).
    let declared = rule_ids(include_str!("../spec/01-purpose-and-scope/index.md"));
    let covered = rule_ids(include_str!("../spec/13-testing-strategy/index.md"));

    assert_eq!(declared.len(), 27, "§1.4 should index R1–R27");
    let missing: Vec<&String> = declared.iter().filter(|r| !covered.contains(r)).collect();
    assert!(missing.is_empty(), "no row in §13.1 for {missing:?}");
    let orphan: Vec<&String> = covered.iter().filter(|r| !declared.contains(r)).collect();
    assert!(
        orphan.is_empty(),
        "§13.1 covers {orphan:?}, which §1.4 does not declare"
    );
}

#[test]
fn every_spec_section_is_indexed_and_present() {
    // The section directories and the table of contents drift apart
    // silently: a new section nobody linked, or a link to a section that
    // was renamed. Each section is `<slug>/index.md`, so the slug is the
    // directory name and the link is the slug plus `/index.md`.
    let index = include_str!("../spec/index.md");
    let directory = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("spec");

    let mut linked: Vec<String> = index
        .match_indices("](")
        .filter_map(|(at, _)| index[at + 2..].split_once(')').map(|(name, _)| name))
        .filter_map(|name| name.strip_suffix("/index.md"))
        .filter(|slug| slug.len() > 3 && slug.as_bytes()[2] == b'-')
        .map(str::to_string)
        .collect();
    linked.sort();
    linked.dedup();

    let mut on_disk: Vec<String> = std::fs::read_dir(&directory)
        .expect("spec directory")
        .filter_map(Result::ok)
        .filter(|entry| entry.path().is_dir())
        .map(|entry| entry.file_name().to_string_lossy().into_owned())
        .filter(|slug| slug.as_bytes()[0].is_ascii_digit())
        .collect();
    on_disk.sort();

    assert_eq!(linked, on_disk, "spec/index.md and spec/ disagree");

    // And every section names itself, so a section that was copied keeps
    // its own number rather than its neighbour's.
    for slug in &on_disk {
        let number = &slug[..2];
        let text = std::fs::read_to_string(directory.join(slug).join("index.md")).expect("section");
        let heading = format!("# {}. ", number.trim_start_matches('0'));
        assert!(
            text.contains(&heading),
            "{slug} has no `{heading}` heading of its own"
        );
    }
}

#[test]
fn cli_supports_double_dash_raw_tabs_and_empty_msh_2_outline() {
    let dir = cli_support::TestDirectory::new();
    let dash_file = dir.path().join("-input.er7");
    std::fs::write(&dash_file, "MSH|^~\\&|LAB\rNTE|1||a\tb").unwrap();
    let path = dash_file.to_string_lossy().into_owned();

    // `--` lets a filename starting with `-` be passed positionally, and
    // `--raw -q` preserves literal tabs.
    let (ok, stdout, stderr) = cli(&["--raw", "-q", "NTE-3", "--", &path], "");
    assert!(ok, "{stderr}");
    assert_eq!(stdout, "a\tb\n");

    // A second positional after `--` is still rejected.
    let (ok, _, stderr) = cli(&["--", &path, &path], "");
    assert!(!ok);
    assert!(stderr.contains("more than one input file"), "{stderr}");

    // Empty MSH-2 is omitted from the outline rather than printed blank.
    let (ok, outline, stderr) = cli(&[], "MSH|\rPID|1");
    assert!(ok, "{stderr}");
    assert!(outline.contains("MSH-1"), "{outline}");
    assert!(!outline.contains("MSH-2"), "{outline}");
}

/// R21, R27: an envelope is its exact name before the declared field
/// separator, so a local segment that only starts like one is kept.
#[test]
fn batch_readers_keep_local_segments_that_begin_like_an_envelope() {
    let read = |text: &str| -> Vec<String> {
        er7::read_messages(std::io::Cursor::new(text))
            .map(|message| message.expect("reads"))
            .collect()
    };
    for name in [
        "BTS-LOCAL",
        "FTS_X",
        "BHS-LOCAL",
        "FHS-LOCAL",
        "MSH-LOCAL",
        "MSH--X",
        "BHS---",
        "FHS-_",
        "MSH-.#",
        "BTS--",
    ] {
        let wire = format!("MSH|^~\\&|A\r{name}|1\rPID|1");
        assert_eq!(parse(&wire).segments[1].name, name);
        assert_eq!(er7::split_messages(&wire), [wire.as_str()], "{name}");
        assert_eq!(read(&wire), [wire.as_str()], "{name}");
    }

    // Real envelopes still end a message, bare or with their own delimiters,
    // and a later header may declare a new set.
    for wire in [
        "FHS|^~\\&\rBHS|^~\\&\rMSH|^~\\&|A\rBTS|1\rFTS",
        "FHS#^~\\&\rMSH|^~\\&|A\rFTS#1",
        "BHS|^~\\&\rMSH|^~\\&|A\rBTS",
    ] {
        assert_eq!(er7::split_messages(wire), ["MSH|^~\\&|A"], "{wire}");
        assert_eq!(read(wire), ["MSH|^~\\&|A"], "{wire}");
    }
    // New delimiters may reuse the old field separator as encoding.
    let reused = "MSH|^~\\&|A\rMSH#|~\\&#B";
    assert_eq!(er7::split_messages(reused), ["MSH|^~\\&|A", "MSH#|~\\&#B"]);
    assert_eq!(read(reused), ["MSH|^~\\&|A", "MSH#|~\\&#B"]);
    let two = "MSH|^~\\&|A\rMSH#^~\\&#B";
    assert_eq!(er7::split_messages(two), ["MSH|^~\\&|A", "MSH#^~\\&#B"]);
    assert_eq!(read(two), ["MSH|^~\\&|A", "MSH#^~\\&#B"]);

    // A header with unusable delimiters still starts a message, so that
    // `parse` reports it instead of it vanishing into the one before.
    let broken = "MSH|^~\\&|A\rMSH#^^~#B";
    assert_eq!(er7::split_messages(broken).len(), 2);
    assert_eq!(read(broken).len(), 2);
}

/// Spec §12.3: a run that cannot write `--output` leaves the old file whole.
#[cfg(unix)]
#[test]
fn a_failed_output_write_leaves_the_destination_alone() {
    use std::os::unix::fs::PermissionsExt;

    let directory = std::env::temp_dir().join(format!("er7-output-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&directory);
    std::fs::create_dir_all(&directory).unwrap();
    let file = directory.join("message.er7");
    let original = "MSH|^~\\&|A\nPID|1\n";
    std::fs::write(&file, original).unwrap();
    let path = file.to_string_lossy().into_owned();
    let mode = |mode| std::fs::set_permissions(&directory, std::fs::Permissions::from_mode(mode));

    // The file can be written; its directory cannot take the temporary file.
    mode(0o500).unwrap();
    let (ok, _, stderr) = cli_support::cli(
        env!("CARGO_BIN_EXE_er7"),
        &["--normalize", "-o", &path, &path],
        "",
    );
    mode(0o700).unwrap();
    let after = std::fs::read_to_string(&file).unwrap();

    // With the directory writable the same command replaces the file, and
    // leaves nothing else behind.
    let (ok_again, _, stderr_again) = cli_support::cli(
        env!("CARGO_BIN_EXE_er7"),
        &["--normalize", "-o", &path, &path],
        "",
    );
    let replaced = std::fs::read_to_string(&file).unwrap();
    let entries = std::fs::read_dir(&directory).unwrap().count();
    std::fs::remove_dir_all(&directory).unwrap();

    assert!(!ok, "{stderr}");
    assert_eq!(after, original);
    assert!(ok_again, "{stderr_again}");
    assert_eq!(replaced, "MSH|^~\\&|A\rPID|1\r");
    assert_eq!(entries, 1);
}

/// Spec §5.6: field 2 of every header is literal, as `parse` stores it.
#[test]
fn validate_accepts_a_later_header_as_parsed() {
    for name in ["MSH", "FHS", "BHS"] {
        let wire = format!("MSH|^~\\&|A\r{name}|^~\\&|B");
        let message = parse(&wire);
        assert_eq!(message.validate().map_err(|e| e.to_string()), Ok(()));
        assert_eq!(message.to_er7(), wire);

        // Still refused: what would not read back as that one literal.
        for bad in ["a\rb", "a|b"] {
            let mut message = message.clone();
            message.segments[1].fields[1].repetitions[0].components[0].subcomponents[0].raw =
                bad.into();
            assert!(message.validate().is_err(), "{bad:?}");
        }
        let mut split = message.clone();
        let repetition = split.segments[1].fields[1].repetitions[0].clone();
        split.segments[1].fields[1].repetitions.push(repetition);
        assert!(split.validate().is_err());
    }
}

/// Spec §5.6: an accepted tree keeps its segment count through a reparse.
#[test]
fn validate_refuses_a_segment_that_would_be_dropped_as_blank() {
    for name in [" ", "\t", "  \t "] {
        let mut message = parse("MSH|^~\\&|A\rPID|1");
        message.segments[1].name = name.into();
        message.segments[1].fields.clear();
        assert!(message.validate().is_err(), "{name:?}");
    }
    // Blanks beside substantive content stay.
    let message = parse("MSH|^~\\&|A\r |1");
    assert!(message.validate().is_ok());
    assert_eq!(parse(&message.to_er7()).segments.len(), 2);
}

/// R21, R27: closing an envelope retires its delimiters so a later message
/// does not treat a local segment with that name and delimiter as a trailer.
#[test]
fn batch_readers_retire_trailer_delimiters_when_envelopes_close() {
    let read = |text: &str| -> Vec<String> {
        er7::read_messages(std::io::Cursor::new(text))
            .map(|message| message.expect("reads"))
            .collect()
    };
    for (wire, expected) in [
        (
            "BHS!^~\\&!B\rMSH|^~\\&|A\rBTS!1\rMSH|^~\\&|B\rBTS!LOCAL|x",
            vec!["MSH|^~\\&|A", "MSH|^~\\&|B\rBTS!LOCAL|x"],
        ),
        (
            "FHS#^~\\&\rBHS!^~\\&\rMSH|^~\\&|A\rFTS#1\rMSH|^~\\&|B\rBTS!LOCAL|x\rFTS#LOCAL|y",
            vec!["MSH|^~\\&|A", "MSH|^~\\&|B\rBTS!LOCAL|x\rFTS#LOCAL|y"],
        ),
        (
            "FHS#^~\\&\rBHS!^~\\&\rMSH|^~\\&|A\rBTS!1\rBHS$^~\\&\rMSH|^~\\&|B\rBTS!LOCAL|x\rBTS$1\rFTS#2",
            vec!["MSH|^~\\&|A", "MSH|^~\\&|B\rBTS!LOCAL|x"],
        ),
        ("BHS!^~\\&!B\rBTS!0\rMSH||A!B", vec!["MSH||A!B"]),
    ] {
        let split = er7::split_messages(wire);
        assert_eq!(split, expected, "{wire:?}");
        let streamed = read(wire);
        assert_eq!(streamed, expected, "{wire:?}");
        let parsed_split: Vec<Message> = split.iter().map(|s| parse(s)).collect();
        let parsed_stream: Vec<Message> = streamed.iter().map(|s| parse(s)).collect();
        assert_eq!(parsed_stream, parsed_split, "{wire:?}");
    }
}

/// Spec §12.4: CR-terminated stdout flushes before returning success.
#[cfg(unix)]
#[test]
fn cli_reports_a_failed_stdout_flush_on_cr_output() {
    let directory = cli_support::TestDirectory::new();
    let input = directory.path().join("in.er7");
    let output = directory.path().join("out.er7");
    std::fs::write(&input, "MSH|^~\\&|A").unwrap();
    let status = std::process::Command::new("sh")
        .args([
            "-c",
            "trap '' XFSZ; ulimit -f 0; exec \"$1\" --normalize \"$2\" >\"$3\"",
            "sh",
            env!("CARGO_BIN_EXE_er7"),
        ])
        .arg(&input)
        .arg(&output)
        .output()
        .unwrap();
    let stderr = String::from_utf8_lossy(&status.stderr);
    assert!(
        !status.status.success(),
        "expected failure, stderr={stderr:?}"
    );
    assert!(
        stderr.contains("writing to standard output"),
        "expected write diagnostic, got {stderr:?}"
    );
}

/// R21, R27: a bare `MSH` declares no separator of its own, so it retires the
/// previous message's separator instead of letting it carry across messages.
#[test]
fn a_bare_msh_retires_the_previous_messages_separator() {
    let read = |text: &str| -> Vec<String> {
        er7::read_messages(std::io::Cursor::new(text))
            .map(|message| message.expect("reads"))
            .collect()
    };
    for (wire, expected) in [
        (
            "MSH|^~\\&|A\rMSH\rMSH!foo",
            vec!["MSH|^~\\&|A", "MSH", "MSH!foo"],
        ),
        (
            "BHS#^~\\&\rMSH|^~\\&|A\rMSH\rMSH#1\rBTS#2",
            vec!["MSH|^~\\&|A", "MSH", "MSH#1"],
        ),
    ] {
        assert_eq!(er7::split_messages(wire), expected, "{wire:?}");
        assert_eq!(read(wire), expected, "{wire:?}");
    }
}

fn next_u64(state: &mut u64) -> u64 {
    let mut x = *state;
    x ^= x << 13;
    x ^= x >> 7;
    x ^= x << 17;
    *state = x;
    x
}

fn pick_index(rng: &mut u64, len: usize) -> usize {
    usize::try_from(next_u64(rng) % u64::try_from(len).unwrap()).unwrap()
}

fn build_generated_segment(
    rng: &mut u64,
    name: &str,
    seps: er7::Separators,
    payloads: &[&str],
) -> er7::Segment {
    use er7::{Component, Field, Repetition, Segment, Subcomponent};

    let mut fields = Vec::new();
    let field_count = 1 + pick_index(rng, 4);
    for _ in 0..field_count {
        let rep_count = 1 + pick_index(rng, 2);
        let mut reps = Vec::new();
        for _ in 0..rep_count {
            let comp_count = 1 + pick_index(rng, 2);
            let mut comps = Vec::new();
            for _ in 0..comp_count {
                let sub_count = 1 + pick_index(rng, 2);
                let mut subs = Vec::new();
                for _ in 0..sub_count {
                    let choice = pick_index(rng, 10);
                    if choice == 0 {
                        subs.push(Subcomponent::new(""));
                    } else if choice == 1 && !seps.is_delimiter('"') {
                        subs.push(Subcomponent::new("\"\""));
                    } else {
                        let raw = payloads[pick_index(rng, payloads.len())];
                        let mut leaf = Subcomponent::new("");
                        leaf.set(raw, &seps);
                        subs.push(leaf);
                    }
                }
                comps.push(Component {
                    subcomponents: subs,
                });
            }
            reps.push(Repetition { components: comps });
        }
        if reps.len() == 1
            && reps[0].components.len() == 1
            && reps[0].components[0].subcomponents.len() == 1
            && reps[0].components[0].subcomponents[0].raw.is_empty()
        {
            fields.push(Field {
                repetitions: Vec::new(),
            });
        } else {
            fields.push(Field { repetitions: reps });
        }
    }
    Segment {
        name: name.to_string(),
        fields,
    }
}

/// Deterministic zero-dependency property suite exercising message construction,
/// escape encoding, validation, round-tripping, `query`/`query_all` agreement,
/// and batch splitting vs. streaming over custom delimiter sets.
fn build_generated_message(rng: &mut u64, seps: er7::Separators) -> er7::Message {
    use er7::{Component, Field, Message, Repetition, Segment, Subcomponent};

    let segment_names = ["PID", "OBR", "OBX", "NTE", "Z99"];
    let payloads = [
        "EVERYWOMAN^EVE",
        "SMITH|JOHN&JR",
        "line1\rline2\nend",
        "\\X0A\\literal",
        "alpha~beta",
        "\"\"",
        "MSG00042",
        "444333222",
    ];
    let text_field = |raw: &str| Field {
        repetitions: vec![Repetition {
            components: vec![Component {
                subcomponents: vec![Subcomponent::new(raw)],
            }],
        }],
    };

    let field_str = seps.field.to_string();
    let enc_str = seps.encoding_characters();
    let mut segments = vec![Segment {
        name: "MSH".to_string(),
        fields: vec![
            text_field(&field_str),
            text_field(&enc_str),
            text_field("LAB"),
            text_field("FAC"),
            Field {
                repetitions: Vec::new(),
            },
            Field {
                repetitions: Vec::new(),
            },
            text_field("20261215"),
            Field {
                repetitions: Vec::new(),
            },
            text_field("ORU"),
        ],
    }];

    let extra_count = 1 + pick_index(rng, 4);
    for _ in 0..extra_count {
        let name = segment_names[pick_index(rng, segment_names.len())];
        segments.push(build_generated_segment(rng, name, seps, &payloads));
    }

    Message {
        separators: seps,
        segments,
    }
}

#[test]
fn generated_messages_round_trip_and_agree_across_queries_and_batch_readers() {
    use er7::{RenderOptions, Separators, Terminator};

    let delimiter_sets = [
        Separators::default(),
        Separators::from_header("MSH!@#*$\r").unwrap(),
        Separators::from_header("MSH,;:/\r").unwrap(),
        Separators::from_header("MSH#^~\\&\r").unwrap(),
    ];
    let segment_names = ["PID", "OBR", "OBX", "NTE", "Z99"];

    let mut rng = 0x5EED_CAFE_BABE_1234_u64;
    let mut batch_messages = Vec::new();

    for case in 0..100 {
        let seps = delimiter_sets[case % delimiter_sets.len()];
        let message = build_generated_message(&mut rng, seps);
        assert!(
            message.validate().is_ok(),
            "case {case} invalid: {:?}",
            message.validate()
        );
        let wire = message.to_er7();
        let reparsed = parse(&wire);
        assert_eq!(reparsed, message, "case {case} failed round-trip");

        // Compare `query` and `query_all` at both segment-only and full leaf paths.
        for name in segment_names {
            for field in 1..=4 {
                for comp in 1..=2 {
                    let path = format!("{name}-{field}.{comp}");
                    let first = message.query(&path).unwrap();
                    let all = message.query_all(&path).unwrap();
                    assert_eq!(first, all.into_iter().next(), "{path}");
                }
            }
        }

        if case < 30 {
            let term = match case % 3 {
                0 => Terminator::Cr,
                1 => Terminator::Lf,
                _ => Terminator::CrLf,
            };
            batch_messages.push(message.to_er7_with(RenderOptions {
                terminator: term,
                trailing_terminator: case % 2 == 0,
            }));
        }
    }

    let mut batch = String::from("FHS|^~\\&|FILE\rBHS#^~\\&#BATCH\r\n");
    for (i, msg) in batch_messages.iter().enumerate() {
        batch.push_str(msg);
        if i % 3 == 0 {
            batch.push_str("\rBTSX|local");
        }
        if i % 5 == 0 {
            batch.push_str("\rMSH");
        }
        batch.push('\n');
        if i % 4 == 0 {
            batch.push_str("  \r\n");
        }
    }
    batch.push_str("BTS#30\rFTS|1\r");

    let split = er7::split_messages(&batch);
    let streamed: Vec<String> = er7::read_messages(std::io::Cursor::new(&batch))
        .map(|item| item.unwrap())
        .collect();
    assert_eq!(streamed.len(), split.len());
    for (stream_slice, split_slice) in streamed.iter().zip(&split) {
        assert_eq!(er7::parse(stream_slice), er7::parse(split_slice));
    }
}

/// Pin exact CLI stdout, stderr, and exit codes across outline, query, normalize,
/// and error modes.
#[test]
fn cli_snapshots_pin_outline_query_normalize_and_errors() {
    use std::io::Write;

    let input = "MSH|^~\\&|LAB|FAC|||20261215||ORU^R01|MSG1|P|2.5\r\nPID|1||444333222||EVERYWOMAN\\S\\EVE^J\r\nNTE|1||note\r\n";

    let (ok, stdout, stderr) = cli(&[], input);
    assert!(ok, "{stderr}");
    assert_eq!(stderr, "");
    assert_eq!(
        stdout,
        "\
MSH-1     |
MSH-2     ^~\\&
MSH-3     LAB
MSH-4     FAC
MSH-7     20261215
MSH-9.1   ORU
MSH-9.2   R01
MSH-10    MSG1
MSH-11    P
MSH-12    2.5
PID-1     1
PID-3     444333222
PID-5.1   EVERYWOMAN^EVE
PID-5.2   J
NTE-1     1
NTE-3     note
"
    );

    let (ok, stdout, stderr) = cli(&["-q", "PID-5.1", "-q", "MSH-9"], input);
    assert!(ok, "{stderr}");
    assert_eq!(stderr, "");
    assert_eq!(stdout, "EVERYWOMAN^EVE\nORU^R01\n");

    let (ok, stdout, stderr) = cli(&["--raw", "-q", "PID-5.1"], input);
    assert!(ok, "{stderr}");
    assert_eq!(stderr, "");
    assert_eq!(stdout, "EVERYWOMAN\\S\\EVE\n");

    let (ok, stdout, stderr) = cli(&["--normalize", "-t", "lf"], input);
    assert!(ok, "{stderr}");
    assert_eq!(stderr, "");
    assert_eq!(
        stdout,
        "MSH|^~\\&|LAB|FAC|||20261215||ORU^R01|MSG1|P|2.5\nPID|1||444333222||EVERYWOMAN\\S\\EVE^J\nNTE|1||note\n"
    );

    let bad_flag = std::process::Command::new(env!("CARGO_BIN_EXE_er7"))
        .arg("--bogus-flag")
        .output()
        .unwrap();
    assert_eq!(bad_flag.status.code(), Some(1));
    assert_eq!(
        String::from_utf8_lossy(&bad_flag.stderr),
        "er7: error: unknown option: --bogus-flag\n"
    );

    let bad_header = std::process::Command::new(env!("CARGO_BIN_EXE_er7"))
        .stdin(std::process::Stdio::piped())
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped())
        .spawn()
        .unwrap();
    let mut child = bad_header;
    child
        .stdin
        .take()
        .unwrap()
        .write_all(b"NOT_HEADER|1\r")
        .unwrap();
    let output = child.wait_with_output().unwrap();
    assert_eq!(output.status.code(), Some(1));
    assert_eq!(
        String::from_utf8_lossy(&output.stderr),
        "er7: error: message 1: message starts with a NOT segment, not the MSH, FHS, or BHS header that declares the delimiters\n"
    );
}

/// Spec §12.1, §12.4: `--max-bytes` rejects invalid arguments, admits inputs up
/// to the byte limit, and rejects oversized stdin or file inputs without
/// modifying any `-o` destination.
#[test]
fn cli_max_bytes_bounds_input_and_rejects_invalid_values() {
    for (args, expected) in [
        (vec!["--max-bytes"], "missing value for --max-bytes"),
        (vec!["--max-bytes", "0"], "positive byte count"),
        (vec!["--max-bytes", "abc"], "positive byte count"),
    ] {
        let (ok, stdout, stderr) = cli(&args, "");
        assert!(!ok, "{args:?}");
        assert_eq!(stdout, "", "{args:?}");
        assert!(stderr.contains(expected), "{args:?}: {stderr:?}");
    }

    let message = "MSH|^~\\&|LAB\rPID|1";
    let exact = message.len().to_string();
    let (ok, stdout, stderr) = cli(&["--normalize", "--max-bytes", &exact], message);
    assert!(ok, "{stderr}");
    assert_eq!(stdout, "MSH|^~\\&|LAB\rPID|1\r");

    let one_under = (message.len() - 1).to_string();
    let (ok, stdout, stderr) = cli(&["--normalize", "--max-bytes", &one_under], message);
    assert!(!ok);
    assert_eq!(stdout, "");
    assert!(
        stderr.contains("reading standard input: input exceeds --max-bytes"),
        "{stderr:?}"
    );

    let dir = cli_support::TestDirectory::new();
    let input = dir.path().join("in.er7");
    let output = dir.path().join("out.er7");
    std::fs::write(&input, message).unwrap();
    std::fs::write(&output, "keep").unwrap();

    let in_str = input.to_string_lossy().into_owned();
    let out_str = output.to_string_lossy().into_owned();
    let (ok, _, stderr) = cli(&["--max-bytes", &one_under, "-o", &out_str, &in_str], "");
    assert!(!ok);
    assert!(stderr.contains("input exceeds --max-bytes"), "{stderr:?}");
    assert_eq!(std::fs::read_to_string(&output).unwrap(), "keep");

    let (ok, _, stderr) = cli(
        &[
            "--normalize",
            "--max-bytes",
            &exact,
            "-o",
            &out_str,
            &in_str,
        ],
        "",
    );
    assert!(ok, "{stderr}");
    assert_eq!(
        std::fs::read_to_string(&output).unwrap(),
        "MSH|^~\\&|LAB\rPID|1\r"
    );
}
