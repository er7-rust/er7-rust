use er7_fake::{Faker, Kind};

const KINDS: [(Kind, &str); 3] = [
    (Kind::AdtA01, "A01"),
    (Kind::AdtA08, "A08"),
    (Kind::OruR01, "R01"),
];

/// The names spec F4 allows, all of them obviously fictional.
const FAMILY_NAMES: [&str; 8] = [
    "EXAMPLE",
    "SAMPLE",
    "TESTER",
    "TESTPATIENT",
    "FAKELY",
    "MOCKSON",
    "PLACEHOLDER",
    "SYNTHETIC",
];

const GIVEN_NAMES: [&str; 8] = [
    "ADAM", "EVE", "ALEX", "SAM", "JORDAN", "TAYLOR", "CASEY", "ROBIN",
];

/// F1, F2: every message parses, validates, and renders as generated.
#[test]
fn every_message_is_valid_and_round_trips() {
    let mut faker = Faker::with_seed(1);
    let mut flags = std::collections::BTreeSet::new();
    for _ in 0..500 {
        for (kind, trigger) in KINDS {
            let text = faker.clone().message_er7(kind);
            let message = faker.message(kind).expect("parses");
            assert!(message.validate().is_ok(), "{text:?}");
            assert_eq!(format!("{}\r", message.to_er7()), text);
            assert_eq!(message.trigger_event().as_deref(), Some(trigger));
            if let Some(flag) = message.query("OBX-8").unwrap() {
                flags.insert(flag);
            }
        }
    }
    assert_eq!(flags.into_iter().collect::<Vec<_>>(), ["H", "L", "N"]);
}

/// F3: a seed fixes the output; different seeds differ.
#[test]
fn a_seed_determines_the_output() {
    for (kind, _) in KINDS {
        let first = Faker::with_seed(42).message_er7(kind);
        assert_eq!(first, Faker::with_seed(42).message_er7(kind));
        assert_ne!(first, Faker::with_seed(43).message_er7(kind));
    }
    assert_ne!(
        Faker::new().message_er7(Kind::AdtA01),
        Faker::default().message_er7(Kind::AdtA01)
    );
}

/// F4: what marks a message as invented.
#[test]
fn every_message_is_marked_as_a_test() {
    let mut faker = Faker::with_seed(2);
    for _ in 0..200 {
        for (kind, _) in KINDS {
            let message = faker.message(kind).expect("parses");
            let value = |path| message.query(path).unwrap().unwrap();
            assert_eq!(value("MSH-11"), "T");
            assert!(value("MSH-10").starts_with("FAKE"));
            assert!(value("PID-3.1").starts_with("FAKE"));
            assert!(value("PID-13").starts_with("555-01"));
            assert!(value("PID-11.1").ends_with("EXAMPLE STREET"));
            assert!(FAMILY_NAMES.contains(&value("PID-5.1").as_str()));
            assert!(GIVEN_NAMES.contains(&value("PID-5.2").as_str()));
            assert!(["F", "M", "O", "U"].contains(&value("PID-8").as_str()));
        }
    }
}

/// F5: dates and times are real ones, in the ranges the crate promises.
#[test]
fn every_date_and_time_exists() {
    let number = |text: &str| text.parse::<u16>().unwrap();
    let check_date = |date: &str, years: std::ops::RangeInclusive<u16>| {
        assert!(years.contains(&number(&date[..4])), "{date}");
        assert!((1..=12).contains(&number(&date[4..6])), "{date}");
        assert!((1..=28).contains(&number(&date[6..8])), "{date}");
    };
    let mut faker = Faker::with_seed(3);
    for _ in 0..200 {
        for (kind, _) in KINDS {
            let message = faker.message(kind).expect("parses");
            let value = |path| message.query(path).unwrap().unwrap();

            let born = value("PID-7");
            assert_eq!(born.len(), 8, "{born}");
            check_date(&born, 1930..=2020);

            let time = value("MSH-7");
            assert_eq!(time.len(), 14, "{time}");
            check_date(&time, 2021..=2025);
            assert!(number(&time[8..10]) < 24, "{time}");
            assert!(number(&time[10..12]) < 60, "{time}");
            assert!(number(&time[12..]) < 60, "{time}");
        }
    }
}
