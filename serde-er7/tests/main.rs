//! Black-box tests through the public API only, exercising the same kind of
//! ER7 fixtures the sibling `er7` crate tests itself against — including
//! its own `samples/` files, read straight from the sibling checkout, so a
//! round trip through this crate is checked against real messages, not
//! just literals written for this crate.

mod spec_links;

use serde_er7::{
    Component, Field, Message, Repetition, Segment, Separators, Strict, Subcomponent, Terminator,
};

// The sample files end with a trailing segment terminator, which `er7`
// itself normalizes away at parse time (there is no trailing terminator by
// default — see `er7::RenderOptions`). Trim it here so the text we compare
// against is already the canonical form a plain `er7::parse(..).to_er7()`
// would produce, and the round-trip assertions below test this crate's
// JSON round trip specifically, not `er7`'s own normalization.
fn sample(text: &str) -> &str {
    text.trim_end_matches(['\r', '\n'])
}

#[test]
fn message_display_writes_incrementally_and_propagates_errors() {
    use std::fmt::{self, Write};

    struct LimitedWriter {
        output: String,
        limit: usize,
    }

    impl Write for LimitedWriter {
        fn write_str(&mut self, text: &str) -> fmt::Result {
            if self.output.len() + text.len() > self.limit {
                return Err(fmt::Error);
            }
            self.output.push_str(text);
            Ok(())
        }
    }

    let header = "MSH#*!?@#LAB";
    let wire = format!("{header}\rZXX#A!!B#名*?F?@C");
    let message = Message::parse(&wire).unwrap();
    for display in [&message as &dyn fmt::Display, &message.0] {
        assert_eq!(display.to_string(), wire);
        let mut sink = LimitedWriter {
            output: String::new(),
            limit: header.len(),
        };
        assert!(write!(sink, "{display}").is_err());
        assert_eq!(sink.output, header);
    }
}

const ORU: &str = include_str!("../../er7-core/samples/oru_r01.er7");
const ADT: &str = include_str!("../../er7-core/samples/adt_a08.er7");
const BATCH: &str = include_str!("../../er7-core/samples/batch.er7");
const MULTILINGUAL: &str = include_str!("../../er7-core/samples/multilingual.er7");

fn round_trips_through_json(text: &str) {
    let text = sample(text);
    let message = Message::parse(text).expect("sample parses");
    let json = serde_json::to_string(&message).expect("serializes");
    let back: Message = serde_json::from_str(&json).expect("deserializes");
    assert_eq!(
        back.to_er7(),
        text,
        "ER7 text changed after a JSON round trip"
    );
    assert_eq!(
        back, message,
        "wrapper equality changed after a JSON round trip"
    );
}

#[test]
fn round_trips_every_sample_from_the_er7_crate() {
    for sample in [ORU, ADT, BATCH, MULTILINGUAL] {
        round_trips_through_json(sample);
    }
}

#[test]
fn map_and_positional_codecs_compose_in_one_round_trip() {
    // S10 with S14: the named form (JSON objects) and the positional form
    // (postcard sequences) are two encodings of one value. Chain them,
    // JSON -> value -> postcard -> value -> JSON, and require the same ER7
    // bytes and the same JSON text at the end.
    for text in [
        sample(ORU),
        sample(ADT),
        sample(BATCH),
        sample(MULTILINGUAL),
    ] {
        let message = Message::parse(text).unwrap();
        let json = serde_json::to_string(&message).unwrap();
        let from_json: Message = serde_json::from_str(&json).unwrap();
        let bytes = postcard::to_stdvec(&from_json).unwrap();
        let from_postcard: Strict<Message> = postcard::from_bytes(&bytes).unwrap();
        assert_eq!(from_postcard.to_er7(), text);
        assert_eq!(serde_json::to_string(&*from_postcard).unwrap(), json);
    }
}

#[test]
fn round_trips_through_postcard() {
    // S14: postcard writes every struct as a positional sequence, which JSON
    // never does. Each sample, plus a declared truncation character and an
    // explicit null, must come back as the same ER7 bytes, read plainly or
    // strictly.
    let truncation = "MSH|^~\\&#|LAB\rZXX|A#B";
    let null = "MSH|^~\\&|LAB\rPID|1||\"\"||X";
    for text in [
        sample(ORU),
        sample(ADT),
        sample(BATCH),
        sample(MULTILINGUAL),
        truncation,
        null,
    ] {
        let message = Message::parse(text).expect("parses");
        let bytes = postcard::to_stdvec(&message).expect("serializes");
        let back: Message = postcard::from_bytes(&bytes).expect("deserializes");
        assert_eq!(back.to_er7(), text);
        let strict: Strict<Message> = postcard::from_bytes(&bytes).expect("deserializes strictly");
        assert_eq!(strict.to_er7(), text);
    }
    let message = Message::parse(null).unwrap();
    let back: Message = postcard::from_bytes(&postcard::to_stdvec(&message).unwrap()).unwrap();
    assert!(back.segment("PID").unwrap().field(3).unwrap().is_null());
    let message = Message::parse(truncation).unwrap();
    let back: Message = postcard::from_bytes(&postcard::to_stdvec(&message).unwrap()).unwrap();
    assert_eq!(back.separators.truncation, Some('#'));
}

#[test]
fn strict_reads_positional_sequences_too() {
    // S14 with S13: positional input is read through the same seeds, so a
    // strict message still rejects an unknown key in a nested object.
    let separators = r#"{"field":"|","component":"^","repetition":"~","escape":"\\","subcomponent":"&","truncation":null}"#;
    let positional = format!(r#"[{separators},[["MSH",[[[["|"]]],[[["^~\\&"]]]]]]]"#);
    let message: Strict<Message> = serde_json::from_str(&positional).expect("positional input");
    assert_eq!(message.to_er7(), "MSH|^~\\&");
    let separators_array = r#"["|","^","~","\\","&",null]"#;
    let all_positional = format!(r#"[{separators_array},[["MSH",[]]]]"#);
    let message: Message = serde_json::from_str(&all_positional).expect("all positional");
    assert_eq!(message.separators.escape, '\\');
    let typo = positional.replace(r#""truncation":null"#, r#""truncation":null,"oops":1"#);
    let error = serde_json::from_str::<Strict<Message>>(&typo).unwrap_err();
    assert!(error.to_string().contains("oops"), "{error}");
    let segment_typo = format!(r#"[{separators},[{{"name":"MSH","fields":[],"oops":1}}]]"#);
    let error = serde_json::from_str::<Strict<Message>>(&segment_typo).unwrap_err();
    assert!(error.to_string().contains("oops"), "{error}");
    // The plain type still ignores it.
    let plain: Message = serde_json::from_str(&typo).expect("tolerant");
    assert_eq!(plain.separators.field, '|');
}

#[test]
fn short_sequences_are_invalid_length_errors() {
    // S14: positional input has no way to omit a field, so every one is
    // required, `truncation` included.
    for (error, expected) in [
        (
            serde_json::from_str::<Message>("[]").unwrap_err(),
            "a Message sequence of 2 elements",
        ),
        (
            serde_json::from_str::<Message>(r#"[["|","^","~","\\","&",null]]"#).unwrap_err(),
            "a Message sequence of 2 elements",
        ),
        (
            serde_json::from_str::<Segment>("[]").unwrap_err(),
            "a segment sequence of 2 elements",
        ),
        (
            serde_json::from_str::<Segment>(r#"["PID"]"#).unwrap_err(),
            "a segment sequence of 2 elements",
        ),
        (
            serde_json::from_str::<Separators>(r#"["|","^","~","\\","&"]"#).unwrap_err(),
            "a Separators sequence of 6 elements",
        ),
        (
            serde_json::from_str::<Segment>(r#"["PID",[],1]"#).unwrap_err(),
            "a segment sequence of 2 elements",
        ),
    ] {
        let text = error.to_string();
        assert!(text.contains("invalid length"), "{text}");
        assert!(text.contains(expected), "{text}");
        assert!(!text.contains("object"), "{text}");
    }
    // One element too many is reported as the length it reached.
    let separators = r#"["|","^","~","\\","&",null"#;
    for (error, length) in [
        (
            serde_json::from_str::<Segment>(r#"["PID",[],1]"#).unwrap_err(),
            3,
        ),
        (
            serde_json::from_str::<Message>(&format!("[{separators}],[],1]")).unwrap_err(),
            3,
        ),
        (
            serde_json::from_str::<Separators>(&format!("{separators},1]")).unwrap_err(),
            7,
        ),
    ] {
        let expected = format!("invalid length {length},");
        assert!(error.to_string().contains(&expected), "{error}");
    }
    for count in 0..5 {
        let values = ["\"|\"", "\"^\"", "\"~\"", "\"\\\\\"", "\"&\""][..count].join(",");
        let error = serde_json::from_str::<Separators>(&format!("[{values}]")).unwrap_err();
        assert!(error.to_string().contains("invalid length"), "{error}");
    }
}

#[test]
fn round_trips_pretty_printed_json_too() {
    // Pretty-printing changes only whitespace between JSON tokens, never
    // the values, so this must round-trip exactly like compact JSON.
    let message = Message::parse(sample(ORU)).unwrap();
    let json = serde_json::to_string_pretty(&message).unwrap();
    let back: Message = serde_json::from_str(&json).unwrap();
    assert_eq!(back.to_er7(), sample(ORU));
}

#[test]
fn keeps_absent_empty_and_null_distinct_through_json() {
    // R10/R11 in the `er7` spec: the explicit `""` means "clear this
    // value", never conflated with "not sent" or "sent blank". This has to
    // survive a JSON round trip exactly as it survives an ER7 one.
    let text = "MSH|^~\\&|LAB\rPID|1||\"\"|X";
    let message = Message::parse(text).unwrap();
    let pid = message.segment("PID").unwrap();
    assert!(pid.field(2).unwrap().is_empty()); // sent as `||`
    assert!(pid.field(3).unwrap().is_null()); // sent as `""`
    assert!(pid.field(9).is_none()); // never sent

    let json = serde_json::to_string(&message).unwrap();
    let back: Message = serde_json::from_str(&json).unwrap();
    let pid = back.segment("PID").unwrap();
    assert!(pid.field(2).unwrap().is_empty());
    assert!(!pid.field(2).unwrap().is_null());
    assert!(pid.field(3).unwrap().is_null());
    assert!(!pid.field(3).unwrap().is_empty());
    assert!(pid.field(9).is_none());
}

#[test]
fn keeps_escape_sequences_raw_through_json() {
    // Subcomponents serialize `raw`, not `value`-decoded, so a JSON round
    // trip must not resolve `\T\` into `&` along the way.
    let text = r"MSH|^~\&|LAB|Smith \T\ Jones^X";
    let message = Message::parse(text).unwrap();
    let json = serde_json::to_string(&message).unwrap();
    assert!(json.contains(r"Smith \\T\\ Jones"), "raw text: {json}");
    let back: Message = serde_json::from_str(&json).unwrap();
    assert_eq!(back.to_er7(), text);
}

#[test]
fn round_trips_unusual_delimiters() {
    let text = "MSH#*!?@#LAB#*A*B#C!D";
    let message = Message::parse(text).unwrap();
    assert_eq!(message.separators.field, '#');
    let json = serde_json::to_string(&message).unwrap();
    let back: Message = serde_json::from_str(&json).unwrap();
    assert_eq!(back.to_er7(), text);
}

#[test]
fn round_trips_the_truncation_character() {
    let text = r"MSH|^~\&#|LAB";
    let message = Message::parse(text).unwrap();
    assert_eq!(message.separators.truncation, Some('#'));
    let json = serde_json::to_string(&message).unwrap();
    let back: Message = serde_json::from_str(&json).unwrap();
    assert_eq!(back.separators.truncation, Some('#'));
    assert_eq!(back.to_er7(), text);
}

#[test]
fn preserves_repeated_fields_and_ragged_segments() {
    // Nothing below the header may fail, and that carries through JSON:
    // unknown segments and stray positions are data, both before and after
    // the round trip.
    let text = "MSH|^~\\&|LAB\rZZZ|1|LOCAL^EXTENSION\rOBX|1||A~~B";
    let message = Message::parse(text).unwrap();
    let json = serde_json::to_string(&message).unwrap();
    let back: Message = serde_json::from_str(&json).unwrap();
    assert_eq!(back.to_er7(), text);
    assert_eq!(
        back.query("OBX-3").unwrap().as_deref(),
        Some("A~~B"),
        "the repetition separator is preserved because the query stops above it"
    );
    assert_eq!(back.query("ZZZ-2.2").unwrap().as_deref(), Some("EXTENSION"));
}

#[test]
fn error_messages_still_name_the_missing_field() {
    let err = serde_json::from_str::<Message>(r#"{"segments":[]}"#).unwrap_err();
    assert!(err.to_string().contains("separators"), "{err}");
}

#[test]
fn wrong_json_kinds_report_each_expected_shape() {
    let cases = [
        serde_json::from_str::<Component>("{}").unwrap_err(),
        serde_json::from_str::<Field>("{}").unwrap_err(),
        serde_json::from_str::<Repetition>("{}").unwrap_err(),
    ];
    for error in cases {
        assert!(error.to_string().contains("array"), "{error}");
    }

    let error = serde_json::from_str::<Subcomponent>("[]").unwrap_err();
    assert!(error.to_string().contains("string"), "{error}");
    let error = serde_json::from_str::<Terminator>("[]").unwrap_err();
    assert!(error.to_string().contains("CrLf"), "{error}");

    let error = serde_json::from_str::<Message>("1").unwrap_err();
    assert!(error.to_string().contains("a Message object"), "{error}");
    let error = serde_json::from_str::<Segment>("1").unwrap_err();
    assert!(error.to_string().contains("a segment object"), "{error}");
    let error = serde_json::from_str::<Separators>("1").unwrap_err();
    assert!(error.to_string().contains("a Separators object"), "{error}");

    let error = serde_json::from_str::<Message>("[]").unwrap_err();
    assert!(error.to_string().contains("separators"), "{error}");
    let error = serde_json::from_str::<Segment>("[]").unwrap_err();
    assert!(error.to_string().contains("name"), "{error}");
    let error = serde_json::from_str::<Separators>("[]").unwrap_err();
    assert!(error.to_string().contains("truncation"), "{error}");
}

#[test]
fn every_wrapper_converts_and_mutates_through() {
    // S11 is a promise about every wrapper, not two representative types.
    // Exercise the public conversion and DerefMut surface from outside the
    // crate so an omitted or incorrectly wired implementation is visible.
    let inner_message = er7::parse("MSH|^~\\&|LAB").unwrap();
    let mut message: Message = inner_message.into();
    message.segments.push(er7::Segment {
        name: "ZZZ".into(),
        fields: Vec::new(),
    });
    let inner_message: er7::Message = message.into();
    assert_eq!(inner_message.segments.last().unwrap().name, "ZZZ");

    let mut segment: Segment = inner_message.segments[0].clone().into();
    segment.name = "HDR".into();
    let inner_segment: er7::Segment = segment.into();
    assert_eq!(inner_segment.name, "HDR");

    let mut field: Field = er7::Field::default().into();
    field.repetitions.push(er7::Repetition::default());
    let inner_field: er7::Field = field.into();
    assert_eq!(inner_field.repetitions.len(), 1);

    let mut repetition: Repetition = er7::Repetition::default().into();
    repetition.components.push(er7::Component::default());
    let inner_repetition: er7::Repetition = repetition.into();
    assert_eq!(inner_repetition.components.len(), 1);

    let mut component: Component = er7::Component::default().into();
    component
        .subcomponents
        .push(er7::Subcomponent::new("VALUE"));
    let inner_component: er7::Component = component.into();
    assert_eq!(inner_component.subcomponents[0].raw, "VALUE");

    let mut subcomponent: Subcomponent = er7::Subcomponent::new("A").into();
    subcomponent.raw.push('B');
    let inner_subcomponent: er7::Subcomponent = subcomponent.into();
    assert_eq!(inner_subcomponent.raw, "AB");

    // Non-default values throughout: a `From` that returned
    // `Default::default()` would otherwise pass (found by cargo-mutants,
    // 2026-11-26).
    let custom = er7::Separators {
        field: '#',
        component: '*',
        repetition: '!',
        escape: '?',
        subcomponent: '@',
        truncation: Some('%'),
    };
    let mut separators: Separators = custom.into();
    assert_eq!(*separators, custom);
    separators.field = '#';
    let inner_separators: er7::Separators = separators.into();
    assert_eq!(inner_separators.field, '#');

    let mut terminator: Terminator = er7::Terminator::Lf.into();
    assert_eq!(*terminator, er7::Terminator::Lf);
    *terminator = er7::Terminator::CrLf;
    let inner_terminator: er7::Terminator = terminator.into();
    assert_eq!(inner_terminator, er7::Terminator::CrLf);

    let mut strict_message: Strict<Message> = Message::parse("MSH|^~\\&|LAB").unwrap().into();
    strict_message.segments.clear();
    let plain_message: Message = strict_message.into();
    assert_eq!(plain_message.segments, [] as [er7::Segment; 0]);

    let mut strict_segment: Strict<Segment> = Segment(inner_segment).into();
    strict_segment.name = "STRICT".into();
    let plain_segment: Segment = strict_segment.into();
    assert_eq!(plain_segment.name, "STRICT");

    let mut strict_separators: Strict<Separators> = Separators::default().into();
    strict_separators.escape = '!';
    let plain_separators: Separators = strict_separators.into();
    assert_eq!(plain_separators.escape, '!');
}

#[test]
fn every_wrapper_dereferences_immutably() {
    // Exercise `Deref::deref` itself, independently of the mutable coercions
    // above. This catches a wrapper accidentally exposing the wrong inner
    // type even when its `DerefMut` implementation remains correct.
    let message = Message::parse("MSH|^~\\&|LAB").unwrap();
    let segment: Segment = message.segments[0].clone().into();
    let field: Field = segment.fields[0].clone().into();
    let repetition: Repetition = field.repetitions[0].clone().into();
    let component: Component = repetition.components[0].clone().into();
    let subcomponent: Subcomponent = component.subcomponents[0].clone().into();
    let separators = Separators(message.separators);
    let terminator = Terminator(er7::Terminator::CrLf);

    let _: &er7::Message = &message;
    let _: &er7::Segment = &segment;
    let _: &er7::Field = &field;
    let _: &er7::Repetition = &repetition;
    let _: &er7::Component = &component;
    let _: &er7::Subcomponent = &subcomponent;
    let _: &er7::Separators = &separators;
    let _: &er7::Terminator = &terminator;
    assert_eq!(message.to_string(), "MSH|^~\\&|LAB");
    // And each one reaches the value it wraps, not merely a value of the
    // right type.
    assert_eq!(&*segment, &message.segments[0]);
    assert_eq!(field.repetitions.len(), 1);
    assert_eq!(*separators, message.separators);
    assert_eq!(*terminator, er7::Terminator::CrLf);
}

/// The `[dependencies]` and `[dev-dependencies]` tables of this crate's
/// own manifest, as raw lines.
fn manifest_dependencies(table: &str) -> Vec<String> {
    let manifest = include_str!("../Cargo.toml");
    let mut inside = false;
    let mut lines = Vec::new();
    for line in manifest.lines() {
        let line = line.trim();
        if line.starts_with('[') {
            inside = line == table;
            continue;
        }
        if !inside || line.is_empty() || line.starts_with('#') {
            continue;
        }
        lines.push(line.to_string());
    }
    lines
}

#[test]
fn the_crate_has_exactly_two_runtime_dependencies() {
    // S1: `serde` is the trait vocabulary this crate implements against and
    // `er7` is the tree it wraps. Both are the point of the crate; a third
    // would be an audit surface for every downstream healthcare project
    // (spec §3.1).
    assert_eq!(
        manifest_dependencies("[dependencies]"),
        [
            r#"serde = "1""#,
            r#"er7 = { package = "er7-core", path = "../er7-core", version = "0.1" }"#
        ]
    );
    // The specification quotes the table, and must follow it.
    let spec = include_str!("../spec/03-dependencies-and-format-agnosticism/index.md");
    let quoted = manifest_dependencies("[dependencies]").join("\n");
    assert!(spec.contains(&quoted), "spec §3.1");
}

#[test]
fn no_format_crate_is_a_runtime_dependency() {
    // S2: this crate is format-agnostic. `serde_json` appears in the tests,
    // the doctests, and the examples because JSON is the easiest format to
    // read on a page — never in `[dependencies]` (spec §3.2).
    let runtime = manifest_dependencies("[dependencies]").join(" ");
    for format in ["serde_json", "serde_yaml", "toml", "ciborium", "postcard"] {
        assert!(
            !runtime.contains(format),
            "{format} is a runtime dependency"
        );
    }
    assert!(
        manifest_dependencies("[dev-dependencies]")
            .iter()
            .any(|line| line.starts_with("serde_json")),
        "serde_json belongs in dev-dependencies, where the tests use it"
    );
}

/// Every `| S<n> |` cell at the start of a table row in `text`.
fn rule_ids(text: &str) -> Vec<String> {
    text.lines()
        .filter_map(|line| line.strip_prefix("| S"))
        .filter_map(|rest| rest.split_once(" |"))
        .map(|(number, _)| format!("S{number}"))
        .filter(|id| id[1..].chars().all(|c| c.is_ascii_digit()))
        .collect()
}

#[test]
fn every_rule_has_a_coverage_row() {
    // Spec-driven development only works if the spec is the single source
    // of truth. A rule in the index with no row in the §7.1 coverage table
    // is a rule nobody agreed to test, and a row for a rule that no longer
    // exists is a table nobody re-read.
    let declared = rule_ids(include_str!("../spec/index.md"));
    let covered = rule_ids(include_str!("../spec/07-testing-strategy/index.md"));

    assert_eq!(declared.len(), 14, "the rule index should hold S1–S14");
    let missing: Vec<&String> = declared.iter().filter(|s| !covered.contains(s)).collect();
    assert!(missing.is_empty(), "no row in §7.1 for {missing:?}");
    let orphan: Vec<&String> = covered.iter().filter(|s| !declared.contains(s)).collect();
    assert!(
        orphan.is_empty(),
        "§7.1 covers {orphan:?}, which the rule index does not declare"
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
}

/// `value` as a LEB128 varint, the way postcard writes a sequence length.
fn varint(mut value: u64) -> Vec<u8> {
    let mut bytes = Vec::new();
    while value >= 0x80 {
        bytes.push(value.to_le_bytes()[0] | 0x80);
        value >>= 7;
    }
    bytes.push(value.to_le_bytes()[0]);
    bytes
}

#[test]
fn crafted_binary_length_prefixes_fail_without_panicking_or_oom() {
    // §5.5: a few bytes claiming a huge sequence, with nothing behind them.
    assert_eq!(varint(300), postcard::to_stdvec(&300_u64).unwrap());
    for count in [u64::MAX, 1_000_000_000] {
        let bytes = varint(count);
        assert!(postcard::from_bytes::<Component>(&bytes).is_err());
        assert!(postcard::from_bytes::<Repetition>(&bytes).is_err());
        assert!(postcard::from_bytes::<Field>(&bytes).is_err());
    }
}

/// A sequence that claims `usize::MAX` elements and holds none: a hostile
/// `size_hint`, independent of what any one codec chooses to report.
struct LyingHint;

impl Iterator for LyingHint {
    type Item = u8;

    fn next(&mut self) -> Option<u8> {
        None
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        (usize::MAX, Some(usize::MAX))
    }
}

#[test]
fn a_hostile_size_hint_does_not_drive_preallocation() {
    // §5.5: without the cap, `Vec::with_capacity` panics on this hint.
    use serde::Deserialize;
    use serde::de::value::{Error, SeqDeserializer};

    let input = || SeqDeserializer::<_, Error>::new(LyingHint);
    assert_eq!(
        Component::deserialize(input()).unwrap().subcomponents,
        [] as [er7::Subcomponent; 0]
    );
    assert_eq!(
        Repetition::deserialize(input()).unwrap().components,
        [] as [er7::Component; 0]
    );
    assert_eq!(
        Field::deserialize(input()).unwrap().repetitions,
        [] as [er7::Repetition; 0]
    );
}

#[test]
fn short_and_trailing_positional_binary_input() {
    // S14 with a codec that fixes a struct's length: truncated input is an
    // error at every cut. Bytes after the value are the caller's to check,
    // and `take_from_bytes` hands them back untouched.
    let message = Message::parse("MSH|^~\\&|LAB\rPID|1").unwrap();
    let mut bytes = postcard::to_stdvec(&message).unwrap();
    for cut in 0..bytes.len() {
        assert!(postcard::from_bytes::<Message>(&bytes[..cut]).is_err());
    }
    bytes.push(0xff);
    let (back, rest) = postcard::take_from_bytes::<Message>(&bytes).unwrap();
    assert_eq!(back, message);
    assert_eq!(rest, [0xff]);
}

#[test]
fn invalid_separators_are_rejected_on_deserialize() {
    let duplicate =
        r#"{"field":"|","component":"|","repetition":"~","escape":"\\","subcomponent":"&"}"#;
    assert!(serde_json::from_str::<serde_er7::Separators>(duplicate).is_err());
    assert!(serde_json::from_str::<serde_er7::Strict<serde_er7::Separators>>(duplicate).is_err());

    let line_ending =
        r#"{"field":"\r","component":"^","repetition":"~","escape":"\\","subcomponent":"&"}"#;
    assert!(serde_json::from_str::<serde_er7::Separators>(line_ending).is_err());

    let positional = postcard::to_stdvec(&('|', '|', '~', '\\', '&', Option::<char>::None))
        .expect("serializes tuple");
    assert!(postcard::from_bytes::<serde_er7::Separators>(&positional).is_err());

    // Trailing positional sequence elements are rejected in Message, Segment, and Separators.
    assert!(
        serde_json::from_str::<serde_er7::Separators>(r#"["|","^","~","\\","&",null,"extra"]"#)
            .is_err()
    );
    assert!(serde_json::from_str::<serde_er7::Segment>(r#"["PID",[],"extra"]"#).is_err());
    assert!(
        serde_json::from_str::<serde_er7::Message>(r#"[["|","^","~","\\","&",null],[],"extra"]"#)
            .is_err()
    );
}

#[test]
fn validate_catches_structural_injection_in_deserialized_messages() {
    let injected = r#"{
        "separators": {"field":"|","component":"^","repetition":"~","escape":"\\","subcomponent":"&"},
        "segments": [
            {"name":"MSH","fields":[[[["|"]]],[[["^~\\&"]]]]},
            {"name":"PID","fields":[[[["1\rOBX|1|NM|FAKE||999"]]]]}
        ]
    }"#;
    let message: serde_er7::Message = serde_json::from_str(injected).unwrap();
    assert!(message.validate().is_err());

    let clean = serde_er7::Message::parse("MSH|^~\\&|LAB\rPID|1").unwrap();
    let json = serde_json::to_string(&clean).unwrap();
    let round_tripped: serde_er7::Message = serde_json::from_str(&json).unwrap();
    assert!(round_tripped.validate().is_ok());
}

#[test]
fn serialization_and_deserialization_propagate_writer_and_field_errors() {
    use std::io;

    struct FailAfterBytes(usize);
    impl io::Write for FailAfterBytes {
        fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
            if self.0 == 0 {
                return Err(io::Error::other("write limit reached"));
            }
            let n = buf.len().min(self.0);
            self.0 -= n;
            Ok(n)
        }
        fn flush(&mut self) -> io::Result<()> {
            Ok(())
        }
    }

    // Exercise every Serialize error propagation branch in borrow.rs and separators.rs.
    let message = serde_er7::Message::parse("MSH|^~\\&#|LAB\rPID|A~B^C&D").unwrap();
    let full_len = serde_json::to_string(&message).unwrap().len();
    for limit in 0..full_len {
        let writer = FailAfterBytes(limit);
        assert!(serde_json::to_writer(writer, &message).is_err());
    }

    // Exercise value/element error propagation branches in Message, Segment, and Separators.
    for bad_message in [
        r#"{"separators": 123, "segments": []}"#,
        r#"{"separators": {"field":"|","component":"^","repetition":"~","escape":"\\","subcomponent":"&"}, "segments": 123}"#,
        r#"{"extra": [}"#,
        r#"[["|","^","~","\\","&",null], [], [}]"#,
    ] {
        assert!(serde_json::from_str::<serde_er7::Message>(bad_message).is_err());
        assert!(
            serde_json::from_str::<serde_er7::Strict<serde_er7::Message>>(bad_message).is_err()
        );
    }

    for bad_segment in [
        r#"{"name": 123, "fields": []}"#,
        r#"{"name": "PID", "fields": 123}"#,
        r#"{"extra": [}"#,
        "[123, []]",
        r#"["PID", 123]"#,
        r#"["PID", [], [}]"#,
    ] {
        assert!(serde_json::from_str::<serde_er7::Segment>(bad_segment).is_err());
        assert!(
            serde_json::from_str::<serde_er7::Strict<serde_er7::Segment>>(bad_segment).is_err()
        );
    }
    assert!(postcard::from_bytes::<serde_er7::Segment>(&[1, 0xff]).is_err());
    assert!(postcard::from_bytes::<serde_er7::Segment>(&[0]).is_err());

    for bad_separators in [
        r#"{"field": 123}"#,
        r#"{"truncation": 123}"#,
        r#"{"extra": [}"#,
        "[123]",
        r#"["|","^","~","\\","&",123]"#,
        r#"["|","^","~","\\","&",null,[}]"#,
    ] {
        assert!(serde_json::from_str::<serde_er7::Separators>(bad_separators).is_err());
        assert!(
            serde_json::from_str::<serde_er7::Strict<serde_er7::Separators>>(bad_separators)
                .is_err()
        );
    }
}
