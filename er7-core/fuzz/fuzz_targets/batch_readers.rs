//! Both batch readers (`split_messages` and `read_messages`) must agree on
//! arbitrary UTF-8 input (R21, R27), `read_messages` must remain total and
//! fused on arbitrary bytes including invalid UTF-8 and bounded reads, and
//! every returned slice must survive `parse` cleanly.
#![forbid(unsafe_code)]
#![no_main]

use std::io::Cursor;

use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    let mut unbounded = er7_core::read_messages(Cursor::new(data));
    let mut streamed = Vec::new();
    let mut errored = false;
    for item in &mut unbounded {
        if let Ok(slice) = item {
            assert!(
                !slice.trim().is_empty(),
                "batch reader yielded an empty slice"
            );
            streamed.push(slice);
        } else {
            errored = true;
            break;
        }
    }
    assert!(unbounded.next().is_none(), "MessageReader is fused");

    let mut bounded = er7_core::read_messages(Cursor::new(data)).with_max_message_bytes(256);
    for slice in (&mut bounded).flatten() {
        assert!(slice.len() <= 256);
    }
    assert!(bounded.next().is_none(), "bounded MessageReader is fused");

    if let Ok(text) = std::str::from_utf8(data) {
        assert!(!errored, "valid UTF-8 in Cursor cannot fail I/O");
        let split = er7_core::split_messages(text);
        assert_eq!(streamed.len(), split.len());
        for (stream_slice, split_slice) in streamed.iter().zip(&split) {
            let parsed_stream = er7_core::parse(stream_slice);
            let parsed_split = er7_core::parse(split_slice);
            assert_eq!(parsed_stream, parsed_split);
            if let Ok(message) = parsed_split {
                let canonical = message.to_er7();
                let reparsed = er7_core::parse(&canonical).expect("rendered message reparses");
                assert_eq!(reparsed.to_er7(), canonical);
            }
        }
    }
});
