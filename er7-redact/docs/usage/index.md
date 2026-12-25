[er7-redact](../../index.md) → docs → usage

# Usage

A walk-through using synthetic fixtures. The
normative rules are in [`spec/`](../../spec/index.md); this page explains
and illustrates them.

## 1. The shortest useful thing

```rust
use er7_redact::{Policy, Redactor};

let mut message = er7::parse(text)?;
let report = Redactor::new(Policy::patient_identifiers()).redact(&mut message)?;

println!("{}", message.to_er7());
println!("{report}");
```

Three lines, and the two things you get back are the redacted message and
a record of what changed. `Redactor::default()` is the same policy with the
default pseudonym key, for when there is nothing to configure.

**What this covers.** Redaction is positional. It changes the positions a
rule names, plus repeats of their values elsewhere while the known-value
sweep is on (§8). Everything else passes through unchanged: free text in
`NTE-3` or `OBX-5`, a site's own `Z` segments, an identifier in a field no
rule names. That holds unless the policy rejects by default (§5). Before
relying on a redaction inside your trust boundary, read what is left with
`er7-redact --uncovered samples/adt_a08.er7` (§7).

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

The [built-in policy](../policies/index.md#the-built-in-policies) named
seventy-seven positions across `PID`, `NK1`, `PV1`, `GT1`, `IN1`, `IN2`, and
`MRG`, and
applied an action to each:

| Went in | Came out | Action |
| ------- | -------- | ------ |
| `PID-3.1` `PATID1234` | `11a9d74f8a6a54a7` | `pseudonym` |
| `PID-5` `EVERYWOMAN^EVE^E` | `REDACTED^REDACTED^REDACTED` | `replace` |
| `PID-7` `19610615` | `1961` | `first 4` |
| `PID-11` `12 ELM ST^^BOSTON^MA^02101` | `^^^^` | `clear` |

What did **not** happen matters as much:

- the message still parses, and every field still counts to the same
  place — `PID-3.4` is still the assigning authority;
- `PID-8` (sex) and the `OBX` results are untouched, because they are not
  identifiers and they are usually the reason the message is being shared;
- nothing was added: a rule for a field the message does not carry did
  nothing at all.

## 3. Saying what you want

A policy is an ordered list of rules. Build one in Rust:

```rust
use er7_redact::{Action, Policy};

let policy = Policy::accept_all()
    .with("PID-3.1", Action::Pseudonym)?
    .with("PID-5", Action::redacted())?
    .with("PID-7", Action::First(4))?
    .with("NTE-3", Action::Clear)?;
```

…or read one from a file, which is what a team reviews in a pull request:

```
PID-3.1  pseudonym    # keep linkage, lose the record number
PID-5    replace REDACTED
PID-7    first 4
NTE-3    clear        # free text, where identifiers hide
```

```rust
let policy = Policy::parse(&std::fs::read_to_string("de-identify.policy")?)?;
```

The paths are `er7`'s, so everything that notation does works here: `OBX-5`
covers every `OBX` in the message, `PID-13[2]` names one repetition, and
`PID-5.1` reaches one component.

The [eight built-in actions](../../spec/03-actions/index.md) are `keep`,
`clear`, `null`, `replace`, `mask`, `first`, `last`, and `pseudonym`. A
ninth, [`Action::custom`](../../spec/03-actions/index.md#38-a-caller-supplied-action-d24),
runs your own function instead, for whatever the eight cannot express.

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

In Rust, the same thing without the file:

```rust
let policy = Policy::patient_identifiers()
    .with("NTE-3", Action::Clear)?
    .with("OBX-5", Action::Clear)?;
```

## 5. When you do not trust the list

If the message is unfamiliar, invert the posture: **reject by default**,
and name what to accept.

```rust
let policy = Policy::all_but_the_header()   // MSH kept; everything else rejected
    .with("OBX-2", Action::Keep)?
    .with("OBX-3", Action::Keep)?
    .with("OBX-5", Action::Keep)?;
```

```sh
er7-redact --all-but-the-header message.er7
```

This is the only way to cover a `Z` segment nobody has documented, and the
only honest answer to "is there anything else in there?".

A `keep` rule **accepts** the position it names; any other action
**rejects** it. Where a position is named by both, the reject wins,
whichever order the two rules are in — a field in both lists is a policy
somebody got wrong, and redacting it is the direction that fails safely.

`--reject-all` goes one step further and takes the header too, which
leaves the message unroutable; it is rarely what you want on a message,
and is the posture to reach for when nothing about the input is trusted.

Either way, `--uncovered` (or `Redactor::uncovered` in Rust,
[spec §2.9](../../spec/02-redaction-model/index.md)) answers the question
this section is really asking: it lists every leaf a rule never named, so
you can check a policy against a real message before trusting it, instead
of trusting the list on faith. It also lists a non-standard segment name
that no rule names, as a row with no field (`<segment-label-1>[1]`): the
name itself may be sender text, such as a line broken off a note.

```sh
er7-redact --uncovered message.er7
```

## 6. Keeping the message joinable

Clearing an identifier destroys the message as test data: nothing ties the
patient here to the same patient in the next message. `pseudonym` replaces
the identifier with a stable stand-in instead:

```rust
let redactor = Redactor::new(Policy::patient_identifiers()).with_key(20260815);
```

Every message redacted with that key maps `PATID1234` to the same token.
Pseudonyms are deterministic for a given key and decoded value. A
different key changes every pseudonym, but that gives no assurance that two
data sets cannot be linked: the fields left in place, such as dates,
codes, and free text, can still join them.

The cost is real and is worth reading before relying on it
([spec §7.3](../../spec/07-pseudonyms/index.md)): a pseudonym preserves
equality on purpose, and anyone who has the key can invert the mapping by
trying every candidate identifier. Use it inside your own trust boundary;
for data leaving it, `clear` or `replace`.

## 7. Checking the work

```rust
for change in &report.changes {
    println!("{} {}", change.path, change.action);
}
// PID[1]-3[1].1.1 pseudonym
// PID[1]-5[1].1.1 replace REDACTED
// PID[1]-7[1].1.1 first 4
```

Every path is fully qualified, so a row can be pasted straight into
`er7 --query` to see what is there now. And a report holds **no values** —
neither the old text nor the new. One part of a path is sender text,
though: the segment ID. A standard ID (`PID`, `ZP1`) is safe to share, but
a message can carry any ID, such as `ZSMITHJOHN`. The `er7-redact` CLI's
`--report` writes such an ID as `<segment-label-N>`
([spec §10.3](../../spec/10-command-line-interface/index.md), D26). Do the
same before pasting `change.path` from your own code into a ticket:
`er7_redact::shareable_path(&change.path, &message)` does it for you, and
`redactor.redact_with_shareable_report(&mut message)` returns a report that is
safe to paste as it is.

An empty report means nothing was found to redact. That is either good news
or a wrong policy, and the crate does not presume to say which; read it
before sharing the message. The command does warn on standard error when a
rule of yours names a segment that is nowhere in the input, since `PDI-5` may
be a mistyped `PID-5`, and when the whole policy redacts nothing, as an empty
file does.

## 8. What this does not do

- It does not find an identifier written into free text **on first
  mention**. `search_known_values` (on by default,
  [spec §2.10](../../spec/02-redaction-model/index.md)) redacts a value
  found at a named position wherever else it repeats, so `NTE-3` saying
  "spoke with Mrs Everywoman" is caught once `EVERYWOMAN` has shown up
  somewhere named — but a name that appears **only** in free text still
  survives every positional policy, and the only current answers are
  naming that position or rejecting by default.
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
