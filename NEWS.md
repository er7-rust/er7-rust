# News

Announcements, project status, where updates appear, and press contacts.

This is not the changelog. [`CHANGELOG.md`](CHANGELOG.md) records what
changed in the code, change by change; this file records what is worth
telling someone who is not reading diffs. The same material, written for
readers rather than for a repository, is at <https://er7-rust.github.io/news/>.

## 2027-01-01 · er7-cli 0.4.1

Typed with no arguments at a terminal, `er7` now prints its help instead of
waiting for input. Pipelines behave as before.

**Upgrading:** run `cargo install er7-cli`.

## 2027-01-01 · er7-redact 0.11.0, er7-cli 0.4.0 and er7 0.10.0

The built-in redaction policy no longer keeps the month and day of a date
that is not written year-first. Version 0.10.2 kept `0615` of `06151961`.
A new `year` action keeps the year of a year-first date and clears anything
else. A policy file of your own that says `first 4` behaves as before, so
change those lines to `year`. `er7-redact` also warns about a misspelled
segment name and about an option that does nothing. All three releases
require Rust 1.99.

**Upgrading:** install the commands with `cargo install er7-cli` and
`cargo install er7-redact`. Rust code that matches on every `Action` needs
an arm for `Year`. If you use the `cli`, `redact`, or `full` feature, update
`er7` to 0.10.

## 2026-12-29 · er7 0.9.0

The `cli` feature now requires `er7-cli` 0.3, and the `redact` feature now
requires `er7-redact` 0.10.2 or later in the 0.10 series. With no features,
nothing changes.

**Upgrading:** if you use the `cli`, `redact`, or `full` feature, update
`er7` to 0.9.

## 2026-12-27 · er7-cli 0.3.0 and er7-redact 0.10.2

Redaction now catches repeated names ending in Greek sigma even when
punctuation changes the surrounding text. The `er7` command stops before
writing an outline larger than 64 MiB. Set `--max-outline-bytes` for
larger exports. Both commands reject malformed settings even when a later
option replaces them. Install the commands with `cargo install er7-cli`
and `cargo install er7-redact`.

## 2026-12-26 · er7-core 0.1.1 and serde-er7 0.7.1

`er7-core`'s `Message::validate` checks whether a segment name is blank before
rendering the segment to look for blank lines, and its documentation now notes
that a parsed line with no segment name (`|X`) round-trips unchanged while
failing `validate`. `serde-er7` updates its dependency documentation for the
`er7-core` split and adds test coverage for its 4 KiB preallocation cap.

## 2026-12-25 · er7-redact 0.10.1 and er7-cli 0.2.2

Redaction reports use less memory on messages with long, non-standard
segment names. Both commands keep errors on one line even when a file name
contains a Unicode line or paragraph separator. The `er7` outline and
decoded queries escape those separators too. Use `--query` with `--raw`
to read the text as sent.

## 2026-12-25 · er7 0.8.0

The `redact` feature now uses `er7-redact` 0.10, which refuses a policy file with lone carriage returns instead of possibly losing rules from it. With no features, nothing changes.

**Upgrading:** if you use the `redact` or `full` feature, change the version to 0.8, and see the `er7-redact` 0.10.0 entry below.

## 2026-12-25 · er7-redact 0.10.0

A policy file with lone carriage returns, the line ending of old Mac files and of ER7 itself, could lose the rules after one, so values those rules named were left in the output with no error or warning. Such a file is now an error.

**Upgrading:** upgrade from any earlier version. Save policy files with LF or CRLF line endings, and check the output of any policy that is refused, since an earlier version may have skipped some of its rules.

## 2026-12-24 · er7 0.7.0

The `redact` feature now uses `er7-redact` 0.9, which refuses a mistyped policy line instead of redacting nothing for it. With no features, nothing changes.

**Upgrading:** if you use the `redact`, `cli`, or `full` feature, change the version to 0.7 and check your policies with `er7-redact --report`.

## 2026-12-22 · er7-redact 0.9.0

A mistyped policy line such as `rejct mask` or `pid-5 clear` used to load as a rule that never matched, so nothing was redacted. It is now an error. The `er7-redact` command also no longer prints the first word of input it cannot read.

**Upgrading:** upgrade from any earlier version, and check your policies with `er7-redact --report`. With the `redact` feature of `er7`, use `er7` 0.7. A policy file can no longer name a segment that is not three characters; use `reject`, or build the rule in Rust.

## 2026-12-22 · er7 0.6.0

er7 is now a thin wrapper over the new er7-core, with redact, serde, fake, and cli feature flags. The er7 command moved to er7-cli, and gains er7 fake for synthetic messages. It also installs with brew install er7-rust/tap/er7.

**Upgrading:** install the command with `cargo install er7-cli`;
`er7-redact` 0.8 and `serde-er7` 0.7 go with `er7` 0.6.

## Status at a glance

| | |
|---|---|
| First published | 2026-08-15 (`er7`); the workspace was assembled 2026-08-19 |
| Crates | Six, versioned and published independently |
| Maturity | `0.x`. New, and the API may still break in a minor bump. |
| Maintainers | One — [`MAINTAINERS.md`](MAINTAINERS.md) states the bus factor plainly |
| Scope | The ER7 pipe-hat *encoding* includes parsing, queries, edits, writing, structural checks, redaction, and Serde. Profile validation, transport, and conversion to the HL7® FHIR® standard are outside its scope |
| Runtime dependencies | `er7-core` none; `er7` only `er7-core` unless a feature is on |
| Rust | Current stable minus two releases; today 1.99 |
| License | MIT OR Apache-2.0 OR BSD-3-Clause OR GPL-2.0-only OR GPL-3.0-only OR OGL-UK-3.0 OR CC-BY-SA-4.0 |

## 2026-12-20 — Maintenance, dependency, and site updates

Three synchronized patch releases: `er7` 0.5.4, `er7-redact` 0.7.4, and
`serde-er7` 0.6.3. No API, wire-shape, CLI, or redaction-policy behavior
changed. Alongside the lockfile and CI-pin updates, `serde-er7` folds its
integration tests into `tests/main.rs`, the workspace adds tiered local CI
tooling (`bin/ci-local`), and the documentation site upgrades to TypeScript
7.1 with Schema.org JSON-LD entity and FAQ markup. See the
[changelog](CHANGELOG.md) for the full list.

## 2026-12-15 — Bounded CLI input, escaped segment-name redaction, and batch-reader fixes

Three patch releases: `er7` 0.5.3, `er7-redact` 0.7.3, and `serde-er7` 0.6.2.
Both command-line tools add `--max-bytes <BYTES>` to cap input size before
buffering, `er7` retires closed message separators on a bare `MSH` header and
adds the `batch_readers` fuzz target, and `er7-redact` decodes escape sequences
when redacting non-standard segment names and assigns safe placeholders for
BOM-prefixed replacements. See the [changelog](CHANGELOG.md) for the full list.

## 2026-12-15 — Batch boundaries and redaction fixes

`er7` 0.5.2 keeps a local segment that could be mistaken for a trailer
after a batch closed. `er7-redact` 0.7.2 preserves segment numbering when
it replaces a label and leaves groups of empty and explicit-null values
intact. Both commands now report failures when flushing buffered output.
See the [changelog](CHANGELOG.md) for the full list.

## 2026-12-05 — Fixes from a second audit

Three patch releases: `er7` 0.5.1, `serde-er7` 0.6.1, `er7-redact` 0.7.1.
They close ways for patient detail to survive redaction under custom rules,
and ways for a batch reader to drop or split part of a message.
`cargo update` picks them up. [`CHANGELOG.md`](CHANGELOG.md) lists every
change, including four in behaviour.

## 2026-12-03 — A security and privacy audit, acted on

Three releases: `er7` 0.5.0, `serde-er7` 0.6.0, `er7-redact` 0.7.0. An audit
found a way for a few bytes of crafted binary input to crash a `serde-er7`
consumer, and ways for patient detail to survive redaction. Both are fixed.
The default redaction policy now names 77 positions, so **redacted output
changes**: compare it on synthetic messages before upgrading a pipeline.
[`CHANGELOG.md`](CHANGELOG.md) lists every change.

## 2026-11-20 — Releases no longer depend on a long-lived registry token

All three crates now require crates.io Trusted Publishing. A release is a
manual, exact dispatch of a protected GitHub workflow for one crate,
version, and signed commit; a maintainer must approve its `release`
environment before crates.io issues a short-lived OIDC credential. No push,
tag, schedule, or other workflow completion can publish.

The three trusted-publisher mappings and non-publishing exchanges were
verified first. The crates.io owner then enabled Trusted-Publishing-only
mode for `er7`, `er7-redact`, and `serde-er7`; their public records report
that enforcement active, and the legacy local token has been removed. The
full authority boundary and evidence are in
[`spec/trusted-publishing/`](spec/trusted-publishing/index.md).

## 2026-08-29 — `er7-redact` now catches a repeated identifier wherever it appears

Three releases today: `er7` 0.2.0, `serde-er7` 0.2.0, `er7-redact` 0.3.0.

The headline is `er7-redact`'s: a patient name removed from `PID-5` is
often still sitting in a free-text note — "spoke with Mrs Everywoman about
the result" — because no positional rule can see it there. Every policy
now sweeps for that, on by default. It collects the values a rule found at
the positions it named, then redacts those same values wherever else they
turn up, case-insensitively and only as a whole word, so a surname `Wood`
does not catch the `Wood` inside `Woodward`. Turn it off with `known-values
off` in a policy file, if a policy should only ever redact by position.
Read the reasoning in [`docs/policies/`](er7-redact/docs/policies/index.md).

Also in this release: `er7-redact` gained a `--uncovered` flag — the
positions no rule names, the same set a rejecting posture already
computes to decide what to blank, now printable on its own — and `er7`
gained a worked example of building a message from scratch without a
builder API, because `parse_with` already is one for anything expressible
as text.

And underneath all three: the workspace's minimum supported Rust version
policy itself moved from current-stable-minus-three to
current-stable-minus-two — a narrower, more current window — so the floor
moved from 1.95 to 1.96.

Full detail, dated and versioned, is in [`CHANGELOG.md`](CHANGELOG.md).

## 2026-08-28 — A stated intent to adopt Trusted Publishing, and a caveat it surfaced

Every crate here still publishes with a long-lived crates.io API token on
the maintainer's own machine, the way every crate in a small workspace
like this one typically does. The intent to move to Trusted Publishing —
short-lived, OIDC-issued credentials, no token sitting around between
releases — is now recorded rather than left as an unstated someday:
[`spec/trusted-publishing/index.md`](spec/trusted-publishing/index.md)
says it plainly, gated on the mechanism being production-ready across
every forge this repository publishes to or mirrors on, not just the
first one that supports it.

Propagating that intent into [`MAINTAINERS.md`](MAINTAINERS.md) and
[`SECURITY.md`](SECURITY.md) surfaced something the original note did not
name: Trusted Publishing authenticates a *CI workflow run*, and this
project's own releases are run by a person, at a terminal, on purpose —
[`GOVERNANCE.md`](GOVERNANCE.md) states that as a rule, not a habit.
Adopting the mechanism as it exists today would mean moving the publish
step into CI first, which is a governance change and not merely a
credential upgrade. Recorded so the two decisions stay visibly separate
rather than one quietly implying the other.

## 2026-08-28 — GitHub Sponsors is live; Open Collective is not, and says so

GitHub Sponsors joined the donation routes in
[`CONTRIBUTING.md`](CONTRIBUTING.md)'s "Money" section and
[`.github/FUNDING.yml`](.github/FUNDING.yml): confirmed live via GitHub's
own API (`hasSponsorsListing: true`), not assumed from the fact that a
`/sponsors/` URL resolves.

Open Collective did not join them, and that is a finding rather than an
oversight. Checked against Open Collective's own API: an account exists
at `joelparkerhenderson`, but as an `INDIVIDUAL` — a personal contributor
profile, not something anyone could donate to *this project* through —
and no collective exists at `er7-rust` at all. Setting one up needs the
maintainer's own sign-in and a choice of fiscal host, which is not a
decision this project's tooling makes on his behalf. If that changes,
`CONTRIBUTING.md` and `.github/FUNDING.yml` get the row the same day.

## 2026-08-26 — `unsafe` is now a compile error

Every crate root in the workspace carries `#![forbid(unsafe_code)]`: the
three libraries, both binaries, every example, the benchmarks, and the
fuzz targets.

The choice of `forbid` over `deny` is the whole point. A `deny` can be
switched off by an `#[allow(unsafe_code)]` on the next function; a `forbid`
cannot be overridden anywhere below it. So this is a property of the build
rather than a convention somebody has to keep, and it is checkable by
anyone in one command.

It costs nothing here. Nothing in an ER7 encoder needs to reach past the
borrow checker — the whole workload is reading `&str`, walking delimiters,
and building `String`s.

## 2026-08-26 — A security policy, and who decides

[`SECURITY.md`](SECURITY.md) says where to send a vulnerability report,
what counts as one, and — the part most such files skip — what does not.
Six documented limitations are named as explicitly *not* vulnerabilities,
each linked to the specification section that argues for it, so that a
reporter can tell in advance whether they have found a bug or a decision.

It publishes six properties a reviewer can confirm without trusting anyone:
no `unsafe` in any published crate — now compiler-enforced by
`#![forbid(unsafe_code)]` on every crate root — no build scripts, no
filesystem, network, process, or environment access from library code, and
the dependency counts of zero, one, and two. Each row carries the command
that checks it.

It also discloses the awkward thing rather than burying it. Error values
here are deliberately narrow and none carries a field value from a message
body — but `er7::Error::MissingHeader` carries the leading alphanumeric run
of the input's first line, so feeding it something that is not ER7 at all
and then logging the whole error will log that. Better said than
discovered.

Disclosure is coordinated on a ninety-day deadline that applies whether or
not a fix exists. That is deliberate: a project with one maintainer is
exactly the kind that might go quiet, and nobody should be asked to sit on
a finding indefinitely on its behalf.

[`GOVERNANCE.md`](GOVERNANCE.md) arrived with it, and answers the question
an evaluator asks next: who decides. It names the model plainly — one
maintainer, no committee, no legal entity — and then sets out what
constrains that person. The strongest constraint is that the specification
is the authority: "R13 says an unrecognised sequence stays literal, and
this code does not" is a complete argument that anyone can make and that
the maintainer cannot wave away.

## 2026-08-26 — Asking for what this project cannot find out alone

[`RFC.md`](RFC.md) is an open request for comments, and it is unusually
specific about what it wants. Twelve questions, each already recorded as an
open question in a specification section, each with what a real answer
would change: whether the value tree matches the messages your senders
actually emit, what the built-in redaction policy misses, whether the
zero-dependency stance mattered in a real audit at your organisation or
bought nothing, and whether six months of Rust-version window is enough for
your toolchain approvals.

The reason it exists is stated in its first paragraph: this is a
one-maintainer project with no production traffic of its own, and no amount
of additional testing closes that gap. It closes when somebody who runs an
interface says what they saw.

[`CONTRIBUTING.md`](CONTRIBUTING.md) arrived alongside it, covering time,
code, and money — including a plain list of what a donation does not buy.

## 2026-08-26 — The evaluation documents are on the website

Everything a reader needs before adopting this is now a page rather than a
file in a repository: [install](https://er7-rust.github.io/install/),
[comparison](https://er7-rust.github.io/comparison/),
[benchmarks](https://er7-rust.github.io/benchmarks/),
[news](https://er7-rust.github.io/news/), and
[trademarks](https://er7-rust.github.io/trademarks/). The Markdown files in
the repository stay canonical; the pages are the same material written for
readers.

## 2026-08-26 — The HL7® marks, marked

HL7 International lets anyone use its word marks descriptively, and asks
three things in return: the ® on a mark's first use on each page, a
disclaimer wherever the marks appear, and the Fast Healthcare
Interoperability Resources called the "HL7® FHIR® standard". This project
now does all three, everywhere — every document, every website page, every
Rust doc comment, every crate description, and both `--help` outputs.

Two decisions are worth stating, because they are visible. Sample messages,
error strings, citation blocks, and code identifiers are **not** marked: a
`®` inside `MSH|^~\&|…` corrupts the sample, and `no HL7 segments` is a
diagnostic that gets grepped and asserted, not prose that gets read. And
none of this is enforced by good intentions: `bin/check-trademarks` fails
the build if a page drifts.

The policy is [`spec/hl7-trademarks-fair-use/index.md`](spec/hl7-trademarks-fair-use/index.md)
and the notice is [`TRADEMARKS.md`](TRADEMARKS.md).

## 2026-08-26 — What this project claims, and how to check it

A set of documents that answer what an evaluation actually asks, rather
than what a README usually says.

**Benchmarks with their method.** [`BENCHMARKS.md`](BENCHMARKS.md)
publishes measured figures with confidence intervals, on a named machine
and toolchain, from benchmarks in the repository that anyone can run. Three
worth carrying away: a 21 KiB, 402-segment lab result parses in about
260 µs; writing a message back out is roughly twelve times cheaper than
parsing it; and a single `query` is effectively independent of message
length, because it returns on first match rather than walking everything.

**A comparison that says when to choose something else.**
[`COMPARISONS.md`](COMPARISONS.md) puts interface engines, HAPI and the
mature libraries, the other Rust HL7® crates, the sibling `hl7-rust` family,
and hand-rolled pipe splitting in their actual categories — and names four
cases where one of those is the better answer. It claims no performance
comparison, because none has been measured.

**A statement of who is behind this, and what happens if he isn't.**
[`MAINTAINERS.md`](MAINTAINERS.md) inventories every publishing identity,
says the bus factor is one, and lists what is missing — no CI, no signed
commits, no security policy file — rather than omitting it.

**A disclosure of how the software is built.**
[`AI_STATEMENT.md`](AI_STATEMENT.md) states where AI tooling is used, at
what level, under which controls, and with which limitations still
standing.

Also added: [`INSTALL.md`](INSTALL.md), [`CHANGELOG.md`](CHANGELOG.md),
[`TRADEMARKS.md`](TRADEMARKS.md),
[`LICENSE.md`](LICENSE.md) at the workspace root, `CITATION.cff` with an
ORCID, `CODEOWNERS`, [`spec/promote/index.md`](spec/promote/index.md), and
this file.

## 2026-08-25 — The website lives in this repository

The source of <https://er7-rust.github.io> moved into this monorepo, so a
change to a crate's public surface and the page that teaches it land
together. A page that still documents a removed API is now a broken change
rather than a follow-up.

## 2026-08-23 — `er7-redact` 0.2.0: a policy states its posture

A redaction policy now says explicitly whether it accepts or rejects by
default. `Policy::all_but_the_header()` rejects every value no rule
accepts, keeping `MSH` intact — the posture to choose when the message is
unfamiliar, because the failure mode of a missed rule is a redacted value
rather than a leaked one. **This is a breaking change**: existing policies
must say which posture they mean.

## 2026-08-20 — Single-value queries stopped walking the whole message

`query` now returns on first match. Against a 402-segment message that is
85% off a field lookup and 92% off a subcomponent lookup. Fuzz targets and
Criterion benchmarks landed in the same release, and the MSRV policy —
current stable minus three — was pinned across the workspace.

## 2026-08-19 — Three repositories became one workspace

`er7`, `er7-redact`, and `serde-er7` were assembled into one Cargo
workspace with their histories preserved. They still version and publish
independently; what they now share is one `Cargo.lock`, one set of build
checks, and one workspace-level [`spec/`](spec/) holding the policy that is
genuinely common to all three.

## Registry snapshots

These are public crates.io observations for release comparisons. Recent
downloads use the registry's rolling count. Builds and repeat downloads
can contribute to both columns. Outside dependents are distinct crates
beyond this workspace, including related projects and optional dependencies.
The counts cannot tell us how many people or organizations use the software.

### 2026-12-29 22:49 UTC

**11** distinct dependent crates outside the workspace across all rows.

| Crate | Latest stable | Outside dependents | Recent downloads | Total downloads |
| --- | --- | ---: | ---: | ---: |
| [er7](https://crates.io/crates/er7/reverse_dependencies) | 0.9.0 | 3 | 26,761 | 27,414 |
| [er7-cli](https://crates.io/crates/er7-cli/reverse_dependencies) | 0.3.0 | 0 | 16 | 16 |
| [er7-core](https://crates.io/crates/er7-core/reverse_dependencies) | 0.1.1 | 8 | 753 | 753 |
| [er7-fake](https://crates.io/crates/er7-fake/reverse_dependencies) | 0.1.0 | 0 | 24 | 24 |
| [er7-redact](https://crates.io/crates/er7-redact/reverse_dependencies) | 0.10.2 | 0 | 95 | 224 |
| [serde-er7](https://crates.io/crates/serde-er7/reverse_dependencies) | 0.7.1 | 0 | 60 | 162 |

### 2026-12-28 22:15 UTC

**11** distinct dependent crates outside the workspace across all rows.

| Crate | Latest stable | Outside dependents | Recent downloads | Total downloads |
| --- | --- | ---: | ---: | ---: |
| [er7](https://crates.io/crates/er7/reverse_dependencies) | 0.8.0 | 3 | 25,733 | 26,388 |
| [er7-cli](https://crates.io/crates/er7-cli/reverse_dependencies) | 0.3.0 | 0 | 15 | 15 |
| [er7-core](https://crates.io/crates/er7-core/reverse_dependencies) | 0.1.1 | 8 | 653 | 653 |
| [er7-fake](https://crates.io/crates/er7-fake/reverse_dependencies) | 0.1.0 | 0 | 24 | 24 |
| [er7-redact](https://crates.io/crates/er7-redact/reverse_dependencies) | 0.10.2 | 0 | 94 | 223 |
| [serde-er7](https://crates.io/crates/serde-er7/reverse_dependencies) | 0.7.1 | 0 | 59 | 161 |

## Where updates appear

| Channel | What arrives there |
|---|---|
| <https://er7-rust.github.io> | Documentation for all six crates, and the ecosystem map |
| [crates.io](https://crates.io/crates/er7) | Every release, per crate; the authoritative version list |
| [GitHub](https://github.com/er7-rust/er7-rust) | Commits, issues, and releases. *Watch → Releases only* is the low-volume subscription. |
| [`CHANGELOG.md`](CHANGELOG.md) | Change-by-change detail |

There is no mailing list and no social account. If one is added, it will be
announced here first. The plan for how this project reaches people, and the
etiquette that governs it, is [`spec/promote/index.md`](spec/promote/index.md).

## Press and media

**Contact:** Joel Parker Henderson, <joel@joelparkerhenderson.com>. Sole
maintainer, and the only person who can speak for the project. Please say
what you are writing and by when; a same-day reply is likely but not
promised, and [`MAINTAINERS.md`](MAINTAINERS.md) explains why nothing here
is promised.

**Available on request:** background on HL7 v2 and why a pipe-delimited
encoding designed in the 1980s is still the backbone of hospital
integration; why de-identifying a message without changing its shape is
harder than it looks, and why the shape matters; commentary on memory
safety and dependency auditing in health IT; the reasoning behind any
design decision in the project, all of which is written down in the specs.

### Boilerplate, ready to quote

> ER7 Rust is an open-source Cargo workspace of six Rust crates for HL7
> v2 messages in the ER7 pipe-hat encoding: `er7-core` parses, queries,
> edits, and writes them with zero runtime dependencies; `er7` wraps
> `er7-core` and exposes the rest behind feature flags; `er7-redact`
> applies a redaction policy while retaining field numbers;
> `serde-er7` carries a message tree through JSON, YAML, or any other
> Serde data format; `er7-cli` provides the `er7` command; and `er7-fake`
> generates synthetic messages. It is multi-licensed under MIT,
> Apache-2.0, BSD-3-Clause, GPL-2.0-only, GPL-3.0-only, OGL-UK-3.0, or
> CC-BY-SA-4.0, at the user's option, and is maintained by Joel Parker
> Henderson. <https://er7-rust.github.io>

### Facts a story might need, all checkable

- **Six crates**, published on crates.io (the first three from 2026-08-15;
  `er7-core`, `er7-cli`, and `er7-fake` split out on 2026-12-22).
- **Zero runtime dependencies in `er7-core`**, enforced by a test that fails if
  one is added. Criterion lives in a separate unpublished workspace member
  so that even the development dependencies stay empty.
- **A byte-for-byte round trip** holds for unmodified
  [canonical input](er7-core/spec/07-writing/index.md#72-whole-messages-and-the-round-trip-r16)
  with matching render options.
- **Redaction preserves segment order and field numbering.** A `null`
  action can collapse a field's repetitions and components. Review any
  remaining identifiers, especially in free text.
- **`er7-redact --report` lists paths and actions.** It omits the original
  field values. Review policy text before sharing a report. Use synthetic
  examples in tickets, even when demonstrating redaction.
- **Seven licenses at the user's option**, chosen so that a proprietary
  vendor and a public-sector project can both adopt it without asking.
- **A minimum supported Rust version of current stable minus two**,
  chosen because hospital toolchains are approved on a cycle measured in
  quarters.
- **Benchmarks and their method are published**, on a named machine, with
  confidence intervals and the reasons not to over-read them.

### What this project will not say

Stated so nobody has to ask twice, and so no quote implies otherwise:

- **It is not certified or accredited by anyone.** HL7 International has
  not assessed it. No conformance testing body has assessed it.
- **It is not a medical device**, and it makes no clinical claim. See
  [`AI_STATEMENT.md`](AI_STATEMENT.md) §2.
- **It does not validate messages** against the standard's tables, and
  never has. A story describing it as a validator would be wrong.
- **It has no production track record to cite.** It was first published in
  2026. Any story implying hospital deployments would be inventing them.
- **No benchmark comparison against another library exists**, so no
  "faster than X" claim can be sourced to this project.
- **No adoption or download figure will be offered as a success metric.**
  The numbers are public on crates.io and are small, as you would expect of
  a project this age.
- **No example, sample, or screenshot anywhere in this project contains
  real patient data**, and none ever will. Every one is synthetic, by
  policy ([§1.4](spec/01-family-policy/index.md)).

### Trademark

HL7® and FHIR® are registered trademarks of Health Level Seven
International. This project implements a published encoding and is
**independent of, not affiliated with, and not endorsed by** HL7
International. Please carry that qualifier in any coverage; a story that
implies otherwise would be wrong in a way that matters to a standards body.

The full notice is [`TRADEMARKS.md`](TRADEMARKS.md), and the fair-use
policy this project holds itself to — including the rule that puts the ®
on this page — is
[`spec/hl7-trademarks-fair-use/index.md`](spec/hl7-trademarks-fair-use/index.md).

## Corrections

If something on this page — or anywhere in this repository — stops being
true, that is a defect and worth reporting the same way any other defect
is. Everything here is written so it can be checked rather than believed,
which only works if people check.

---

HL7®, and FHIR® are the registered trademarks of Health Level Seven
International and their use of these trademarks does not constitute an
endorsement by HL7.
