# er7-redact

**[website](https://er7-rust.github.io/er7-redact/)**
•
**[documentation](https://docs.rs/er7-redact/)**
•
**[source](https://github.com/er7-rust/er7-rust/tree/main/er7-redact)**
•
**[crate](https://crates.io/crates/er7-redact)**
•
**[email](mailto:joel@joelparkerhenderson.com)**

Remove patient detail from HL7® v2 messages in the **ER7** pipe-hat
encoding — as a Rust library and a command-line tool — **without breaking
the message**.

```
PID|1||PATID1234^5^M11^ADT1^MR^MCM||JONES^WILLIAM^A^III||19610615|M||C|1200 N ELM STREET^^GREENSBORO^NC^27401-1020
```

becomes

```
PID|1||11a9d74f8a6a54a7^5^M11^ADT1^MR^MCM||REDACTED^REDACTED^REDACTED^REDACTED||1961|M||C|^^^^
```

This example preserves the positions of the masked values. A policy can
leave identifiers elsewhere, including in free text. Use synthetic input
for tickets and fixtures. A `null` rule targeting a field collapses its contents.

Install the command with `cargo install er7-redact` or use the
[library example](#library).

## Contents

- [Install](#install)
- [Command line](#command-line)
- [Library](#library)
- [What it does](#what-it-does)
- [What it deliberately does not do](#what-it-deliberately-does-not-do)
- [Documentation](#documentation)
- [Development](#development)
- [License](#license)

## Install

```sh
cargo add er7 er7-redact
```

Or for the command-line tool:

```sh
cargo install er7-redact
```

## Command line

```sh
# Redact with the built-in policy
er7-redact samples/adt_a08.er7
```

```
MSH|^~\&|ADT1|MCM|LABADT|MCM|20260815140000||ADT^A08^ADT_A01|MSG00001|P|2.5
EVN|A08|20260815140000
PID|1||11a9d74f8a6a54a7^5^M11^ADT1^MR^MCM~374783cbc2a61b9c^^^USSSA^SS||REDACTED^REDACTED^REDACTED^REDACTED||1961|M||C|^^^^|||||S||9acfbbb0593d8f35^2^M10^ADT1^AN^A||^
NK1|1|REDACTED^REDACTED^REDACTED|SPO^Spouse^HL70063|^^^^|
PV1|1|I|2000^2012^01||||REDACTED^REDACTED^REDACTED^REDACTED|||SUR||||ADM|A0||||63d6f85fb1af0958
GT1|1|c622f7be86c48d7b^^^MCM^AN|REDACTED^REDACTED^REDACTED^REDACTED||^^^^|||1961|M
IN1|1|BC1^BLUE CROSS|BC001|BLUE CROSS OF NC||||||||||||REDACTED^REDACTED^REDACTED^REDACTED|SEL|1961|^^^^
AL1|1|DA|1605^ACETAMINOPHEN^L|MO|HEADACHE
ZPD|1|LOCAL^EXTENSION^SEGMENT
```

```sh
# Say what would change, and change nothing
er7-redact --report samples/adt_a08.er7
```

The first five of 51 edits are shown here.

```
PID[1]-3[1].1.1   pseudonym
PID[1]-3[2].1.1   pseudonym
PID[1]-5[1].1.1   replace REDACTED
PID[1]-5[1].2.1   replace REDACTED
PID[1]-5[1].3.1   replace REDACTED
```

The CLI lists paths and actions, omitting original leaf values and
substituting numbered labels for non-standard segment IDs. Actions can
include replacement text from your policy. The ordinary Rust `Report`
retains the original segment IDs.

**A rule supplied with `-r` alone replaces the built-in list.** To extend
the list, save it and load it alongside your rule. The
[redaction walkthrough](../docs/redaction-review/index.md) shows how a
note can appear in both `--report` and `--uncovered`.

```sh
er7-redact --show-policy --output base.policy
er7-redact -p base.policy -r "NTE-3 clear" message.er7

# The two postures, as flags
er7-redact --all-but-the-header message.er7     # reject every value but keep MSH
er7-redact --accept-all -p strict.policy m.er7  # run its rules, not its reject
```

## Library

Run the Rust examples in order inside a function returning
`Result<(), Box<dyn std::error::Error>>`.

```rust
use er7_redact::{Action, Policy, Redactor};

let text = "MSH|^~\\&|TEST\rPID|1||FAKE123||EXAMPLE^ELI";
let mut message = er7::parse(text)?;
let report = Redactor::new(Policy::patient_identifiers()).redact(&mut message)?;

assert_eq!(message.query("PID-5.1")?.as_deref(), Some("REDACTED"));
assert!(!report.changes.is_empty());
```

A policy is an ordered list of rules — an HL7 path and an action:

```rust
let policy = Policy::accept_all()
    .with("PID-3.1", Action::Pseudonym)?   // stable stand-in, so messages still join
    .with("PID-5", Action::redacted())?    // REDACTED^REDACTED
    .with("PID-7", Action::First(4))?      // 19610615 → 1961
    .with("PID-11", Action::Clear)?        // ^^^^
    .with("PID-19", Action::Null)?;        // "" — tell the receiver to clear its copy
let mut example = er7::parse(text)?;
Redactor::new(policy).redact(&mut example)?;
assert_eq!(example.query("PID-5.1")?.as_deref(), Some("REDACTED"));
```

…or the same thing as a file, which is what a team reviews in a pull
request:

```
PID-3.1  pseudonym
PID-5    replace REDACTED
PID-7    first 4       # the birth year is enough for most tests
PID-11   clear
PID-19   null
```

Invert it — reject every value by default, and name what to accept — when
the message is unfamiliar:

```rust
let policy = Policy::all_but_the_header()
    .with("OBX-3", Action::Keep)?
    .with("OBX-5", Action::Keep)?;
let mut example = er7::parse(text)?;
Redactor::new(policy).redact(&mut example)?;
assert_eq!(example.query("PID-3")?.as_deref(), Some("REDACTED"));
```

The same thing as a file ends with the two lines that say what the policy
does by default:

```
OBX-3  keep
OBX-5  keep

reject        replace REDACTED
unrecognised  refuse
```

## What it does

| | |
| --- | --- |
| **Preserves the shape** | Leaf text is rewritten; no segment, field, repetition, component, or subcomponent is added or removed. `Null` is the one documented exception. |
| **Keeps absent, empty, and null apart** | An empty field stays empty — writing `REDACTED` into it would invent a value. An explicit `""` stays null — overwriting it would turn "clear this" into a value. |
| **Never creates a position** | A rule for a field the message does not carry does nothing, rather than padding the segment out to reach it. |
| **Cannot corrupt the message** | Replacement text goes in escaped, so a `\|` in a placeholder can never split a field. |
| **Eight built-in actions, plus a caller-supplied ninth** | `keep`, `clear`, `null`, `replace`, `mask`, `first`, `last`, `pseudonym` — or `Action::custom` for a real MAC, a lookup table, or a date shift. |
| **Sweeps for repeated known values** | By default, a qualifying whole-word match can change an entire note. The sweep uses `replace REDACTED` for `first` and `last` rules. Short values, adjacent letters, and different Unicode spellings can leave a note untouched. See the [worked examples](docs/policies/index.md#values-found-elsewhere). |
| **Finds what a policy is missing** | `--uncovered` (or `Redactor::uncovered`) lists unnamed text positions in the input, including those a sweep or rejecting default can change. |
| **Stable pseudonyms** | The same identifier maps the same way in every message redacted with the same key, so a redacted export is still joinable. |
| **Reports what it did** | One row per edit with a path and action. A position can appear more than once. |
| **One dependency** | [`er7-core`](https://crates.io/crates/er7-core), imported as `er7`, has no dependencies of its own. |

## What it deliberately does not do

This is a **positional editor, not a compliance tool**.

- It cannot tell you whether the result is de-identified. That is a
  judgement about a whole data set, its recipients, and what else they
  hold — made by a person who is accountable for it.
- It does not know which positions *your* senders use. Run
  `er7 message.er7` and read what is actually in there.
- A name found only in a note can survive the default policy. Name the
  note explicitly or reject unnamed values by default.
- `pseudonym` preserves equality and offers no cryptographic protection.
  Use `clear` or `replace` for positions where linkage is unnecessary.
- There is no way back: no mapping table, no key escrow, no undo.

A message this crate has redacted is a message with less in it, which is
progress, and is not the same thing as a safe one.

## Documentation

| Where | What |
| ----- | ---- |
| [`spec/`](spec/index.md) | the normative specification — one file per section, rules `D1`–`D28` |
| [`docs/usage/`](docs/usage/index.md) | the walk-through |
| [`docs/policies/`](docs/policies/index.md) | the policy format, the actions, the built-in tables |
| [`docs/api/`](docs/api/index.md) | every public item |
| [`docs/faq/`](docs/faq/index.md) | the questions the rest raise |
| [`examples/`](examples/README.md) | runnable programs that assert their own results |
| [`AGENTS.md`](AGENTS.md) | how to change this code |

## Development

```sh
cargo test                                  # unit, integration, and doc tests
cargo clippy --all-targets -- -D warnings   # lint
cargo fmt --check                           # format
cargo rustdoc --lib -- -D warnings -D missing-docs # every public item documented
```

All four are clean on `main` and must stay that way. Behavioural changes
start in [`spec/`](spec/index.md) — see
[`AGENTS/spec-driven-development.md`](AGENTS/spec-driven-development.md).

Every message in this repository is **synthetic**, and must stay that way:
a repository about redaction is exactly where somebody would be tempted to
commit a real one. See [`AGENTS/safety.md`](AGENTS/safety.md).

## See also

- [`er7`](https://github.com/er7-rust/er7-rust/tree/main/er7) — parse,
  query, edit, and write ER7. Its logic, `er7-core`, is the layer underneath
  this one.
- [`serde-er7`](https://github.com/er7-rust/er7-rust/tree/main/serde-er7) —
  Serde support for the same value tree.
- [`hl7-2-from-er7-into-xml`](https://crates.io/crates/hl7-2-from-er7-into-xml) and
  [`hl7-2-from-er7-into-json`](https://crates.io/crates/hl7-2-from-er7-into-json) — the HL7
  v2.5 dictionary layer.

The whole family, and the boundary between the layers, is at
<https://er7-rust.github.io/ecosystem/>; this crate's own tutorial is at
<https://er7-rust.github.io/er7-redact/>.

## Contributing, conduct, and security

The workspace-level documents at the repository root cover this crate,
deliberately — one copy cannot drift:
[CONTRIBUTING.md](https://github.com/er7-rust/er7-rust/blob/main/CONTRIBUTING.md)
(including how to report a problem without pasting patient data),
[CODE_OF_CONDUCT.md](https://github.com/er7-rust/er7-rust/blob/main/CODE_OF_CONDUCT.md),
and
[SECURITY.md](https://github.com/er7-rust/er7-rust/blob/main/SECURITY.md).

## License

MIT OR Apache-2.0 OR BSD-3-Clause OR GPL-2.0-only OR GPL-3.0-only OR OGL-UK-3.0 OR CC-BY-SA-4.0 — see
[LICENSE.md](LICENSE.md).

---

HL7®, and FHIR® are the registered trademarks of Health Level Seven
International and their use of these trademarks does not constitute an
endorsement by HL7.
