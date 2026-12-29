[`er7` specification](../index.md) — section 1 of 19. Section numbers
(§1.x) are stable and cited from code, tests, and commit messages.

# 1. Purpose and scope

## 1.1 Purpose

Read, query, edit, and write HL7® v2 messages in the **ER7** encoding — the
pipe-hat, positional text encoding described in
[§2](../02-er7-encoding/index.md) and defined by chapter 2 of every HL7 v2
release, from 2.1 (1990) through 2.9.

The crate is a **library**. The command-line tool is a separate crate,
`er7-cli` ([§12](../12-command-line-interface/index.md)), a thin
presentation layer that adds no behaviour of its own.

## 1.2 In scope

| Capability | Section |
| ---------- | ------- |
| Reading a message's own delimiter set, including the v2.7 truncation character | [§3](../03-delimiters/index.md) |
| Parsing text into the six-level value tree | [§4](../04-parsing/index.md), [§5](../05-value-tree/index.md) |
| Distinguishing absent, empty, and explicit-null values | [§5.3](../05-value-tree/index.md) |
| Tokenizing, decoding, and encoding escape sequences | [§6](../06-escape-sequences/index.md) |
| Writing the tree back out, byte for byte | [§7](../07-writing/index.md) |
| Reading values by HL7 path (`PID-5.1`, `OBX[2]-5`) | [§8](../08-paths-and-queries/index.md) |
| Splitting batch files and concatenated messages | [§9](../09-batch-input/index.md) |
| Optional structural checks on a message tree | [§5.6](../05-value-tree/index.md) |
| Five `MSH` routing accessors | [§10](../10-msh-conveniences/index.md) |

## 1.3 Out of scope

This crate is an **encoding**, not a dictionary. **[R24]** It does not know:

- which fields a given segment has, or what data type each one carries;
- which message structures exist, or how segments group into them;
- what any code-table value means;
- whether a message meets a clinical or implementation profile;
- how a message is framed on the wire (MLLP), or acknowledged.

All of that is version-specific and belongs in a layer above. §10 is the
one narrow, justified exception. The rationale, and the alternatives
considered, are in [§18.1](../18-open-questions-and-divergences/index.md).

### 1.3.1 Where the rest lives — the crate family

The six published workspace crates share the same tree. `er7-core` owns
the implementation. Its siblings can refer to that crate by the local
name `er7` in their manifests. The public `er7` package is the facade.

| Crate | Role | Direct workspace dependencies |
| ----- | ---- | ----------------------------- |
| [`er7-core`](https://crates.io/crates/er7-core) | Parse, query, edit, check structure, and write ER7 | None |
| [`er7`](https://crates.io/crates/er7) | Re-export the core API and enable optional modules | `er7-core` by default, the four packages below via features |
| [`er7-redact`](https://crates.io/crates/er7-redact) | Apply a redaction policy and report the changes | `er7-core` |
| [`serde-er7`](https://crates.io/crates/serde-er7) | Provide Serde wrappers for the tree | `er7-core` |
| [`er7-fake`](https://crates.io/crates/er7-fake) | Generate synthetic messages | `er7-core` |
| [`er7-cli`](https://crates.io/crates/er7-cli) | Install the `er7` command | `er7-core`, `er7-fake` |

The dictionary and renderer crates
[`hl7-2-from-er7-into-xml`](https://crates.io/crates/hl7-2-from-er7-into-xml)
and [`hl7-2-from-er7-into-json`](https://crates.io/crates/hl7-2-from-er7-into-json)
live in separate repositories. See [§16.3](../16-roadmap/index.md)
and the [ecosystem guide](https://er7-rust.github.io/ecosystem/).
Keeping these layers separate preserves the core's empty dependency
table ([§15.3](../15-dependencies-and-build/index.md)).

## 1.4 Rule index (R1–R27)

Every behavioural rule the crate guarantees, with a stable ID. Prose,
tests, code comments, and commit messages cite these. **IDs are never
reused.** [§13.1](../13-testing-strategy/index.md) maps each rule to the
test that enforces it.

| ID | Rule | Section |
| -- | ---- | ------- |
| R1 | Delimiters are read from the message's own header, never assumed. | [§3.2](../03-delimiters/index.md) |
| R2 | A delimiter set with an alphanumeric, line-ending, or repeated character is rejected. | [§3.3](../03-delimiters/index.md) |
| R3 | Encoding characters the sender omitted fall back to their recommended values. | [§3.2](../03-delimiters/index.md) |
| R4 | Segments divide at `\r`, `\n`, or `\r\n`; blank lines are dropped; nothing else is trimmed. | [§4.1](../04-parsing/index.md) |
| R5 | `parse` requires the first segment to be `MSH`, `FHS`, or `BHS`. | [§4.2](../04-parsing/index.md) |
| R6 | Nothing below the header can fail. | [§4.2](../04-parsing/index.md) |
| R7 | A field the sender left empty has zero repetitions. | [§4.4](../04-parsing/index.md) |
| R8 | Header fields 1 and 2 are the delimiters themselves, stored whole and never decoded. | [§4.4](../04-parsing/index.md) |
| R9 | Leaf text is stored exactly as sent and decoded only on demand. | [§5.2](../05-value-tree/index.md) |
| R10 | Absent, empty, and explicit null are three distinct states. | [§5.3](../05-value-tree/index.md) |
| R11 | `is_empty` and `is_null` are never both true. | [§5.3](../05-value-tree/index.md) |
| R12 | Tokenizing escape sequences is lossless and never fails. | [§6.1](../06-escape-sequences/index.md) |
| R13 | `unescape` resolves only the sequences that stand for characters; the rest stay literal. | [§6.2](../06-escape-sequences/index.md) |
| R14 | `escape` encodes the five structural delimiters, plus `\r` and `\n` as hex, and text that is exactly `""` as `\X2222\` so it never becomes the explicit null. | [§6.3](../06-escape-sequences/index.md) |
| R15 | `unescape(escape(value)) == value` for every value. | [§6.3](../06-escape-sequences/index.md) |
| R16 | Writing reproduces canonical parsed input byte for byte. | [§7.2](../07-writing/index.md) |
| R17 | Structural delimiters remain in `to_text`; only leaf text is decoded. | [§7.1](../07-writing/index.md) |
| R18 | Path indices are 1-based, and `0` is rejected rather than clamped. | [§8.1](../08-paths-and-queries/index.md) |
| R19 | An omitted segment occurrence or repetition index matches every one. | [§8.2](../08-paths-and-queries/index.md) |
| R20 | A position the message does not have yields no value, not an error and not an empty string. | [§8.2](../08-paths-and-queries/index.md) |
| R21 | `split_messages` starts a message at each `MSH` and drops batch envelope segments. | [§9](../09-batch-input/index.md) |
| R22 | The MSH conveniences return `None` when the position is absent or empty. | [§10](../10-msh-conveniences/index.md) |
| R23 | Exactly four error variants exist, arising from exactly two situations. | [§11](../11-error-handling/index.md) |
| R24 | No dictionary, profile validation, or transport. | [§1.3](index.md) |
| R25 | Zero runtime dependencies. | [§15](../15-dependencies-and-build/index.md) |
| R26 | `Segment::first_value` decodes the first repetition and subcomponent of a field, treating an empty result as absent. | [§5.4](../05-value-tree/index.md) |
| R27 | `read_messages` applies the same batch rules as `split_messages`, reading from a `BufRead` one message at a time rather than holding the whole input. | [§9.5](../09-batch-input/index.md) |

The next rule ID is **R28**.

## 1.5 Design priorities, in order

When two goals conflict, the earlier one wins. This ordering is what makes
the rest of the spec predictable.

1. **Fidelity.** Any message the crate reads, it can write back unchanged
   (R16). A crate that silently alters a clinical message is worse than one
   that refuses to read it.
2. **Distinction.** Absent, empty, and null stay separate (R10, R11).
   Collapsing them corrupts patient records.
3. **Tolerance.** Below the header, nothing fails (R6). A receiver that
   rejects a message it could have read is worse than one that reads it as
   written.
4. **Ergonomics.** Paths, accessors, and the CLI outline exist to make the
   positional structure legible.
5. **Performance.** Zero-copy where it is free (`Cow`, borrowed slices from
   `split_messages`), never at the cost of the four goals above.

---

HL7®, and FHIR® are the registered trademarks of Health Level Seven
International and their use of these trademarks does not constitute an
endorsement by HL7.
