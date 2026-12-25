//! Criterion benchmarks for the operation this crate exists to do:
//! `Redactor::redact` on a parsed message. Closes `er7-redact` spec §15
//! task T4 — "there is no measurement, only the argument that redaction
//! is one pass over a small message." This measures that argument.
//!
//! The inputs are synthetic — never real patient data (workspace family
//! policy §1.4) — chosen to bracket what a real export looks like: one
//! ADT message, the shape most interfaces move one at a time, and a
//! 50-message batch, the shape a de-identification run over an export
//! actually processes.
//!
//! Run with `cargo bench -p er7-redact-bench`; compare against a baseline
//! with `cargo bench -p er7-redact-bench -- --save-baseline before`.
#![forbid(unsafe_code)]

use criterion::{BatchSize, Criterion, criterion_group, criterion_main};
use er7::Message;
use er7_redact::{Action, Policy, Redactor};
use std::hint::black_box;

/// The HL7® v2 reference `ADT^A08` example — the same shape every sample
/// and doc-test in this workspace already uses. Carries five of the seven
/// segments the built-in redaction policy targets: `PID`, `NK1`, `PV1`,
/// `GT1`, and `IN1` (`IN2` and `MRG` are covered too).
fn adt_a08() -> String {
    "MSH|^~\\&|ADT1|MCM|LABADT|MCM|20260815140000||ADT^A08^ADT_A01|MSG00001|P|2.5\r\
     EVN|A08|20260815140000\r\
     PID|1||PATID1234^5^M11^ADT1^MR^MCM~123456789^^^USSSA^SS||JONES^WILLIAM^A^III||19610615|M||C|1200 N ELM STREET^^GREENSBORO^NC^27401-1020|GL|(919)379-1212|(919)271-3434||S||PATID12345001^2^M10^ADT1^AN^A|444333222|987654^NC\r\
     NK1|1|JONES^BARBARA^K|SPO^Spouse^HL70063|1200 N ELM STREET^^GREENSBORO^NC^27401-1020|(919)379-1212\r\
     PV1|1|I|2000^2012^01||||004777^ATTEND^AARON^A|||SUR||||ADM|A0||||V00001\r\
     GT1|1|1122334^^^MCM^AN|JONES^WILLIAM^A^III||1200 N ELM STREET^^GREENSBORO^NC^27401-1020|(919)379-1212||19610615|\r\
     IN1|1|BC1^BLUE CROSS|BC001|BLUE CROSS OF NC||||||||||||JONES^WILLIAM^A^III|SEL|19610615|1200 N ELM STREET^^GREENSBORO^NC^27401-1020\r\
     AL1|1|DA|1605^ACETAMINOPHEN^L|MO|HEADACHE"
        .to_string()
}

/// Fifty independently parsed copies of the reference message, standing in
/// for a batch export. Redaction cost is what is measured, not parsing
/// cost — that is `er7`'s own benchmark's concern — so every message is
/// parsed once up front, outside the timed closure.
fn batch() -> Vec<Message> {
    let text = adt_a08();
    (0..50)
        .map(|_| er7::parse(&text).expect("the reference message parses"))
        .collect()
}

/// A synthetic message carrying a long repeated-word clinical note (`NTE-3`)
/// alongside punctuation-prefixed phone numbers and patient names, to guard
/// the known-value sweep against quadratic rescanning regressions.
fn adt_with_long_note() -> Message {
    let mut text = adt_a08();
    text.push_str("\rNTE|1||");
    for _ in 0..200 {
        text.push_str("Follow-up call scheduled; patient reviewed lab results. ");
    }
    text.push_str("Callback number (919)379-1212 confirmed on file.");
    er7::parse(&text).expect("the long-note message parses")
}

fn bench_redact(c: &mut Criterion) {
    let small = er7::parse(&adt_a08()).unwrap();
    let batch = batch();
    let long_note = adt_with_long_note();
    let redactor = Redactor::new(Policy::patient_identifiers());
    let mut group = c.benchmark_group("redact");
    group.bench_function("small", |b| {
        b.iter_batched(
            || small.clone(),
            |mut message| black_box(redactor.redact(black_box(&mut message)).expect("redacts")),
            BatchSize::SmallInput,
        );
    });
    group.bench_function("known_value_sweep_long_note", |b| {
        b.iter_batched(
            || long_note.clone(),
            |mut message| black_box(redactor.redact(black_box(&mut message)).expect("redacts")),
            BatchSize::SmallInput,
        );
    });
    group.bench_function("batch_of_50", |b| {
        b.iter_batched(
            || batch.clone(),
            |mut messages| {
                for message in &mut messages {
                    let _ = black_box(redactor.redact(message).expect("redacts"));
                }
                messages
            },
            BatchSize::SmallInput,
        );
    });
    group.finish();
}

/// The two postures cost different amounts of work by construction: accept
/// by default only touches the leaves a rule names, reject by default
/// walks and judges every leaf in the message. Worth measuring
/// side by side rather than assuming the gap is small.
fn bench_posture(c: &mut Criterion) {
    let small = er7::parse(&adt_a08()).unwrap();
    let accept_redactor = Redactor::new(Policy::patient_identifiers());
    let without_sweep = Redactor::new(Policy::patient_identifiers().search_known_values(false));
    let reject_redactor = Redactor::new(Policy::all_but_the_header());
    let mut group = c.benchmark_group("posture");
    group.bench_function("accept_by_default", |b| {
        b.iter_batched(
            || small.clone(),
            |mut message| {
                black_box(
                    accept_redactor
                        .redact(black_box(&mut message))
                        .expect("redacts"),
                )
            },
            BatchSize::SmallInput,
        );
    });
    // The difference from `accept_by_default` is the cost of D23, the search
    // for collected values in the text that no rule names.
    group.bench_function("accept_without_known_values", |b| {
        b.iter_batched(
            || small.clone(),
            |mut message| {
                black_box(
                    without_sweep
                        .redact(black_box(&mut message))
                        .expect("redacts"),
                )
            },
            BatchSize::SmallInput,
        );
    });
    group.bench_function("reject_by_default", |b| {
        b.iter_batched(
            || small.clone(),
            |mut message| {
                black_box(
                    reject_redactor
                        .redact(black_box(&mut message))
                        .expect("redacts"),
                )
            },
            BatchSize::SmallInput,
        );
    });
    group.finish();
}

/// Exercise D23 with a common first word and distinct second words.
fn bench_shared_first_word(c: &mut Criterion) {
    let redactor = Redactor::new(Policy::accept_all().with("ZXX-1", Action::Clear).unwrap());
    let mut group = c.benchmark_group("shared_first_word");
    for count in [512, 1024, 2048, 4096] {
        let values = (0..count)
            .map(|i| format!("sample {i}"))
            .collect::<Vec<_>>()
            .join("~");
        let notes = vec!["sample missing"; count].join("~");
        let message = er7::parse(&format!("MSH|^~\\&\rZXX|{values}|{notes}")).unwrap();
        group.bench_function(count.to_string(), |b| {
            b.iter_batched(
                || message.clone(),
                |mut input| black_box(redactor.redact(black_box(&mut input)).unwrap()),
                BatchSize::SmallInput,
            );
        });
    }
    group.finish();
}

criterion_group!(
    benches,
    bench_redact,
    bench_posture,
    bench_shared_first_word
);
criterion_main!(benches);
