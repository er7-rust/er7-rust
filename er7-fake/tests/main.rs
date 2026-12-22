use er7_fake::{Faker, Kind};

const KINDS: [(Kind, &str); 3] = [
    (Kind::AdtA01, "A01"),
    (Kind::AdtA08, "A08"),
    (Kind::OruR01, "R01"),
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
        }
    }
}
