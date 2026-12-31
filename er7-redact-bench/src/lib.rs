//! Benchmarks for `er7-redact`, kept in their own crate for the same
//! reason `er7-bench` is: `er7-redact` carries exactly one runtime
//! dependency (D16, `er7-redact` spec §12.1) and, as of this crate's
//! addition, still zero development ones — Criterion's own dependency
//! tree lives here instead, one directory over, where it cannot reach the
//! audit surface of the crate being measured.
//!
//! There is no library here; the code is in `benches/`. Run it with:
//!
//! ```sh
//! cargo bench -p er7-redact-bench
//! cargo bench -p er7-redact-bench --bench er7-redact -- --save-baseline before
//! cargo bench -p er7-redact-bench --bench er7-redact -- --baseline before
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
