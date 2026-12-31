//! Synthetic HL7® v2 messages in the ER7 encoding, for tests and
//! demonstrations.
//!
//! Every value is invented. Names are obviously fictional, identifiers start
//! with `FAKE`, telephone numbers are in the range reserved for fiction
//! (555-0100 to 555-0199), and MSH-11 is `T`, so that a receiver which
//! honours the processing ID treats the message as a test.
//!
//! ```
//! use er7_fake::{Faker, Kind};
//!
//! let message = Faker::with_seed(7).message(Kind::AdtA01)?;
//! assert_eq!(message.query("MSH-11")?.as_deref(), Some("T"));
//! # Ok::<(), er7::Error>(())
//! ```
//!
//! The behaviour is specified in `spec/index.md`.
//!
//! HL7®, and FHIR® are the registered trademarks of Health Level Seven
//! International and their use of these trademarks does not constitute an
//! endorsement by HL7.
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
#![deny(missing_docs)]

const FAMILY_NAMES: &[&str] = &[
    "EXAMPLE",
    "SAMPLE",
    "TESTER",
    "TESTPATIENT",
    "FAKELY",
    "MOCKSON",
    "PLACEHOLDER",
    "SYNTHETIC",
];

const GIVEN_NAMES: &[&str] = &[
    "ADAM", "EVE", "ALEX", "SAM", "JORDAN", "TAYLOR", "CASEY", "ROBIN",
];

const SEXES: &[&str] = &["F", "M", "O", "U"];

/// The kind of message to generate.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    /// `ADT^A01`, admit a patient.
    AdtA01,
    /// `ADT^A08`, update patient information.
    AdtA08,
    /// `ORU^R01`, an observation result.
    OruR01,
}

/// A source of synthetic messages.
///
/// The same seed gives the same messages in the same order, for one release
/// of this crate. The generator is not cryptographic.
#[derive(Debug, Clone)]
pub struct Faker {
    rng: fastrand::Rng,
}

impl Default for Faker {
    fn default() -> Self {
        Self::new()
    }
}

impl Faker {
    /// A generator with a seed chosen at random.
    #[must_use]
    pub fn new() -> Self {
        Self {
            rng: fastrand::Rng::new(),
        }
    }

    /// A generator whose output is determined by `seed`.
    #[must_use]
    pub fn with_seed(seed: u64) -> Self {
        Self {
            rng: fastrand::Rng::with_seed(seed),
        }
    }

    /// The next message, parsed.
    ///
    /// # Errors
    ///
    /// Returns the parser's error if the generated text does not parse, which
    /// would be a defect in this crate.
    pub fn message(&mut self, kind: Kind) -> Result<er7::Message, er7::Error> {
        er7::parse(&self.message_er7(kind))
    }

    /// The next message as ER7 text, each segment ended by a carriage return.
    pub fn message_er7(&mut self, kind: Kind) -> String {
        let time = self.timestamp();
        let (message_type, structure) = match kind {
            Kind::AdtA01 => ("ADT^A01", "ADT_A01"),
            Kind::AdtA08 => ("ADT^A08", "ADT_A01"),
            Kind::OruR01 => ("ORU^R01", "ORU_R01"),
        };
        let control = self.rng.u32(..=999_999_999);
        let header = format!(
            "MSH|^~\\&|FAKEAPP|FAKEFAC|TESTAPP|TESTFAC|{time}||{message_type}^{structure}|FAKE{control:09}|T|2.5\r"
        );
        let body = match kind {
            Kind::AdtA01 => self.admission("A01", &time),
            Kind::AdtA08 => self.admission("A08", &time),
            Kind::OruR01 => self.result(&time),
        };
        header + &body
    }

    fn admission(&mut self, event: &str, time: &str) -> String {
        let patient = self.patient();
        let ward = self.rng.u8(1..=9);
        let room = self.rng.u16(100..=499);
        let bed = self.rng.u8(1..=4);
        let doctor = self.rng.u32(..=999_999);
        let family = self.pick(FAMILY_NAMES);
        let given = self.pick(GIVEN_NAMES);
        format!(
            "EVN|{event}|{time}\r{patient}PV1|1|I|WARD{ward}^{room}^{bed}||||FAKE{doctor:06}^{family}^{given}\r"
        )
    }

    fn result(&mut self, time: &str) -> String {
        let patient = self.patient();
        let order = self.rng.u32(..=999_999);
        let glucose = self.rng.u16(50..=250);
        let flag = match glucose {
            ..70 => "L",
            70..=99 => "N",
            _ => "H",
        };
        format!(
            "{patient}OBR|1|FAKE{order:06}||2345-7^GLUCOSE^LN|||{time}\r\
             OBX|1|NM|2345-7^GLUCOSE^LN||{glucose}|mg/dL|70-99|{flag}|||F\r"
        )
    }

    fn patient(&mut self) -> String {
        let id = self.rng.u32(..=99_999_999);
        let family = self.pick(FAMILY_NAMES);
        let given = self.pick(GIVEN_NAMES);
        let born = self.date(1930, 2020);
        let sex = self.pick(SEXES);
        let house = self.rng.u16(1..=999);
        let line = self.rng.u8(..=99);
        format!(
            "PID|1||FAKE{id:08}^^^FAKEFAC^MR||{family}^{given}||{born}|{sex}|||{house} EXAMPLE STREET^^TESTVILLE^ZZ^00000||555-01{line:02}\r"
        )
    }

    /// A date as `YYYYMMDD`. Days stop at 28, so every one of them exists.
    fn date(&mut self, first_year: u16, last_year: u16) -> String {
        let year = self.rng.u16(first_year..=last_year);
        let month = self.rng.u8(1..=12);
        let day = self.rng.u8(1..=28);
        format!("{year:04}{month:02}{day:02}")
    }

    /// A date and time as `YYYYMMDDHHMMSS`. The clock is never read.
    fn timestamp(&mut self) -> String {
        let date = self.date(2021, 2025);
        let hour = self.rng.u8(..24);
        let minute = self.rng.u8(..60);
        let second = self.rng.u8(..60);
        format!("{date}{hour:02}{minute:02}{second:02}")
    }

    fn pick(&mut self, list: &[&'static str]) -> &'static str {
        self.rng.choice(list).copied().unwrap_or("EXAMPLE")
    }
}
