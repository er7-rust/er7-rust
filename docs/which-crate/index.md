[er7-rust](../../index.md) → [docs](../index.md) → which crate

# Which crate do I need?

Pick the tasks you need for HL7® v2 messages. You can combine them in one program.

```text
What do you want to do?
├── Inspect a file from a terminal  → er7-cli
├── Generate synthetic test data    → er7-fake (or er7 fake in a terminal)
├── Parse, query, edit, or stream   → er7 (or er7-core for zero dependencies)
├── Remove patient details         → er7-redact
└── Serialize a tree as JSON        → serde-er7
```

| Crate | Command | Depends on | Gives you |
| ----- | ----------- | ---------- | --------- |
| [`er7`](../../er7/index.md) | `cargo add er7` | `er7-core`, which depends on nothing | `parse`, `Message`, paths and `query`, escapes, `to_er7`, batch reading; optional features add the rest |
| [`er7-redact`](../../er7-redact/index.md) | `cargo add er7 er7-redact` | `er7-core` | `Policy`, `Redactor`, `Report`, and pseudonyms. Install the CLI separately with `cargo install er7-redact` |
| [`serde-er7`](../../serde-er7/index.md) | `cargo add er7 serde-er7` | `er7-core`, `serde` | `Serialize` and `Deserialize` wrappers for every `er7` type, plus `Strict<T>` |
| [`er7-core`](../../er7-core/index.md) | `cargo add er7-core` | Nothing | The same encoding API under `er7_core`, including `read_messages` for large batches |
| [`er7-fake`](../../er7-fake/index.md) | `cargo add --dev er7-fake` | `er7-core`, `fastrand` | Synthetic messages in tests and examples |
| [`er7-cli`](../../er7-cli/index.md) | `cargo install er7-cli` | `er7-core`, `er7-fake`, `clap` | The `er7` command, including `er7 fake` |

The table shows direct dependencies. To use one crate name in your code,
run `cargo add er7 --features redact,serde` and refer to
`er7::redact::Redactor` and `er7::serde::Message`. Apply the policy before
serializing. Check which positions the policy covers for your senders.
The [Rust API guide](https://er7-rust.github.io/api/#combine) shows the
steps with a synthetic message.

## Scope

- **No dictionary.** The parser gives you positions. It does not define
  which fields a message type requires. See
  [HL7 v2 for Rust developers](../hl7-v2-for-rust-developers/index.md#no-dictionary).
- **No profile validation.** `Message::validate` checks the structure of
  the tree, including segment names and delimiters.
- **No transport.** For MLLP framing over TCP, pair `er7` with a codec
  crate. [`COMPARISONS.md`](../../COMPARISONS.md) lists some.
- **No FHIR® conversion.** Mapping a message to resources of the
  HL7® FHIR® standard requires a separate layer.

[`COMPARISONS.md`](../../COMPARISONS.md) covers when an interface engine,
HAPI, or another Rust crate is the better choice.

---

HL7®, and FHIR® are the registered trademarks of Health Level Seven
International and their use of these trademarks does not constitute an
endorsement by HL7.
