[`er7-redact` specification](../index.md) — section 10 of 17. Section
numbers (§10.x) are stable and cited from code, tests, and commit messages.

# 10. Command-line interface

Implemented in `src/main.rs`. This is a contract, not an implementation
detail: scripts depend on it, so it is specified here and pinned by the
`cli_*` tests in `tests/main.rs`.

The CLI adds **no behaviour** of its own. Everything it writes is the
library's output, formatted ([§1.1](../01-purpose-and-scope/index.md)),
except for its warnings ([§10.4](#104-exit-codes-and-diagnostics)).

## 10.1 Synopsis

```
er7-redact [OPTIONS] [FILE]
```

`FILE` holds one or more messages, or a batch file. `-` or no argument
reads standard input. Input is split with `er7::split_messages`, and
**every payload is parsed before anything is written**, so a payload the
policy refuses ([§2.8](../02-redaction-model/index.md)) fails the run
rather than producing a half-redacted output, however late in a batch it
is. The batch envelope lines (`FHS`, `BHS`, `BTS`, `FTS`) are not messages,
so they are dropped and never written.

| Option | Effect |
| ------ | ------ |
| `-p, --policy <FILE>` | read rules from a policy file ([§6](../06-policy-file-format/index.md)); may be repeated, and files are concatenated in the order given |
| `-r, --rule <RULE>` | add one rule, e.g. `-r "PID-5 replace REDACTED"`; may be repeated |
| `--accept-all` | accept by default: applied last, this is the one way to switch off a `reject` a policy file asked for ([§10.2](#102-which-policy-runs)) |
| `--reject-all` | start from `Policy::reject_all()`: reject every value, header included ([§5.6](../05-built-in-policies/index.md)) |
| `--all-but-the-header` | start from `Policy::all_but_the_header()`: reject every value but keep `MSH` ([§5.2](../05-built-in-policies/index.md)). This is what `--all` did |
| `-k, --key <KEY>` | the pseudonym key, a `u64`; default `0` ([§7](../07-pseudonyms/index.md)). A command line is visible to other users of the machine (`ps`) and kept in shell history, so a key given this way is not a secret |
| `--key-file <FILE>` | read the pseudonym key from `FILE`: one `u64` in decimal, with a leading byte-order mark and any white space around it ignored. Giving `--key` as well is an error. Every occurrence of `--key` must parse, even if a later value replaces it. Diagnostics omit key values. The key stays out of the process list and shell history; the pseudonyms are no stronger ([§7.2](../07-pseudonyms/index.md)) |
| `-m, --message <N>` | use only the Nth message of the input, counting from 1 |
| `-t, --terminator <KIND>` | segment terminator to write: `cr` (default), `lf`, `crlf` |
| `--max-bytes <BYTES>` | refuse input larger than `BYTES` bytes (a positive integer) |
| `-o, --output <FILE>` | write to `FILE` instead of standard output |
| `--report` | write the report ([§8](../08-report/index.md)) instead of the redacted message |
| `--uncovered` | write the positions no rule names ([§2.9](../02-redaction-model/index.md#29-what-no-rule-names-d22)) instead of the redacted message |
| `--show-policy` | write the policy that would be applied, and exit |
| `-h, --help` | print usage |
| `-V, --version` | print the version |

Arguments need not be UTF-8 where they name a file: `FILE`, `--policy`,
and `--output` take whatever name the operating system allows. Any other
argument that is not UTF-8 is an ordinary error (exit 1), never a crash.

## 10.2 Which policy runs

| Given | Policy |
| ----- | ------ |
| nothing | `Policy::patient_identifiers()` ([§5.1](../05-built-in-policies/index.md)) |
| `--reject-all` | `Policy::reject_all()` ([§5.6](../05-built-in-policies/index.md)) |
| `--all-but-the-header` | `Policy::all_but_the_header()` ([§5.2](../05-built-in-policies/index.md)) |
| `--policy` or `--rule` | an accepting policy that **refuses** an unrecognised payload, plus those rules |
| `--accept-all` | the same, with the posture forced to accept last |
| a starting flag with `--policy` or `--rule` | that policy, plus those rules |

The CLI's own empty policy is not quite `Policy::accept_all()`: it accepts
by default, as that does, but it refuses a payload it cannot read where
`accept_all` passes one ([§2.8](../02-redaction-model/index.md)). A run
handed nothing but rules has been told nothing about what an unreadable
payload is worth, and refusing is the disposition that loses no value
quietly. Ask for `unrecognised pass` in a policy file to get the other one
— a file that states a disposition is not overruled (D20).

Rules are appended in the order the options were given, with `--policy`
files before `--rule` arguments, and order is significant (D7,
[§2.4](../02-redaction-model/index.md)). Appending never weakens the
defaults the starting policy came with (D20,
[§2.6](../02-redaction-model/index.md)): a policy file of extra rules
cannot turn `--reject-all` back off.

**The known-value sweep follows the first policy file.** The CLI's own
empty policy has no sweep setting of its own to defend, so when no
starting flag is given (or only `--accept-all`), the first `--policy`
file's `known-values` line decides it. A file that says `known-values off`
runs with the sweep off, and `--show-policy` says `known-values  off`.
Later files append as usual, and the sweep only ever turns on (D20). So
`off` then `off` stays off, and `off` then `on` (in either order) is on.
A file that says nothing about it means `on`. A built-in starting policy
(`--reject-all`, `--all-but-the-header`) has the sweep on, and a file
cannot turn it off. A run with only `--rule` arguments keeps the sweep
on.

`--accept-all` is the exception, and the only one. It is not a starting
policy: it sets the posture of whatever policy the run assembled from
`--policy` files and `--rule` arguments, and so it wins over a `reject`
line inside a file. Combining `--accept-all` with `--reject-all` or
`--all-but-the-header` (or combining `--reject-all` with
`--all-but-the-header`) is an error rather than letting flag order silently
switch posture. `--` ends option parsing so a filename beginning with `-`
can be passed positionally.

```sh
er7-redact --accept-all -p strict.policy message.er7   # rules yes, reject no
```

The built-in default is used **only** when nothing else is asked for. A
caller who names their own rules gets exactly those: silently adding
the whole built-in table would make the CLI's output impossible to predict from its
arguments, and would make `--show-policy` the only way to find out what
ran. To combine, ask for both:

```sh
er7-redact --show-policy > base.policy   # the built-in default, as a file
er7-redact -p base.policy -r "NTE-3 clear" message.er7
```

The [redaction walkthrough](../../../docs/redaction-review/index.md)
exercises both cases. `redaction_tutorial_matches_the_binary` runs the
commands in order on the synthetic input, including writing the policy
file and reading it back. Compare both reports with the rendered message
to see why a path can occur in both reports (§2.9 and §2.10).

`--all` was removed in 0.2 and is an error naming its replacement, rather
than an unknown option:

```
er7-redact: error: --all is now --all-but-the-header (or --reject-all, which redacts the header too)
```

It could not stay: `-a` meant *reject* everything, and the flags that
replaced it are named for the two postures
([§2.6](../02-redaction-model/index.md)). A script that kept working but
had switched posture is the one outcome worth ruling out.

## 10.3 Output

The default output is the redacted messages as canonical ER7, each
segment terminated including the last, which is what a receiver expects
and what makes concatenating two runs safe.

`--report` writes the report instead, one row per change, path and action
in two columns:

```
PID[1]-3[1].1.1  pseudonym
PID[1]-5[1].1.1  replace REDACTED
PID[1]-5[1].2.1  replace REDACTED
PID[1]-7[1].1.1  first 4
```

When the run reports more than one message, each message's rows are
preceded by a `# message N` heading and a blank line separates them. Paths
are padded to a common width, clamped between 8 and 28 characters, then
two spaces before the action — the same layout as the `er7` CLI's outline,
for the same reason.

A payload that was not ER7 and that the policy did not refuse
([§2.8](../02-redaction-model/index.md)) has no positions, and so
contributes no rows. It gets a comment line instead, which is not a change
row and cannot be mistaken for one:

```
# message 2: unrecognised payload, mask *
# message 3: unrecognised payload, passed through
```

Message numbers in errors and report comments refer to the original input.
For example, with `--message 3`, an unrecognised payload comment in
`--report` or `--uncovered` starts with `# message 3`.

**`--report` does not write the redacted message.** It is a dry run: it
says what would change, and changes nothing on disk. To get both, run the
command twice, or redirect them separately.

`--uncovered` writes the positions
[§2.9](../02-redaction-model/index.md#29-what-no-rule-names-d22) reports —
every leaf that carries text and is named by no rule — one path per line,
no second column, since there is no action to show:

```
NTE[1]-3[1].1.1
OBX[1]-5[1].1.1
PID[1]-8[1].1.1
```

The same `# message N` heading and blank-line separation apply when the
input holds more than one message, and the same comment line stands in
for a payload that was not ER7 and that the policy did not refuse, since
it has no positions either way:

```
# message 2: unrecognised payload, mask *
```

**A segment ID that is not standard is never copied [D26].** A report row
names a position, and a position starts with a segment ID. The standard
shape is three characters: an uppercase ASCII letter, then two uppercase
ASCII letters or digits (`PID`, `OBX`, `ZP1`). Anything else, such as
`ZSMITHJOHN`, a lowercase name, or one holding spaces or non-ASCII text, is
sender text that `er7` keeps as data (its R6). A crafted or broken message
can therefore carry patient detail in that position. Both `--report` and
`--uncovered` write such an ID as `<segment-label-N>`, where `N` numbers the
distinct non-standard IDs of that message in order of first appearance in
the message. Both CLI reports take their paths from the library in this form
([§8.6](../08-report/index.md)), so all rows of a message share the same
labels. Error paths use the single-path
form `shareable_path` ([§9.2](../09-error-handling/index.md)):

```
MSH[1]-3[1].1.1                    replace REDACTED
<segment-label-1>[1]-1[1].1.1      replace REDACTED
```

The row is then no longer a valid `er7 --query` argument for that one
segment. That is the privacy-first trade ([§1.5](../01-purpose-and-scope/index.md)).
The library's `Change::path` and `Redactor::uncovered` still carry the ID as
sent, because a caller in-process already holds the message. A caller who
shares those paths should pass them through `shareable_path` first, or ask for
`redact_with_shareable_report` and `shareable_uncovered` instead.

Like `--report`, **`--uncovered` does not write the redacted message**, is
independent of the policy's posture, and reports on the input as given —
running it against a message already redacted by an earlier pass shows
what that pass's rules left alone, not what a fresh run would leak.

`--show-policy` writes the policy in the canonical form of
[§6.5](../06-policy-file-format/index.md) and exits without reading any
input, so it works with no `FILE` argument and never blocks on standard
input.

**`--output` replaces the file in one step.** The text is written to a
temporary file in the destination's directory, which is then renamed over
the destination. A failed run leaves the old file as it was, never a
truncated one, so `-o` may name the input file. The new file keeps the old
one's permissions, a symbolic link keeps pointing where it did (the file it
names is replaced), and a read-only destination is still refused. The
directory must therefore be writable, and the replaced file belongs to
whoever ran the command; other hard links keep the old content. A
destination that is not a regular file (a device such as `/dev/null`, a
named pipe) cannot be replaced, and is written to directly.

## 10.4 Exit codes and diagnostics

Files and piped input are read as UTF-8. When `--max-bytes <BYTES>` is set,
the command reads at most `BYTES + 1` bytes so an oversized file or stream
fails immediately without allocating the remainder of the input (note
`--show-policy` exits before reading input after validating `--max-bytes`).
Invalid UTF-8, a `0` or non-integer `--max-bytes`, or an input exceeding
`BYTES` bytes exits with code 1 before payload policy evaluation or opening
the output file. An existing destination keeps its bytes. Message output
uses the selected segment terminator on files and pipes on every platform.

| Code | Meaning |
| ---- | ------- |
| 0 | success |
| 1 | any error: bad arguments, an unreadable policy or input, a message that failed to parse, or an unwritable output |

An error goes to standard error, prefixed `er7-redact: error: `, one
line. File names and unknown options escape control characters, Unicode
line and paragraph separators (U+2028 and U+2029), and characters that
reorder text (U+202A to U+202E and U+2066 to U+2069). For example, a line
feed is written as `\n`. A message that failed to parse is identified by its 1-based position
in the input:

```
er7-redact: error: message 3: input contains no HL7 segments
er7-redact: error: reading de-identify.policy: No such file or directory (os error 2)
er7-redact: error: policy line 4: "PID-5 obfuscate": unknown action "obfuscate"
```

**A payload that is not ER7 fails the run only when the policy refuses
one** ([§2.8](../02-redaction-model/index.md)), which the two curated
policies do, and so does every run that names none. `er7::Error::MissingHeader`
carries the first word of the payload, which can be a patient's name, so the
CLI never prints that word, whatever its shape (D26):

```
er7-redact: error: message 1: message does not start with an MSH, FHS, or BHS header that declares the delimiters
```

A policy that passes such a payload through, or masks it whole, exits 0 and writes
it — the run did what the policy said. This is the one place a CLI
diagnostic depends on the policy rather than the input.

**An action that writes nothing for a leaf with text fails the run**
([§9.2](../09-error-handling/index.md)). The policy language cannot express
one, so this guards a policy built through the library; the run exits 1
with `message N: the action "<custom>" writes nothing at PID[1]-5[1].1.1,
so the value cannot be redacted`, and writes no output at all, because
every payload is redacted before any is written.

**A policy that changes nothing is not an error.** The message is written
out unchanged and the run exits 0 — the message simply carried none of the
positions the policy names (D8). A script that needs to know should use
`--report` and look for the paths it expects, **under each message's heading**.
Testing for empty output is not enough: a batch has its headings, and an
unrecognised payload its comment, even when nothing changed. Nor does one row
show that a policy did all it should.

**A rule whose segment is nowhere in the input gets a warning** (D8,
[§2.5](../02-redaction-model/index.md)), because it may be mistyped. There is
one line on standard error for each such segment, in rule order, listing the
rules that named it:

```
er7-redact: warning: no PDI segment in the input, so nothing was done for PDI-5, PDI-7
er7-redact: warning: no OBX[9] segment in the input, so nothing was done for OBX[9]-5
```

- It covers rules from `--policy` and `--rule`, except a rule for a segment
  that the built-in policy names ([§5.1](../05-built-in-policies/index.md)),
  such as `GT1`. Such a name is not mistyped, and most messages lack several
  of them, so a policy file that began as `--show-policy` output would warn on
  every run. A rule that gives an occurrence, such as `PID[2]-5`, is still
  covered.
- The input is every payload the run used: a segment in any message of a
  batch is enough, and with `--message` only that message counts. A payload
  that is not ER7 has no segments.
- It is about segments only. A field the segment lacks causes no warning,
  since senders leave fields out all the time.
- It is the same for `--report` and `--uncovered`. `--show-policy` reads no
  input, so it gives none.
- The exit code stays 0, and standard output is unchanged. A run that fails
  writes its error and no warning.
- It quotes the policy and never the input.

**A segment name that looks misspelled gets a warning** (D8). Segment names
are matched exactly, so no rule reaches a segment sent as ` PID` or `pid`, and
under an accepting posture its values are written out as they were. When a
segment's name is not the standard shape ([§10.3](#103-output)), but matches a
name the policy redacts once surrounding white space, control characters, and
byte-order marks are trimmed and ASCII letters are upper-cased, there is one
line on standard error for each such policy name, in rule order:

```
er7-redact: warning: a segment name in the input differs from PID only by case or surrounding space, so the PID rules did not reach it
```

- Every rule that would change something counts, the built-in ones included. A
  `keep` rule does not.
- A rejecting posture already redacts an unnamed segment of this kind
  ([§4](../04-what-redaction-preserves/index.md)), so it gives no such warning.
- The input, `--report`, `--uncovered`, the exit code, standard output, and a
  run that fails are as for the warning above.
- It quotes the policy and never the input (D26).
- It catches these two mistakes only. A segment sent as `PlD` or `P1D` has no
  warning.

**A policy that cannot redact anything gets a warning**: it accepts by default,
and has no rule except `keep` rules. An empty policy file is the usual cause. It is
about ER7 messages only, since the policy may still mask a payload that is not
one.

```
er7-redact: warning: the policy has no rule that redacts and no "reject", so nothing in an ER7 message was redacted
```

`--accept-all` asks for that outcome, so with it there is no such warning. The
exit code, standard output, `--show-policy`, and a run that fails are as above.

**An option that can do nothing gets a warning.** The output is what it would
have been without the option, so the exit code stays 0. The `er7` command
makes the like mistake an error (its rule C6); this command does not, so that a
script which passes such an option keeps working.

| Given | Warning, after `er7-redact: warning: ` |
| ----- | -------------------------------------- |
| `--report` with `--uncovered` | `--report does nothing with --uncovered` |
| `--terminator` with `--report` or `--uncovered` | `--terminator does nothing with --report or --uncovered` |
| a key, and no `pseudonym` action in the policy | `the policy has no "pseudonym" action, so the key was not used` |
| `--show-policy` with `FILE`, `--report`, `--uncovered`, `--message`, `--terminator`, `--max-bytes`, or a key | one line each, such as `FILE does nothing with --show-policy`; a key is named `--key`, however it was given |

A closed output pipe (`er7-redact … | head -3`) exits 0 rather than
reporting a broken-pipe error, which is what every other Unix filter does.
Writing to standard output flushes the stream before exiting and reports any
flush error (exit 1), except `BrokenPipe` (exit 0).

## 10.5 Stability

The CLI is covered by the same semantic-versioning promise as the library
([§13](../13-compatibility-and-versioning/index.md)): removing an option,
changing an exit code, changing which policy runs by default, or changing
the report's layout is a breaking change. Adding an option is not. Removing
`--all` in 0.2 was such a change, and is why 0.2 is not 0.1.3.
