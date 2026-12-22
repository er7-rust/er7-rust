//! Reading a message and writing it back must be stable and total.
//!
//! Properties checked on each UTF-8 input:
//!
//! 1. **Total.** `parse` either returns a message or an error; it never
//!    panics, overflows the stack, or hangs, whatever bytes arrive. A
//!    receiver does not get to choose what a sender sends.
//! 2. **Lossless.** The first render preserves every nonblank segment
//!    after removing a leading byte-order mark (R4, R16).
//! 3. **Idempotent.** Parsing and rendering that output reproduces it.
#![forbid(unsafe_code)]
#![no_main]

use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    let Ok(text) = std::str::from_utf8(data) else {
        return;
    };
    let Ok(message) = er7_core::parse(text) else {
        return;
    };
    let once = message.to_er7();
    let original = text.strip_prefix('\u{feff}').unwrap_or(text);
    let segments = original
        .split(['\r', '\n'])
        .filter(|line| !line.trim().is_empty());
    assert!(
        once.split('\r').eq(segments),
        "first render changed segment text"
    );
    let Ok(reparsed) = er7_core::parse(&once) else {
        panic!("rendered message no longer parses: {once:?}");
    };
    let twice = reparsed.to_er7();
    assert_eq!(once, twice, "rendering is not a fixed point");
});
