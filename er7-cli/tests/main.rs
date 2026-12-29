//! The `er7` command, run as a process (spec C1-C6).

#[path = "../../er7-core/tests/support/cli.rs"]
mod cli_support;

const ORU: &str = include_str!("../../er7-core/samples/oru_r01.er7");

const BATCH: &str = include_str!("../../er7-core/samples/batch.er7");

/// A message exercising the corners: a v2.7 truncation character, an
/// explicit null, a formatting escape, a decoded delimiter, and hex data.
const EDGES: &str = "MSH|^~\\&#|LAB|ACME|EHR|CLINIC|20260815120000||ADT^A08^ADT_A01|N1|P|2.7\r\
                     PID|1||9^^^ACME^MR||\"\"||19800101|M\r\
                     NTE|1||Line one\\.br\\Line two \\S\\ more\\X0D\\tail#";

/// Run the command with `args`, feeding it `stdin`, and return
/// (exit status success, stdout, stderr).
fn cli(args: &[&str], stdin: &str) -> (bool, String, String) {
    cli_support::cli(env!("CARGO_BIN_EXE_er7"), args, stdin)
}

#[test]
fn cli_path_tutorial_matches_the_binary() {
    cli_support::check_tutorial(
        env!("CARGO_BIN_EXE_er7"),
        include_str!("../../docs/cli-paths/index.md"),
        &[
            &["-q", "OBX[2]-5", "report.er7"],
            &["report.er7"],
            &["-q", "OBX[2]-3.2", "-q", "OBX[2]-4", "report.er7"],
            &["-q", "PID-13[2]", "report.er7"],
            &["--raw", "-q", "OBX-5", "report.er7"],
        ],
    );
}

#[test]
fn cli_preserves_utf8_and_output_bytes() {
    cli_support::check_utf8_io(env!("CARGO_BIN_EXE_er7"), &["--normalize"], "ZTX|示例^例文");
}

#[test]
fn cli_checks_every_setting() {
    for pair in [
        &["-n", "-m", "0", "-m", "1"][..],
        &["-n", "-t", "oops", "-t", "lf"],
        &["--max-bytes", "0", "--max-bytes", "100"],
        &["--max-outline-bytes", "0", "--max-outline-bytes", "100"],
        &["-n", "--max-outline-bytes", "100"],
        &["-q", "PID-5", "--max-outline-bytes", "100"],
    ] {
        let (ok, out, err) = cli(pair, "MSH|^~\\&");
        assert!(!ok && out.is_empty() && !err.is_empty(), "{pair:?}");
    }
    let batch = "MSH|^~\\&|A\rMSH|^^";
    let (ok, out, _) = cli(&["-m", "2", "-m", "1", "-q", "MSH-3", "-q", "MSH-3"], batch);
    assert!(ok);
    assert_eq!(out, "A\nA\n");
    assert!(!cli(&[], batch).0);
}

#[test]
fn cli_limits_outline_bytes_before_writing() {
    let text = format!(
        "MSH|^~\\&|LAB\r{}{}\rMSH|^~\\&|LAB\r名|é",
        "Z".repeat(256),
        "|X".repeat(256)
    );
    let (ok, full, _) = cli(&[], &text);
    assert!(ok && full.len() > 65_536);
    let limit = "--max-outline-bytes";
    let exact = full.len().to_string();
    let under = (full.len() - 1).to_string();
    assert_eq!(cli(&[limit, &exact], &text).1, full);
    let dir = cli_support::TestDirectory::new();
    let file = dir.path().join("existing");
    std::fs::write(&file, "old").unwrap();
    for args in [
        vec![limit, "1"],
        vec![limit, "100"],
        vec![limit, &under, "-o", file.to_str().unwrap()],
    ] {
        let (ok, out, err) = cli(&args, &text);
        assert!(
            !ok && out.is_empty() && err.contains("outline exceeds"),
            "{err}"
        );
    }
    assert_eq!(std::fs::read(&file).unwrap(), b"old");

    // A 24 KiB message would repeat its 8 KiB label over 8,000 times.
    let wide = format!("MSH|^~\\&|LAB\r{}{}", "Z".repeat(8192), "|X".repeat(8192));
    let (ok, out, err) = cli(&[], &wide);
    assert!(!ok && out.is_empty() && err.contains("outline exceeds"));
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

    // A decoded query shows a null as an empty line; --raw shows it as sent
    // (spec §12.4).
    assert_eq!(cli(&["-q", "PID-5"], EDGES).1, "\n");
    assert_eq!(cli(&["--raw", "-q", "PID-5"], EDGES).1, "\"\"\n");

    let separators = "MSH|^~\\&|SRC\rNTE|1||a\u{2028}b\u{2029}c";
    let displayed = "a\\u{2028}b\\u{2029}c\n";
    assert!(cli(&[], separators).1.ends_with(displayed));
    assert_eq!(cli(&["-q", "NTE-3"], separators).1, displayed);
    assert_eq!(
        cli(&["--raw", "-q", "NTE-3"], separators).1,
        "a\u{2028}b\u{2029}c\n"
    );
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

/// C6: an option that would have no effect is refused, not ignored.
#[test]
fn cli_rejects_options_that_have_no_effect() {
    let raw = "er7: error: --raw has no effect with --normalize, which always writes text as sent; remove --raw\n";
    let terminator = "er7: error: --terminator has no effect without --normalize; add --normalize or remove --terminator\n";
    for (args, expected) in [
        (&["--raw", "--normalize"][..], raw),
        (&["-n", "-r", "-t", "lf"][..], raw),
        (&["--terminator", "lf"][..], terminator),
        // The default, spelled out, has no effect either.
        (&["-t", "cr"][..], terminator),
        (&["-t", "crlf", "-q", "PID-5.1"][..], terminator),
        (&["-t", "lf", "--raw"][..], terminator),
    ] {
        let (ok, stdout, stderr) = cli(args, ORU);
        assert!(!ok, "expected {args:?} to fail");
        assert_eq!(stdout, "", "{args:?}");
        assert_eq!(stderr, expected, "{args:?}");
    }

    // Other mistakes keep their own diagnostics.
    for (args, expected) in [
        (&["-t", "line"][..], "wants cr, lf, or crlf"),
        (&["-n", "-q", "PID-5", "-r"][..], "choose one"),
    ] {
        let (ok, _, stderr) = cli(args, ORU);
        assert!(!ok, "expected {args:?} to fail");
        assert!(stderr.contains(expected), "{args:?}: {stderr}");
    }

    // Where they do have an effect, both still work.
    for args in [
        &["--raw"][..],
        &["-r", "-q", "PID-5.1"][..],
        &["-n", "-t", "lf"][..],
    ] {
        let (ok, _, stderr) = cli(args, ORU);
        assert!(ok, "{args:?}: {stderr}");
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

    // One line, whatever the name holds (C3).
    let (ok, _, stderr) = cli(&["nonexistent\nSECOND\u{2028}\u{2029}\u{202e}"], "");
    assert!(!ok);
    assert_eq!(stderr.lines().count(), 1, "{stderr}");
    assert!(
        stderr.contains("reading nonexistent\\nSECOND\\u{2028}\\u{2029}\\u{202e}: "),
        "{stderr}"
    );
    let output = "nonexistent/a\nb";
    let (ok, _, stderr) = cli(&["--normalize", "--output", output], ORU);
    assert!(!ok);
    assert!(stderr.contains("writing nonexistent/a\\nb: "), "{stderr}");
    assert_eq!(stderr.lines().count(), 1, "{stderr}");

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

/// Spec §12.4: a named pipe is written to, not replaced by a file.
#[cfg(unix)]
#[test]
fn cli_output_writes_to_a_named_pipe() {
    use std::os::unix::fs::FileTypeExt;

    let directory = cli_support::TestDirectory::new();
    let pipe = directory.path().join("pipe");
    let made = std::process::Command::new("mkfifo").arg(&pipe).status();
    assert!(made.unwrap().success());
    let source = pipe.clone();
    let reader = std::thread::spawn(move || std::fs::read_to_string(source).unwrap());

    // Checked before joining: the reader waits until something is written.
    let (ok, _, stderr) = cli(&["--normalize", "-o", &pipe.to_string_lossy()], ORU);
    assert!(ok, "{stderr}");
    let kind = std::fs::symlink_metadata(&pipe).unwrap().file_type();
    assert!(kind.is_fifo(), "{kind:?}");
    assert!(reader.join().unwrap().starts_with("MSH"));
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

/// C5: `er7 fake` writes messages the rest of the command reads back.
#[test]
fn cli_fake_writes_readable_messages() {
    let (ok, stdout, stderr) = cli(&["fake", "--seed", "1"], "");
    assert!(ok, "{stderr}");
    assert!(stdout.starts_with("MSH|^~\\&|FAKEAPP|"), "{stdout:?}");
    assert!(stdout.ends_with('\r'), "{stdout:?}");
    assert_eq!(cli(&["fake", "-s", "1"], "").1, stdout);

    let (ok, ids, stderr) = cli(&["-q", "MSH-9.2"], &stdout);
    assert!(ok, "{stderr}");
    assert_eq!(ids, "A01\n");

    for (kind, trigger) in [("adt-a01", "A01"), ("adt-a08", "A08"), ("oru-r01", "R01")] {
        let (ok, out, stderr) = cli(&["fake", kind, "--count", "3"], "");
        assert!(ok, "{stderr}");
        let (ok, triggers, stderr) = cli(&["-q", "MSH-9.2"], &out);
        assert!(ok, "{stderr}");
        assert_eq!(triggers, format!("{trigger}\n").repeat(3));
    }
}

/// C5: without `--seed`, runs differ, and each one says how to repeat it.
#[test]
fn cli_fake_names_a_random_seed_that_repeats_the_run() {
    let run = ["fake", "oru-r01", "--count", "3"];
    let random = || {
        let (ok, stdout, stderr) = cli(&run, "");
        assert!(ok, "{stderr}");
        let seed = stderr
            .strip_prefix("er7: note: repeat this run with --seed ")
            .and_then(|rest| rest.strip_suffix('\n'))
            .unwrap_or_else(|| panic!("{stderr:?}"))
            .to_string();
        (stdout, seed)
    };
    let (first, first_seed) = random();
    let (second, second_seed) = random();
    assert_ne!(first_seed, second_seed);
    assert_ne!(first, second);

    for (messages, seed) in [(first, first_seed), (second, second_seed)] {
        let (ok, stdout, stderr) = cli(&[&run[..], &["--seed", &seed]].concat(), "");
        assert!(ok, "{stderr}");
        assert_eq!(stdout, messages);
        assert_eq!(stderr, "", "a chosen seed needs no note");
    }

    let (ok, _, stderr) = cli(&["fake", "-o", "no/such/directory/fake.er7"], "");
    assert!(!ok);
    assert!(!stderr.contains("note"), "{stderr}");
}

/// C5: each terminator, and `--output`.
#[test]
fn cli_fake_honours_terminator_and_output() {
    for (name, ending) in [("cr", "\r"), ("lf", "\n"), ("crlf", "\r\n")] {
        let (ok, stdout, stderr) = cli(&["fake", "-s", "4", "-t", name], "");
        assert!(ok, "{stderr}");
        assert!(stdout.ends_with(ending), "{name}: {stdout:?}");
        assert_eq!(stdout.matches(ending).count(), 4, "{stdout:?}");
    }
    let directory = cli_support::TestDirectory::new();
    let path = directory.path().join("fake.er7");
    let path_text = path.to_string_lossy().into_owned();
    let (ok, stdout, stderr) = cli(&["fake", "-s", "4", "-o", &path_text], "");
    assert!(ok, "{stderr}");
    assert_eq!(stdout, "");
    assert_eq!(
        std::fs::read_to_string(&path).unwrap(),
        cli(&["fake", "-s", "4"], "").1
    );
}

/// C3, C5: bad `fake` arguments exit 1 with one line.
#[test]
fn cli_fake_rejects_bad_arguments() {
    for (args, expected) in [
        (vec!["fake", "--count", "0"], "1..=10000"),
        (vec!["fake", "--count", "10001"], "1..=10000"),
        (vec!["fake", "nope"], "invalid value 'nope'"),
        (vec!["fake", "--nope"], "unknown option: --nope"),
        (
            vec!["fake", "adt-a01", "extra"],
            "unexpected argument 'extra' found",
        ),
        (vec!["fake", "--seed"], "missing value for --seed"),
    ] {
        let (ok, stdout, stderr) = cli(&args, "");
        assert!(!ok, "{args:?}");
        assert_eq!(stdout, "", "{args:?}");
        assert!(stderr.starts_with("er7: error: "), "{stderr}");
        assert!(stderr.contains(expected), "{args:?}: {stderr}");
        assert_eq!(stderr.lines().count(), 1, "{stderr}");
    }
    let (ok, help, _) = cli(&["fake", "--help"], "");
    assert!(ok);
    assert!(help.contains("Usage: er7 fake"), "{help}");
}

/// C1: `fake` is a command only as the first argument.
#[test]
fn cli_reads_fake_as_a_file_name_after_other_arguments() {
    for args in [["--", "fake"], ["-n", "fake"]] {
        let (ok, _, stderr) = cli(&args, "");
        assert!(!ok, "{args:?}");
        assert!(stderr.contains("reading fake"), "{args:?}: {stderr}");
    }
}
