[`er7-redact` specification](../index.md) — section 4 of 17. Section
numbers (§4.x) are stable and cited from code, tests, and commit messages.

# 4. What redaction preserves

Implemented in `src/redact.rs`.

This is the section that makes the crate usable rather than merely
destructive. A redacted message has to survive everything that was going
to be done to the original.

## 4.1 The shape is preserved [D1]

Redaction rewrites **leaf text only**. After a redaction:

- the same segments are present, with the same names, in the same order;
- each segment has the same number of fields;
- each field has the same number of repetitions;
- each repetition has the same number of components;
- each component has the same number of subcomponents;
- the delimiter set is unchanged.

So every field number still counts to the same place. A test harness that
asserts on `PID-13[2]` finds that position afterwards; a message viewer
lines up the same way.

`Action::Null` is the sole exception in the tree, and it collapses on
purpose (D6, [§3.4](../03-actions/index.md)).

### The one thing writing out changes

Written back to text and read again, a redacted message has the same
segments and the same field numbering — always. Below the field, there is
one unavoidable difference, and it is HL7®'s rather than this crate's:

```
PID|1||9|X^Y          →   PID|1|||^          (PID-3 and PID-4 cleared)
```

`PID-4` kept both component positions, because the `^` between them is
still written. `PID-3` had one value, so clearing it leaves an empty
field — and an empty field, re-read, has no repetitions at all (`er7` R7).

The field still occupies its position, so nothing shifts and no path
resolves to the wrong place. And it is what a cleared value has to look
like: a redacted field that could still be told apart from a field the
sender left empty would be announcing that something had been removed.

## 4.2 No position is created [D2]

Redaction never lengthens a segment, a field, a repetition, or a
component. A rule for `PID-19` against a message whose `PID` stops at
field 18 does nothing at all — it does not pad the segment with empty
fields in order to have something to redact.

Two reasons. Padding changes what the message says: HL7 distinguishes a
field that was never sent from one sent empty, and inventing the latter is
a claim the sender never made. And padding is visible: a message that grew
eleven trailing pipes announces that something was redacted there, which
is the opposite of the point.

## 4.3 Empty stays empty, null stays null [D3, D4]

Before any action runs, two kinds of leaf are skipped:

| Leaf | Why it is skipped |
| ---- | ----------------- |
| empty (`\|\|`) | there is nothing to redact. Writing `REDACTED` into it would **invent** a value — and announce that a value used to be there, which is a disclosure in itself |
| explicit null (`\|""\|`) | the null is an instruction to the receiver, not patient data. Overwriting it turns "clear this value" into a value, which corrupts a record (the `er7` spec §5.3, R10) |

The skip is unconditional: it applies to rules and to the posture alike,
and to every action. An explicitly written `PID-5 replace REDACTED` still
leaves an empty `PID-5` empty.

`Action::Null` is no exception: a `null` rule naming a field, a
repetition, a component, or a subcomponent that holds no text writes
nothing and reports nothing. Writing `""` there would tell a receiver to
delete a stored value the sender never mentioned. A container holds text for
`Action::Null` only when at least one leaf beneath it is neither empty nor
an explicit null; a container holding only empty and explicit-null leaves is
left untouched, and any container that holds text anywhere beneath it is
collapsed as [§3.4](../03-actions/index.md) says.

A leaf spelled `""` is the explicit null **only where `"` is not one of the
message's delimiters**. Where it is (as the escape character, say), the
same two characters are ordinary sender text: rules, the posture, the
sweep, and `uncovered` treat them as text, and a `null` action aimed at
them fails closed (D25).

To *make* a position that carries text null, use `Action::Null`, which is the only way to
write one ([§3.3](../03-actions/index.md)).

## 4.4 The delimiters are untouchable [D5]

Fields 1 and 2 of a header segment — `MSH`, `FHS`, `BHS` — are the field
separator and the encoding characters (`er7` R8). They are structure, not
data, and neither a rule nor a posture ever changes them. A rule naming them is
accepted, applied to nothing, and reported as nothing.

Which fields are delimiters is decided by the segment name **as sent**. A
rejecting posture or the sweep may rewrite a non-standard name, and that
changes nothing about how the segment's fields are treated. A rewritten
name is never blank, never has the standard three-character segment ID shape
(`[A-Z][A-Z0-9]{2}`), never names an ID used by any rule in the policy or
present in the original message, and its leading run of letters and digits
is never `MSH`, `FHS`, `BHS`, `BTS`, or `FTS`: where the action would
produce one, the name uses the first unused placeholder in `REDACTED`,
`REDACTED2`, `REDACTED3`, …, skipping rule-named IDs and untouched
surviving segment IDs. If redacting a segment's fields leaves the entire
rendered segment line blank (for example, a whitespace or empty segment
name under a whitespace field separator), its name is replaced with that
safe placeholder and recorded in the report so the segment never vanishes
on reparse (D1). So the segment survives a reparse, with its fields where
they were.

A message whose `MSH-1` had been redacted would not parse; a message whose
`MSH-2` had been redacted would parse into different values. Both are
worse than the disclosure they would prevent, and neither field carries
patient detail in the first place.

## 4.5 An untouched message round-trips [D17]

If no rule and no posture names anything the message carries, then
`redact` leaves the tree exactly as it was, and writing it back reproduces
the input byte for byte — the `er7` round-trip guarantee (R16) carries
through unchanged.

More narrowly, and just as important: **a leaf no action touches is never
rewritten.** Its raw text is left as the sender wrote it rather than
decoded and re-encoded, so an escape sequence the crate does not
understand, or one spelled unusually, survives redaction intact.

## 4.6 What is not preserved

Stated plainly, so nobody is surprised:

- **The values.** That is the point.
- **Byte length.** `Replace` and `Pseudonym` change how long a value is.
  `Mask` does not, which is exactly why `Mask` leaks a little
  ([§5.5](../05-built-in-policies/index.md)).
- **Complete cross-field consistency.** By default the known-value sweep (D23,
  [§2.10](../02-redaction-model/index.md)) catches whole-word repeats of
  collected values in uncovered positions such as `NTE-3`, but reformatted,
  abbreviated, or sub-3-character copies can still survive — nothing positional
  or literal-matching replaces semantic NER.
- **Any way back.** There is no mapping table and no undo
  ([§1.3](../01-purpose-and-scope/index.md)).

---

HL7®, and FHIR® are the registered trademarks of Health Level Seven
International and their use of these trademarks does not constitute an
endorsement by HL7.
