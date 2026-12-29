# er7-core

Parse, query, edit, and write HL7® v2 messages in the ER7 pipe-hat encoding.
This library has zero dependencies. Run `cargo add er7-core` to use it directly.
See [how to verify the dependency tree](../docs/core-dependencies/index.md).

```rust
let message = er7_core::parse("MSH|^~\\&|LAB\rPID|1||||EXAMPLE^ELI")?;
assert_eq!(message.query("PID-5.1")?.as_deref(), Some("EXAMPLE"));
```

The [`er7` facade](../er7/index.md) re-exports this API under `er7::`
and adds optional modules. The [`er7-cli` package](../er7-cli/index.md)
installs the command.

**[website](https://er7-rust.github.io/)**
•
**[documentation](https://docs.rs/er7-core/)**
•
**[source](https://github.com/er7-rust/er7-rust)**
•
**[crate](https://crates.io/crates/er7-core)**
•
**[email](mailto:joel@joelparkerhenderson.com)**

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
cargo add er7-core
```

The command-line tool is the separate [`er7-cli`](../er7-cli/index.md)
crate:

```sh
brew install er7-rust/tap/er7  # macOS or Linux; no Rust needed
cargo install er7-cli          # any platform with Rust
```

## Command line

From the `er7-core` directory, run `er7 samples/oru_r01.er7` to see the
whole outline. Pick a label and pass it back as a query. For example,
the second observation has a name and a value.

```console
$ er7 -q 'OBX[2]-3.2' -q 'OBX[2]-5' samples/oru_r01.er7
Triglycerides
102
```

Labels starting with `!` mark malformed segment names that a query cannot
address. See the [path tutorial](../docs/cli-paths/index.md) for an
example of a value that appears one field earlier than expected.

## Library

Run these snippets in order inside a function returning
`Result<(), Box<dyn std::error::Error>>`.

```rust
let text = "MSH|^~\\&|LAB|ACME|EHR|CLINIC|20260815081500||ORU^R01|MSG00042|P|2.5\r\
            PID|1||444333222^^^ACME^MR||EVERYWOMAN^EVE^E||19620320|F\r\
            OBX|1|NM|2093-3^Cholesterol^LN||187|mg/dL|||||F";

let mut message = er7_core::parse(text)?;

assert_eq!(message.control_id().as_deref(), Some("MSG00042"));
assert_eq!(message.query("PID-5.1")?.as_deref(), Some("EVERYWOMAN"));
assert_eq!(message.query("OBX-3.2")?.as_deref(), Some("Cholesterol"));

// What went in comes back out, byte for byte.
assert_eq!(message.to_er7(), text);
```

`query` returns the first match and `query_all` returns every one, so
`OBX-5` across a result with three observations gives three values.

Editing goes through `set`, which encodes delimiters on the way in, so a
value can never break the structure that holds it:

```rust
let separators = message.separators;
message
    .segment_at_mut("PID", 1).unwrap()
    .field_mut(5).unwrap()
    .repetition_mut(1).unwrap()
    .component_mut(1).unwrap()
    .subcomponent_mut(1).unwrap()
    .set("O'BRIEN & SONS", &separators);

assert!(message.to_er7().contains(r"O'BRIEN \T\ SONS"));
assert_eq!(message.query("PID-5.1")?.as_deref(), Some("O'BRIEN & SONS"));
```

There is a runnable program for each of these in
[`examples/`](examples/README.md), and a step-by-step walk-through in
[`docs/usage/`](docs/usage/index.md).

## What it does

- **Full hierarchy**: message, segment, field, repetition (`~`), component
  (`^`), subcomponent (`&`).
- **Delimiters from the message**: MSH-1 and MSH-2 are read, never assumed,
  including the truncation character HL7 v2.7 added. A message that uses
  `#*!?@` parses as happily as one that uses `|^~\&`.
- **Round trip, byte for byte**: canonical input is stored as it arrived and
  decoded only when you ask for a value, so a message survives a trip
  through this crate unchanged — unusual delimiters, unknown segments,
  empty positions, escape sequences, and all.
- **Escape sequences**: the whole vocabulary — `\F\ \S\ \T\ \R\ \E\`,
  `\Xdd..\`, `\H\`, `\N\`, `\Zdd..\`, `\Cxxyy\`, `\Mxxyyzz\`, `\.br\` — is
  tokenized and classified. The ones that stand for characters decode; the
  ones that describe presentation are preserved as written. See
  [`docs/escapes/`](docs/escapes/index.md).
- **HL7 paths**: `PID-5.1`, `OBX[2]-5`, `PID-13[2].1`, in either the
  `PID-5.1` or `PID.5.1` spelling. See
  [`docs/paths/`](docs/paths/index.md).
- **Absent, empty, and null** are three different answers, not one — the
  explicit `""` means *clear this value*, and losing that distinction
  corrupts patient records.
- **Batch files**: `FHS`/`BHS`/`BTS`/`FTS` envelopes are recognized and
  messages come out one at a time, as borrowed slices of the input
  (`split_messages`) or streamed from a `BufRead` without holding the
  whole file in memory (`read_messages`).
- **Parsing** requires a usable header. Unknown segments, local `Z`
  segments, and ragged field counts are preserved.
- **Structural checks** are optional. After editing or deserializing a
  tree, call [`Message::validate`](spec/05-value-tree/index.md#56-structural-validation)
  to check its delimiters, segment names, and raw leaf text.

## What it deliberately does not do

This crate is an **encoding, not a dictionary**. It does not know which
fields a segment has, what data type each carries, which message structures
exist, or what any code table means — all of that is version-specific and
belongs in a layer above. Profile validation and transport
(including MLLP framing) are separate concerns.

The one exception is a handful of `MSH` accessors — `message_code`,
`trigger_event`, `message_structure`, `control_id`, `version` — because
routing a message requires reading them and those positions have never
moved in any HL7 v2 release. The reasoning, and what was declined, is in
[spec §10](spec/10-msh-conveniences/index.md).

### The crate family

The [crate selector](../docs/which-crate/index.md) covers the facade,
redaction, Serde, synthetic messages, and command-line tools. The
[family table](spec/01-purpose-and-scope/index.md#131-where-the-rest-lives--the-crate-family)
lists their dependencies.

## Documentation

| Where | What |
| ----- | ---- |
| [`docs/usage/`](docs/usage/index.md) | tutorial: from a string to values, edits, and back |
| [`docs/paths/`](docs/paths/index.md) | HL7 path notation, in full |
| [`docs/escapes/`](docs/escapes/index.md) | escape sequences, with worked examples |
| [`docs/api/`](docs/api/index.md) | the complete public API surface |
| [`docs/faq/`](docs/faq/index.md) | frequently asked questions |
| [`examples/`](examples/README.md) | runnable programs, one concept each |
| [`spec/`](spec/index.md) | the normative specification — source of truth for behaviour |
| [`spec/02-er7-encoding/index.md`](spec/02-er7-encoding/index.md) | the ER7 format itself, independent of this crate |
| [`AGENTS.md`](AGENTS.md) | conventions and required checks for anyone, human or agent, changing this code |
| [`samples/`](samples/) | example messages: a lab result, an admission update with a `Z` segment, a batch file |

Rendered API docs are at <https://docs.rs/er7-core/>, or locally with
`cargo doc --no-deps --open`. The same material, presented for the web, is
at <https://er7-rust.github.io/>.

## Development

```sh
cargo test                                # unit, integration, and doc tests
cargo clippy --all-targets -- -D warnings # lint-clean
cargo fmt --check                         # formatting
cargo rustdoc --lib -- -D warnings -D missing-docs # every public item documented
cargo run -p er7-cli -- samples/oru_r01.er7 # try the CLI
cargo run --example parse_a_message       # try an example
```

Behavioural changes start in [`spec/`](spec/index.md), not in the code —
see
[`AGENTS/spec-driven-development.md`](AGENTS/spec-driven-development.md).

## Contributing, conduct, and security

The workspace-level documents at the repository root cover this crate,
deliberately — one copy cannot drift:
[CONTRIBUTING.md](https://github.com/er7-rust/er7-rust/blob/main/CONTRIBUTING.md)
(including how to report a problem without pasting patient data),
[CODE_OF_CONDUCT.md](https://github.com/er7-rust/er7-rust/blob/main/CODE_OF_CONDUCT.md),
and
[SECURITY.md](https://github.com/er7-rust/er7-rust/blob/main/SECURITY.md).
This crate's own [CONTRIBUTING.md](CONTRIBUTING.md) is a pointer at the
root one.

## License

Multi-licensed, so a downstream project can pick whichever fits: MIT,
Apache-2.0, BSD-3-Clause, GPL-2.0-only, GPL-3.0-only, OGL-UK-3.0, or CC-BY-SA-4.0. See
[LICENSE.md](LICENSE.md).

---

HL7®, and FHIR® are the registered trademarks of Health Level Seven
International and their use of these trademarks does not constitute an
endorsement by HL7.
