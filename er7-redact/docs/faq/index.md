[er7-redact](../../index.md) → docs → faq

# FAQ

## Is a message this crate redacted safe to share?

No library can answer that, and this one does not pretend to. It removes
the values you named, in the positions you named, and tells you what it
did. Whether what remains identifies anybody depends on your data set, its
recipients, and what else they hold — which is a judgement a person makes
and is accountable for.

What the crate does give you is a report to review before you share, and a
reject-by-default posture (`--all-but-the-header`) for when "not that I
listed" is not a good enough answer.

## Does it find identifiers in free text?

The default known-value sweep can catch a repeat from a named field.
First mentions, short repeats, and visually identical accents written
with different Unicode characters can survive in a note. If the note
must be cleared, name its position explicitly, for example
`NTE-3 clear`. See the [worked cases](../policies/index.md#values-found-elsewhere)
and [spec §2.10](../../spec/02-redaction-model/index.md).

Pattern matching was considered and declined
([spec §16.2](../../spec/16-open-questions-and-declined-decisions/index.md)):
`123-45-6789` is an SSN, `1.23-45.6789` is a reference range, and a
redactor that quietly destroys lab values is worse than one that misses an
identifier.

## Why does a redacted name read `REDACTED^REDACTED^REDACTED`?

Because the shape of the message is preserved. `SMITH^JOHN^Q` has three
components, and a receiver that reads `PID-5.2` has to still find something
there. Collapsing the field to one `REDACTED` would shift what everything
after it means to a component-indexing consumer
([spec §16.1](../../spec/16-open-questions-and-declined-decisions/index.md)).

## Why is an empty field left empty rather than redacted?

Writing `REDACTED` into a field that carried nothing invents a value — and
announces that one used to be there, which is itself a disclosure. Same for
the explicit null `""`, which is an instruction to the receiver rather than
patient data
([spec §4.3](../../spec/04-what-redaction-preserves/index.md)).

## `clear` or `null`?

`clear` unless you mean it. An empty field says "the sender said nothing
about this"; `""` says "delete your stored value". A redacted copy for
testing should not be telling anything to delete a record.

## Can I get the original values back?

No. There is no mapping table, no key escrow, and no undo. A crate that
could put the names back would be a crate that had to be secured, and the
whole value of a redacted export is that it does not.

## Is `pseudonym` secure?

No, and it says so. It is FNV-1a over the key and the value: stable,
deterministic, and invertible by anyone who has the key and can guess the
identifier space — which, for medical record numbers, is everyone. It
preserves equality on purpose, which is the point of it and is also a leak.

Use it inside your own trust boundary. For data leaving it, use `clear` or
`replace` ([spec §7.3](../../spec/07-pseudonyms/index.md)).

## Why not HMAC-SHA-256?

It needs a dependency, and this crate has exactly one. More to the point,
it would strengthen the claim more than the deployment: the key would still
be a number in a config file next to the data
([spec §16.3](../../spec/16-open-questions-and-declined-decisions/index.md)).

## Why does `Policy` have no `Default`, and no `new`?

Because either default would be a silent choice about the posture. An
accepting empty policy would redact nothing — the failure this crate exists
to prevent — and a curated one would redact dozens of positions without being
asked. Name the policy you mean: `Policy::accept_all()`,
`Policy::reject_all()`, `Policy::patient_identifiers()`, or
`Policy::all_but_the_header()`.

`Redactor::default()` does exist, and is the curated policy with key `0`.

## What is the difference between `accept_all` and `patient_identifiers`?

Both accept by default. `accept_all` has no rules, so it redacts nothing at
all; `patient_identifiers` carries the curated table of seventy-seven
positions. They also differ on a payload that is not ER7: `accept_all`
passes one through, and `patient_identifiers` refuses it, because a list of
positions has no opinion about input with no positions in it.

## Why did my policy file's `reject` line get ignored?

It did not — but a `--policy` file cannot weaken a posture the run already
had. `er7-redact --all-but-the-header -p mine.policy` rejects by default
whatever `mine.policy` says, because a file of extra rules says nothing
about its posture and adopting that silence would switch redaction off for
everything the file did not name
([spec §2.6](../../spec/02-redaction-model/index.md), D20).

`--accept-all` is applied last and is the one thing that can relax it.

## Why `accept` and `reject` rather than `allow` and `deny`?

Because allow/deny describes who may reach a thing, and this crate decides
whether a value survives into the output. A reader who maps `deny` onto
"blocked, and therefore safe" has it backwards: a rejected value is
rewritten, not withheld, and everything around it is still emitted
([spec §16.8](../../spec/16-open-questions-and-declined-decisions/index.md)).

## Why did `keep` not undo my earlier rule?

Rules apply in order, to the message as it stands, so once a value has been
replaced there is nothing left to restore it from. `keep` **accepts** a
position, exempting it from the posture, which is what it is for
([spec §2.4](../../spec/02-redaction-model/index.md)).

The same thing seen from the other side: a reject rule beats an accept rule
for the same position, whichever order the two are in. A field in both
lists is a policy somebody got wrong, and redacting it is the direction
that fails safely (D19).

## My policy matched nothing and the command still exited 0

That is deliberate. A policy is written against a family of messages, not
one: a rule for `GT1` against a message with no guarantor segment has to be
a no-op, or every policy would need a variant per message type.

If a script needs to know, have it run `--report` and look for the paths you
expect under each `# message N` heading. Do not just test for empty output: a
batch report has its headings even when nothing changed.

```sh
cat one.er7 two.er7 | er7-redact --report -r 'PID-19 clear'
```

```
# message 1

# message 2
PID[1]-19[1].1.1  clear
```

Here nothing changed in the first message. A payload that is not ER7 has a
comment in place of rows, such as `# message 3: unrecognised payload, mask *`.

If one of your own rules names a segment that is nowhere in the input, the
command also warns on standard error, because the name may be mistyped:

```
er7-redact: warning: no PDI segment in the input, so nothing was done for PDI-5
```

If the segment really is absent, ignore the warning. If you meant `PID`, the
patient's name is still in the output. Segments that the built-in policy names,
such as `GT1`, cause no warning. A policy with no rule that redacts, such as an
empty file, does
([spec §10.4](../../spec/10-command-line-interface/index.md)).

The command also warns when the input has a segment such as ` PID` or `pid`.
Segment names are matched exactly, so the `PID` rules do not reach it, and the
built-in policy leaves its values in place. Fix the sender, or use
`--all-but-the-header`, which redacts it.

## Will the built-in policy change?

It may **grow** in a minor release, and never shrink
([spec §13.3](../../spec/13-compatibility-and-versioning/index.md)). If a
position turns out to carry patient detail, waiting for a major version to
start redacting it would be the wrong trade.

If you need the exact same redaction next year, pin it:
`er7-redact --show-policy > de-identify.policy`, and check the file in.

## Will a pseudonym change?

Never. `pseudonym(key, value)` is frozen across all future releases,
including major ones, because it is a join key: a data set redacted last
year and a message redacted today have to still agree about which patient
is which
([spec §13.2](../../spec/13-compatibility-and-versioning/index.md)).

## Does redaction change how long the message is?

Yes, unless every action is `mask`. `Mask` preserves length — which is
exactly why it leaks a little — and `replace`, `first`, `last`, and
`pseudonym` do not.

## Can I redact a batch file?

Yes: the CLI splits input with `er7::split_messages` and redacts each
message, with `--message N` to pick one. The batch envelope lines (`FHS`,
`BHS`, `BTS`, and `FTS`) are not written: their counts and identifiers
describe the original file. In Rust it is a loop, one report
per message
([spec §16.7](../../spec/16-open-questions-and-declined-decisions/index.md)).

## Why is this a separate crate from `er7`?

`er7` is an encoding and refuses to know what `PID-5` means; that refusal
is what makes it trustworthy at the bottom of a stack. Knowing which
positions carry patient detail is a layer above, and this is that layer
([spec §5.3](../../spec/05-built-in-policies/index.md)).
