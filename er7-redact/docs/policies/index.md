[er7-redact](../../index.md) → docs → policies

# Policies

A reference for the policy file format and the four built-in policies. The
normative text is [spec §5](../../spec/05-built-in-policies/index.md) and
[§6](../../spec/06-policy-file-format/index.md); this page is the working
copy.

## The file format

One rule per line: a path, whitespace, an action.

```
# de-identify.policy

PID-3.1  pseudonym          # keep linkage, lose the record number
PID-5    replace REDACTED
PID-7    year               # a birth date reduced to its year
PID-11   clear
PID-19   null               # tell the receiver to clear its copy
NTE-3    clear
```

- Save the file with LF or CRLF line endings. Any other line break, such as a
  lone carriage return, is an error, because it could hide a rule.
- Blank lines are ignored.
- `#` starts a comment, on its own line or after a rule. It also ends an
  action's argument, so replacement text cannot contain a `#`.
- Rules apply **in order**, and order is significant.
- Four reserved first words — `accept`, `reject`, `unrecognised`, and
  `known-values` — set what the policy does by default rather than naming
  a position.

## The actions

| Written | `PATID1234` becomes | Use for |
| ------- | ------------------- | ------- |
| `keep` | `PATID1234` | **accepting** a position, so a rejecting posture leaves it alone |
| `clear` | | an address, a phone number, anything a placeholder would not help |
| `null` | `""` | telling a receiver to **clear its stored value** |
| `replace` | `REDACTED` | shorthand for `replace REDACTED` |
| `replace NOT ON FILE` | `NOT ON FILE` | a name, where a placeholder reads better than a blank |
| `mask` | `*********` | shorthand for `mask *` |
| `mask X` | `XXXXXXXXX` | a value whose length is wanted and whose content is not |
| `first 4` | `PATI` | a fixed-width prefix |
| `year` | | a birth date reduced to its year (`19610615` → `1961`); anything not written year-first is cleared |
| `last 4` | `1234` | an account number reduced to the digits a human matches on |
| `pseudonym` | `11a9d74f8a6a54a7` | an identifier that must stay linkable |

Action names are case-insensitive; replacement text is taken as written.
`first 0` and `last 0` are legal, and mean the same as `clear`.

**A policy file and a quoted inline rule treat `#` differently.**
In a file, `PID-3.1 mask #` starts a comment after `mask` and uses
the default `*`. With `-r 'PID-3.1 mask #'`, the mask is literally
`#`. The latter shows up as `<unwritable>` in `--show-policy`. Choose
a character such as `X` if the policy needs to round-trip through a file.

### `clear` versus `null`

| Action | Writes | A receiver reads it as |
| ------ | ------ | ---------------------- |
| `clear` | nothing | "the sender said nothing about this" — leave the stored value alone |
| `null` | `""` | "the sender is clearing this" — **delete** the stored value |

`clear` is almost always what redaction means. Use `null` only when the
policy really is meant to say "this system must not hold this value".

## Accept by default versus reject by default

Every policy is one of the two, and says which on its last lines.

**Accept by default** — redact what is listed, leave everything else:

```
PID-5  replace REDACTED
PID-7  year

accept
unrecognised  refuse
known-values  on
```

**Reject by default** — redact everything, and `keep` becomes the
interesting rule:

```
MSH    keep
OBX-2  keep
OBX-3  keep
OBX-5  keep

reject        replace REDACTED
unrecognised  mask *
known-values  on
```

The posture always runs last, wherever its line appears in the file. A
file that states no posture accepts by default; `reject keep` is legal and
means `accept`.

### A reject beats an accept

A `keep` rule **accepts** the position it names; a rule with any other
action **rejects** it. Where a position is named by both, the rejecting
rule wins — **whichever order they are in**, and at whatever depth:

```
PID    replace REDACTED   # rejecting the segment...
PID-5  keep               # ...does not carve the name back out
```

A field in both lists is a policy somebody got wrong, and redacting it is
the direction that fails safely: a value redacted by mistake costs a
policy edit, and a value left behind by mistake cannot be recalled.

Note that `keep` **exempts a position from the posture**; it does not undo
an earlier rule. Rules run in order against the message as it stands, so
once a value has been replaced there is nothing to restore it from.

A `keep` naming a whole segment is not narrowed by the posture: `MSH keep`
accepts every leaf of the header, including ones the policy's author never
saw. Only a reject rule reaches back into it.

### A payload that is not ER7

Input that does not parse has no positions in it, so no rule and no
posture can speak to it. The `unrecognised` line says what happens
instead:

| Written | Effect |
| ------- | ------ |
| `unrecognised refuse` | the run fails and writes nothing — the fail-closed default for a policy file, and for the CLI |
| `unrecognised pass` | the payload is written out byte for byte |
| `unrecognised mask *` | the payload is masked whole; any action works here |

Only the first payload of an input can be unrecognised: messages are split
at their headers, so junk after a message arrives as a segment of it.

### Values found elsewhere

A patient name removed from `PID-5` is often still sitting in `NTE-3`:
"spoke with Mrs Everywoman about the result." Every policy also sweeps for
this, on by default: a value a rule found at a named position is redacted
wherever else it turns up, case-insensitively and only as a whole word (so
a surname `Wood` does not catch the `Wood` inside `Woodward`). A
`keep` rule contributes no value to the sweep. A rejecting default already
handles every unnamed position, so its output receives no further sweep.

The following examples use a rule that replaces the named field. The
rule always replaces that field. A note containing the value may survive.

| Value in the field | What happens in a note |
| --- | --- |
| `AB-AB` | The last `AB-AB` in `XAB-AB-AB` has word boundaries on both sides. The rule applies to the whole note. |
| `CAFÉ` | `«café»` matches when both accents use a single character. An `e` followed by a combining acute accent survives. The sweep preserves the distinction between the two spellings. |
| `ΑΒΓΣ` | Greek `Σ`, `σ` and `ς` compare alike. `ΑΒΓΣ.a` matches because the period ends the word. `ΑΒΓΣa` survives because the letter continues the word. |
| `İX` | Lowercasing produces three Unicode scalar values (`i`, combining dot above, and `x`). That meets the three-scalar minimum. The dotted spelling matches and plain `ix` survives. |
| `示例` | This two-scalar value falls below the minimum. Even an exact repeat in the note survives. |
| `示例甲` | `«示例甲»` matches. A letter touching either end, as in `前示例甲` or `示例甲後`, prevents a match. |

Name a free-text field explicitly when it must be cleared regardless of
spelling, length, or surrounding text.

The match affects the **whole leaf**. The sweep normally uses the
action that changed the named value. For `first N` and `last N`, it
uses `replace REDACTED` to avoid retaining part of a note.

To disable the sweep, include this line in the policy file.

```
known-values off
```

`--show-policy` prints three default lines covering the posture
(`accept` or `reject`), unrecognised payloads, and known values.
See [spec §2.10](../../spec/02-redaction-model/index.md).

## The built-in policies

### `patient_identifiers` — the default

Seventy-seven positions across seven segments. The full table with a reason
per action is [spec §5.1](../../spec/05-built-in-policies/index.md); in
summary:

| Segment | Covers |
| ------- | ------ |
| `PID` | patient and account identifiers, names, birth and death dates, address, county, phones, SSN, driver's licence, mother's identifier, birth place |
| `NK1` | next of kin and contact person names, mother's maiden name, addresses, phones, identifiers, organization name, birth date and place, SSN |
| `PV1` | preadmit, visit, and alternate visit numbers, attending, referring, consulting, admitting, and other providers, admit and discharge dates (to the year) |
| `GT1` | guarantor number, names, address, phones, birth date and place, SSN, mother's maiden name, employer, employee ID, contact person |
| `IN1` | insured's name, birth date, address, policy number, identifier |
| `IN2` | insured's employee ID, SSN, member number, home phone |
| `MRG` | prior patient, account, and visit identifiers, prior name |

Identifier rules name the field's **first component** — `PID-3.1`, not
`PID-3` — so that the assigning authority and identifier type beside it
survive, and the message still looks like the interface it came from.

Write it out to a file to see it all, and to pin it:

```sh
er7-redact --show-policy > de-identify.policy
```

### `all_but_the_header` — the other posture

```
MSH  keep

reject        replace REDACTED
unrecognised  refuse
known-values  on
```

The default replaces text below the header with `REDACTED`, including
text in local `Z` segments. Add `keep` rules for what a test needs.
Empty and explicit-null leaves stay as sent.

Non-standard segment labels can also contain sender text. When a label
needs a placeholder, the redactor skips names reserved by rules or kept
by another segment. For example, if a custom action preserves an existing
`REDACTED` label, the placeholder starts at `REDACTED2`. This keeps
`REDACTED[1]` pointing to the original segment.

### `accept_all` and `reject_all` — the bare postures

No rules, and no knowledge of HL7® at all. `accept_all` redacts nothing and
passes a payload it cannot parse through unchanged; `reject_all` redacts
everything it can reach — the header included, so the message stops being
routable — and masks such a payload whole.

They are the starting points, not the answers: `accept_all` is what you
build a policy on top of, and `reject_all` is `all_but_the_header` without
the one rule that keeps a message usable.

## Positions the default rules leave unnamed

The sweep can change any eligible unnamed text position, even a set ID.
If both `PID-3.1` and `OBX-1` contain `123`, the built-in policy
pseudonymizes both. The position `OBX-1` still appears in `--uncovered`.
A one-digit value cannot trigger a match.

| Position | Why not named | Reachable by value? |
| -------- | -------------- | -------------------- |
| `NTE-3`, `OBX-5`, other free text | a rule for the position could discard a whole note or observation | yes, if the value repeats one from a named position — see above |
| `PID-8`, `PID-10`, `PID-15`–`PID-17`, `PID-22` | sensitive, but not identifiers, and usually the point of the test. Quasi-identifiers in combination: in a small population, redact them too | only by coincidence |
| `MSH-3`–`MSH-6` | organisational rather than personal, and often what makes a message reproducible | only by coincidence |
| `Z` segments | local, so no position means anything a list could know | yes, same as free text |
| `PID-3.2` and other identifier check digits | one derived digit, not an identifier by itself; add a `clear` rule if your senders send it | no — too short |
| `GT1-47`, `MSH-8` | a coded contact reason, and the security field (some interfaces put a token there) | only by coincidence |
| other dates (`MSH-7`, `EVN-2`, `OBR-7`, `OBX-14`) | event times, usually the point of the test | only by coincidence |
| set IDs (`PID-1`, `OBX-1`) | ordinal numbers, not data | yes, if long enough to match a known value |

The default policy **does** name `PID-7`. Its `year` rule leaves the birth
year visible. Use `clear` where the year must also go.

`year` keeps a year only from a date written year-first, as HL7® v2 writes
one, and clears anything else
([spec §3.9](../../spec/03-actions/index.md#39-the-year-of-a-date)). A policy
file written from an earlier release still says `first 4`, which keeps
`0615` of `06151961`: change those lines to `year`.

## Reviewing a policy

A policy is a list of positions somebody wrote down. It removes the values
you name, in the positions you name, and reports what it did. Whether what
remains is safe to share is a judgement about your data set and its
recipients, and no library can make it for you.

## See also

- [`docs/usage/`](../usage/index.md) — the walk-through
- [`spec/05`](../../spec/05-built-in-policies/index.md),
  [`spec/06`](../../spec/06-policy-file-format/index.md) — the normative
  text
- [`samples/de-identify.policy`](../../samples/de-identify.policy) — a
  policy file that exercises every action

---

HL7®, and FHIR® are the registered trademarks of Health Level Seven
International and their use of these trademarks does not constitute an
endorsement by HL7.
