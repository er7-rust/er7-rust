# er7

Parse, query, edit, and write HL7® v2 messages in the ER7 pipe-hat encoding.

Run `cargo add er7` for parsing without third-party dependencies.
Use `cargo add er7 --features full` for all four optional modules.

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
