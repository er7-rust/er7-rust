[`er7-redact` specification](../index.md) — section 5 of 17. Section
numbers (§5.x) are stable and cited from code, tests, and commit messages.

# 5. Built-in policies

Implemented in `src/policy.rs`.

There are four, and they are the only way to make a `Policy`: a policy
cannot exist without a posture ([§2.6](../02-redaction-model/index.md)), so
there is no `Policy::new` and no `Policy::default` to make one without
saying which posture is meant.

| Policy | Posture | Rules | Unrecognised payload |
| ------ | ------- | ----- | -------------------- |
| [`accept_all()`](#56-policyaccept_all-and-policyreject_all) | accept | none | pass |
| [`reject_all()`](#56-policyaccept_all-and-policyreject_all) | reject `replace REDACTED` | none | `mask *` |
| [`patient_identifiers()`](#51-policypatient_identifiers) | accept | the curated table below | refuse |
| [`all_but_the_header()`](#52-policyall_but_the_header) | reject `replace REDACTED` | `MSH keep` | refuse |

All four also search for a known value wherever else it appears
([§2.10](../02-redaction-model/index.md)) — `search_known_values` defaults
to on, and none of the four turns it off. `accept_all()` and a rejecting
posture both make it moot in practice: the first has no rules to collect
a known value from, and the second has already redacted everywhere the
sweep would look.

The first two are the bare postures, and carry no knowledge of HL7® at all.
The last two are **curated**: somebody wrote down a list. **Both are a
starting point, not a compliance certification [D14]** — read
[§5.5](#55-what-these-policies-do-not-do-d14) before relying on either.

## 5.1 `Policy::patient_identifiers()`

What the CLI uses when no policy is given, and what
`Redactor::default()` applies. It names the positions that carry a
**patient identifier** in the seven segments that carry them across HL7
v2 releases (`PID`, `NK1`, `PV1`, `GT1`, `IN1`, `IN2`, and `MRG`).

An identifier rule names the field's **first component** — `PID-3.1`, not
`PID-3` — because that component is the ID number itself. The assigning
authority and identifier type beside it (`^^^ADT1^MR`) describe the
interface rather than the patient, and a message that keeps them still
looks like the one it came from, which is most of what makes it useful as
test data. Everything else names the whole field.

There is deliberately no `Policy::default()`. An empty default would
silently redact nothing and a curated one would silently redact seventy-seven
positions; a redaction crate can afford neither surprise, so a caller
names the policy they mean.

It **accepts by default**: a position this table does not name is left as
it is, unless it happens to repeat a value the table *did* find elsewhere
— `search_known_values` is on by default on every built-in policy, this
one included ([§2.10](../02-redaction-model/index.md)). That reach is by
**value**, not position, so it is not something to rely on for any
identifier that never turns up at a named position in the first place.
[§5.4](#54-what-the-default-policy-does-not-name--and-what-still-reaches-it) is the
list of what accepting by default still means in practice.

### PID — patient identification

| Path | Field | Action | Why this action |
| ---- | ----- | ------ | --------------- |
| `PID-2.1` | Patient ID | `pseudonym` | an identifier; linkage across messages is usually wanted |
| `PID-3.1` | Patient identifier list | `pseudonym` | the identifier everything else joins on |
| `PID-4.1` | Alternate patient ID | `pseudonym` | as `PID-3.1` |
| `PID-5` | Patient name | `replace REDACTED` | a blank name reads as a parsing bug; a placeholder does not |
| `PID-6` | Mother's maiden name | `replace REDACTED` | a classic knowledge-based authenticator |
| `PID-7` | Date of birth | `first 4` | the year is usually what a test needs; the day is what identifies |
| `PID-9` | Patient alias | `replace REDACTED` | as `PID-5` |
| `PID-11` | Patient address | `clear` | no placeholder is meaningful for an address |
| `PID-12` | County code | `clear` | geography narrows a population fast |
| `PID-13` | Home phone | `clear` | directly contactable |
| `PID-14` | Business phone | `clear` | as `PID-13` |
| `PID-18.1` | Patient account number | `pseudonym` | an identifier, and often a join key |
| `PID-19` | Social security number | `clear` | the single most re-identifying value in the message |
| `PID-20` | Driver's licence number | `clear` | as `PID-19` |
| `PID-21.1` | Mother's identifier | `pseudonym` | identifies a second person |
| `PID-23` | Birth place | `clear` | as `PID-12` |
| `PID-29` | Death date and time | `first 4` | as `PID-7` |
| `PID-40` | Patient telecommunication information | `clear` | directly contactable (v2.7+) |

### NK1 — next of kin

| Path | Field | Action |
| ---- | ----- | ------ |
| `NK1-2` | Name | `replace REDACTED` |
| `NK1-4` | Address | `clear` |
| `NK1-5` | Phone number | `clear` |
| `NK1-6` | Business phone number | `clear` |
| `NK1-12.1` | Next of kin's employee number | `pseudonym` |
| `NK1-13` | Organization name | `replace REDACTED` |
| `NK1-16` | Date/time of birth | `first 4` |
| `NK1-26` | Mother's maiden name | `replace REDACTED` |
| `NK1-30` | Contact person's name | `replace REDACTED` |
| `NK1-31` | Contact person's telephone number | `clear` |
| `NK1-32` | Contact person's address | `clear` |
| `NK1-33.1` | Next of kin's identifiers | `pseudonym` |
| `NK1-37` | Contact person's social security number | `clear` |
| `NK1-38` | Next of kin's birth place (v2.5.1+) | `clear` |
| `NK1-40` | Next of kin's telecommunication information (v2.7+) | `clear` |
| `NK1-41` | Contact person's telecommunication information (v2.7+) | `clear` |

### PV1 — patient visit

| Path | Field | Action |
| ---- | ----- | ------ |
| `PV1-5.1` | Preadmit number | `pseudonym` |
| `PV1-7` | Attending doctor | `replace REDACTED` |
| `PV1-8` | Referring doctor | `replace REDACTED` |
| `PV1-9` | Consulting doctor | `replace REDACTED` |
| `PV1-17` | Admitting doctor | `replace REDACTED` |
| `PV1-19.1` | Visit number | `pseudonym` |
| `PV1-44` | Admit date/time | `first 4` |
| `PV1-45` | Discharge date/time | `first 4` |
| `PV1-50.1` | Alternate visit ID | `pseudonym` |
| `PV1-52` | Other healthcare provider | `replace REDACTED` |

Clinician names are not patient identifiers, but a small enough care team
identifies a patient as surely as a name does, and they are the values
most often objected to in a shared message.

### GT1 — guarantor

| Path | Field | Action |
| ---- | ----- | ------ |
| `GT1-2.1` | Guarantor number | `pseudonym` |
| `GT1-3` | Guarantor name | `replace REDACTED` |
| `GT1-4` | Guarantor spouse name | `replace REDACTED` |
| `GT1-5` | Guarantor address | `clear` |
| `GT1-6` | Guarantor home phone | `clear` |
| `GT1-7` | Guarantor business phone | `clear` |
| `GT1-8` | Guarantor date of birth | `first 4` |
| `GT1-12` | Guarantor SSN | `clear` |
| `GT1-16` | Guarantor employer name | `replace REDACTED` |
| `GT1-17` | Guarantor employer address | `clear` |
| `GT1-18` | Guarantor employer phone number | `clear` |
| `GT1-19.1` | Guarantor employee ID number | `pseudonym` |
| `GT1-42` | Guarantor mother's maiden name | `replace REDACTED` |
| `GT1-45` | Contact person's name | `replace REDACTED` |
| `GT1-46` | Contact person's telephone number | `clear` |
| `GT1-51` | Guarantor employer's organization name | `replace REDACTED` |
| `GT1-56` | Guarantor birth place | `clear` |

### IN1 — insurance

| Path | Field | Action |
| ---- | ----- | ------ |
| `IN1-16` | Name of insured | `replace REDACTED` |
| `IN1-18` | Insured's date of birth | `first 4` |
| `IN1-19` | Insured's address | `clear` |
| `IN1-36` | Policy number | `pseudonym` |
| `IN1-49.1` | Insured's ID number | `pseudonym` |

### IN2 — insurance additional information

| Path | Field | Action |
| ---- | ----- | ------ |
| `IN2-1.1` | Insured's employee ID | `pseudonym` |
| `IN2-2` | Insured's social security number | `clear` |
| `IN2-61.1` | Patient member number | `pseudonym` |
| `IN2-63` | Insured's home phone number | `clear` |

### MRG — merge patient information

| Path | Field | Action |
| ---- | ----- | ------ |
| `MRG-1.1` | Prior patient identifier list | `pseudonym` |
| `MRG-2.1` | Prior alternate patient ID | `pseudonym` |
| `MRG-3.1` | Prior patient account number | `pseudonym` |
| `MRG-4.1` | Prior patient ID | `pseudonym` |
| `MRG-5.1` | Prior visit number | `pseudonym` |
| `MRG-6.1` | Prior alternate visit ID | `pseudonym` |
| `MRG-7` | Prior patient name | `replace REDACTED` |

## 5.2 `Policy::all_but_the_header()`

The other posture, curated: **reject by default** with `replace REDACTED`,
and one `keep` rule for the whole `MSH` segment so the message stays
routable and identifiable.

```
MSH  keep

reject        replace REDACTED
unrecognised  refuse
```

Use it when the message is unfamiliar, when it is full of `Z` segments
nobody has documented, or when the answer to "is there anything else in
here?" has to be "no" rather than "not that I listed". The cost is that the
result is no longer clinically meaningful: every code, every value, and
every timestamp below `MSH` reads `REDACTED`.

Add `keep` rules for the positions a test actually needs:

```rust
let policy = Policy::all_but_the_header()
    .with("OBX-2", Action::Keep)?   // value type
    .with("OBX-3", Action::Keep)?;  // observation identifier
```

The header exception is an ordinary accept rule, so an ordinary reject rule
overrides it (D19, [§2.4](../02-redaction-model/index.md)) — this redacts
the sending facility too, and everything else `MSH-3` and beyond carries:

```rust
let policy = Policy::all_but_the_header().with("MSH", Action::redacted())?;
```

`MSH-1` and `MSH-2` survive that, as they survive everything: they are the
delimiters themselves (D5,
[§4.4](../04-what-redaction-preserves/index.md)).

## 5.3 Why this crate may hold a field table at all

`er7` refuses to know what `PID-5` means (its R24), and that refusal is
the reason it is trustworthy at the bottom of a stack. This crate is a
layer above, and knowing which positions carry patient detail is precisely
the capability it exists to add. The table is:

- **explicit** — written out above, not inferred from a data dictionary;
- **narrow** — seven segments (`PID`, `NK1`, `PV1`, `GT1`, `IN1`, `IN2`,
  `MRG`), chosen because their identifier fields have been stable across
  v2 releases;
- **overridable** — every built-in policy is an ordinary `Policy` value
  that a caller can extend, edit, or ignore;
- **not authoritative** — see below.

## 5.4 What the default policy does not name — and what still reaches it

No position below is a rule's target, and none of that changed. What
changed is that a positional gap is no longer the same thing as an
untouched one: since [§2.10](../02-redaction-model/index.md) shipped, a
value the table *did* find at a named position is redacted wherever else
it repeats, `NTE-3` included. That reach is by exact, repeated **value**
— it catches `SMITH` in a note because `PID-5` already said `SMITH`
elsewhere in the same message. It does not catch an identifier that never
appears anywhere the table names, which is most of what free text still
carries: a phone number typed into a note, a relative's name that is
nowhere in `PID` or `NK1`, a diagnosis. The row below is honest about
that difference now.

| Position | Why not named | Still reachable by value? |
| -------- | -------------- | -------------------------- |
| `NTE-3`, `OBX-5` and other free text | identifiers hide in free text constantly, and no positional rule can find them | yes — a value repeated from a named position is caught ([§2.10](../02-redaction-model/index.md)); anything else in the note is not |
| `PID-8` (sex), `PID-10` (race), `PID-15` (language), `PID-16` (marital status), `PID-17` (religion), `PID-22` (ethnic group) | sensitive, but not identifiers, and the values a clinical test is usually about. They are also quasi-identifiers in combination: in a small population, redact them too | only by coincidence — these are short codes, not the kind of text a named position also holds |
| `MSH-3` to `MSH-6` (sending and receiving application and facility) | organisational, not personal — and a facility name is often what makes the message reproducible. It is also, in a small enough system, a quasi-identifier | only by coincidence |
| `Z` segments | local extensions, so no position means anything the crate could know. Rejecting by default is the answer here | yes, on the same terms as free text — a `Z` segment is still a leaf the sweep can reach |
| `PID-3.2`, and the check digit of every other identifier | one digit computed from the number, not an identifier by itself. It does narrow which numbers could have produced it, so add a `clear` rule where your senders populate it | no — too short |
| `GT1-47` (contact reason) | a coded reason for contacting that person, not who they are | only by coincidence |
| `MSH-8` (security) | a header field with no patient meaning in the standard. Some interfaces put a password, token, or user ID there; add a rule if yours does | only by coincidence |
| Dates and times not listed in [§5.1](#51-policypatient_identifiers), such as `MSH-7`, `EVN-2`, `OBR-7`, `OBX-14` | event times of the interface and the clinical record, and usually what a test is about. They are still dates tied to a patient | only by coincidence |
| `PID-1`, `OBX-1` and other set IDs | ordinal numbers, not data | no — too short to ever pass the three-character minimum ([§2.10](../02-redaction-model/index.md)) |

Redact free text explicitly where a policy needs more than the sweep
gives it, or reject by default ([§5.2](#52-policyall_but_the_header)),
which is the only posture that does not depend on a value having shown up
somewhere else first.

## 5.5 What these policies do not do [D14]

A curated policy ([§5.1](#51-policypatient_identifiers), [§5.2](#52-policyall_but_the_header))
is a list of positions someone wrote down. It is not:

- **a compliance determination.** Whether a data set is de-identified is a
  judgement about the whole set, its recipients, and what else they hold —
  not a property of one message, and not something a library can assert;
- **a match for your senders.** Field usage varies by interface. Run the
  `er7` CLI's outline over a real message and read what is actually in it
  before trusting any policy, including this one;
- **proof against inference.** A rare diagnosis, a timestamp, and a
  facility identify a patient with no name at all;
- **an age rule.** `first 4` keeps the year of a birth date (`PID-7`,
  `NK1-16`, `GT1-8`, `IN1-18`) whatever the patient's age. A year that shows
  someone is over 89 is itself identifying (the US HIPAA Safe Harbor
  method, for one, requires such ages to be aggregated), and the crate does
  no date arithmetic. Add a `clear` rule for those positions where such
  patients can appear;
- **leak-free by construction.** `Mask` preserves length. `First(4)` on a
  birth date preserves the year. `Pseudonym` preserves *equality*, which
  is the whole point of it and is also what makes a frequency analysis
  possible ([§7.3](../07-pseudonyms/index.md)).

The honest summary: this crate removes the values you name, in the
positions you name, and reports what it did. Everything else is yours.

## 5.6 `Policy::accept_all()` and `Policy::reject_all()`

The two bare postures, with no rules and no field table:

| | `accept_all()` | `reject_all()` |
| - | -------------- | -------------- |
| a leaf no rule names | is left alone | becomes `REDACTED` |
| the `MSH` header | untouched | redacted from `MSH-3` on |
| an unrecognised payload | passes through | is masked whole |
| redacts, on its own | nothing at all | everything it can reach |

`accept_all()` is the starting point for building a policy up rule by rule;
it is what `Policy::parse` starts from, and what the CLI applies `--policy`
and `--rule` on top of ([§10.2](../10-command-line-interface/index.md)). On
its own it is a no-op, and an honest one: it does not pretend to have
redacted anything, and it passes a payload it cannot parse through
unchanged rather than mangling it ([§2.8](../02-redaction-model/index.md)).

`reject_all()` is the strictest thing in the crate. It leaves no value
below `MSH-2` and no unrecognised payload legible, which also means it
leaves nothing routable: prefer
[`all_but_the_header()`](#52-policyall_but_the_header) unless the header
really is meant to go too.

---

HL7®, and FHIR® are the registered trademarks of Health Level Seven
International and their use of these trademarks does not constitute an
endorsement by HL7.
