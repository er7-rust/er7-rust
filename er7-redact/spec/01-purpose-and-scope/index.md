[`er7-redact` specification](../index.md) — section 1 of 17. Section
numbers (§1.x) are stable and cited from code, tests, and commit messages.

# 1. Purpose and scope

## 1.1 Purpose

Remove or mask patient detail from HL7® v2 messages in the **ER7**
pipe-hat encoding, **without breaking the message**. A redacted message
still parses, still carries its delimiters, and still has a value in every
position that had one before — so the tools downstream of it (an interface
engine, a test harness, a message viewer) behave the same way they did on
the original.

The crate is a **library first** and a command-line tool second. The
library is the contract; the CLI
([§10](../10-command-line-interface/index.md)) is a thin presentation layer
over it and adds no behaviour of its own.

The motivating job: removing patient detail from ER7 messages inside a
team's trust boundary — for staging feeds, internal troubleshooting, or
structural inspection — without distorting their shape. Public repositories,
issue trackers, and test suites still require synthetic fixtures rather than
redacted real messages.

## 1.2 In scope

| Capability | Section |
| ---------- | ------- |
| A policy: an ordered list of rules, each an HL7 path and an action | [§2](../02-redaction-model/index.md) |
| Two postures: accept by default, or reject by default | [§2.6](../02-redaction-model/index.md) |
| Nine built-in actions — keep, clear, null, replace, mask, first, last, year, pseudonym — plus a caller-supplied one | [§3](../03-actions/index.md) |
| Shape preservation, and the absent/empty/null contract | [§4](../04-what-redaction-preserves/index.md) |
| Four built-in policies, and the curated positions behind two of them | [§5](../05-built-in-policies/index.md) |
| A line-oriented policy file, readable and writable | [§6](../06-policy-file-format/index.md) |
| Stable pseudonyms, so an identifier maps the same way in every message | [§7](../07-pseudonyms/index.md) |
| An audit report of every position that changed | [§8](../08-report/index.md) |

## 1.3 Out of scope

**This crate is a positional editor, not a compliance tool. [D14]** It
does not know:

- whether the positions it redacts are the ones *your* senders use;
- whether what remains is de-identified under HIPAA, GDPR, or any other
  regime — that is a determination about a whole data set, made by a
  person who is accountable for it, not a property of one message;
- what free text means. An identifier written into an `NTE-3` comment or
  an `OBX-5` result stays there unless a rule names that position
  ([§5.4](../05-built-in-policies/index.md));
- how to re-identify anything. There is no key escrow, no mapping table,
  and no undo.

It also does not parse, validate, or transport messages: that is `er7`'s
job and the `er7` spec's §1.3.

A message this crate has redacted is **a message with less in it**, which
is progress, and is not the same thing as a safe one. See
[§5.5](../05-built-in-policies/index.md) for how to think about the gap.

## 1.4 Rule index (D1–D28)

Every behavioural rule the crate guarantees, with a stable ID. Prose,
tests, code comments, and commit messages cite these. **IDs are never
reused.** [§11.1](../11-testing-strategy/index.md) maps each rule to the
test that enforces it.

| ID | Rule | Section |
| -- | ---- | ------- |
| D1 | Redaction preserves segment order and field numbering. It rewrites leaf text and can replace non-standard segment labels as §4.4 describes. | [§4.1](../04-what-redaction-preserves/index.md) |
| D2 | Redaction never creates a position the message did not carry. | [§4.2](../04-what-redaction-preserves/index.md) |
| D3 | A leaf that carried no text is left empty; redaction never invents a value. | [§4.3](../04-what-redaction-preserves/index.md) |
| D4 | An explicit null stays null; redaction never turns "clear this" into a value. | [§4.3](../04-what-redaction-preserves/index.md) |
| D5 | The header's delimiter fields are never redacted, by any rule. | [§4.4](../04-what-redaction-preserves/index.md) |
| D6 | `Null` is the only action that changes shape: it collapses the named position to `""`. | [§3.4](../03-actions/index.md) |
| D7 | Rules apply in order, each to the message as it stands. | [§2.4](../02-redaction-model/index.md) |
| D8 | A rule that matches nothing is not an error; the CLI warns when its segment may be mistyped, when a segment in the input may be misspelled, and when the whole policy redacts nothing. | [§2.5](../02-redaction-model/index.md) |
| D9 | A policy accepts or rejects by default; rejecting applies its action to every leaf no rule named. | [§2.6](../02-redaction-model/index.md) |
| D10 | Every action except `Pseudonym` is idempotent. | [§3.6](../03-actions/index.md) |
| D11 | Replacement text is encoded on the way in, so redaction can never introduce a delimiter. | [§3.5](../03-actions/index.md) |
| D12 | A pseudonym is stable for a given key and value, and is not a cryptographic guarantee. | [§7](../07-pseudonyms/index.md) |
| D13 | A report never contains the text that was redacted. | [§8.2](../08-report/index.md) |
| D14 | The built-in policies are a starting point, not a compliance certification. | [§1.3](index.md), [§5](../05-built-in-policies/index.md) |
| D15 | Errors arise from five situations: a policy that cannot be read, an invalid path, an action writing nothing for an unrecognised payload or a leaf, or an unrepresentable `null`. | [§9](../09-error-handling/index.md) |
| D16 | Exactly one runtime dependency: `er7`. | [§12](../12-dependencies-and-build/index.md) |
| D17 | A message no rule touches is written back byte for byte. | [§4.5](../04-what-redaction-preserves/index.md) |
| D18 | The policy file format is one rule per line, and it is part of the public API. | [§6](../06-policy-file-format/index.md) |
| D19 | A reject rule beats an accept rule for the same leaf, whichever order they are in. | [§2.4](../02-redaction-model/index.md) |
| D20 | Appending one policy to another never weakens what it does by default. | [§2.6](../02-redaction-model/index.md) |
| D21 | A payload that is not ER7 is refused, passed through, or acted on whole, as the policy says. | [§2.8](../02-redaction-model/index.md) |
| D22 | `uncovered` reports every leaf that carries text, and every non-standard segment name, that no rule names, independent of posture and without invoking actions. | [§2.9](../02-redaction-model/index.md) |
| D23 | By default, a qualifying whole-word repeat of a collected value receives its rule’s action. §2.10 defines eligibility, Unicode lowercasing, the length threshold, and boundaries. | [§2.10](../02-redaction-model/index.md) |
| D24 | A caller-supplied action runs the same way a built-in one does; `Action` keeps `Debug`, `Clone`, `PartialEq`, and `Eq`; it has no policy-file spelling. | [§3.8](../03-actions/index.md) |
| D25 | A `null` that the message's delimiters cannot represent fails the redaction closed, and no action's text ever becomes an explicit null. | [§3.4](../03-actions/index.md), [§9.2](../09-error-handling/index.md) |
| D26 | Output meant to be shared never copies a segment ID that is not the standard three-character shape: the CLI's `--report` and `--uncovered`, and every error's path. Such an ID is sender text, and is written as a numbered placeholder (`shareable_path`). | [§10.3](../10-command-line-interface/index.md) |
| D27 | A policy file or `--rule` line that names a segment no standard message can carry is an error, not a rule that never matches. | [§6.4](../06-policy-file-format/index.md) |
| D28 | A policy line ends with LF or CRLF. Any other line break in a policy file or a `--rule` is an error, found before comments are removed. | [§6.1](../06-policy-file-format/index.md) |

The next rule ID is **D29**.

## 1.5 Design priorities, in order

When two goals conflict, the earlier one wins. This ordering is what makes
the rest of the spec predictable.

1. **Privacy.** When the choice is between redacting too much and too
   little, redact. A value that should have been removed and was not is
   the failure that cannot be undone; a value that was removed and was
   wanted is a policy edit away.
2. **Structural fidelity.** A redacted message must still parse, and every
   value must still be in the position it was in (D1, D2). A redaction
   that shifts a field is worse than no redaction at all: it is a message
   that looks fine and says something else.
3. **Clinical meaning.** Never turn "clear this value" into a value (D4),
   and never invent one where nothing was sent (D3). The `er7` spec's §5.3
   applies here unchanged.
4. **Predictability.** The same policy, key, and message always produce the
   same output, byte for byte. Redaction is run in scripts and in CI, and
   a diff that moves on its own is unusable as an audit trail.
5. **Ergonomics.** Paths, the policy file, and the CLI exist to make the
   positional structure legible. They come last: a convenience that costs
   any of the four goals above is not a convenience.

---

HL7®, and FHIR® are the registered trademarks of Health Level Seven
International and their use of these trademarks does not constitute an
endorsement by HL7.
