//! Benchmarks for `er7-core`, kept in their own crate so that `er7-core` itself can
//! carry no dependencies at all — not even development ones, which its own
//! test enforces (`the_crate_has_no_runtime_dependencies`, `er7-core` spec
//! §15.1, R25).
//!
//! There is no library here; the code is in `benches/`. Run it with:
//!
//! ```sh
//! cargo bench -p er7-bench
//! cargo bench -p er7-bench --bench er7 -- --save-baseline before
//! cargo bench -p er7-bench --bench er7 -- --baseline before
//! ```
#![forbid(unsafe_code)]
