# er7

Parse, query, edit, and write HL7® v2 messages in the ER7 pipe-hat encoding.

```toml
[dependencies]
er7 = "0.8"                                   # parsing only, no third-party code
er7 = { version = "0.8", features = ["full"] } # everything
```

```rust
let message = er7::parse("MSH|^~\\&|LAB|ACME\rPID|1||9||SMITH^JOHN")?;
assert_eq!(message.query("PID-5.1")?.as_deref(), Some("SMITH"));
```

This crate is a thin wrapper. The logic is in the crates it re-exports:

| Feature | Module | Crate |
|---------|--------|-------|
| (always) | `er7` | [`er7-core`](../er7-core/index.md) |
| `redact` | `er7::redact` | [`er7-redact`](../er7-redact/index.md) |
| `serde` | `er7::serde` | [`serde-er7`](../serde-er7/index.md) |
| `fake` | `er7::fake` | [`er7-fake`](../er7-fake/index.md) |
| `cli` | `er7::cli` | [`er7-cli`](../er7-cli/index.md) |

`full` turns on all four. For the `er7` command, install
[`er7-cli`](../er7-cli/index.md).

- Tutorials and reference: [`er7-core/docs/`](../er7-core/docs/index.md)
- Specification: [spec/](spec/index.md)

---

HL7®, and FHIR® are the registered trademarks of Health Level Seven
International and their use of these trademarks does not constitute an
endorsement by HL7.
