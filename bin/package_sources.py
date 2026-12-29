"""Check the family packages Cargo selected for a standalone consumer."""

PACKAGES = ("er7", "er7-core", "er7-redact", "serde-er7", "er7-fake", "er7-cli")
CRATES_IO = "registry+https://github.com/rust-lang/crates.io-index"


def check_sources(rows: list[dict], expected: dict[str, str | None], registry: set[str]) -> None:
    """Require exactly one entry per expected crate. None lets Cargo choose a version."""
    family = [p for p in rows if p["name"] in PACKAGES]
    unexpected = {p["name"] for p in family} - expected.keys()
    if unexpected:
        raise SystemExit(f"unexpected family packages in Cargo.lock: {sorted(unexpected)}")
    for name, version in expected.items():
        matches = [p for p in family if p["name"] == name]
        if len(matches) != 1:
            raise SystemExit(f"expected exactly one {name} in Cargo.lock, found {len(matches)}")
        entry = matches[0]
        if version is not None and entry["version"] != version:
            raise SystemExit(f"expected {name} {version}, resolved {entry['version']}")
        source = CRATES_IO if name in registry else None
        if entry.get("source") != source:
            origin = "crates.io" if source else "the packaged archive"
            raise SystemExit(f"expected {name} from {origin}, got {entry.get('source', 'local')}")
