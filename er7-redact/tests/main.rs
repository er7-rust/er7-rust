//! Black-box tests: the public API as a caller sees it, and the command's
//! input/output contract. Rules about one module's internals are tested
//! next to that module instead.

#[path = "../../er7-core/tests/support/cli.rs"]
mod cli_support;

use er7::Message;
use er7_redact::{Action, Policy, Redactor};

const ADT: &str = include_str!("../samples/adt_a08.er7");
const ORU: &str = include_str!("../samples/oru_r01.er7");
const POLICY: &str = include_str!("../samples/de-identify.policy");

fn parse(text: &str) -> Message {
    er7::parse(text).expect("sample parses")
}

/// Every count in the tree, so a test can assert the shape did not move.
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

/// The segment names and field counts: the numbering every path depends
/// on, and the part of the shape that survives being written out.
fn numbering(message: &Message) -> Vec<(String, usize)> {
    message
        .segments
        .iter()
        .map(|segment| (segment.name.clone(), segment.fields.len()))
        .collect()
}

#[test]
fn multilingual_known_values_in_notes() {
    let policy = Policy::accept_all()
        .with("ZTX-1", Action::redacted())
        .unwrap();
    let redactor = Redactor::new(policy);
    for (field, note, swept) in [
        ("CAFÉ", "«café»", true),
        ("CAFÉ", "«cafe\u{301}»", false),
        ("CAFE\u{301}", "«café»", false),
        ("CAFE\u{301}", "«cafe\u{301}»", true),
        ("İX", "«i\u{307}x»", true),
        ("İX", "«ix»", false),
        ("ΑΒΓΣ", "ΑΒΓΣ a", true),
        ("ΑΒΓΣ", "αβγσ", true),
        ("αβγς", "ΑΒΓΣ.a", true),
        ("ΑΒΓΣ", "ΑΒΓΣa", false),
        ("ΑΒΓΣ", "aΑΒΓΣ", false),
        ("示例", "«示例»", false),
        ("示例甲", "«示例甲»", true),
        ("示例甲", "«前示例甲»", false),
        ("示例甲", "«示例甲後»", false),
    ] {
        let mut message = parse(&format!("MSH|^~\\&\rZTX|{field}\rNTE|1||{note}"));
        redactor.redact(&mut message).unwrap();
        let expected_note = if swept { "REDACTED" } else { note };
        assert_eq!(
            message.to_er7(),
            format!("MSH|^~\\&\rZTX|REDACTED\rNTE|1||{expected_note}"),
            "field {field:?}, note {note:?}"
        );
    }
}

#[test]
fn sigma_matches_in_local_segment_names() {
    let mut message = parse("MSH|^~\\&\rPID|1||||αβγς\rΑΒΓΣ.a|note");
    let before = shape(&message);
    let report = Redactor::default().redact(&mut message).unwrap();
    let wire = message.to_er7();
    assert_eq!(wire, "MSH|^~\\&\rPID|1||||REDACTED\rREDACTED|note");
    assert_eq!(report.len(), 2);
    assert_eq!(shape(&parse(&wire)), before);
}

#[test]
fn masking_one_multilingual_leaf_preserves_the_surrounding_wire_text() {
    let source = include_str!("../../er7-core/samples/multilingual.er7").trim_end_matches('\r');
    let mut message = parse(source);
    let before = shape(&message);
    let policy = Policy::accept_all()
        .with("ZTX-2[1].2", Action::Mask('*'))
        .unwrap();
    let report = Redactor::new(policy).redact(&mut message).unwrap();
    assert_eq!(report.changes.len(), 1);
    assert_eq!(report.changes[0].path.to_string(), "ZTX[1]-2[1].2.1");
    let wire = message.to_er7();
    assert_eq!(wire, source.replace("مثال", "****"));
    assert_eq!(shape(&parse(&wire)), before);
}

#[test]
fn every_sample_keeps_its_shape() {
    // D1: whatever the policy, the redacted message has the same segments,
    // fields, repetitions, components, and subcomponents as the original
    // (spec §4.1).
    for sample in [ADT, ORU] {
        for policy in [
            Policy::patient_identifiers(),
            Policy::all_but_the_header(),
            Policy::reject_all(),
            Policy::parse(POLICY).expect("the sample policy parses"),
        ] {
            let mut message = parse(sample);
            let before = shape(&message);
            let numbers = numbering(&message);
            Redactor::new(policy).redact(&mut message).unwrap();
            assert_eq!(shape(&message), before);

            // Written out and read back, the field numbering every path
            // depends on is unchanged too — and that is the guarantee that
            // matters downstream (spec §4.1).
            let text = message.to_er7();
            let again = parse(&text);
            assert_eq!(numbering(&again), numbers);
        }
    }
}

#[test]
fn a_cleared_field_reads_back_as_an_empty_one() {
    // The one place a written-out redaction is not shape-identical, and it
    // is HL7's doing rather than this crate's: a field whose only value was
    // cleared writes as empty, and an empty field has no repetitions at all
    // (`er7` R7). The field still occupies its position, so nothing shifts
    // (spec §4.1).
    let mut message = parse("MSH|^~\\&|LAB\rPID|1||9|X^Y");
    let policy = Policy::accept_all()
        .with("PID-3", Action::Clear)
        .unwrap()
        .with("PID-4", Action::Clear)
        .unwrap();
    Redactor::new(policy).redact(&mut message).unwrap();
    assert_eq!(message.to_er7(), "MSH|^~\\&|LAB\rPID|1|||^");

    let again = parse(&message.to_er7());
    assert_eq!(numbering(&again), numbering(&message));
    // The single-component field lost its repetition on the way back...
    assert_eq!(
        again
            .segment("PID")
            .unwrap()
            .field(3)
            .unwrap()
            .repetitions
            .len(),
        0
    );
    // ...while the two-component field kept both positions.
    assert_eq!(again.query("PID-4").unwrap().as_deref(), Some("^"));
}

#[test]
fn redacts_the_identifiers_a_sample_carries() {
    // The property every redaction test asserts (spec §11.5): the message
    // parses, the shape holds, and the value is gone from the *whole*
    // message rather than merely from the position that was named.
    let mut message = parse(ADT);
    let report = Redactor::default().redact(&mut message).unwrap();
    let text = message.to_er7();

    for value in [
        "PATID1234",     // PID-3.1
        "JONES",         // PID-5, NK1-2, GT1-3, IN1-16
        "WILLIAM",       // as above
        "19610615",      // PID-7, GT1-8, IN1-18
        "GREENSBORO",    // PID-11, NK1-4, GT1-5, IN1-19
        "27401-1020",    // as above
        "(919)379-1212", // PID-13, NK1-5, GT1-6
        "444333222",     // PID-19
        "ATTEND",        // PV1-7
        "V00001",        // PV1-19.1
        "1122334",       // GT1-2.1
    ] {
        assert!(!text.contains(value), "{value} survived redaction");
    }

    // What is left is still a message, and still recognisable as the one
    // it came from.
    let message = parse(&text);
    assert_eq!(message.control_id().as_deref(), Some("MSG00001"));
    assert_eq!(message.query("PID-3.4").unwrap().as_deref(), Some("ADT1"));
    assert_eq!(message.query("PID-8").unwrap().as_deref(), Some("M"));
    assert_eq!(
        message.query("AL1-3.2").unwrap().as_deref(),
        Some("ACETAMINOPHEN")
    );
    assert!(!report.is_empty());
}

#[test]
fn an_untouched_message_round_trips() {
    // D17: a policy that names nothing the message carries leaves the tree
    // exactly as it was, so `er7`'s round-trip guarantee carries through
    // (spec §4.5).
    let policy = Policy::accept_all()
        .with("ZZZ-1", Action::redacted())
        .unwrap()
        .with("PID-99", Action::Clear)
        .unwrap();
    for sample in [ADT, ORU] {
        let mut message = parse(sample);
        let report = Redactor::new(policy.clone()).redact(&mut message).unwrap();
        assert!(report.is_empty());
        assert_eq!(message.to_er7(), sample);
    }

    // And a leaf no action touched keeps the sender's own spelling, escape
    // sequences included, rather than being decoded and re-encoded.
    let text = "MSH|^~\\&|LAB\rOBX|3|ST|X||Sample hemolysed \\T\\ redrawn";
    let mut message = parse(text);
    Redactor::new(Policy::patient_identifiers())
        .redact(&mut message)
        .unwrap();
    assert_eq!(message.to_er7(), text);
}

#[test]
fn replacement_text_cannot_break_the_message() {
    // D11: replacement text goes in through `Subcomponent::set`, so a
    // delimiter inside it is escaped rather than splitting the message
    // (spec §3.5).
    let mut message = parse("MSH|^~\\&|LAB\rPID|1||9||SMITH^JOHN");
    let policy = Policy::accept_all()
        .with("PID-5", Action::Replace("A|B^C~D&E".to_string()))
        .unwrap();
    Redactor::new(policy).redact(&mut message).unwrap();

    let text = message.to_er7();
    assert_eq!(
        text,
        "MSH|^~\\&|LAB\rPID|1||9||A\\F\\B\\S\\C\\R\\D\\T\\E^A\\F\\B\\S\\C\\R\\D\\T\\E"
    );

    // It reads back as what was written, in the position it was written.
    let message = parse(&text);
    assert_eq!(
        shape(&message),
        shape(&parse("MSH|^~\\&|LAB\rPID|1||9||SMITH^JOHN"))
    );
    assert_eq!(
        message.query("PID-5.1").unwrap().as_deref(),
        Some("A|B^C~D&E")
    );

    // The same holds for a mask character that is itself a delimiter.
    let mut message = parse("MSH|^~\\&|LAB\rPID|AB");
    let policy = Policy::accept_all()
        .with("PID-1", Action::Mask('|'))
        .unwrap();
    Redactor::new(policy).redact(&mut message).unwrap();
    assert_eq!(message.to_er7(), "MSH|^~\\&|LAB\rPID|\\F\\\\F\\");
    assert_eq!(
        parse(&message.to_er7()).query("PID-1").unwrap().as_deref(),
        Some("||")
    );
}

#[test]
fn pseudonyms_link_across_messages() {
    // The point of a pseudonym: the same identifier maps the same way in
    // every message redacted with the same key, and differently under a
    // different key (spec §7.1).
    let redactor = Redactor::new(Policy::patient_identifiers()).with_key(42);
    let one = {
        let mut message = parse("MSH|^~\\&|LAB\rPID|1||PATID1234^^^ACME^MR");
        redactor.redact(&mut message).unwrap();
        message.query("PID-3.1").unwrap().expect("a value")
    };
    let two = {
        // Sixteen empty fields between PV1-2 and the visit number, so that
        // the identifier really is in field 19.
        let text = format!("MSH|^~\\&|LAB\rPV1|1|I{}|PATID1234", "|".repeat(16));
        let mut message = parse(&text);
        Redactor::new(
            Policy::accept_all()
                .with("PV1-19.1", Action::Pseudonym)
                .unwrap(),
        )
        .with_key(42)
        .redact(&mut message)
        .unwrap();
        message.query("PV1-19.1").unwrap().expect("a value")
    };
    assert_eq!(one, two);

    let other = {
        let mut message = parse("MSH|^~\\&|LAB\rPID|1||PATID1234^^^ACME^MR");
        Redactor::new(Policy::patient_identifiers())
            .with_key(43)
            .redact(&mut message)
            .unwrap();
        message.query("PID-3.1").unwrap().expect("a value")
    };
    assert_ne!(one, other);
}

#[test]
fn redaction_is_reproducible() {
    // Spec §2.7: nothing reads the clock, the environment, or a random
    // source, so the same policy over the same message is byte-identical
    // — which is what makes a redacted message diffable in a repository.
    let run = || {
        let mut message = parse(ADT);
        let report = Redactor::default().redact(&mut message).unwrap();
        (message.to_er7(), report.to_string())
    };
    assert_eq!(run(), run());
}

#[test]
fn the_sample_policy_exercises_every_action() {
    // The policy file in `samples/` is the readable form of spec §6, and
    // reading it must not drift from writing it (D18).
    let policy = Policy::parse(POLICY).expect("the sample policy parses");
    assert_eq!(Policy::parse(&policy.to_string()).unwrap(), policy);

    let mut message = parse(ORU);
    Redactor::new(policy).redact(&mut message).unwrap();

    assert_eq!(
        message.query("PID-5.1").unwrap().as_deref(),
        Some("REDACTED")
    );
    assert_eq!(message.query("PID-7").unwrap().as_deref(), Some("1961"));
    assert_eq!(message.query("PID-11.1").unwrap().as_deref(), Some(""));
    assert_eq!(
        message.query("PID-13[1]").unwrap().as_deref(),
        Some("************")
    );
    assert_eq!(message.query("NTE-3").unwrap().as_deref(), Some(""));
    // `null` says "clear your stored value", which is not the same as
    // saying nothing (spec §3.3); this message has no PID-19, so the
    // rule applies to nothing at all (D2).
    assert!(message.segment("PID").unwrap().field(19).is_none());
    // And the timestamp a `keep` rule exempted is still there.
    assert_eq!(
        message.query("MSH-7").unwrap().as_deref(),
        Some("20260815120000")
    );
}

#[test]
fn the_crate_has_one_runtime_dependency() {
    // D16: `er7` and nothing else, in a domain where every transitive
    // dependency is another crate somebody has to audit (spec §12.1).
    let manifest = include_str!("../Cargo.toml");
    let mut in_dependencies = false;
    let mut dependencies = Vec::new();
    for line in manifest.lines() {
        let line = line.trim();
        if line.starts_with('[') {
            in_dependencies = line.contains("dependencies");
            continue;
        }
        if !in_dependencies || line.is_empty() || line.starts_with('#') {
            continue;
        }
        dependencies.push(line.to_string());
    }
    assert_eq!(
        dependencies,
        [r#"er7 = { package = "er7-core", path = "../er7-core", version = "0.1" }"#]
    );
    // The specification quotes the table, and must follow it.
    let spec = include_str!("../spec/12-dependencies-and-build/index.md");
    assert!(spec.contains(&dependencies.join("\n")), "spec §12.1");
}

/// Run the command with `args`, feeding it `stdin`, and return
/// (exit status success, stdout, stderr).
fn cli(args: &[&str], stdin: &str) -> (bool, String, String) {
    cli_support::cli(env!("CARGO_BIN_EXE_er7-redact"), args, stdin)
}

#[test]
fn redaction_tutorial_matches_the_binary() {
    cli_support::check_tutorial(
        env!("CARGO_BIN_EXE_er7-redact"),
        include_str!("../../docs/redaction-review/index.md"),
        &[
            &["-t", "lf", "report.er7"],
            &["--report", "report.er7"],
            &["--uncovered", "report.er7"],
            &["-r", "ZXX-1 clear", "-t", "lf", "report.er7"],
            &["--show-policy", "--output", "base.policy"],
            &[
                "-p",
                "base.policy",
                "-r",
                "ZXX-1 clear",
                "-t",
                "lf",
                "report.er7",
            ],
        ],
    );
}

#[test]
fn cli_preserves_utf8_and_output_bytes() {
    cli_support::check_utf8_io(
        env!("CARGO_BIN_EXE_er7-redact"),
        &["--rule", "ZTX-1.1 replace REDACTED"],
        "ZTX|REDACTED^例文",
    );
}

#[test]
fn cli_redacts_stdin_with_the_built_in_policy() {
    let (ok, stdout, _) = cli(&[], ADT);
    assert!(ok);
    assert!(!stdout.contains("JONES"), "{stdout}");
    assert!(!stdout.contains("PATID1234"), "{stdout}");
    // The header is untouched, and every segment is terminated.
    assert!(stdout.starts_with("MSH|^~\\&|ADT1|MCM|"), "{stdout}");
    assert!(stdout.ends_with('\r'), "{stdout:?}");
    assert!(er7::parse(&stdout).is_ok());
}

#[test]
fn cli_known_values_default_policy_catches_a_repeated_name() {
    // T1, at the CLI level: the built-in policy's own patient name,
    // repeated in free text the policy does not name, does not survive
    // either (D23, spec §2.10) — on by default, no flag needed.
    let text = "MSH|^~\\&|LAB|ACME|EHR|CLINIC|20260815081500||ADT^A08|MSG00042|P|2.5\r\
                PID|1||444333222^^^ACME^MR||EVERYWOMAN^EVE||19610615|F\r\
                NTE|1||spoke with EVERYWOMAN about the results";
    let (ok, stdout, _) = cli(&[], text);
    assert!(ok);
    assert!(!stdout.contains("EVERYWOMAN"), "{stdout}");
    assert!(er7::parse(&stdout).is_ok());
}

#[test]
fn cli_sweeps_sigma_before_punctuation() {
    let text = "MSH|^~\\&|LAB\rPID|1||||ΑΒΓΣ\rNTE|1||ΑΒΓΣ.a";
    let (ok, stdout, stderr) = cli(&[], text);
    assert!(ok, "{stderr}");
    assert_eq!(
        stdout,
        "MSH|^~\\&|LAB\rPID|1||||REDACTED\rNTE|1||REDACTED\r"
    );
    assert_eq!(shape(&parse(&stdout)), shape(&parse(text)));

    let (ok, report, stderr) = cli(&["--report"], text);
    assert!(ok, "{stderr}");
    assert_eq!(
        report,
        "PID[1]-5[1].1.1  replace REDACTED\nNTE[1]-3[1].1.1  replace REDACTED\n"
    );
}

#[test]
fn cli_takes_rules_instead_of_the_built_in_policy() {
    // Spec §10.2: naming rules replaces the default rather than adding to
    // it, so what runs can be predicted from the arguments.
    let (ok, stdout, _) = cli(&["-r", "PID-5 replace X"], ADT);
    assert!(ok);
    assert!(stdout.contains("|X^X^X^X|"), "{stdout}");
    // The default policy was not applied, so the birth date is intact.
    assert!(stdout.contains("|19610615|"), "{stdout}");
}

#[test]
fn cli_rejects_everything_but_the_header() {
    // Spec §10.2: the two rejecting flags differ by exactly one rule —
    // whether the header survives to make the message routable.
    let (ok, stdout, _) = cli(&["--all-but-the-header"], ADT);
    assert!(ok);
    assert!(stdout.starts_with("MSH|^~\\&|ADT1|MCM|"), "{stdout}");
    assert!(stdout.contains("EVN|REDACTED|REDACTED"), "{stdout}");
    assert!(
        stdout.contains("ZPD|REDACTED|REDACTED^REDACTED^REDACTED"),
        "{stdout}"
    );
    assert!(er7::parse(&stdout).is_ok());

    let (ok, stdout, _) = cli(&["--reject-all"], ADT);
    assert!(ok);
    // The delimiters survive, because they are the delimiters (D5); the
    // rest of the header does not.
    assert!(
        stdout.starts_with("MSH|^~\\&|REDACTED|REDACTED|"),
        "{stdout}"
    );
    assert!(!stdout.contains("ADT1"), "{stdout}");
    assert!(er7::parse(&stdout).is_ok());

    // `--all` was removed, and says so rather than reading as unknown.
    let (ok, _, stderr) = cli(&["--all"], ADT);
    assert!(!ok);
    assert!(
        stderr.contains("--all is now --all-but-the-header"),
        "{stderr}"
    );
}

#[test]
fn cli_accept_all_switches_off_a_policy_files_reject() {
    // Spec §10.2: appending never weakens (D20), so `--accept-all` is
    // applied last and is the one thing that can.
    let policy = "OBX-3 clear\nreject replace REDACTED\n";
    let directory = cli_support::TestDirectory::new();
    let path = directory.path().join("accept-all.policy");
    std::fs::write(&path, policy).expect("writes the policy");
    let path = path.to_string_lossy().into_owned();

    let (ok, rejecting, _) = cli(&["-p", &path], ORU);
    assert!(ok);
    assert!(rejecting.contains("REDACTED"), "{rejecting}");

    let (ok, accepting, _) = cli(&["--accept-all", "-p", &path], ORU);
    assert!(ok);
    assert!(!accepting.contains("REDACTED"), "{accepting}");
    // The file's own rule still ran; only its posture was overridden.
    assert!(!accepting.contains("2093-3"), "{accepting}");
}

#[test]
fn cli_hash_starts_a_comment_only_in_a_policy_file() {
    // D18, §6.1 and §6.5. The two input forms intentionally differ.
    let directory = cli_support::TestDirectory::new();
    let path = directory.path().join("mask.policy");
    let rule = "PID-3.1 mask #";
    std::fs::write(&path, rule).unwrap();
    let input = "MSH|^~\\&|LAB\rPID|1||PATID1234\r";
    let (ok, file, err) = cli(&["-p", &path.to_string_lossy()], input);
    assert!(ok, "{err}");
    assert_eq!(file, input.replace("PATID1234", "*********"));
    let (ok, inline, err) = cli(&["-r", rule], input);
    assert!(ok, "{err}");
    assert_eq!(inline, input.replace("PATID1234", "#########"));

    let (ok, shown, err) = cli(&["-r", rule, "--show-policy"], "");
    assert!(ok, "{err}");
    assert!(shown.contains("<unwritable>"), "{shown}");
    assert!(Policy::parse(&shown).is_err());
}

#[test]
fn cli_follows_the_first_policy_files_known_values_line() {
    // Spec §10.2: the CLI's neutral start must not force the sweep on over
    // a file that says `known-values off`; later files and built-in
    // starting policies may still only turn it on (D20).
    let directory = cli_support::TestDirectory::new();
    let write = |name: &str, text: &str| {
        let path = directory.path().join(name);
        std::fs::write(&path, text).expect("writes the policy");
        path.to_string_lossy().into_owned()
    };
    let off = write("off.policy", "known-values off\nZXX-1 clear\n");
    let on = write("on.policy", "known-values on\nZXX-1 clear\n");
    let input = "MSH|^~\\&|A\rZXX|SAMPLE|SAMPLE\r";
    let swept = "MSH|^~\\&|A\rZXX||\r";
    let kept = "MSH|^~\\&|A\rZXX||SAMPLE\r";
    for (args, shown, output) in [
        (vec!["-r", "ZXX-1 clear"], "on", swept),
        (vec!["-p", off.as_str()], "off", kept),
        (vec!["-p", off.as_str(), "-p", off.as_str()], "off", kept),
        (vec!["-p", off.as_str(), "-p", on.as_str()], "on", swept),
        (vec!["-p", on.as_str(), "-p", off.as_str()], "on", swept),
        (vec!["--accept-all", "-p", off.as_str()], "off", kept),
        (vec!["--all-but-the-header", "-p", off.as_str()], "on", ""),
    ] {
        let mut show = args.clone();
        show.push("--show-policy");
        let (ok, policy, _) = cli(&show, "");
        assert!(ok);
        assert!(
            policy.contains(&format!("known-values  {shown}\n")),
            "{args:?}: {policy}"
        );
        if !output.is_empty() {
            let (ok, stdout, _) = cli(&args, input);
            assert!(ok);
            assert_eq!(stdout, output, "{args:?}");
        }
    }
}

#[test]
fn cli_masks_an_unrecognised_payload() {
    // D21: what a payload that is not ER7 gets is the policy's to say,
    // and only refusing it fails the run (spec §2.8, §10.4).
    //
    // Leading text before the first MSH forms its own payload (spec §2.8).
    let batch = format!("{{\"patient\": \"EVERYWOMAN\"}}\r{ADT}");

    // The built-in default refuses, which is what it did before 0.2.
    let (ok, stdout, stderr) = cli(&[], &batch);
    assert!(!ok, "{stdout}");
    assert!(stdout.is_empty(), "{stdout}");
    assert!(stderr.contains("message 1"), "{stderr}");

    // `--reject-all` masks it whole, and nothing of it survives.
    let (ok, stdout, _) = cli(&["--reject-all"], &batch);
    assert!(ok);
    assert!(!stdout.contains("EVERYWOMAN"), "{stdout}");
    assert!(stdout.starts_with("****"), "{stdout}");
    // The message after it was still redacted.
    assert!(!stdout.contains("JONES"), "{stdout}");
    // What comes out is not itself a message, and cannot be: a masked
    // payload is a wall of asterisks where a header would have to be.
    assert!(er7::parse(&stdout).is_err());

    // A policy file can ask for either, and the report says which.
    let directory = cli_support::TestDirectory::new();
    let path = directory.path().join("unrecognised.policy");
    std::fs::write(&path, "PID-5 clear\nunrecognised pass\n").expect("writes the policy");
    let path = path.to_string_lossy().into_owned();

    let (ok, stdout, _) = cli(&["-p", &path], &batch);
    assert!(ok);
    assert!(stdout.contains("{\"patient\": \"EVERYWOMAN\"}"), "{stdout}");

    let (ok, stdout, _) = cli(&["-p", &path, "--report"], &batch);
    assert!(ok);
    assert!(
        stdout.contains("# message 1: unrecognised payload, passed through"),
        "{stdout}"
    );
}

#[test]
fn cli_writes_a_report_instead_of_the_message() {
    let (ok, stdout, _) = cli(&["--report"], ADT);
    assert!(ok);
    // Paths are padded to a common width, then two spaces, then the
    // action (spec §10.3).
    assert!(
        stdout.contains("PID[1]-5[1].1.1   replace REDACTED\n"),
        "{stdout}"
    );
    assert!(stdout.contains("PID[1]-11[1].1.1  clear\n"), "{stdout}");
    // D13: a report holds paths and actions, and no values.
    for value in ["JONES", "PATID1234", "19610615"] {
        assert!(!stdout.contains(value), "the report leaked {value}");
    }
    // A dry run: the message itself is not written.
    assert!(!stdout.contains("MSH|"), "{stdout}");
}

#[test]
fn cli_report_and_uncovered_never_copy_a_nonstandard_segment_id() {
    // D26: a segment ID is sender text. A crafted one carrying a synthetic
    // name must not reach output that is meant to be pasted into a ticket.
    let input = "MSH|^~\\&|LAB\rZSMITHJOHN|x\rZXX|y\rZSMITHJOHN|z\r";
    let (ok, report, _) = cli(&["--reject-all", "--report"], input);
    assert!(ok);
    assert!(!report.contains("SMITHJOHN"), "{report}");
    assert!(report.contains("<segment-label-1>[1]-1[1].1.1"), "{report}");
    assert!(report.contains("<segment-label-1>[2]-1[1].1.1"), "{report}");
    assert!(report.contains("ZXX[1]-1[1].1.1"), "{report}");
    let (ok, uncovered, _) = cli(&["--uncovered"], input);
    assert!(ok);
    assert!(!uncovered.contains("SMITHJOHN"), "{uncovered}");
    assert!(
        uncovered.contains("<segment-label-1>[1]-1[1].1.1\n"),
        "{uncovered}"
    );
}

#[test]
fn cli_report_and_uncovered_are_exact_over_two_messages() {
    // Spec §10.3, exactly: a heading per message and one blank line
    // between them, but no heading for a single message (found by
    // cargo-mutants, 2026-11-26).
    let two = "MSH|^~\\&|LAB\rPID|1||9||SMITH\rMSH|^~\\&|LAB2\rPID|1||8||JONES\r";
    let (ok, report, _) = cli(&["--report"], two);
    assert!(ok);
    assert_eq!(
        report,
        "# message 1\nPID[1]-3[1].1.1  pseudonym\nPID[1]-5[1].1.1  replace REDACTED\n\n\
         # message 2\nPID[1]-3[1].1.1  pseudonym\nPID[1]-5[1].1.1  replace REDACTED\n"
    );
    let (ok, gaps, _) = cli(&["--uncovered", "-r", "PID-5 clear"], two);
    assert!(ok);
    assert_eq!(
        gaps,
        "# message 1\nMSH[1]-3[1].1.1\nPID[1]-1[1].1.1\nPID[1]-3[1].1.1\n\n\
         # message 2\nMSH[1]-3[1].1.1\nPID[1]-1[1].1.1\nPID[1]-3[1].1.1\n"
    );
    let one = "MSH|^~\\&|LAB\rPID|1||9||SMITH\r";
    let (ok, gaps, _) = cli(&["--uncovered", "-r", "PID-5 clear"], one);
    assert!(ok);
    assert_eq!(gaps, "MSH[1]-3[1].1.1\nPID[1]-1[1].1.1\nPID[1]-3[1].1.1\n");
}

#[test]
fn cli_reads_standard_input_given_as_a_dash() {
    // Spec §10.1: "-" is standard input, and only a second input is an
    // error (found by cargo-mutants, 2026-11-26).
    let (ok, stdout, stderr) = cli(
        &["-r", "PID-5 clear", "-"],
        "MSH|^~\\&|LAB\rPID|1||9||SMITH",
    );
    assert!(ok, "{stderr}");
    assert_eq!(stdout, "MSH|^~\\&|LAB\rPID|1||9||\r");
}

#[test]
fn unnamed_set_ids_can_match_a_known_identifier() {
    // D22/D23: even a set ID can meet the three-scalar threshold (§5.4).
    for (id, swept) in [("12", false), ("123", true)] {
        let input = format!("MSH|^~\\&|LAB\rPID|1||{id}\rOBX|{id}");
        let (ok, gaps, err) = cli(&["--uncovered"], &input);
        assert!(
            ok && gaps.lines().any(|path| path == "OBX[1]-1[1].1.1"),
            "{err} {gaps}"
        );
        let mut message = parse(&input);
        Redactor::default().redact(&mut message).unwrap();
        let token = message.query("PID-3.1").unwrap().unwrap();
        assert_ne!(token, id);
        assert_eq!(
            message.query("OBX-1").unwrap().unwrap(),
            if swept { &token } else { id }
        );
    }
}

#[test]
fn cli_uncovered_lists_the_documented_gaps() {
    // T6, done when: running the check against samples/adt_a08.er7 with
    // the default policy lists the free-text and quasi-identifier
    // positions spec §5.4 documents as unnamed.
    let (ok, stdout, _) = cli(&["--uncovered"], ADT);
    assert!(ok);
    // Set IDs (§5.4): named by no rule, in every segment that has one.
    assert!(stdout.contains("PID[1]-1[1].1.1\n"), "{stdout}");
    assert!(stdout.contains("NK1[1]-1[1].1.1\n"), "{stdout}");
    assert!(stdout.contains("PV1[1]-1[1].1.1\n"), "{stdout}");
    // Free text: AL1-5, the reaction description.
    assert!(stdout.contains("AL1[1]-5[1].1.1\n"), "{stdout}");
    // A Z segment: not in the built-in table at all.
    assert!(stdout.contains("ZPD[1]-1[1].1.1\n"), "{stdout}");
    // Positions the default policy does name are not gaps.
    assert!(!stdout.contains("PID[1]-5"), "{stdout}");
    assert!(!stdout.contains("PID[1]-3[1].1.1"), "{stdout}");
    // One path per line, no second column: there is no action to show.
    assert!(!stdout.contains("replace"), "{stdout}");
    assert!(!stdout.contains("clear"), "{stdout}");
    // A dry run: the message itself is not written.
    assert!(!stdout.contains("MSH|"), "{stdout}");
}

#[test]
fn cli_shows_the_policy_without_reading_input() {
    // No FILE, no stdin: `--show-policy` must not block (spec §10.3).
    let (ok, stdout, _) = cli(&["--show-policy"], "");
    assert!(ok);
    assert!(stdout.starts_with("PID-2.1   pseudonym\n"), "{stdout}");
    // All three defaults are stated, so a reader never has to know which
    // one was the quiet one (spec §6.5).
    assert!(
        stdout.ends_with("\naccept\nunrecognised  refuse\nknown-values  on\n"),
        "{stdout}"
    );
    // What it writes is a policy file that reads back.
    let policy = Policy::parse(&stdout).expect("the shown policy parses");
    assert_eq!(policy, Policy::patient_identifiers());

    let (ok, stdout, _) = cli(&["--show-policy", "--all-but-the-header"], "");
    assert!(ok);
    assert_eq!(
        stdout,
        "MSH  keep\n\n\
         reject        replace REDACTED\n\
         unrecognised  refuse\n\
         known-values  on\n"
    );
}

#[test]
fn cli_errors_keep_the_input_message_number() {
    let batch = "FHS|^~\\&|FILE\rMSH|^~\\&|A\rMSH|^~\\&|B\rMSH";
    for args in [&[][..], &["--message", "3"][..]] {
        let (ok, stdout, stderr) = cli(args, batch);
        assert!(!ok);
        assert_eq!(stdout, "");
        assert!(
            stderr.starts_with("er7-redact: error: message 3:"),
            "{stderr}"
        );
    }

    let batch = "MSH|^~\\&|A\rMSH\"^~\\&\"B\rZXX\"VALUE";
    let (ok, stdout, stderr) = cli(&["--message", "2", "-r", "ZXX-1 null"], batch);
    assert!(!ok);
    assert_eq!(stdout, "");
    assert!(
        stderr.starts_with("er7-redact: error: message 2: a null cannot be written"),
        "{stderr}"
    );
}

#[test]
fn cli_rejects_conflicting_posture_flags_and_scrubs_missing_header_phi() {
    // H-2: conflicting posture flags fail closed rather than silently accepting.
    for args in [
        &["--accept-all", "--reject-all"][..],
        &["--reject-all", "--accept-all"][..],
        &["--accept-all", "--all-but-the-header"][..],
    ] {
        let (ok, stdout, stderr) = cli(args, ADT);
        assert!(!ok, "{args:?} unexpectedly succeeded: {stdout}");
        assert_eq!(stdout, "");
        assert!(stderr.contains("choose one"), "{stderr}");
    }

    // H-3: a refused non-ER7 payload never echoes a non-standard leading token
    // (which could carry PHI) to stderr.
    let (ok, stdout, stderr) = cli(&[], "EVERYWOMAN19610615|not-hl7");
    assert!(!ok);
    assert_eq!(stdout, "");
    assert!(!stderr.contains("EVERYWOMAN"), "{stderr}");
    assert!(
        stderr.contains("message does not start with an MSH, FHS, or BHS header"),
        "{stderr}"
    );

    // M-11: --uncovered inspects the input tree without running redaction
    // actions, so a quote delimiter with a `null` rule does not abort inspection.
    let (ok, stdout, stderr) = cli(
        &["-r", "ZXX-1 null", "--uncovered"],
        "MSH\"^~\\&\"LAB\rZXX\"secret\"other",
    );
    assert!(ok, "{stderr}");
    assert_eq!(stdout, "MSH[1]-3[1].1.1\nZXX[1]-2[1].1.1\n");

    // `--` allows a filename starting with `-`, and still rejects a second input.
    let dir = cli_support::TestDirectory::new();
    let dash_file = dir.path().join("-msg.er7");
    std::fs::write(&dash_file, "MSH|^~\\&|LAB\rPID|1||9||SMITH").unwrap();
    let path = dash_file.to_string_lossy().into_owned();
    let (ok, stdout, stderr) = cli(&["-r", "PID-5 clear", "--", &path], "");
    assert!(ok, "{stderr}");
    assert!(!stdout.contains("SMITH"), "{stdout}");
    let (ok, _, stderr) = cli(&["--", &path, &path], "");
    assert!(!ok);
    assert!(stderr.contains("more than one input file"), "{stderr}");
}

#[test]
fn cli_unrecognised_payload_comments_keep_the_input_message_number() {
    for mode in ["--report", "--uncovered"] {
        let (ok, stdout, stderr) = cli(
            &["--reject-all", "--message", "2", mode],
            "MSH|^~\\&|A\rMSH",
        );
        assert!(ok, "{stderr}");
        assert_eq!(stdout, "# message 2: unrecognised payload, mask *\n");
    }
}

#[test]
fn cli_selects_one_message_and_a_terminator() {
    let batch = format!("{ADT}\r{ORU}");
    let (ok, stdout, _) = cli(&["--message", "2", "--terminator", "lf"], &batch);
    assert!(ok);
    assert!(stdout.starts_with("MSH|^~\\&|LAB|ACME|"), "{stdout}");
    assert!(!stdout.contains('\r'), "{stdout:?}");
    assert_eq!(stdout.lines().count(), 7);

    let (ok, _, stderr) = cli(&["--message", "9"], &batch);
    assert!(!ok);
    assert!(stderr.contains("the input holds 2"), "{stderr}");
}

#[test]
fn cli_checks_overridden_keys_without_echoing_them() {
    let (ok, out, err) = cli(&["--key", "oops", "-k", "7654321"], ADT);
    assert!(!ok && out.is_empty());
    assert!(err.contains("--key") && !err.contains("oops") && !err.contains("7654321"));
    assert_eq!(cli(&["-k", "42", "-k", "7"], ADT), cli(&["-k", "7"], ADT));
}

#[test]
fn cli_keys_its_pseudonyms() {
    let (ok, one, _) = cli(&["-r", "PID-3.1 pseudonym", "-k", "1"], ADT);
    let (_, two, _) = cli(&["-r", "PID-3.1 pseudonym", "-k", "2"], ADT);
    let (_, again, _) = cli(&["-r", "PID-3.1 pseudonym", "-k", "1"], ADT);
    assert!(ok);
    assert_ne!(one, two);
    assert_eq!(one, again);
}

#[test]
fn cli_reads_the_pseudonym_key_from_a_file() {
    // Spec §10.1.
    let directory = cli_support::TestDirectory::new();
    let file = directory.path().join("key");
    let name = file.to_string_lossy().into_owned();
    let rule = ["-r", "PID-3.1 pseudonym"];
    let with = |key: &[&str]| cli(&[&rule, key].concat(), ADT);

    std::fs::write(&file, " 20260815\r\n").unwrap();
    let (ok, from_file, stderr) = with(&["--key-file", &name]);
    assert!(ok, "{stderr}");
    assert_eq!(from_file, with(&["--key", "20260815"]).1);
    assert_ne!(from_file, with(&[]).1);

    // Windows tools put a byte-order mark at the start of a text file.
    std::fs::write(&file, "\u{feff}20260815\r\n").unwrap();
    assert_eq!(from_file, with(&["--key-file", &name]).1);

    let (ok, stdout, stderr) = with(&["--key-file", &name, "--key", "20260815"]);
    assert!(!ok && stdout.is_empty(), "{stdout}");
    assert!(stderr.contains("choose one"), "{stderr}");

    // An unusable key fails the run rather than falling back to 0, and the
    // diagnostic does not repeat it.
    for text in ["", "-5151", "5151 5151", "515151515151515151515"] {
        std::fs::write(&file, text).unwrap();
        for args in [["--key-file", name.as_str()], ["--key", text]] {
            let (ok, stdout, stderr) = with(&args);
            assert!(!ok && stdout.is_empty(), "{args:?}: {stdout}");
            assert!(stderr.contains("wants a number"), "{args:?}: {stderr}");
            assert!(!stderr.replace(&name, "").contains("5151"), "{stderr}");
        }
    }

    let (ok, _, stderr) = with(&["--key-file", "no/such/key"]);
    assert!(!ok);
    assert!(stderr.contains("reading no/such/key"), "{stderr}");
}

#[test]
fn cli_reports_errors_on_stderr() {
    // D15: the two situations that can fail, plus the argument errors the
    // command adds (spec §10.4).
    for (args, input, expected) in [
        (
            vec![],
            "PID|1",
            "does not start with an MSH, FHS, or BHS header",
        ),
        (vec![], "", "no HL7 segments"),
        (vec!["-r", "PID-5 obfuscate"], ADT, "unknown action"),
        (vec!["-r", "PID-0 clear"], ADT, "invalid HL7 path"),
        (vec!["-p", "no/such/policy"], ADT, "reading no/such/policy"),
        (vec!["--key", "many"], ADT, "--key wants a number"),
        (vec!["--nope"], ADT, "unknown option"),
        (
            vec!["-r", "ZXX-1 null"],
            "MSH\"^~\\&\"A\rZXX\"X\"Y\r",
            "a null cannot be written at ZXX[1]-1[1].1.1",
        ),
    ] {
        let (ok, stdout, stderr) = cli(&args, input);
        assert!(!ok, "expected {args:?} to fail");
        assert!(stdout.is_empty(), "{stdout}");
        assert!(stderr.contains(expected), "{args:?}: {stderr}");
        assert!(stderr.starts_with("er7-redact: error: "), "{stderr}");
    }
}

#[test]
fn cli_rejects_invalid_and_incomplete_arguments() {
    for (args, expected) in [
        (vec!["--policy"], "missing value for --policy"),
        (vec!["--rule"], "missing value for --rule"),
        (vec!["--output"], "missing value for --output"),
        (vec!["--key"], "missing value for --key"),
        (vec!["--key-file"], "missing value for --key-file"),
        (vec!["--message"], "missing value for --message"),
        (vec!["--message", "0"], "wants a number from 1"),
        (vec!["--terminator"], "missing value for --terminator"),
        (vec!["--terminator", "line"], "wants cr, lf, or crlf"),
        (vec!["-", "-"], "more than one input file"),
        (vec!["first.er7", "second.er7"], "more than one input file"),
    ] {
        let (ok, stdout, stderr) = cli(&args, ADT);
        assert!(!ok, "expected {args:?} to fail");
        assert!(stdout.is_empty(), "{args:?}: {stdout}");
        assert!(stderr.contains(expected), "{args:?}: {stderr}");
    }
}

#[test]
fn cli_output_replaces_the_file_in_one_step() {
    // Spec §10.3.
    let directory = cli_support::TestDirectory::new();
    let file = directory.path().join("message.er7");
    std::fs::write(&file, ADT).unwrap();
    let name = file.to_string_lossy().into_owned();
    let (ok, _, stderr) = cli(&["--output", &name, &name], "");
    assert!(ok, "{stderr}");
    let written = std::fs::read_to_string(&file).unwrap();
    assert!(written.contains("REDACTED"), "{written}");
    assert_eq!(std::fs::read_dir(directory.path()).unwrap().count(), 1);
}

/// Spec §10.3: a named pipe is written to, not replaced by a file.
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
    let (ok, _, stderr) = cli(&["-o", &pipe.to_string_lossy()], ADT);
    assert!(ok, "{stderr}");
    let kind = std::fs::symlink_metadata(&pipe).unwrap().file_type();
    assert!(kind.is_fifo(), "{kind:?}");
    assert!(reader.join().unwrap().starts_with("MSH"));
}

/// Spec §10.3: a run that cannot replace the file leaves the old one whole.
#[cfg(unix)]
#[test]
fn cli_a_failed_output_write_leaves_the_destination_alone() {
    use std::os::unix::fs::PermissionsExt;

    let directory = cli_support::TestDirectory::new();
    let file = directory.path().join("message.er7");
    std::fs::write(&file, ADT).unwrap();
    let mode = |mode| {
        let permissions = std::fs::Permissions::from_mode(mode);
        std::fs::set_permissions(directory.path(), permissions).unwrap();
    };

    // The file can be written; its directory cannot take the temporary file.
    mode(0o500);
    // A privileged user can create it anyway, so only then is there nothing
    // to assert.
    let refused = std::fs::File::create(directory.path().join("probe")).is_err();
    let (ok, _, stderr) = cli(&["-o", &file.to_string_lossy()], ADT);
    mode(0o700);
    if refused {
        assert!(!ok);
        assert!(stderr.contains("writing"), "{stderr}");
        assert_eq!(std::fs::read_to_string(&file).unwrap(), ADT);
    }
}

#[cfg(unix)]
#[test]
fn cli_output_keeps_permissions_links_and_devices() {
    use std::os::unix::fs::{PermissionsExt, symlink};

    let directory = cli_support::TestDirectory::new();
    let file = directory.path().join("out.er7");
    let link = directory.path().join("link.er7");
    std::fs::write(&file, "old").unwrap();
    std::fs::set_permissions(&file, std::fs::Permissions::from_mode(0o600)).unwrap();
    symlink(&file, &link).unwrap();
    let (ok, _, stderr) = cli(&["-o", &link.to_string_lossy()], ADT);
    assert!(ok, "{stderr}");
    assert!(std::fs::symlink_metadata(&link).unwrap().is_symlink());
    assert!(std::fs::read_to_string(&file).unwrap().starts_with("MSH"));
    let mode = std::fs::metadata(&file).unwrap().permissions().mode();
    assert_eq!(mode & 0o777, 0o600);

    // A read-only destination is refused and left alone.
    std::fs::write(directory.path().join("locked"), "old").unwrap();
    let locked = directory.path().join("locked");
    std::fs::set_permissions(&locked, std::fs::Permissions::from_mode(0o400)).unwrap();
    // A privileged user can write it anyway, so only then is there nothing
    // to assert.
    if std::fs::OpenOptions::new()
        .write(true)
        .open(&locked)
        .is_err()
    {
        let (ok, _, stderr) = cli(&["-o", &locked.to_string_lossy()], ADT);
        assert!(!ok);
        assert!(stderr.contains("writing"), "{stderr}");
        assert_eq!(std::fs::read_to_string(&locked).unwrap(), "old");
    }

    // A device is written to, not replaced.
    let (ok, _, stderr) = cli(&["-o", "/dev/null"], ADT);
    assert!(ok, "{stderr}");
}

#[cfg(unix)]
#[test]
fn cli_never_panics_on_an_argument_that_is_not_utf8() {
    // Spec §10.1.
    use std::os::unix::ffi::OsStrExt;

    let bad = std::ffi::OsStr::from_bytes(b"bad\xff");
    let option = std::ffi::OsStr::from_bytes(b"--bad\xff");
    let run = |args: &[&std::ffi::OsStr]| {
        let output = std::process::Command::new(env!("CARGO_BIN_EXE_er7-redact"))
            .args(args)
            .stdin(std::process::Stdio::null())
            .output()
            .unwrap();
        assert_eq!(output.status.code(), Some(1), "{args:?}");
        String::from_utf8_lossy(&output.stderr).into_owned()
    };
    let word = std::ffi::OsStr::new;
    assert!(run(&[bad]).contains("reading"));
    assert!(run(&[word("--"), bad]).contains("reading"));
    assert!(run(&[word("--policy"), bad]).contains("reading"));
    assert!(run(&[option]).contains("unknown option"));
    for name in [
        "--rule",
        "--key",
        "--message",
        "--terminator",
        "--max-bytes",
    ] {
        assert!(run(&[word(name), bad]).contains("UTF-8"), "{name}");
    }
}

#[test]
fn cli_help_warns_that_the_key_is_visible() {
    let (ok, stdout, _) = cli(&["--help"], "");
    assert!(ok);
    assert!(stdout.contains("visible in ps"), "{stdout}");
}

#[test]
fn cli_reports_policy_input_and_output_file_errors() {
    let directory = cli_support::TestDirectory::new();
    let bad_policy = directory.path().join("bad.policy");
    std::fs::write(&bad_policy, "PID-5 obfuscate").unwrap();
    let bad_policy = bad_policy.to_string_lossy().into_owned();
    let (ok, _, stderr) = cli(&["--policy", &bad_policy], ADT);
    assert!(!ok);
    assert!(stderr.contains("unknown action"), "{stderr}");

    let missing = "/a/path/that/does/not/exist/er7-redact-input";
    let (ok, _, stderr) = cli(&[missing], "");
    assert!(!ok);
    assert!(stderr.contains("reading"), "{stderr}");

    let unwritable = "/a/path/that/does/not/exist/er7-redact-output";
    let (ok, _, stderr) = cli(&["--output", unwritable], ADT);
    assert!(!ok);
    assert!(stderr.contains("writing"), "{stderr}");
}

#[test]
fn cli_reports_applied_actions_for_unrecognised_payloads() {
    let directory = cli_support::TestDirectory::new();
    let policy = directory.path().join("unrecognised-apply.policy");
    std::fs::write(&policy, "unrecognised replace HIDDEN\n").unwrap();
    let policy = policy.to_string_lossy().into_owned();
    let batch = format!("not a message\r{ADT}");

    for flag in ["--report", "--uncovered"] {
        let (ok, stdout, stderr) = cli(&["--policy", &policy, flag], &batch);
        assert!(ok, "{stderr}");
        assert!(
            stdout.contains("# message 1: unrecognised payload, replace HIDDEN"),
            "{stdout}"
        );
        assert!(stdout.contains("# message 2"), "{stdout}");
    }

    for (terminator, ending) in [("lf", "HIDDEN\n"), ("crlf", "HIDDEN\r\n")] {
        let (ok, stdout, stderr) = cli(
            &["--policy", &policy, "--terminator", terminator],
            "not a message",
        );
        assert!(ok, "{stderr}");
        assert_eq!(stdout, ending);
    }
}

#[test]
fn cli_warns_about_a_rule_whose_segment_is_nowhere_in_the_input() {
    // D8, spec §10.4: `PDI` for `PID` has the standard shape, so only a
    // warning can show that the patient's name was left in place.
    let input = "MSH|^~\\&|LAB\rPID|1||9||SMITH^JOHN\rOBX|1||||5";
    let mistyped = "er7-redact: warning: no PDI segment in the input, \
                    so nothing was done for PDI-5, PDI-7\n";
    let rules = [
        "-r",
        "PDI-5 clear",
        "-r",
        "PID-3 clear",
        "-r",
        "PDI-7 clear",
    ];

    let (ok, stdout, stderr) = cli(&rules, input);
    assert!(ok, "{stderr}");
    assert_eq!(stderr, mistyped);
    assert_eq!(stdout, "MSH|^~\\&|LAB\rPID|1||||SMITH^JOHN\rOBX|1||||5\r");

    for mode in ["--report", "--uncovered"] {
        let mut args = rules.to_vec();
        args.push(mode);
        let (ok, stdout, stderr) = cli(&args, input);
        assert!(ok, "{stderr}");
        assert_eq!(stderr, mistyped, "{mode}");
        assert!(!stdout.contains("warning"), "{stdout}");
    }

    // One line for each segment, in rule order, and each rule named once.
    // An occurrence no message reaches is as absent as a segment.
    let (ok, _, stderr) = cli(
        &[
            "-r",
            "OBX[2]-5 clear",
            "-r",
            "NTE clear",
            "-r",
            "OBX[1]-5 clear",
            "-r",
            "NTE mask",
            "-r",
            "PID[2]-5 clear",
        ],
        input,
    );
    assert!(ok, "{stderr}");
    assert_eq!(
        stderr,
        "er7-redact: warning: no OBX[2] segment in the input, so nothing was done for OBX[2]-5\n\
         er7-redact: warning: no NTE segment in the input, so nothing was done for NTE\n\
         er7-redact: warning: no PID[2] segment in the input, so nothing was done for PID[2]-5\n"
    );

    // A policy file's rules count too, whatever the starting policy.
    let directory = cli_support::TestDirectory::new();
    let policy = directory.path().join("mistyped.policy");
    std::fs::write(&policy, "PDI-5 keep\n").unwrap();
    let policy = policy.to_string_lossy().into_owned();
    let (ok, _, stderr) = cli(&["--reject-all", "-p", &policy], input);
    assert!(ok, "{stderr}");
    assert_eq!(
        stderr,
        "er7-redact: warning: no PDI segment in the input, so nothing was done for PDI-5\n"
    );
}

#[test]
fn cli_does_not_warn_about_a_rule_that_is_not_suspect() {
    // Spec §10.4. The built-in policies name segments this message lacks.
    let input = "MSH|^~\\&|LAB\rPID|1||9";
    for (args, input) in [
        (vec![], input),
        (vec!["--reject-all"], input),
        (vec!["--all-but-the-header"], input),
        // The built-in policy names it, so it is not mistyped.
        (vec!["-r", "GT1-3 clear"], input),
        // The segment is there; the field is not.
        (vec!["-r", "PID-30 clear"], input),
        // Nothing was read, so nothing was missing.
        (vec!["-r", "PDI-5 clear", "--show-policy"], ""),
    ] {
        let (ok, _, stderr) = cli(&args, input);
        assert!(ok, "{args:?}: {stderr}");
        assert_eq!(stderr, "", "{args:?}");
    }

    // One message of a batch is enough, unless `--message` leaves it out.
    let batch = "MSH|^~\\&|A\rPID|1||9\rMSH|^~\\&|B\rNTE|1";
    let (ok, _, stderr) = cli(&["-r", "NTE-1 clear"], batch);
    assert!(ok);
    assert_eq!(stderr, "");
    let (ok, _, stderr) = cli(&["-r", "NTE-1 clear", "-m", "1"], batch);
    assert!(ok);
    assert!(stderr.contains("warning: no NTE segment"), "{stderr}");

    // A payload that is not ER7 has no segments.
    let directory = cli_support::TestDirectory::new();
    let policy = directory.path().join("pass.policy");
    std::fs::write(&policy, "NTE-3 clear\nunrecognised pass\n").unwrap();
    let policy = policy.to_string_lossy().into_owned();
    let (ok, _, stderr) = cli(&["-p", &policy], "NTE-3 is not a message");
    assert!(ok, "{stderr}");
    assert!(stderr.contains("warning: no NTE segment"), "{stderr}");

    // The built-in policy, written to a file to edit, says nothing new.
    let base = directory.path().join("base.policy");
    std::fs::write(&base, cli(&["--show-policy"], "").1).unwrap();
    let base = base.to_string_lossy().into_owned();
    let (ok, stdout, stderr) = cli(&["-p", &base], input);
    assert!(ok, "{stderr}");
    assert_eq!(stderr, "");
    assert_eq!(stdout, cli(&[], input).1);

    // A run that fails says why, and nothing else.
    let (ok, _, stderr) = cli(&["-r", "PDI-5 clear"], "not a message");
    assert!(!ok);
    assert!(stderr.starts_with("er7-redact: error: "), "{stderr}");
    assert_eq!(stderr.lines().count(), 1, "{stderr}");
}

#[test]
fn cli_warns_about_a_misspelled_segment_name_in_the_input() {
    // D8, spec §10.4: no rule reaches ` PID` or `pid`, so the patient's name
    // is written out as it was, and only a warning can show it.
    let warning = "er7-redact: warning: a segment name in the input differs from PID \
                   only by case or surrounding space, so the PID rules did not reach it\n";
    for name in [" PID", "pid", "PID ", "\u{feff}PID", "\tPid"] {
        let input = format!("MSH|^~\\&|A\r{name}|1||||SMITH^JO");
        for args in [vec![], vec!["--report"], vec!["--uncovered"]] {
            let (ok, stdout, stderr) = cli(&args, &input);
            assert!(ok, "{stderr}");
            assert_eq!(stderr, warning, "{name:?} {args:?}");
            assert!(!stdout.contains("warning"), "{stdout}");
        }
    }

    // One line for each segment, however many times it is misspelled.
    let batch = "MSH|^~\\&|A\rpid|1\r nk1|1\rMSH|^~\\&|B\rPid|1";
    let (ok, _, stderr) = cli(&[], batch);
    assert!(ok);
    assert_eq!(stderr.lines().count(), 2, "{stderr}");
    assert!(stderr.starts_with(warning), "{stderr}");
    assert!(stderr.contains("differs from NK1 only"), "{stderr}");

    // Nothing to say: a rejecting posture reaches such a segment anyway, a
    // `keep` rule would change nothing, and no rule names `ZZZ`.
    let input = "MSH|^~\\&|A\rpid|1||||SMITH^JO";
    for args in [
        vec!["--all-but-the-header"],
        vec!["--reject-all"],
        vec!["--accept-all", "-r", "PID-5 keep"],
    ] {
        let (ok, _, stderr) = cli(&args, input);
        assert!(ok, "{args:?}: {stderr}");
        assert_eq!(stderr, "", "{args:?}");
    }
    assert_eq!(cli(&[], "MSH|^~\\&|A\rzzz|1\rNTE|1||ok").2, "");
}

#[test]
fn cli_warns_about_an_option_that_does_nothing() {
    const INPUT: &str = "MSH|^~\\&|A\rPID|1||PATID1234||SMITH^JO";
    let stderr = |args: &[&str]| {
        let (ok, stdout, stderr) = cli(args, INPUT);
        assert!(ok, "{args:?}: {stderr:?}");
        assert!(!stdout.is_empty(), "{args:?}");
        stderr
    };
    let warns = |args: &[&str], says: &str| {
        let line = format!("er7-redact: warning: {says}\n");
        assert_eq!(stderr(args), line, "{args:?}");
    };

    warns(
        &["--report", "--uncovered"],
        "--report does nothing with --uncovered",
    );
    for mode in ["--report", "--uncovered"] {
        warns(
            &[mode, "-t", "lf"],
            "--terminator does nothing with --report or --uncovered",
        );
    }
    warns(
        &["--reject-all", "--key", "7"],
        "the policy has no \"pseudonym\" action, so the key was not used",
    );
    for (option, name) in [
        (&["--report"][..], "--report"),
        (&["--uncovered"][..], "--uncovered"),
        (&["-m", "1"][..], "--message"),
        (&["-t", "lf"][..], "--terminator"),
        (&["-k", "7"][..], "--key"),
        (&["--max-bytes", "99"][..], "--max-bytes"),
        (&["message.er7"][..], "FILE"),
    ] {
        warns(
            &[&["--show-policy"][..], option].concat(),
            &format!("{name} does nothing with --show-policy"),
        );
    }

    // What is used is not warned about.
    for args in [
        &["-t", "lf"][..],
        &["--key", "7"],
        &["--accept-all", "-r", "PID-5 pseudonym", "--key", "7"],
        &["--reject-all", "-r", "PID-3 pseudonym", "--key", "7"],
        &["--show-policy"],
    ] {
        assert_eq!(stderr(args), "", "{args:?}");
    }
}

#[test]
fn cli_warns_about_a_policy_that_cannot_redact() {
    // D8, spec §10.4: an empty file, as a failed `--show-policy >` leaves,
    // would otherwise write out the patient's name without a word.
    let input = "MSH|^~\\&|LAB\rPID|1||9||SMITH^JOHN\r";
    let warning = "er7-redact: warning: the policy has no rule that redacts and no \"reject\", \
                   so nothing in an ER7 message was redacted\n";
    let directory = cli_support::TestDirectory::new();
    let path = directory.path().join("some.policy");
    let name = path.to_string_lossy().into_owned();

    for text in ["", "# PID-5 clear\n", "PID-5 keep\naccept\n"] {
        std::fs::write(&path, text).unwrap();
        let (ok, stdout, stderr) = cli(&["-p", &name], input);
        assert!(ok, "{stderr}");
        assert_eq!(stderr, warning, "{text:?}");
        assert_eq!(stdout, input, "{text:?}");
        for mode in ["--report", "--uncovered"] {
            assert_eq!(cli(&["-p", &name, mode], input).2, warning, "{mode}");
        }
        for quiet in ["--accept-all", "--reject-all", "--show-policy"] {
            assert_eq!(cli(&["-p", &name, quiet], input).2, "", "{quiet}");
        }
        assert_eq!(cli(&["-p", &name, "-r", "PID-5 clear"], input).2, "");
    }

    std::fs::write(&path, "reject clear\n").unwrap();
    assert_eq!(cli(&["-p", &name], input).2, "");

    // The warning is about ER7 messages, so it stays true of a payload that
    // is not one and was masked.
    std::fs::write(&path, "unrecognised mask *\n").unwrap();
    let (ok, stdout, stderr) = cli(&["-p", &name], "UNPARSED");
    assert!(ok, "{stderr}");
    assert_eq!((stdout.as_str(), stderr.as_str()), ("********\r", warning));
    let (ok, stdout, stderr) = cli(&["-p", &name], &format!("UNPARSED\r{input}"));
    assert!(ok, "{stderr}");
    assert_eq!(stdout, format!("********\r{input}"));
    assert_eq!(stderr, warning);
}

/// D28, spec §6.1: a line break the format does not use could hide the rules
/// after it, so the run fails and the destination is not touched.
#[test]
fn cli_refuses_a_policy_line_that_holds_another_line_break() {
    let input = "MSH|^~\\&|SRC\rPID|1||FAKE42||EXAMPLE\r";
    let redacted = "MSH|^~\\&|SRC\rPID|1||||\r";
    let directory = cli_support::TestDirectory::new();
    let path = directory.path().join("some.policy");
    let name = path.to_string_lossy().into_owned();
    let output = directory.path().join("out.er7");
    let output_name = output.to_string_lossy().into_owned();

    for ending in ["\n", "\r\n"] {
        let text = ["PID-5 clear # name", "PID-3 clear", ""].join(ending);
        std::fs::write(&path, text).unwrap();
        let (ok, stdout, stderr) = cli(&["-p", &name], input);
        assert!(ok, "{stderr}");
        assert_eq!(stdout, redacted, "{ending:?}");
    }

    std::fs::write(&output, "as it was").unwrap();
    for text in [
        "PID-5 clear # name\rPID-3 clear\r",
        "PID-5 replace X\rPID-3 clear",
        "PID-5 clear # name\u{2028}PID-3 clear\n",
    ] {
        std::fs::write(&path, text).unwrap();
        let (ok, stdout, stderr) = cli(&["-p", &name, "-o", &output_name], input);
        assert!(!ok, "{text:?}");
        assert_eq!(stdout, "");
        assert!(
            stderr.contains("policy line 1: contains the line break U+"),
            "{stderr}"
        );
        assert_eq!(stderr.lines().count(), 1, "{stderr}");
        assert_eq!(std::fs::read_to_string(&output).unwrap(), "as it was");
    }

    let (ok, _, stderr) = cli(&["-r", "PID-5 replace X\nPID-3 clear"], input);
    assert!(!ok);
    assert!(
        stderr.contains("contains the line break U+000A"),
        "{stderr}"
    );
    assert_eq!(stderr.lines().count(), 1, "{stderr}");
}

/// Spec §10.4: a report of a batch has headings even when nothing changed, so
/// a script looks for the rows it expects under each one.
#[test]
fn cli_a_batch_report_with_no_changes_is_not_empty() {
    let one = "MSH|^~\\&|SRC\rPID|1||FAKE42||EXAMPLE\r";
    let two = "MSH|^~\\&|SRC\rPID|1||||EXAMPLE\r";

    let (ok, stdout, stderr) = cli(&["--report", "-r", "PID-19 clear"], &format!("{one}{one}"));
    assert!(ok);
    assert_eq!(stdout, "# message 1\n\n# message 2\n");
    assert_eq!(stderr, "");

    let (ok, stdout, _) = cli(&["--report", "-r", "PID-3 clear"], &format!("{one}{two}"));
    assert!(ok);
    assert_eq!(
        stdout,
        "# message 1\nPID[1]-3[1].1.1  clear\n\n# message 2\n"
    );
}

/// Spec §10.4: a diagnostic is one line, whatever a file name holds.
#[test]
fn cli_escapes_a_file_name_in_a_diagnostic() {
    let missing = "nonexistent\nSECOND\u{2028}\u{2029}\u{202e}LINE\u{1b}[0m";
    let shown = "nonexistent\\nSECOND\\u{2028}\\u{2029}\\u{202e}LINE\\u{1b}[0m";
    let output = format!("nonexistent/{missing}");
    let option = format!("--{missing}");
    for args in [
        vec![missing],
        vec![&option],
        vec!["-p", missing],
        vec!["--key-file", missing],
        vec!["-o", &output],
    ] {
        let (ok, _, stderr) = cli(&args, ADT);
        assert!(!ok, "{args:?}");
        assert_eq!(stderr.lines().count(), 1, "{stderr}");
        assert!(stderr.contains(shown), "{stderr}");
    }
}

#[test]
fn cli_a_policy_that_changes_nothing_is_not_an_error() {
    // Spec §10.4: the message simply carried none of the positions the
    // policy names, which is not a failure.
    let (ok, stdout, _) = cli(&["-r", "ZZZ-1 clear"], ORU);
    assert!(ok);
    assert_eq!(stdout, format!("{ORU}\r"));

    let (ok, stdout, _) = cli(&["-r", "ZZZ-1 clear", "--report"], ORU);
    assert!(ok);
    assert!(stdout.is_empty(), "{stdout}");
}

#[test]
fn cli_prints_help_and_version() {
    for flag in ["-h", "--help"] {
        let (ok, stdout, _) = cli(&[flag], "");
        assert!(ok);
        assert!(
            stdout.contains("Usage: er7-redact [OPTIONS] [FILE]"),
            "{stdout}"
        );
    }
    for flag in ["-V", "--version"] {
        let (ok, stdout, _) = cli(&[flag], "");
        assert!(ok);
        assert_eq!(
            stdout,
            format!("er7-redact {}\n", env!("CARGO_PKG_VERSION"))
        );
    }
}

/// Every `| D<n> |` cell at the start of a table row in `text`.
fn rule_ids(text: &str) -> Vec<String> {
    text.lines()
        .filter_map(|line| line.strip_prefix("| D"))
        .filter_map(|rest| rest.split_once(" |"))
        .map(|(number, _)| format!("D{number}"))
        .filter(|id| id[1..].chars().all(|c| c.is_ascii_digit()))
        .collect()
}

#[test]
fn every_rule_has_a_coverage_row() {
    // Spec-driven development only works if the spec is the single source
    // of truth. A rule in the §1.4 index with no row in the §11.1 coverage
    // table is a rule nobody agreed to test, and a row in §11.1 for a rule
    // that no longer exists is a table nobody re-read
    // (AGENTS/spec-driven-development.md).
    let declared = rule_ids(include_str!("../spec/01-purpose-and-scope/index.md"));
    let covered = rule_ids(include_str!("../spec/11-testing-strategy/index.md"));

    assert_eq!(declared.len(), 28, "§1.4 should index D1–D28");
    let missing: Vec<&String> = declared.iter().filter(|d| !covered.contains(d)).collect();
    assert!(missing.is_empty(), "no row in §11.1 for {missing:?}");
    let orphan: Vec<&String> = covered.iter().filter(|d| !declared.contains(d)).collect();
    assert!(
        orphan.is_empty(),
        "§11.1 covers {orphan:?}, which §1.4 does not declare"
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
        let number = slug[..2].trim_start_matches('0');
        let heading = format!("# {number}. ");
        let text = std::fs::read_to_string(directory.join(slug).join("index.md")).expect("section");
        assert!(
            text.contains(&heading),
            "{slug} has no `{heading}` heading of its own"
        );
    }
}

#[test]
fn the_documented_positions_match_the_built_in_policy() {
    // D14: spec §5.1 is the normative table and `Policy::patient_identifiers`
    // is its executable form. They are changed together, so a path in one
    // and not the other is a bug in whichever was forgotten.
    let spec = include_str!("../spec/05-built-in-policies/index.md");
    // §5.1 only: §5.4 tabulates the positions the policy deliberately does
    // *not* touch, which are paths in the same shape.
    let spec = spec.split("## 5.2").next().expect("§5.1 comes first");
    let documented: Vec<String> = spec
        .lines()
        .filter_map(|line| line.strip_prefix("| `"))
        .filter_map(|rest| rest.split_once('`'))
        .map(|(path, _)| path.to_string())
        .filter(|path| path.contains('-') && path.as_bytes()[0].is_ascii_uppercase())
        .collect();

    let policy: Vec<String> = Policy::patient_identifiers()
        .rules
        .iter()
        .map(|rule| rule.path.to_string())
        .collect();

    assert_eq!(documented, policy, "spec §5.1 and Policy disagree");
}

/// How many fields each segment has.
fn field_counts(message: &Message) -> Vec<usize> {
    message.segments.iter().map(|s| s.fields.len()).collect()
}

/// Spec §4.4: rewriting a segment name never changes how its fields are
/// treated, and never loses the segment.
#[test]
fn a_redacted_segment_name_keeps_the_segment_and_its_fields() {
    for policy in [
        "reject clear",
        "reject replace MSH",
        "reject replace FHS",
        "reject replace BTS",
        "reject mask",
    ] {
        for wire in [
            "MSH|^~\\&\rSYNTHETIC LABEL",
            "MSH|^~\\&\rSYNTHETIC LABEL|AAA|BBB",
        ] {
            let mut message = parse(wire);
            let before = field_counts(&message);
            Redactor::new(Policy::parse(policy).unwrap())
                .redact(&mut message)
                .unwrap();
            let output = message.to_er7();
            assert_eq!(
                field_counts(&parse(&output)),
                before,
                "{policy}: {output:?}"
            );
            assert_eq!(
                er7::split_messages(&output).len(),
                1,
                "{policy}: {output:?}"
            );
            assert!(
                !["SYNTHETIC", "AAA", "BBB"]
                    .iter()
                    .any(|s| output.contains(s)),
                "{policy}: {output:?}"
            );
            let name = &message.segments[1].name;
            assert!(!["MSH", "FHS", "BHS", "BTS", "FTS"].contains(&name.as_str()));
        }
    }
}

/// Spec §4.4: nor does a replacement that only begins like a header or an
/// envelope name.
#[test]
fn a_redacted_segment_name_never_reads_as_an_envelope() {
    for replacement in ["BTS ", "MSH-", "FHS--", "BHS_", "FTS."] {
        let policy = Policy::accept_all().posture(er7_redact::Posture::Reject(Action::Replace(
            replacement.into(),
        )));
        let mut message = parse("MSH|^~\\&\rSYNTHETIC LABEL");
        Redactor::new(policy).redact(&mut message).unwrap();
        let output = message.to_er7();
        assert_eq!(message.segments[1].name, "REDACTED", "{replacement:?}");
        assert_eq!(
            er7::split_messages(&output),
            [output.as_str()],
            "{replacement:?}"
        );
    }
}

/// D20: a posture spelled `Reject(Keep)` accepts, on either side of a merge.
#[test]
fn appending_a_rejecting_keep_posture_does_not_switch_rejection_off() {
    let mut keep = Policy::accept_all();
    keep.posture = er7_redact::Posture::Reject(Action::Keep);
    let strict = Policy::all_but_the_header();
    for (first, second) in [
        (strict.clone(), keep.clone()),
        (keep.clone(), strict.clone()),
    ] {
        let mut policy = first;
        policy.append(second);
        assert_eq!(policy.posture, strict.posture);
        let mut message = parse("MSH|^~\\&|LAB\rZZZ|SECRET");
        Redactor::new(policy).redact(&mut message).unwrap();
        assert!(!message.to_er7().contains("SECRET"));
    }
    let mut both = keep.clone();
    both.append(keep);
    assert_eq!(both.posture, er7_redact::Posture::Accept);
}

/// Spec §4.4: choosing a placeholder for one segment does not name another
/// that arrived with no name and kept its line.
#[test]
fn a_placeholder_is_not_given_to_a_segment_that_had_no_name() {
    let mut message = er7::parse("MSH|^~\\&|LAB\rSMITH|X\r|X").unwrap();
    let policy = Policy::accept_all().posture(er7_redact::Posture::Reject(Action::Clear));
    let report = Redactor::new(policy).redact(&mut message).unwrap();
    assert_eq!(message.to_er7(), "MSH|^~\\&|\rREDACTED|\r|");
    assert_eq!(report.changes.len(), 4, "{report}");
}

/// Spec §6.5: a rule that would read back as a directive is not written.
#[test]
fn a_rule_that_spells_a_directive_never_reloads_as_one() {
    for name in [
        "accept",
        "REJECT",
        "Unrecognised",
        "unrecognized",
        "Known-Values",
        "*",
    ] {
        let Ok(rule) = er7_redact::Rule::new(name, Action::Clear) else {
            continue;
        };
        let mut policy = Policy::accept_all();
        policy.rules.push(rule);
        let text = policy.to_string();
        assert!(Policy::parse(&text).is_err(), "{name}: {text:?}");
    }
}

/// D27, spec §6.4: a mistake that would redact nothing fails the run.
#[test]
fn cli_refuses_a_mistyped_policy_line() {
    for rule in ["reject mask", "REJECT clear", "pid-5 replace X"] {
        let (ok, stdout, stderr) = cli(&["--rule", rule], ADT);
        assert!(!ok, "{rule}");
        assert!(stdout.is_empty(), "{stdout}");
        assert!(stderr.contains("is not a segment name"), "{stderr}");
    }

    let directory = cli_support::TestDirectory::new();
    let file = directory.path().join("mistyped.policy");
    std::fs::write(&file, "rejct mask\n").unwrap();
    let (ok, stdout, stderr) = cli(&["-p", file.to_str().unwrap()], ADT);
    assert!(!ok);
    assert!(stdout.is_empty(), "{stdout}");
    assert!(stderr.contains("policy line 1"), "{stderr}");
}

/// D26, spec §10.4: a short name in capitals looks like a segment name.
#[test]
fn cli_never_prints_the_first_word_of_unreadable_input() {
    for input in ["LEE CHAN", "EVERYWOMAN EVE"] {
        let (ok, stdout, stderr) = cli(&[], input);
        assert!(!ok);
        assert!(stdout.is_empty(), "{stdout}");
        for word in input.split(' ') {
            assert!(!stderr.contains(word), "{stderr}");
        }
    }
}

/// Spec §4.4: a name already written as the placeholder is not a change.
#[test]
fn redacting_a_segment_name_again_reports_nothing_more() {
    let redactor = Redactor::new(Policy::parse("reject clear").unwrap());
    let mut message = parse("MSH|^~\\&\rSYNTHETIC LABEL");
    assert_eq!(redactor.redact(&mut message).unwrap().changes.len(), 1);
    assert_eq!(redactor.redact(&mut message).unwrap().changes.len(), 0);
    assert_eq!(message.segments[1].name, "REDACTED");
}

/// D22: a non-standard segment name that no rule names is a gap of its own.
#[test]
fn uncovered_reports_an_unnamed_nonstandard_segment_name() {
    let wire = "MSH|^~\\&\rSYNTHETIC LABEL";
    let redactor = Redactor::new(Policy::parse("reject clear").unwrap());
    let gaps: Vec<String> = redactor
        .uncovered(&parse(wire))
        .iter()
        .map(ToString::to_string)
        .collect();
    assert_eq!(gaps, ["SYNTHETIC LABEL[1]"]);

    let (ok, stdout, stderr) = cli(&["--uncovered"], wire);
    assert!(ok, "{stderr}");
    assert_eq!(stdout, "<segment-label-1>[1]\n");

    // Naming the segment covers its name; a standard ID is never a gap.
    assert_eq!(redactor.uncovered(&parse("MSH|^~\\&\rZZZ")), Vec::new());
    let named = Policy::accept_all()
        .with("ZSMITH-1", Action::Clear)
        .unwrap();
    assert_eq!(
        Redactor::new(named).uncovered(&parse("MSH|^~\\&\rZSMITH")),
        Vec::new()
    );
}

/// D6: a container holding only empty and explicit-null leaves has no text to
/// collapse, so `null` leaves it untouched at every depth.
#[test]
fn null_does_not_collapse_a_container_of_only_empty_and_null_leaves() {
    for (rule, unchanged, collapsed, positive) in [
        (
            "ZXX-1 null",
            "MSH|^~\\&\rZXX|\"\"^",
            "MSH|^~\\&\rZXX|\"\"^y",
            "MSH|^~\\&\rZXX|\"\"",
        ),
        (
            "ZXX-1[1] null",
            "MSH|^~\\&\rZXX|\"\"^~x",
            "MSH|^~\\&\rZXX|\"\"^y~x",
            "MSH|^~\\&\rZXX|\"\"~x",
        ),
        (
            "ZXX-1.1 null",
            "MSH|^~\\&\rZXX|\"\"&^x",
            "MSH|^~\\&\rZXX|\"\"&y^x",
            "MSH|^~\\&\rZXX|\"\"^x",
        ),
    ] {
        let policy = Policy::accept_all()
            .with(rule.split_whitespace().next().unwrap(), Action::Null)
            .unwrap();
        let redactor = Redactor::new(policy);

        let mut message = parse(unchanged);
        let report = redactor.redact(&mut message).unwrap();
        assert_eq!(message.to_er7(), unchanged, "{rule}");
        assert!(report.is_empty(), "{rule}: {report}");

        let mut message = parse(collapsed);
        let report = redactor.redact(&mut message).unwrap();
        assert_eq!(message.to_er7(), positive, "{rule}");
        assert_eq!(report.len(), 1, "{rule}: {report}");
    }
}

/// D18: `Unrecognised::Apply(Action::Keep)` set via the public field writes
/// `<unwritable>` rather than reloading as `Unrecognised::Pass`.
#[test]
fn saving_an_unrecognised_keep_action_writes_unwritable() {
    let mut policy = Policy::reject_all();
    policy.unrecognised = er7_redact::Unrecognised::Apply(Action::Keep);
    assert!(matches!(
        Redactor::new(policy.clone()).unrecognised("SAMPLE"),
        Err(er7_redact::Error::NoReplacement { ref action }) if action == "keep"
    ));
    let saved = policy.to_string();
    assert!(saved.contains("unrecognised  <unwritable>"), "{saved}");
    assert!(Policy::parse(&saved).is_err(), "{saved}");

    let normalized =
        Policy::reject_all().on_unrecognised(er7_redact::Unrecognised::Apply(Action::Keep));
    let reloaded = Policy::parse(&normalized.to_string()).unwrap();
    assert_eq!(
        Redactor::new(reloaded)
            .unrecognised("SAMPLE")
            .unwrap()
            .as_deref(),
        Some("SAMPLE")
    );
}

/// D1, D10: rewriting a non-standard segment name never collides with an
/// original segment ID, a standard segment ID, or a rule-named segment ID.
#[test]
fn a_rewritten_segment_name_never_collides_with_existing_or_rule_paths() {
    let policy = Policy::parse("PID keep\nreject replace PID").unwrap();
    let redactor = Redactor::new(policy);
    let mut message = parse("MSH|^~\\&\rZLOCAL|first\rPID|original");
    let report = redactor.redact(&mut message).unwrap();
    assert_eq!(message.segments.len(), 3);
    assert_eq!(message.segments[1].name, "REDACTED");
    assert_eq!(
        message.query("PID[1]-1").unwrap().as_deref(),
        Some("original")
    );
    assert!(!report.is_empty());
    assert!(redactor.redact(&mut message).unwrap().is_empty());

    // A policy line cannot name such a segment (D27), but a Rust caller can.
    let token = || Action::Replace("TOKEN".into());
    let policy = Policy::parse("reject replace REDACTED")
        .unwrap()
        .with("REDACTED-1", token())
        .unwrap();
    let redactor = Redactor::new(policy);
    let mut message = parse("MSH|^~\\&\rLOCAL|sample");
    redactor.redact(&mut message).unwrap();
    let once = message.to_er7();
    assert_eq!(once, "MSH|^~\\&\rREDACTED2|REDACTED");
    let second = redactor.redact(&mut message).unwrap();
    assert_eq!(message.to_er7(), once);
    assert!(second.is_empty());

    let policy = Policy::parse("reject clear")
        .unwrap()
        .with("REDACTED-1", token())
        .unwrap()
        .with("REDACTED2-1", token())
        .unwrap();
    let redactor = Redactor::new(policy);
    let mut message = parse("MSH|^~\\&\rLOCAL|sample");
    redactor.redact(&mut message).unwrap();
    assert_eq!(message.to_er7(), "MSH|^~\\&\rREDACTED3|");
    assert!(redactor.redact(&mut message).unwrap().is_empty());

    for (rule_text, wire, kept_id) in [
        (
            "reject replace CUSTOMSEG",
            "MSH|^~\\&\rZLOCAL|first\rCUSTOMSEG|second",
            "CUSTOMSEG",
        ),
        (
            "reject replace REDACTED",
            "MSH|^~\\&\rZLOCAL|first\rREDACTED|second",
            "REDACTED",
        ),
    ] {
        let redactor = Redactor::new(Policy::parse(rule_text).unwrap());
        let mut message = parse(wire);
        redactor.redact(&mut message).unwrap();
        assert_ne!(message.segments[1].name, kept_id);
        assert_eq!(message.segments[2].name, kept_id);
        assert!(redactor.redact(&mut message).unwrap().is_empty());
    }

    let redactor = Redactor::new(Policy::parse("reject clear").unwrap());
    let mut message = parse("MSH|^~\\&\rLOCAL1|a\rLOCAL2|b");
    redactor.redact(&mut message).unwrap();
    assert_eq!(message.segments[1].name, "REDACTED");
    assert_eq!(message.segments[2].name, "REDACTED");
    assert!(redactor.redact(&mut message).unwrap().is_empty());

    let sweep_policy = Policy::accept_all().with("PID-1", Action::Clear).unwrap();
    let redactor = Redactor::new(sweep_policy);
    let mut message = parse("MSH|^~\\&\rPID|SAMPLE\rREDACTED|keep\rZ_SAMPLE|x");
    redactor.redact(&mut message).unwrap();
    assert_eq!(message.segments[2].name, "REDACTED");
    assert_eq!(message.segments[3].name, "REDACTED2");
    assert_eq!(
        message.query("REDACTED[1]-1").unwrap().as_deref(),
        Some("keep")
    );
}

/// D1: a null action cannot move an existing null label to occurrence two.
#[test]
fn a_null_action_preserves_an_existing_null_label() {
    let redactor = Redactor::new(Policy::parse("reject null").unwrap());
    let mut message = parse("MSH|^~\\&\rLOCAL|first\r\"\"|second");
    redactor.redact(&mut message).unwrap();
    assert_eq!(message.to_er7(), "MSH|^~\\&\rREDACTED|\"\"\r\"\"|\"\"");
    assert!(redactor.redact(&mut message).unwrap().is_empty());
}

/// D1, D24: only the callback itself knows which original IDs survive.
#[test]
fn a_placeholder_skips_names_kept_by_a_custom_action() {
    use std::sync::{Arc, Mutex};
    let calls = Arc::new(Mutex::new(Vec::new()));
    let log = Arc::clone(&calls);
    let action = Action::custom(move |value, _| {
        log.lock().unwrap().push(value.to_string());
        Some(if value == "LOCAL" { "" } else { value }.to_string())
    });
    let policy = Policy::accept_all().posture(er7_redact::Posture::Reject(action));
    let mut message = parse("MSH|^~\\&\rLOCAL|first\rREDACTED|second");
    let report = Redactor::new(policy).redact(&mut message).unwrap();
    assert_eq!(message.segments[1].name, "REDACTED2");
    assert_eq!(
        message.query("REDACTED[1]-1").unwrap().as_deref(),
        Some("second")
    );
    assert_eq!(report.len(), 1);
    assert_eq!(
        *calls.lock().unwrap(),
        ["LOCAL", "first", "REDACTED", "second"]
    );
}

/// D1, D23: a sweep hit can keep a label even though the named leaf changed.
#[test]
fn a_placeholder_skips_names_kept_by_the_sweep() {
    let policy = Policy::parse("PID-1 clear\nPID-2 replace REDACTED").unwrap();
    let mut message = parse("MSH|^~\\&\rPID|SAMPLE|redacted\rZ_SAMPLE|one\rREDACTED|two");
    Redactor::new(policy).redact(&mut message).unwrap();
    assert_eq!(message.segments[2].name, "REDACTED2");
    assert_eq!(
        message.query("REDACTED[1]-1").unwrap().as_deref(),
        Some("two")
    );
}

/// D1: clearing the last visible value in a whitespace-named segment with a
/// whitespace field separator keeps the segment from vanishing on reparse.
#[test]
fn clearing_the_last_visible_value_preserves_a_whitespace_delimited_segment() {
    for (policy, wire) in [
        (
            Policy::accept_all().with("PID-1", Action::Clear).unwrap(),
            "MSH ^~\\& A\rPID SAMPLE\r\t SAMPLE",
        ),
        (
            Policy::parse("PID-1 clear\nreject clear").unwrap(),
            "MSH ^~\\& A\rPID SAMPLE\r SAMPLE",
        ),
    ] {
        let redactor = Redactor::new(policy);
        let mut message = parse(wire);
        let before = field_counts(&message);
        let report = redactor.redact(&mut message).unwrap();
        let output = message.to_er7();
        assert!(!output.contains("SAMPLE"), "{output:?}");
        let reparsed = parse(&output);
        assert_eq!(reparsed.segments.len(), 3, "{output:?}");
        assert_eq!(field_counts(&reparsed), before, "{output:?}");
        assert!(message.validate().is_ok());
        assert!(
            report
                .changes
                .iter()
                .any(|c| c.path.field.is_none() && c.action == Action::redacted()),
            "{report}"
        );
        assert!(redactor.redact(&mut message).unwrap().is_empty());
    }
}

/// Spec §10.4: CR-terminated stdout flushes before returning success.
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
            "trap '' XFSZ; ulimit -f 0; exec \"$1\" \"$2\" >\"$3\"",
            "sh",
            env!("CARGO_BIN_EXE_er7-redact"),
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

/// D1: a BOM-prefixed segment replacement would be stripped on reparse or turn
/// into a header boundary in batch splitting, so it uses a safe placeholder.
#[test]
fn a_bom_prefixed_segment_replacement_uses_a_placeholder() {
    for replacement in ["\u{feff}MSH", "\u{feff}LOCAL"] {
        let policy = Policy::accept_all().posture(er7_redact::Posture::Reject(Action::Replace(
            replacement.to_string(),
        )));
        let mut message = parse("MSH|^~\\&|A\rLOCAL|val");
        let report = Redactor::new(policy).redact(&mut message).unwrap();
        assert_eq!(message.segments[1].name, "REDACTED");
        assert_eq!(report.len(), 3);
        let reparsed = parse(&message.to_er7());
        assert_eq!(reparsed.segments[1].name, "REDACTED");
        let custom_policy = Policy::accept_all().posture(er7_redact::Posture::Reject(
            Action::custom(move |_, _| Some(replacement.to_string())),
        ));
        let mut msg2 = parse("MSH|^~\\&|A\rOTHER|x");
        Redactor::new(custom_policy).redact(&mut msg2).unwrap();
        assert_eq!(msg2.segments[1].name, "REDACTED");
    }
}

/// D10, D23: segment-name redaction under a rejecting posture or known-value
/// sweep decodes escapes before running the action or matching, and compares
/// against the decoded text so a second pass is a no-op.
#[test]
fn segment_name_redaction_decodes_escapes_and_stays_idempotent() {
    // 1. Escaped replacement text (A^B -> A\S\B) must be idempotent on pass 2.
    let policy = Policy::accept_all().posture(er7_redact::Posture::Reject(Action::Replace(
        "A^B".to_string(),
    )));
    let redactor = Redactor::new(policy);
    let mut message = parse("MSH|^~\\&|A\rLOCAL|x");
    let first = redactor.redact(&mut message).unwrap();
    assert_eq!(message.segments[1].name, "A\\S\\B");
    assert_eq!(first.len(), 3);
    let second = redactor.redact(&mut message).unwrap();
    assert!(
        second.is_empty(),
        "second pass must be idempotent: {second}"
    );

    // 2. Rejecting posture passes decoded segment name to Mask/Custom.
    let mask_policy = Policy::accept_all().posture(er7_redact::Posture::Reject(Action::Mask('*')));
    let mut masked = parse("MSH|^~\\&|A\rZ\\S\\1|v");
    Redactor::new(mask_policy).redact(&mut masked).unwrap();
    assert_eq!(masked.segments[1].name, "***");

    // 3. Known-value sweep decodes escapes in non-standard segment names and is idempotent.
    let sweep_policy = Policy::parse("PID-5 replace REMOVED").unwrap();
    let sweep_redactor = Redactor::new(sweep_policy);
    let mut swept = parse("MSH|^~\\&|A\rPID|1||9||EVE\\S\\ONE\rEVE\\S\\ONE|note");
    let sweep_first = sweep_redactor.redact(&mut swept).unwrap();
    assert_eq!(swept.segments[2].name, "REMOVED");
    assert_eq!(sweep_first.len(), 2);
    let sweep_second = sweep_redactor.redact(&mut swept).unwrap();
    assert!(
        sweep_second.is_empty(),
        "second sweep pass must be idempotent: {sweep_second}"
    );
}

/// D10, spec §4.4: where an action cannot name a segment, the placeholder is
/// one the action leaves alone, so a second pass changes nothing.
#[test]
fn a_placeholder_segment_name_survives_a_second_pass() {
    let mask = Action::Mask;
    for (action, name, expected) in [
        (mask('X'), "abc", "XXXXXXXX"),
        (Action::First(4), "MSH-X", "REDA"),
        (Action::Last(4), "x-PID", "-PID"),
        (Action::Last(3), "x-PID", "RE"),
        (Action::First(3), "PIDS", "RE"),
        (Action::First(1), "\u{feff}abc", "R"),
        (Action::First(0), "abcd", "REDACTED"),
        (mask(' '), "abcd", "REDACTED"),
        (Action::Clear, "abcd", "REDACTED"),
        (Action::Replace("PID".into()), "abcd", "REDACTED"),
    ] {
        let policy = Policy::accept_all().posture(er7_redact::Posture::Reject(action.clone()));
        let redactor = Redactor::new(policy);
        let mut message = parse(&format!("MSH|^~\\&|A\r{name}|test"));
        let report = redactor.redact(&mut message).unwrap();
        assert_eq!(message.segments[1].name, expected, "{action:?} {name:?}");
        assert!(!report.is_empty());

        let first = message.clone();
        let report = redactor.redact(&mut message).unwrap();
        assert!(report.is_empty(), "{action:?} {name:?}: {report}");
        assert_eq!(message, first, "{action:?} {name:?}");
    }

    // The placeholder is free of the names that stay, and of a rule's.
    for (action, text, expected) in [
        (
            mask('X'),
            "XXXXXXXX|a\rabc|b\rdef|c",
            ["XXXXXXXX", "XXXXXXXXX", "XXXXXXXXX"],
        ),
        (
            Action::First(4),
            "REDA|a\rMSH-X|b\rBHS.x|c",
            ["REDA", "RE", "RE"],
        ),
    ] {
        let policy = Policy::accept_all().posture(er7_redact::Posture::Reject(action));
        let redactor = Redactor::new(policy);
        let mut message = parse(&format!("MSH|^~\\&|A\r{text}"));
        redactor.redact(&mut message).unwrap();
        let names: Vec<&str> = message.segments[1..]
            .iter()
            .map(|s| s.name.as_str())
            .collect();
        assert_eq!(names, expected);
        let first = message.clone();
        assert!(redactor.redact(&mut message).unwrap().is_empty());
        assert_eq!(message, first);
    }
}

/// Spec §4.4: the sweep can apply several actions to segment names, and each
/// gets the placeholder that its own action keeps.
#[test]
fn each_action_gets_its_own_placeholder_segment_name() {
    let policy = Policy::parse("PID-3 mask X\nPID-5 replace OBX").unwrap();
    let redactor = Redactor::new(policy);
    let mut message = parse("MSH|^~\\&|A\rPID|1||abc||SMITHSON\rabc|1\rSMITHSON|2\rabc|3");
    let report = redactor.redact(&mut message).unwrap();
    let names: Vec<&str> = message.segments.iter().map(|s| s.name.as_str()).collect();
    assert_eq!(names, ["MSH", "PID", "XXXXXXXX", "REDACTED", "XXXXXXXX"]);
    assert_eq!(report.len(), 5);
    let first = message.clone();
    redactor.redact(&mut message).unwrap();
    assert_eq!(message, first);
}

/// Spec §8.6: the shareable forms are the ordinary ones with D26 applied, and
/// no path holds a copy of a sender's long segment name.
#[test]
fn shareable_reports_match_and_never_copy_a_long_segment_name() {
    let long = "z".repeat(5000);
    let long = format!(
        "MSH|^~\\&|A\rPID|1||9||SMITHSON\r{long}{}\r{long}|x",
        "|x".repeat(300)
    );
    let odd = "MSH|^~\\&|A\rPID|1||9||SMITHSON\rabc|test\rSMITHSON x|note\rabc|SMITHSON";
    let blank = "MSH ^~\\& LAB\r A\rPID 1";
    for text in [ADT, ORU, odd, blank, &long] {
        for policy in [
            Policy::patient_identifiers(),
            Policy::reject_all(),
            Policy::parse("reject mask X").unwrap(),
            Policy::parse("reject clear").unwrap(),
            Policy::parse("PID-5 null").unwrap(),
        ] {
            let redactor = Redactor::new(policy);
            let original = parse(text);
            let mut one = original.clone();
            let mut two = original.clone();
            let as_sent = redactor.redact(&mut one).unwrap();
            let shareable = redactor.redact_with_shareable_report(&mut two).unwrap();
            assert_eq!(one, two);

            let paths = |changes: &[er7_redact::Change]| -> Vec<er7::Path> {
                changes.iter().map(|c| c.path.clone()).collect()
            };
            let gaps = redactor.uncovered(&original);
            let shareable_gaps = redactor.shareable_uncovered(&original);
            for (as_sent, shareable) in [
                (paths(&as_sent.changes), paths(&shareable.changes)),
                (gaps, shareable_gaps),
            ] {
                let expected: Vec<String> =
                    er7_redact::shareable_paths(&as_sent, &original).collect();
                let actual: Vec<String> = shareable.iter().map(ToString::to_string).collect();
                assert_eq!(actual, expected);
                assert!(shareable.iter().all(|path| path.segment.len() < 30));
            }
            let actions = |changes: &[er7_redact::Change]| -> Vec<Action> {
                changes.iter().map(|c| c.action.clone()).collect()
            };
            assert_eq!(actions(&as_sent.changes), actions(&shareable.changes));
        }
    }
}

/// An error after editing PID-3 must leave the caller's original message intact.
#[test]
fn every_report_mode_rolls_back_a_late_failure() {
    let redactor = Redactor::new(
        Policy::accept_all()
            .with("PID-3", Action::Clear)
            .unwrap()
            .with("PID-5", Action::custom(|_, _| None))
            .unwrap(),
    );
    let original = parse(ADT);
    let mut message = original.clone();
    assert!(redactor.redact(&mut message).is_err());
    assert_eq!(message, original);
    assert!(redactor.redact_with_shareable_report(&mut message).is_err());
    assert_eq!(message, original);
    assert!(redactor.redact_without_report(&mut message).is_err());
    assert_eq!(message, original);
}

/// Spec §8.6: leaving out the report changes nothing else.
#[test]
fn redacting_without_a_report_writes_the_same_message() {
    let odd = "MSH|^~\\&|A\rPID|1||9||SMITHSON\rabc|test\rSMITHSON x|note\rMSH-X|SMITHSON";
    let blank = "MSH ^~\\& LAB\r A\rPID 1";
    for text in [ADT, ORU, odd, blank] {
        for policy in [
            Policy::patient_identifiers(),
            Policy::reject_all(),
            Policy::parse("reject mask X").unwrap(),
            Policy::parse("reject clear").unwrap(),
            Policy::parse("PID-5 null").unwrap(),
        ] {
            let redactor = Redactor::new(policy);
            let mut with = parse(text);
            let mut without = with.clone();
            redactor.redact(&mut with).unwrap();
            redactor.redact_without_report(&mut without).unwrap();
            assert_eq!(with, without, "{text:?}");
        }
    }
}

/// Spec §8.4: a row records an edit, so a report can have rows for a message
/// that ends as it began. The reverse always holds.
#[test]
fn a_rule_that_undoes_another_leaves_rows_and_no_change() {
    let policy = Policy::parse("ZXX-1 replace B\nZXX-1 replace A").unwrap();
    let mut message = parse("MSH|^~\\&|LAB\rZXX|A");
    let original = message.clone();
    let report = Redactor::new(policy).redact(&mut message).unwrap();
    assert_eq!(report.len(), 2);
    assert_eq!(message, original);
}

/// Pin exact CLI stdout, stderr, and exit codes across redact, --report,
/// --uncovered, --show-policy, and error paths.
#[test]
fn cli_snapshots_pin_redact_report_uncovered_policy_and_errors() {
    let input = "MSH|^~\\&|LAB|FAC|||20261215||ORU^R01|MSG00042|P|2.5\rPID|1||444333222||EVERYWOMAN^EVE||19800101\rNTE|1||spoke with EVERYWOMAN\r";

    let (ok, stdout, stderr) = cli(&["-t", "lf"], input);
    assert!(ok, "{stderr}");
    assert_eq!(stderr, "");
    assert_eq!(
        stdout,
        "MSH|^~\\&|LAB|FAC|||20261215||ORU^R01|MSG00042|P|2.5\nPID|1||73f419a72093eda0||REDACTED^REDACTED||1980\nNTE|1||REDACTED\n"
    );

    let (ok, stdout, stderr) = cli(&["--report"], input);
    assert!(ok, "{stderr}");
    assert_eq!(stderr, "");
    assert_eq!(
        stdout,
        "\
PID[1]-3[1].1.1  pseudonym
PID[1]-5[1].1.1  replace REDACTED
PID[1]-5[1].2.1  replace REDACTED
PID[1]-7[1].1.1  year
NTE[1]-3[1].1.1  replace REDACTED
"
    );

    let (ok, stdout, stderr) = cli(&["--uncovered"], input);
    assert!(ok, "{stderr}");
    assert_eq!(stderr, "");
    assert_eq!(
        stdout,
        "\
MSH[1]-3[1].1.1
MSH[1]-4[1].1.1
MSH[1]-7[1].1.1
MSH[1]-9[1].1.1
MSH[1]-9[1].2.1
MSH[1]-10[1].1.1
MSH[1]-11[1].1.1
MSH[1]-12[1].1.1
PID[1]-1[1].1.1
NTE[1]-1[1].1.1
NTE[1]-3[1].1.1
"
    );

    let (ok, stdout, stderr) = cli(&["--show-policy", "--rule", "ZTX-1 mask"], "");
    assert!(ok, "{stderr}");
    assert_eq!(stderr, "");
    assert_eq!(
        stdout,
        "ZTX-1  mask *\n\naccept\nunrecognised  refuse\nknown-values  on\n"
    );

    let refused = cli(&["--rule", "PID-5 replace X"], "NOT_ER7_INPUT");
    assert!(!refused.0);
    assert_eq!(refused.1, "");
    assert_eq!(
        refused.2,
        "er7-redact: error: message 1: message does not start with an MSH, FHS, or BHS header that declares the delimiters\n"
    );

    let bad_rule = std::process::Command::new(env!("CARGO_BIN_EXE_er7-redact"))
        .args(["--rule", "NO_SUCH_RULE"])
        .output()
        .unwrap();
    assert_eq!(bad_rule.status.code(), Some(1));
    assert_eq!(
        String::from_utf8_lossy(&bad_rule.stderr),
        "er7-redact: error: rule \"NO_SUCH_RULE\": expected a path and an action\n"
    );
}

/// Spec §10.1, §10.4: `--max-bytes` rejects invalid arguments, admits inputs up
/// to the byte limit, and rejects oversized stdin or file inputs before
/// touching `-o`.
#[test]
fn cli_max_bytes_bounds_input_and_rejects_invalid_values() {
    for (args, expected) in [
        (vec!["--max-bytes"], "missing value for --max-bytes"),
        (vec!["--max-bytes", "0"], "positive byte count"),
        (vec!["--max-bytes", "abc"], "positive byte count"),
    ] {
        let (ok, stdout, stderr) = cli(&args, "");
        assert!(!ok, "{args:?}");
        assert!(stdout.is_empty(), "{args:?}: {stdout:?}");
        assert!(stderr.contains(expected), "{args:?}: {stderr:?}");
    }

    let message = "MSH|^~\\&|LAB\rPID|1||9||EVERYWOMAN^EVE";
    let exact = message.len().to_string();
    let (ok, stdout, stderr) = cli(&["--max-bytes", &exact], message);
    assert!(ok, "{stderr}");
    assert!(!stdout.contains("EVERYWOMAN"), "{stdout:?}");

    let one_under = (message.len() - 1).to_string();
    let (ok, stdout, stderr) = cli(&["--max-bytes", &one_under], message);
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

    let (ok, _, stderr) = cli(&["--max-bytes", &exact, "-o", &out_str, &in_str], "");
    assert!(ok, "{stderr}");
    assert!(
        !std::fs::read_to_string(&output)
            .unwrap()
            .contains("EVERYWOMAN")
    );
}

#[test]
fn a_birth_date_never_keeps_its_month_and_day() {
    // T16, spec §3.9: the built-in policy keeps a year only from a value
    // written year-first. Anything else is cleared, not sliced.
    for (sent, kept) in [
        ("19610615", "1961"),
        ("196106", "1961"),
        ("1961", "1961"),
        ("19610615103000-0500", "1961"),
        ("1961-06-15", "1961"),
        ("1961/6/15", "1961"),
        // Month first, day first, and punctuated dates.
        ("06151961", ""),
        ("12061961", ""),
        ("15/06/1961", ""),
        ("06/15/1961", ""),
        ("15.06.1961", ""),
        // Day first, where the first four digits look like a year.
        ("19061961", ""),
        ("20121961", ""),
        ("191261", ""),
        ("2006/1961", ""),
        // Not a date at all.
        ("15 JUNE 1961", ""),
        ("١٩٦١", ""),
        // Shorter than a year, and a century followed by no digits.
        ("61", ""),
        ("19XX0615", ""),
    ] {
        let mut message = parse(&format!("MSH|^~\\&|A\rPID|1||||||{sent}"));
        Redactor::default().redact(&mut message).unwrap();
        assert_eq!(
            message.query("PID-7").unwrap().as_deref().unwrap_or(""),
            kept,
            "{sent}"
        );
    }
}
