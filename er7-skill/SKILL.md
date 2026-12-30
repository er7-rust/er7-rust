---
name: er7-skill
description: Parse, query, edit, write, and redact HL7® v2 messages in the ER7 pipe-hat encoding using the er7-rust family of Rust crates (er7, serde-er7, er7-redact). Use when a task involves reading or building an HL7 v2 message in Rust, an ER7 or MLLP-stripped batch file, an HL7 path such as PID-5.1 or OBX[2]-5, giving a message tree Serde support, or removing patient detail from a message before it is logged, shared, or committed.
---

# er7-skill — work with ER7-encoded HL7® v2 messages in Rust

HL7® v2 messages travel as **ER7**: pipe-and-hat delimited text, six levels
deep (message, segment, field, repetition, component, subcomponent). This
skill is how to read, build, edit, and redact that text correctly with the
`er7-rust` crate family, rather than hand-rolling a `split('|')` that
quietly breaks on the first escaped delimiter or repeated field.

This skill is for **using** ER7 and this crate family, in any project.
It teaches the domain — what an ER7 message actually looks like, the
terms an HL7 message uses for its own parts, and where the sharp edges
are — with worked examples. If the task is instead *changing* the
`er7-rust` repository itself (its code, spec, or release process), that is
a different skill: `er7-rust-maintainer-skill`.

## Concepts and terminology

An ER7 message is one **message**, made of **segments** (one per line,
each starting with a three-letter name like `MSH` or `PID`), each holding
**fields** separated by `|`. A field can repeat (`~`), and each repetition
can hold **components** (`^`) and, below that, **subcomponents** (`&`). A
value lives only at the bottom of that tree, in a subcomponent; everything
above it is structure.

```
PID|1||12345^^^ACME^MR||SMITH^JOHN^Q||19800101|M
```

This is one segment, `PID`. Field 3 is `12345^^^ACME^MR`. Its five
components are the ID, two empty positions, the assigning authority
(`ACME`), and the identifier type (`MR`). Field 5 is `SMITH^JOHN^Q` — the patient's name, as
components family/given/middle. Nothing here repeats (`~`), so there is
only one occurrence of each field.

A few terms carry real weight once you start editing a message rather
than just reading it:

| Term | Means |
| ---- | ----- |
| **Delimiters** | Which characters mean field/repetition/component/subcomponent/escape. Declared by the message itself, in `MSH-1` and `MSH-2` — never assume `\|^~\&`, even though it is the HL7®-recommended default. |
| **Path** | The address of one value, e.g. `PID-5.1` (segment `PID`, field 5, component 1) or `OBX[2]-5` (the *second* `OBX` segment). |
| **Absent vs. empty vs. null** | Three different facts a field can carry — see the rules below. Getting this wrong is the single most common way integration code corrupts a clinical record. |
| **Escape sequence** | A `\F\`-style token inside a value that stands for a delimiter character, so the value can contain one without breaking the structure. |
| **Batch file** | Several messages concatenated, optionally wrapped in `FHS`/`BHS` (file/batch header) and `BTS`/`FTS` (trailer) segments that describe the *file*, not any message in it. |
| **Redaction** | Removing patient detail from a message *without changing its shape* — same segments, same fields, same delimiters, so downstream tooling that expects that shape still works. |

## The crates, and which one you want

| Crate | Adds | Reach for it when |
| ----- | ---- | ------------------ |
| [`er7`](https://docs.rs/er7/) | Parse, query, edit, and write ER7 text. No third-party dependencies; features `redact`, `serde`, `fake`, `cli` add the rest. | You need to read a value out of a message, build one, or write one back out — this is almost always the crate you want. |
| [`er7-redact`](https://docs.rs/er7-redact/) | Removes patient detail from a message without moving its shape, by a policy of HL7 paths and actions. | The message (or anything derived from it — a log line, a test fixture, a bug report) is about to leave the system it arrived in. |
| [`serde-er7`](https://docs.rs/serde-er7/) | `Serialize`/`Deserialize` for every `er7` type. | A message tree needs to cross a Serde boundary — JSON over HTTP, a config file, anything besides ER7 text itself. |

```sh
cargo add er7
cargo add er7-redact           # for the redaction recipe
cargo add serde-er7 serde_json # for the JSON recipe
```

None of these three know what a field *means* — no dictionary of segment
or data-type definitions, no message-structure grammars, no profile validation.
That is deliberate: the encoding is stable across every HL7 v2 release,
2.1 through 2.9, and a dictionary is version-specific. If a task needs
"what should `OBX-5` contain for this message type," that is a layer
above this skill, not a gap to patch here.

## The five rules that keep a message intact

Get these wrong and the code will compile, run, and quietly corrupt a
clinical record. Read them before writing anything that touches a
message's contents.

1. **The round trip is byte-for-byte.** `er7::parse(text)?.to_er7() ==
   text` for any canonical input. Never trim, normalize, case-fold, or
   "clean up" a value on the way in or out — a value that looks like
   whitespace might be data this crate cannot tell apart from noise.
2. **Distinguish absent, empty, and explicit null.** An absent field
   gives `None` from `segment.field(n)`. An empty field (`||`) is present
   and passes `is_empty()`. Both leave a stored value alone. An explicit
   null (`""`) means *clear this value*. Check `field.is_null()` and
   `!message.separators.is_delimiter('"')` together. Empty and null both
   decode to the empty string.
3. **Edit through `Subcomponent::set`, not by assigning `raw` directly.**
   `set` encodes delimiters on the way in — and starting in `er7 0.4`, it
   also encodes literal `""` as `\X2222\` so text never becomes an explicit
   null. To write an explicit HL7 null intentionally, assign
   `subcomponent.raw = er7::message::NULL.to_string()` (when `"` is not a delimiter).
   A raw `&` or `^` written straight into `raw` silently splits the value the
   next time the message is parsed, shifting every value after it.
4. **Nothing below the header can fail.** Unknown segments, ragged field
   counts, an odd number of components — all data, not errors. The only
   things `parse` rejects are a missing or unusable header. Use
   `message.validate()?` for an optional structural check after editing
   or deserializing a tree.
5. **A message is a clinical record about a real patient.** Never put a
   real message in a test fixture, a log statement, a bug report, or a
   commit — reproduce the shape with synthetic data instead
   (`SMITH^JOHN`, `MSG00042`, `444333222`). If a message must leave the
   system it arrived in for any reason, redact it first with
   `er7-redact` — and even then, remember pseudonyms are stable
   identifiers for linking records, not a security primitive.

## Quick recipes

The Rust blocks run in order inside a function that returns
`Result<(), Box<dyn std::error::Error>>`.

**Parse and query:**

```rust
let text = "MSH|^~\\&|LAB|ACME|EHR|CLINIC|20260815120000||ORU^R01|MSG9|P|2.5\r\
            PID|1||12345^^^ACME^MR||SMITH^JOHN^Q||19800101|M\r\
            OBX|1|NM|2093-3^Cholesterol^LN||187|mg/dL|||||F";

let mut message = er7::parse(text)?;
let last_name = message.query("PID-5.1")?;          // first match, decoded
let all_obx_values = message.query_all("OBX-5")?;    // every match
assert_eq!(last_name.as_deref(), Some("SMITH"));
assert_eq!(all_obx_values, ["187"]);
assert_eq!(message.query("PID-3.5")?.as_deref(), Some("MR"));
```

**Check field presence before decoding.**

```rust
let update = er7::parse("MSH|^~\\&|TEST\rPID|1||\"\"")?;
let pid = update.segment("PID").unwrap();
assert!(pid.field(4).is_none());
assert!(pid.field(2).unwrap().is_empty());
assert!(pid.field(3).unwrap().is_null() && !update.separators.is_delimiter('"'));
assert_eq!(update.query("PID-2")?, update.query("PID-3")?);
```

Already holding one `Segment` while iterating (say, every `OBX` in a
message)? `Segment::first_value` reads one field's first repetition and
subcomponent directly, treating an empty result as absent — no need to
re-query the whole message by path:

```rust
for obx in message.segments_named("OBX") {
    let observation_id = obx.first_value(3, 1, &message.separators); // Option<String>, e.g. "2093-3"
}
```

**Edit a value and write it back:**

```rust
let separators = message.separators;
message
    .segment_at_mut("PID", 1).unwrap()
    .field_mut(5).unwrap()
    .repetition_mut(1).unwrap()
    .component_mut(1).unwrap()
    .subcomponent_mut(1).unwrap()
    .set("O'BRIEN & SONS", &separators);

let out = message.to_er7();
assert_eq!(er7::parse(&out)?.query("PID-5.1")?.as_deref(), Some("O'BRIEN & SONS"));
```

**Split a batch file** (an `FHS`/`BHS`/`BTS`/`FTS`-wrapped file, or several
messages concatenated):

```rust
let batch_text = format!("{text}\r{text}");
let sources = er7::split_messages(&batch_text);
assert_eq!(sources.len(), 2);
for source in sources {
    let message = er7::parse(source)?;
    // Process one message.
}
```

For any `BufRead`, `er7::read_messages` assembles one message at a
time. Set a byte limit on untrusted input. Avoid logging parse errors
verbatim because `MissingHeader` includes sender text.

```rust
let reader = std::io::Cursor::new(batch_text); // or BufReader::new(file)
for source in er7::read_messages(reader).with_max_message_bytes(1_048_576) {
    let message = er7::parse(&source?)?;
    message.validate()?;
}
```

**Redact before sharing:**

```sh
er7-redact message.er7            # a redacted copy, same shape
er7-redact --report message.er7   # what changed: paths and actions, no values
er7-redact --uncovered message.er7 # positions no rule names, and not the message
```

By default `Policy::search_known_values` is `true`. When a rule changes
a leaf, the sweep looks for its original decoded value in untouched text
using case-insensitive whole-word matching. It skips values shorter than
three Unicode scalar values after lowercasing. Review what the policy
leaves in place before sharing anything. Turn the sweep off with
`Policy::search_known_values(false)`, or `known-values off` in a policy
file, for a policy that should only ever redact by position.

From Rust, `redact` edits the message in place and returns
`Result<Report, er7_redact::Error>`; on an error the message is unchanged:

```rust
let mut message = er7::parse(text)?;
let policy = er7_redact::Policy::patient_identifiers();
let report = er7_redact::Redactor::new(policy).redact(&mut message)?;
let safer = message.to_er7();
assert_eq!(message.query("PID-5.1")?.as_deref(), Some("REDACTED"));
```

`Redactor::uncovered(&message)` includes text-carrying leaves and
nonstandard segment names that no rule names. Paths can contain sender
text. Use `shareable_uncovered` or `redact_with_shareable_report` when
the segment names must be replaced with placeholders.

**Cross a Serde boundary (JSON):**

```rust
let message = serde_er7::Message::parse(&safer)?;
let json = serde_json::to_string(&message)?;
let back: serde_er7::Message = serde_json::from_str(&json)?;
assert_eq!(back.to_er7(), safer);
```

Hand-writing a JSON fixture instead of generating one? Parse it as
`serde_er7::Strict<serde_er7::Message>` rather than plain `Message`. Two
distinct wins, not one: a typo on a *required* key (`"feilds"` for
`"fields"`) already fails with the plain type, but only as a generic
"missing field `fields`" that never names the typo — `Strict<Message>`
reports `` unknown field `feilds` `` instead. A typo on the one *optional*
key this crate has (`separators.truncation`) is the case the plain type
genuinely hides: it silently defaults to `None`, with no error at all,
where `Strict<Message>` catches it.

## Command-line tools

The `er7` command is the `er7-cli` crate. Install it with
`brew install er7-rust/tap/er7` (macOS or Linux; no Rust needed), with `apt`
on Debian or Ubuntu (`https://er7-rust.github.io/apt`, signed with
`82BF111F447042D14B08AF68D2724C1A0E3153FD`; also provides `er7-redact`, see
`INSTALL.md`), or with `cargo install er7-cli` (any platform with Rust).
On Windows, `winget install er7` (awaiting Microsoft's review),
`choco install er7` (awaiting Chocolatey Community Repository submission and
review), and `scoop install er7-rust/er7` (awaiting bucket publication) are
not available yet. Use cargo until they are.
It also writes synthetic messages: `er7 fake`. Each run is different and names
its seed on standard error; `--seed` repeats it. The other command is
`cargo install er7-redact`:

```sh
er7 message.er7                       # outline: one line per value, labelled with its HL7 path
er7 -q PID-5.1 -q 'OBX[2]-5' file     # print values at paths (repeatable); "-" or no FILE reads stdin
er7 -n -t lf message.er7              # rewrite as canonical ER7 (terminator cr|lf|crlf)
er7 -m 2 batch.er7                    # use only the 2nd message of a batch
er7 -r message.er7                    # show text as sent, escapes undecoded
er7 --max-bytes 1048576 message.er7   # refuse input larger than BYTES bytes (also on er7-redact)
er7-redact -p policy -r RULE -k N -o out.er7 message.er7   # see `er7-redact --help` for policies, --show-policy
```

`--normalize` and `--query` are mutually exclusive. Run each binary with `--help` for the current option list.

## Troubleshooting

- **If `parse` fails**, check the first nonblank line for an `MSH`, `FHS`, or `BHS` header with usable delimiters. Segment terminators can be `\r`, `\n`, or `\r\n`.
- **A value comes back changed after a round trip**: something edited `raw` directly or normalized whitespace upstream; use `Subcomponent::set` and never trim.
- **A query returns nothing**: `query` is the first match; absent and empty are different. Use `query_all` and check `is_null()` / `is_empty()` explicitly.
- **Redaction missed a field**: run `er7-redact --uncovered` to list positions no rule names.
- **MSRV**: the crates track the repository toolchain policy (N-2); see each crate's `Cargo.toml` `rust-version`.

## Where to look next

Each crate ships its own tutorial-style docs and a spec that is the
single source of truth for its behaviour — read the crate's own
documentation before guessing at an edge case:

- <https://docs.rs/er7/> — full API reference, generated from the source
- <https://er7-rust.github.io/> — worked examples for the format, paths,
  escapes, the CLI, and the ecosystem as a whole
- <https://github.com/er7-rust/er7-rust> — source, specs (`spec/` in each
  crate directory), and runnable `examples/` (`cargo run -p er7-core --example parse_a_message`)
- `docs/getting-started`, `docs/cli-paths`, `docs/redaction-review`, `docs/core-dependencies`, `docs/which-crate`, `docs/hl7-v2-for-rust-developers`, and `docs/glossary` in the repo

---

HL7®, and FHIR® are the registered trademarks of Health Level Seven
International and their use of these trademarks does not constitute an
endorsement by HL7.
