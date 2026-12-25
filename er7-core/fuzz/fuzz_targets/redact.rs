//! Redaction keeps a message's shape, whatever the message and the policy
//! (er7-redact D1, D3 to D6, and spec §4 and §9.2).
//!
//! The input is a policy file, a NUL, and a message. A policy that does not
//! parse is replaced by a built-in one, so that no input is wasted.
//!
//! Properties checked:
//!
//! 1. **Total.** `redact` returns a report or an error; it never panics.
//! 2. **All or nothing.** On an error the message is as it was.
//! 3. **Shape.** The segments are as many as before, and what is written
//!    parses into the same segments and renders the same again.
//! 4. **Honest report.** A message that changed has a row. One rule can undo
//!    another, so rows do not show that the message changed (spec §8.4).
//! 5. **Report modes agree.** Shareable labels and omitting the report
//!    preserve both the outcome and the final message.
#![forbid(unsafe_code)]
#![no_main]

use er7_redact::{Policy, Redactor};
use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    let Ok(text) = std::str::from_utf8(data) else {
        return;
    };
    let Some((policy, message)) = text.split_once('\u{0}') else {
        return;
    };
    let Ok(original) = er7_core::parse(message) else {
        return;
    };
    let policy = Policy::parse(policy).unwrap_or_else(|_| match policy.len() % 3 {
        0 => Policy::patient_identifiers(),
        1 => Policy::reject_all(),
        _ => Policy::all_but_the_header(),
    });

    let redactor = Redactor::new(policy);
    let mut redacted = original.clone();
    let mut unreported = original.clone();
    let mut labelled = original.clone();
    let quiet = redactor.redact_without_report(&mut unreported);
    let shareable = redactor.redact_with_shareable_report(&mut labelled);
    let Ok(report) = redactor.redact(&mut redacted) else {
        assert!(quiet.is_err());
        assert!(shareable.is_err());
        assert_eq!(unreported, original);
        assert_eq!(labelled, original);
        assert_eq!(redacted, original, "a failed redaction changed the message");
        return;
    };
    assert!(quiet.is_ok());
    assert_eq!(shareable.unwrap().len(), report.len());
    assert_eq!(labelled, redacted, "shareable labels changed the message");
    assert_eq!(unreported, redacted, "the report changed the message");
    assert!(
        !report.is_empty() || redacted == original,
        "the message changed, and the report is empty"
    );
    assert_eq!(redacted.segments.len(), original.segments.len());

    let wire = redacted.to_er7();
    let reparsed = er7_core::parse(&wire).expect("a redacted message parses");
    assert_eq!(
        reparsed.segments.len(),
        original.segments.len(),
        "redaction added or dropped a segment"
    );
    assert_eq!(reparsed.to_er7(), wire, "rendering is not a fixed point");
});
