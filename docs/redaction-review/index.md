[er7-rust](../../index.md) → [docs](../index.md) → redaction

# Redacting an HL7® v2 message without changing its shape

A note disappears from a message. The coverage report still lists it.
An identifier in the very next line survives. How can both be true?

Run this experiment with [er7-redact 0.10.2](https://crates.io/crates/er7-redact/0.10.2).
It uses an invented message throughout. Keep real messages out of
fixtures, screenshots, and issue reports, even after redaction.

```sh
cargo install er7-redact --locked --version 0.10.2
```

## Follow two values

In an empty directory, save these four lines as `report.er7`.
The note repeats the name `EXAMPLE` with different capitalization.
It also mentions `CASE42`, a local identifier stored in `ZXX-1`.

```text
MSH|^~\&|LAB|||||||DEMO|T|2.5
PID|1||FAKE123||EXAMPLE^ELI~SAMPLE^""
NTE|1||Example rang about CASE42
ZXX|CASE42
```

Run the built-in policy. The `-t lf` option puts each segment on its
own line in the terminal. The default separator is a carriage return.

```console
$ er7-redact -t lf report.er7
MSH|^~\&|LAB|||||||DEMO|T|2.5
PID|1||f9735492e425064c||REDACTED^REDACTED~REDACTED^""
NTE|1||REDACTED
ZXX|CASE42
```

Follow the separators in `PID-5`. The two names still occupy two
repetitions separated by `~`. Each still has two components separated
by `^`. The explicit null `""` stays in place. The identifier in
`PID-3` has a stable pseudonym, which can link records and offers no
cryptographic protection.

**The entire note changed, yet `ZXX|CASE42` survived.** To see why,
ask two questions about the original file.

## Which positions did the redactor edit?

```console
$ er7-redact --report report.er7
PID[1]-3[1].1.1  pseudonym
PID[1]-5[1].1.1  replace REDACTED
PID[1]-5[1].2.1  replace REDACTED
PID[1]-5[2].1.1  replace REDACTED
NTE[1]-3[1].1.1  replace REDACTED
```

Each row gives a path and the action taken. The last row records
an edit to the note in `NTE-3`. The command omits the original leaf
text, but a replacement such as `REDACTED` comes from the policy.
Review policy text before sharing a report.

## Which positions did the rules leave unnamed?

```console
$ er7-redact --uncovered report.er7
MSH[1]-3[1].1.1
MSH[1]-10[1].1.1
MSH[1]-11[1].1.1
MSH[1]-12[1].1.1
PID[1]-1[1].1.1
NTE[1]-1[1].1.1
NTE[1]-3[1].1.1
ZXX[1]-1[1].1.1
```

Find `NTE[1]-3[1].1.1` on **both** lists. No rule named the note.
A second pass found `Example` as a whole word in the note because a
rule had already changed `EXAMPLE` in the name. The replacement applies
to the whole leaf. A note containing only `CASE42` would escape that
match. The sweep skips values shorter than three Unicode scalar values
after lowercasing and can miss spelling variants.

The second list tells you where to look for gaps. A path on it can
also change under a policy that rejects unnamed values by default.

## Extend the policy deliberately

Try a single rule to clear the local identifier.

```console
$ er7-redact -r 'ZXX-1 clear' -t lf report.er7
MSH|^~\&|LAB|||||||DEMO|T|2.5
PID|1||FAKE123||EXAMPLE^ELI~SAMPLE^""
NTE|1||
ZXX|
```

Look back at `PID`. **The names and original identifier are visible
again.** Supplying a rule selects a custom policy. Only the local
identifier was targeted, and the sweep cleared the note containing
that identifier.

To keep the built-in rules too, first save them in a file.

```console
$ er7-redact --show-policy --output base.policy
```

Load that file and supply the extra rule in the same command.

```console
$ er7-redact -p base.policy -r 'ZXX-1 clear' -t lf report.er7
MSH|^~\&|LAB|||||||DEMO|T|2.5
PID|1||f9735492e425064c||REDACTED^REDACTED~REDACTED^""
NTE|1||REDACTED
ZXX|
```

The local field is present and empty. The trailing pipe in `ZXX|`
matters. A `null` rule would write `""` for the whole field and can
collapse repetitions. Use `clear` when you need the separators to stay.

Before adopting a policy, build synthetic cases for the positions
your sender uses, including a note with a value that appears nowhere
else. Check the edits, the unnamed positions, and the resulting message.
These checks cannot tell you whether the remaining text identifies someone.

See the [policy guide](../../er7-redact/docs/policies/index.md) and
[known-value matching rules](../../er7-redact/spec/02-redaction-model/index.md#210-known-values-wherever-they-appear-d23).

---

HL7®, and FHIR® are the registered trademarks of Health Level Seven
International and their use of these trademarks does not constitute an
endorsement by HL7.
