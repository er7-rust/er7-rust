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
