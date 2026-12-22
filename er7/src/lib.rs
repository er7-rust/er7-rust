//! ER7, the pipe-hat encoding that carries HL7® v2 messages: parse, query,
//! edit, and write it.
//!
//! This crate holds no logic. It re-exports [`er7-core`](https://docs.rs/er7-core)
//! at its root, and the rest of the family behind features:
//!
//! | Feature | Module | Crate |
//! |---------|--------|-------|
//! | (always) | the crate root | `er7-core` |
//! | `redact` | `er7::redact` | `er7-redact` |
//! | `serde` | `er7::serde` | `serde-er7` |
//! | `fake` | `er7::fake` | `er7-fake` |
//! | `cli` | `er7::cli` | `er7-cli` |
//!
//! `full` turns on all four. To install the `er7` command, install `er7-cli`.
//!
//! ```
//! # fn main() -> Result<(), er7::Error> {
//! let message = er7::parse("MSH|^~\\&|LAB|ACME\rPID|1||9||SMITH^JOHN")?;
//! assert_eq!(message.query("PID-5.1")?.as_deref(), Some("SMITH"));
//! # Ok(())
//! # }
//! ```
//!
//! # Trademarks
//!
//! HL7®, and FHIR® are the registered trademarks of Health Level Seven
//! International and their use of these trademarks does not constitute an
//! endorsement by HL7.
#![forbid(unsafe_code)]

pub use er7_core::*;

#[cfg(feature = "cli")]
pub use er7_cli as cli;
#[cfg(feature = "fake")]
pub use er7_fake as fake;
#[cfg(feature = "redact")]
pub use er7_redact as redact;
#[cfg(feature = "serde")]
pub use serde_er7 as serde;
