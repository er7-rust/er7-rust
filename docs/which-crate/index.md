[er7-rust](../../index.md) → [docs](../index.md) → which crate

# Which crate do I need?

One layer per crate. Start at the top and stop at the first "yes".

```text
Do you need HL7® v2 messages with patient detail stripped for internal
troubleshooting, staging feeds, or structural checks?
├── yes → er7-redact   (and er7, to parse)
└── no
    Do you need a message as JSON, YAML, postcard, or
    another Serde format (an API, a queue, a document store)?
    ├── yes → serde-er7  (and er7, to parse)
    └── no
        Do you need to parse, query, edit, or write a message?
        ├── yes → er7
        └── no  → none of these: see "Not here" below
```

| Crate | Add it with | Depends on | Gives you |
| ----- | ----------- | ---------- | --------- |
| [`er7`](../../er7/index.md) | `cargo add er7` | `er7-core`, which depends on nothing | `parse`, `Message`, paths and `query`, escapes, `to_er7`, batch reading; optional features add the rest |
| [`er7-redact`](../../er7-redact/index.md) | `cargo add er7 er7-redact` | `er7-core` | `Policy`, `Redactor`, `Report`, pseudonyms, and the `er7-redact` CLI |
| [`serde-er7`](../../serde-er7/index.md) | `cargo add er7 serde-er7` | `er7-core`, `serde` | `Serialize` and `Deserialize` wrappers for every `er7` type, plus `Strict<T>` |

Add `er7` directly as well whenever your own code calls `er7::parse` or
names an `er7` type. `serde-er7` also re-exports it as `serde_er7::er7`.

The remaining three crates in this workspace sit alongside those layers:
[`er7-core`](../../er7-core/index.md) is the zero-dependency library that
`er7` re-exports, [`er7-cli`](../../er7-cli/index.md) provides the `er7`
command (`cargo install er7-cli`, including `er7 fake`), and
[`er7-fake`](../../er7-fake/index.md) generates synthetic test messages
(`cargo add --dev er7-fake`).

Combining them is normal. A service that receives HL7® v2, redacts it, and
stores it as JSON uses all three. Redact first, then serialize, so no
unredacted value ever reaches the store.

## Not here

These crates are the **encoding layer** only, on purpose:

- **No dictionary.** Nothing here knows that `PID-5` is a patient name or
  which fields a message type requires. You name positions; see
  [HL7 v2 for Rust developers](../hl7-v2-for-rust-developers/index.md#no-dictionary).
- **No validation** against a message profile or conformance rules.
- **No transport.** For MLLP framing over TCP, pair `er7` with a codec
  crate. [`COMPARISONS.md`](../../COMPARISONS.md) lists some.
- **No FHIR®.** Converting HL7 v2 to resources of the HL7® FHIR® standard
  is a mapping problem, a separate layer above this one.

[`COMPARISONS.md`](../../COMPARISONS.md) covers when an interface engine,
HAPI, or another Rust crate is the better choice.

---

HL7®, and FHIR® are the registered trademarks of Health Level Seven
International and their use of these trademarks does not constitute an
endorsement by HL7.
