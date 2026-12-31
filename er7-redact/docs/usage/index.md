[er7-redact](../../index.md) → docs → usage

# Usage

A walk-through using synthetic fixtures. The
normative rules are in [`spec/`](../../spec/index.md); this page explains
and illustrates them. Run the Rust blocks in order inside a function
returning `Result<(), Box<dyn std::error::Error>>` from the `er7-redact`
directory. The examples use the files under `samples/`.

## 1. The shortest useful thing

```rust
use er7_redact::{Policy, Redactor};

let text = std::fs::read_to_string("samples/adt_a08.er7")?;
let mut message = er7::parse(&text)?;
let report = Redactor::new(Policy::patient_identifiers()).redact(&mut message)?;

assert_eq!(message.query("PID-5.1")?.as_deref(), Some("REDACTED"));
assert_eq!(message.query("PID-7")?.as_deref(), Some("1961"));
```

The redactor edits the message in place and returns a record of its
edits. `Redactor::default()` uses this policy and the default pseudonym key.

Compare `--report` (§7) with `--uncovered` (§5) on the original fixture.
An unnamed position may still change when the known-value sweep (§8)
matches text there or when the policy rejects unnamed values.

On the command line, start with a synthetic fixture:

```sh
er7-redact samples/adt_a08.er7 > redacted.er7
er7-redact --report samples/adt_a08.er7   # what would change, and nothing else
```

Pass `--max-bytes <BYTES>` to cap input size when piping untrusted streams
(spec [§10](../../spec/10-command-line-interface/index.md)).

For a bug first observed in real input, recreate the relevant structure
with invented values before posting it to an issue or committing a test —
never attach or commit a redacted real message.

## 2. What just happened

The [built-in policy](../policies/index.md#the-built-in-policies) names
77 positions across `PID`, `NK1`, `PV1`, `GT1`, `IN1`, `IN2`, and `MRG`.
Here are four examples from `samples/adt_a08.er7`.

| Went in | Came out | Action |
| ------- | -------- | ------ |
| `PID-3[1].1` `PATID1234` | `11a9d74f8a6a54a7` | `pseudonym` |
| `PID-5` `JONES^WILLIAM^A^III` | `REDACTED^REDACTED^REDACTED^REDACTED` | `replace` |
| `PID-7` `19610615` | `1961` | `year` |
| `PID-11` `1200 N ELM STREET^^GREENSBORO^NC^27401-1020` | `^^^^` | `clear` |

What did **not** happen matters as much:

- the message still parses, and every field still counts to the same
  place — `PID-3.4` is still the assigning authority;
- `PID-8` stays `M` in this fixture. The policy leaves this position
  unnamed. A sender can use other fields in ways the policy cannot predict.
- nothing was added: a rule for a field the message does not carry did
  nothing at all.

## 3. Saying what you want

A policy is an ordered list of rules. Build one in Rust:

```rust
use er7_redact::Action;

let policy = Policy::accept_all()
    .with("PID-3.1", Action::Pseudonym)?
    .with("PID-5", Action::redacted())?
    .with("PID-7", Action::Year)?
    .with("NTE-3", Action::Clear)?;
```

To load rules from a file, read the supplied sample. It includes
additional rules and covers a different set of positions.

```rust
let file_policy = Policy::parse(&std::fs::read_to_string("samples/de-identify.policy")?)?;
assert!(file_policy.rules.len() > policy.rules.len());
```

The paths are `er7`'s, so everything that notation does works here: `OBX-5`
covers every `OBX` in the message, `PID-13[2]` names one repetition, and
`PID-5.1` reaches one component.

The [nine built-in actions](../../spec/03-actions/index.md) are `keep`,
`clear`, `null`, `replace`, `mask`, `first`, `last`, `year`, and `pseudonym`. A
tenth, [`Action::custom`](../../spec/03-actions/index.md#38-a-caller-supplied-action-d24),
runs your own function instead, for whatever the nine cannot express.

## 4. Starting from the built-in

To keep the crate's list and add to it, write it out and edit the file:

```sh
er7-redact --show-policy > de-identify.policy
$EDITOR de-identify.policy
er7-redact --policy de-identify.policy message.er7
```

This is also how a policy gets pinned: the built-in list may **grow** in a
minor release
([spec §13.3](../../spec/13-compatibility-and-versioning/index.md)), so a
repository that needs the exact same redaction next year should check the
file in.

In Rust, extend the current built-in list directly. This follows changes
to the list when you upgrade the crate.

```rust
let extended = Policy::patient_identifiers()
    .with("NTE-3", Action::Clear)?
    .with("OBX-5", Action::Clear)?;
assert_eq!(extended.rules.len(), Policy::patient_identifiers().rules.len() + 2);
```

## 5. When you do not trust the list

If the message is unfamiliar, invert the posture: **reject by default**,
and name what to accept.

```rust
let restricted = Policy::all_but_the_header()   // MSH kept; everything else rejected
    .with("OBX-2", Action::Keep)?
    .with("OBX-3", Action::Keep)?
    .with("OBX-5", Action::Keep)?;
let mut copy = er7::parse(&text)?;
Redactor::new(restricted).redact(&mut copy)?;
assert_eq!(copy.query("ZPD-1")?.as_deref(), Some("REDACTED"));
```

```sh
er7-redact --all-but-the-header message.er7
```

This covers unfamiliar fields in local `Z` segments. Review the retained
header separately. Keep `OBX-5` only if you intend to preserve observation
values, which can include free text.

A `keep` rule **accepts** the position it names; any other action
**rejects** it. Where a position is named by both, the reject wins,
whichever order the two rules are in — a field in both lists is a policy
somebody got wrong, and redacting it is the direction that fails safely.

`--reject-all` goes one step further and takes the header too, which
leaves the message unroutable; it is rarely what you want on a message,
and is the posture to reach for when nothing about the input is trusted.

Under either posture, `--uncovered` (or `Redactor::uncovered` in Rust,
[spec §2.9](../../spec/02-redaction-model/index.md)) lists unnamed text
positions in the input. It also lists a non-standard segment name
that no rule names, as a row with no field (`<segment-label-1>[1]`): the
name itself may be sender text, such as a line broken off a note.

```sh
er7-redact --uncovered message.er7
```

## 6. Keeping the message joinable

If a test needs two occurrences of an identifier to remain linkable,
`pseudonym` supplies a stable stand-in.

```rust
let redactor = Redactor::new(Policy::patient_identifiers()).with_key(20260815);
assert_eq!(redactor.key(), 20260815);
```

Every message redacted with that key maps `PATID1234` to the same token.
Pseudonyms are deterministic for a given key and decoded value. A
different key changes every pseudonym, but that gives no assurance that two
data sets cannot be linked: the fields left in place, such as dates,
codes, and free text, can still join them.

The [pseudonym](../../spec/07-pseudonyms/index.md) exposes equality
and offers no cryptographic protection. Use `clear` or `replace` when
you do not need linkage.

## 7. Checking the work

```rust
for change in &report.changes {
    println!("{} {}", change.path, change.action);
}
```

Each row records one edit. Two edits to the same position can cancel
each other out. In a batch, check the expected paths under **each**
`# message N` heading. A message with no edits still has a heading.
Review comments about unrecognised payloads separately. The
[FAQ](../faq/index.md) shows a batch where only the second message changed.

You can pass a path with a standard segment ID to `er7 --query` to
inspect the result. The CLI replaces non-standard IDs with numbered
labels such as `<segment-label-1>` because the sender can put arbitrary
text there. These labels cannot be queried
([spec §10.3](../../spec/10-command-line-interface/index.md), D26).
In Rust, `redactor.redact_with_shareable_report(&mut message)` applies
the same labels. The ordinary `redact` report retains the original IDs.

The command warns about a suspect segment name such as `PDI` when it
occurs nowhere in the batch. A missing field in a present segment gives
no warning. It also warns about a segment sent as ` PID` or `pid`, which no
`PID` rule reaches. Check the report even when standard error is empty.
It warns, too, about an option that can do nothing, such as `--terminator` with
`--report`.

## 8. What this does not do

- The [known-value sweep](../../spec/02-redaction-model/index.md#210-known-values-wherever-they-appear-d23)
  looks for whole-word matches of qualifying values changed by rules.
  It can replace a whole note containing a repeated name. A name found
  only in a note can survive the built-in policy. Name that position
  explicitly or reject unnamed values by default.
- It does not tell you the result is de-identified. That is a judgement
  about a whole data set, made by a person who is accountable for it.
- It does not go back. There is no mapping table and no undo.

## See also

- [`docs/policies/`](../policies/index.md) — the file format and the
  built-in tables in full
- [`docs/api/`](../api/index.md) — every public item
- [`docs/faq/`](../faq/index.md) — the questions this page raises
- [`examples/`](../../examples/README.md) — the same ground as runnable
  programs
