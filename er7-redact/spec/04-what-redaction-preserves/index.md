[`er7-redact` specification](../index.md) — section 4 of 17. Section
numbers (§4.x) are stable and cited from code, tests, and commit messages.

# 4. What redaction preserves

Implemented in `src/redact.rs`.

This is the section that makes the crate usable rather than merely
destructive. A redacted message has to survive everything that was going
to be done to the original.

## 4.1 The shape is preserved [D1]

Redaction edits leaf text and, in the cases described in §4.4, non-standard
segment labels. It preserves the following properties.

- the same segments are present in the same order;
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

Field 1 of a header segment (`MSH`, `FHS`, `BHS`) holds the field separator.
Field 2 of the first header declares the encoding characters (`er7` R8).
Neither a rule nor a posture changes these structural fields. A later
header's field 2 is ordinary sender text, as [§2.6](../02-redaction-model/index.md)
describes.

The segment name **as sent** determines how its fields are treated.
A rejecting posture or the sweep decodes escape sequences in a non-standard
name before looking up known values or applying an action, compares the
action's output against that decoded text so an unchanged value writes
and reports nothing (D10, D23), and re-escapes any replacement before
storing it ([§3.2](../03-actions/index.md)). A replacement needs a
placeholder if it is blank, starts with a UTF-8 byte order mark
(`'\u{feff}'`), has the standard three-character shape (`[A-Z][A-Z0-9]{2}`),
or matches a rule's segment ID or any original segment ID. The same
applies if its leading run of letters and digits is `MSH`, `FHS`, `BHS`,
`BTS`, or `FTS`.

The placeholder is the first of these that no rule names and no segment
retains:

| Action | Placeholders |
| ------ | ------------ |
| `mask C` | `C` eight times, then nine, then ten, … |
| `first N`, `last N` | `REDACTED`, `RE`, `A`, `B`, … `Z`, each cut to `N` characters |
| any other, or when none of those can be used | `REDACTED`, `REDACTED2`, `REDACTED3`, … |

The same action leaves its own placeholder alone, so a second pass changes
nothing (D10). The one exception is a `first` or `last` whose every
placeholder is taken. The length says nothing about the name that was there. A
retained name includes one left unchanged by a custom action or a known-value
match, even if it occurs later. Segments that need a placeholder for the same
action share it. Applying the same placeholder again
produces no report entry. The same collision check applies to a `null`
action on a segment name. If `""` is already a label, the new name uses
the placeholder. The action still writes explicit nulls to eligible leaves.

If redacting a segment's fields leaves the entire rendered line blank
(for example, an empty name under a whitespace field separator), the
redactor assigns the safe placeholder and records the change in the
report. The segment survives reparsing with its fields in place (D1).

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
