//! The facade re-exports each crate and adds nothing (spec W1-W3).

const TEXT: &str = "MSH|^~\\&|LAB|ACME\rPID|1||9||SMITH^JOHN";

#[test]
fn root_re_exports_core() {
    let message: er7_core::Message = er7::parse(TEXT).unwrap();
    assert_eq!(message.query("PID-5.1").unwrap().as_deref(), Some("SMITH"));
    assert_eq!(
        er7::escape::escape("|", &er7::Separators::default()),
        "\\F\\"
    );
}

#[test]
fn default_features_add_only_core() {
    let manifest = include_str!("../Cargo.toml");
    let dependencies = manifest
        .split("[dependencies]")
        .nth(1)
        .and_then(|rest| rest.split("\n[").next())
        .unwrap();
    let required: Vec<_> = dependencies
        .lines()
        .filter(|line| line.contains('=') && !line.contains("optional = true"))
        .collect();
    assert_eq!(required.len(), 1);
    assert!(required[0].starts_with("er7-core = "));
    // By line: a Windows checkout ends lines with CRLF.
    assert!(manifest.lines().any(|line| line == "default = []"));
}

#[cfg(feature = "fake")]
#[test]
fn fake_feature() {
    let message: er7::Message = er7::fake::Faker::with_seed(1)
        .message(er7::fake::Kind::AdtA01)
        .unwrap();
    assert!(message.control_id().is_some());
}

#[cfg(feature = "redact")]
#[test]
fn redact_feature() {
    let mut message = er7::parse(TEXT).unwrap();
    let policy = er7::redact::Policy::patient_identifiers();
    er7::redact::Redactor::new(policy)
        .redact(&mut message)
        .unwrap();
    assert!(!message.to_er7().contains("SMITH"));
}

#[cfg(feature = "serde")]
#[test]
fn serde_feature() {
    fn serializes<T: serde::Serialize>() {}
    serializes::<er7::serde::Message>();
}

#[cfg(feature = "cli")]
#[test]
fn cli_feature() {
    let _: fn() -> std::process::ExitCode = er7::cli::run;
}
