# er7-cli specification

[er7-rust](../../index.md) → [er7-cli](../index.md) → spec

The contract of the `er7` command. It was section 12 of the `er7`
specification until the command moved into this crate, and keeps those
section numbers so that citations stay valid.

## Rules

| ID | Rule | Tests (`tests/main.rs`) |
| -- | ---- | ----------------------- |
| C1 | `er7 [OPTIONS] [FILE]` reads ER7; `fake` is a command only as the first argument (§12.1) | `cli_outlines_stdin_by_default`, `cli_reads_fake_as_a_file_name_after_other_arguments` |
| C2 | A file name need not be UTF-8; a text option must be (§12.1) | `cli_accepts_non_utf8_arguments_without_panicking` |
| C3 | Every error exits 1 with one line starting `er7: error: ` (§12.4) | `cli_rejects_invalid_and_incomplete_arguments`, `cli_fake_rejects_bad_arguments` |
| C4 | `--output` replaces a file in one step (§12.4) | `a_failed_output_write_leaves_the_destination_alone` |
| C5 | `er7 fake` writes synthetic messages (§12.6) | `cli_fake_writes_readable_messages`, `cli_fake_names_a_random_seed_that_repeats_the_run`, `cli_fake_honours_terminator_and_output` |
| C6 | An option that would have no effect is an error (§12.1) | `cli_rejects_options_that_have_no_effect`, `cli_checks_every_setting`, `cli_limits_outline_bytes_before_writing` |

# 12. Command-line interface

Implemented in `src/lib.rs` with `clap`. This is a contract, not an implementation
detail: scripts depend on it, so it is specified here and pinned by the CLI
tests in `tests/main.rs`.

The CLI adds **no behaviour** of its own. Everything it prints is the
library's output, or `er7-fake`'s, formatted.

## 12.1 Synopsis

```
er7 [OPTIONS] [FILE]
er7 fake [OPTIONS] [KIND]
```

`fake` (§12.6) is a command only as the first argument. To read a file of
that name, write `./fake` or `-- fake`.

`FILE` holds one or more messages, or a batch file. `-` or no argument
reads standard input. With no arguments at all and a terminal as standard input,
there is nothing to read, so the command prints its help, as `--help` does, and
exits 0; piped or redirected input is outlined as before. `--` ends option parsing so a filename beginning with
`-` can be passed positionally. At most one input may be named: a second
one, `-` included, is an error rather than a silent replacement of the first.

Arguments are taken as the operating system supplies them. `FILE` and the
`--output` path need not be UTF-8. The values of `--query`, `--message`,
`--max-bytes`, `--max-outline-bytes`, and `--terminator` must be, and a non-UTF-8 value is an
ordinary error (§12.4), as is an unrecognized argument that starts with `-`.
Input is split per [§9](../../er7-core/spec/09-batch-input/index.md), and
**every selected message is parsed before anything is written**. With
`--message N` only that message is parsed. Without it, a malformed
message late in a batch fails the run with no output.

| Option | Effect |
|--------|--------|
| `-q, --query <PATH>` | print the values at an HL7® path, one per line; may be repeated, and outputs appear in the order the options were given |
| `-n, --normalize` | rewrite the input as canonical ER7 ([§7.2](../../er7-core/spec/07-writing/index.md)), with a trailing terminator on every message |
| `-m, --message <N>` | use only the Nth message of the input, counting from 1 |
| `-r, --raw` | show text as sent, without decoding escape sequences; not with `--normalize` |
| `-t, --terminator <KIND>` | segment terminator for `--normalize` to write: `cr` (default), `lf`, `crlf` |
| `--max-bytes <BYTES>` | refuse input larger than `BYTES` bytes (a positive integer) |
| `--max-outline-bytes <BYTES>` | limit the complete outline to this many UTF-8 bytes (positive, default 67,108,864). Only valid in outline mode. |
| `-o, --output <FILE>` | write to `FILE` instead of standard output |
| `-h, --help` | print usage |
| `-V, --version` | print the version |

Combining `--query` with `--normalize` is an error: they ask for different
output, and silently preferring one would hide a mistake in a script.

For the same reason, an option that would have no effect is an error:

- `--raw` with `--normalize`, because the normalizer always writes text as it
  was sent.
- `--terminator` without `--normalize`, because the outline and `--query`
  always write one line per value. This includes `--terminator cr`, the default.

Each occurrence of `--message`, `--terminator`, `--max-bytes` and
`--max-outline-bytes` must be valid. The last valid setting wins when all
are valid. Queries accumulate in order.

An option's value is checked first, so `--terminator line` is reported as a bad
value whatever else was given. Version 0.1 accepted and ignored both options.

## 12.2 Actions

Without `fake`, exactly one action runs per invocation:

| Action | Selected by | Output |
| ------ | ----------- | ------ |
| outline | the default | one line per value, labelled with its path (§12.3) |
| query | `--query` | one line per matching value |
| normalize | `--normalize` | canonical ER7 |

## 12.3 The outline

The [path tutorial](../../docs/cli-paths/index.md) uses a synthetic
message with one shifted value. Capture its terminal output from the
released command. `cli_path_tutorial_matches_the_binary` compares the
complete outline and every query with the current binary, including
the difference between no output and an empty line (§12.4).

The default output, and the reason the CLI exists: it answers "which
position is this value actually in?", which is the hardest thing about a
positional format.

```
MSH-1       |
MSH-2       ^~\&
MSH-9.1     ORU
PID-3.4.2   1.2.840.114398.1.100
PID-5.1     EVERYWOMAN
PID-13[1]   555-555-1111
PID-13[2]   555-555-2222
OBX[1]-3.2  Cholesterol
OBX[2]-3.2  Triglycerides
```

Rules:

- **Every label is a valid `--query` argument.** This is the point of the
  format: a path read off the outline can be pasted straight back in. The
  one exception is marked, below.
- A segment whose name is not a path name ([§8.1](../../er7-core/spec/08-paths-and-queries/index.md):
  one or more ASCII letters and digits) cannot be queried. Its labels start
  with `!`, as in `!Z_1-1`, and `--query` rejects them rather than selecting
  something else. Such names come from malformed input: an indented line, a
  stray punctuation character, a line beginning with the field separator
  (labelled `!-1`), or a non-ASCII name. Control characters in the name are
  escaped as they are in values.
- A single value in a field takes the field label, such as `NTE-3`.
  A subcomponent index always follows a component index. For example,
  `ZXX|A&&B` labels the two values `ZXX-1.1.1` and `ZXX-1.1.3`.
- Repeated **segments** are labelled `OBX[2]-…`; repeated **fields** are
  labelled `PID-13[2]`.
- Positions with **no value are left out** entirely.
- An **explicit null is shown as the `""` it was sent as**, since that is
  exactly what distinguishes it from a field left out
  ([§8.2.1](../../er7-core/spec/08-paths-and-queries/index.md)).
- Carriage returns, line feeds, and tabs inside a decoded value are shown
  as `\r`, `\n`, and `\t`, and any other C0/C1 control characters (such as
  ANSI `ESC`) are escaped as `\xNN` / `\u{...}` so one value stays on one
  line without injecting terminal escapes. The Unicode line and paragraph
  separators U+2028 and U+2029 are escaped too. The Unicode characters that
  reorder text, U+202A to U+202E and U+2066 to U+2069, are escaped the same
  way, so a value cannot be shown in a false order; the marks U+200E and
  U+200F are not, because ordinary right-to-left text uses them. Under `--query --raw`, literal
  tabs in the raw value are preserved verbatim, as is every other control
  character. A terminal acts on an escape sequence that the sender put there, so
  redirect this output when the sender is not trusted.
- Labels are padded to a common character width, clamped between 8 and 28
  characters, then two spaces before the value.

When the input holds more than one message, each outline is preceded by a
`# message N` heading naming the message code, trigger event, control ID,
and version where the message supplies them (with control characters escaped),
and a blank line separates messages.

## 12.4 Exit codes and diagnostics

**`--output` replaces the file in one step.** The text is written to a
temporary file in the destination's directory, which is then renamed over
the destination. A failed run leaves the old file as it was, so `-o` may
name the input file. The new file keeps the old one's permissions, a
symbolic link keeps pointing where it did, and a read-only destination is
still refused. The directory must therefore be writable, the replaced file
belongs to whoever ran the command, and other hard links keep the old
content. A destination that is not a regular file (a device, a named pipe)
is written to directly.

The outline budget includes every heading, separator, padded label, displayed
value and newline across selected messages. Exceeding it fails before writing
stdout or replacing a file. Count repeated segment names before copying them
into the output. The input and outline limits bound bytes in their respective
streams. Neither caps process memory.

Files and piped input are read as UTF-8. When `--max-bytes <BYTES>` is set,
the command reads at most `BYTES + 1` bytes so an oversized file or stream
fails immediately without allocating the remainder of the input. Invalid
UTF-8, a `0` or non-integer `--max-bytes`, or an input exceeding `BYTES`
bytes exits with code 1 before opening the output file, so an existing
destination keeps its bytes. The normalizer writes the selected segment
terminator to files and pipes on every platform.

| Code | Meaning |
| ---- | ------- |
| 0 | success |
| 1 | any error: bad arguments, unreadable input, a message that failed to parse, or an unwritable output |

Diagnostics go to standard error, prefixed `er7: error: `, one line. A file
name in one is escaped as a value is (§12.3). A
message that failed to parse is identified by its 1-based position in the
input: `er7: error: message 3: input contains no HL7 segments`. Selecting
`--message 3` preserves that number in the diagnostic.

**A query prints an explicit null as an empty line**, the same as a value that
is present and empty, because `--query` decodes
([§8.2.1](../../er7-core/spec/08-paths-and-queries/index.md)). A null tells the
receiver to clear the stored value, so a script that must tell the two apart
uses `--raw`, which prints it as `""`.

**A query that matches nothing prints nothing and still exits 0.** The
message simply did not carry that value, which is not a failure — R20 at
the CLI level. Scripts that need to distinguish should test for empty
output.

A closed output pipe (`er7 … | head -3`) exits 0 rather than reporting a
broken-pipe error, which is what every other Unix filter does. Writing to
standard output flushes the stream before exiting and reports any flush error
(exit 1), except `BrokenPipe` (exit 0).

## 12.5 Stability

The CLI is covered by the same semantic-versioning promise as the library
([§14](../../er7-core/spec/14-compatibility-and-versioning/index.md)): removing an option,
changing an exit code, or changing the outline's label format is a breaking
change. Adding an option is not.

## 12.6 `er7 fake`

Writes synthetic messages made by [`er7-fake`](../../er7-fake/spec/index.md).
It reads no input.

```
er7 fake [OPTIONS] [KIND]
```

`KIND` is `adt-a01` (the default), `adt-a08`, or `oru-r01`.

| Option | Effect |
|--------|--------|
| `-c, --count <N>` | how many messages, 1 (default) to 10000 |
| `-s, --seed <N>` | repeat a run exactly: the same seed, `KIND`, and `--count` write the same messages, for one release of `er7-fake`. Without it each run has a new random seed |
| `-t, --terminator <KIND>` | `cr`, `lf`, or `crlf` |
| `-o, --output <FILE>` | write to `FILE`, as §12.4 describes |

**A run without `--seed` names the seed it used**, so that it can be repeated.
Once the messages are written, one line goes to standard error:

```
er7: note: repeat this run with --seed 4129806153308419752
```

Standard output holds only the messages. With `--seed`, or when the run fails,
there is no note. The seed is not suitable for anything secret.

Without `--terminator`, segments end in a carriage return, except when
standard output is a terminal: there they end in a line feed, because a
carriage return alone would make each segment overwrite the last. A pipe or
a file always gets carriage returns.

## 12.7 Mutation testing

`cargo mutants -p er7-cli` (cargo-mutants 27.1.0, 2026-12-23): 119 mutants.
109 were caught, 5 did not compile, and 5 survived. Tests or a simplification
now cover four: the message for an unexpected argument, line endings on a
terminal, `--output` to a named pipe, and a redundant null check in the
outline. The fifth is equivalent: retrying a temporary file after any error
ends with the same error.

## 12.8 Open tasks

From the 2026-12-22 audit (`docs/audits/2026-12-22.md`, folded into [`tasks.md`](../../tasks.md#audit-2026-12-22-commit-82456ec) and removed), finding 9.
Task IDs are never reused; the next is **CT3**. Nothing is open.

---

HL7®, and FHIR® are the registered trademarks of Health Level Seven
International and their use of these trademarks does not constitute an
endorsement by HL7.
