[er7-rust](../../index.md) → [help](../index.md) → outreach

# Outreach

[Rule 9](../../spec/professionalization/index.md#rules) requires a check
of the specific material being promoted. The [outreach plan](../../spec/promote/index.md)
covers audiences and timing. This checklist records what a reader can
use today and which corrections are still local.

## Contents

- [Prerequisites](#prerequisites)
- [Verdict](#verdict)
- [Submission review](#submission-review)
- [Recording a baseline](#recording-a-baseline)
- [Re-checking this page](#re-checking-this-page)

## Prerequisites

Checked **2026-12-29**. All six [crates.io](https://crates.io/) package
records pointed to this repository. Each docs.rs module returned HTTP 200
and named the latest stable version from the registry.

| Package and registry record | First published | Verified docs.rs build |
| --- | --- | --- |
| [er7](https://crates.io/crates/er7) | 2026-08-15 | [0.8.0](https://docs.rs/er7/0.8.0/er7/) |
| [serde-er7](https://crates.io/crates/serde-er7) | 2026-08-16 | [0.7.1](https://docs.rs/serde-er7/0.7.1/serde_er7/) |
| [er7-redact](https://crates.io/crates/er7-redact) | 2026-08-17 | [0.10.2](https://docs.rs/er7-redact/0.10.2/er7_redact/) |
| [er7-core](https://crates.io/crates/er7-core) | 2026-12-22 | [0.1.1](https://docs.rs/er7-core/0.1.1/er7_core/) |
| [er7-cli](https://crates.io/crates/er7-cli) | 2026-12-22 | [0.3.0](https://docs.rs/er7-cli/0.3.0/er7_cli/) |
| [er7-fake](https://crates.io/crates/er7-fake) | 2026-12-22 | [0.1.0](https://docs.rs/er7-fake/0.1.0/er7_fake/) |

| Prerequisite | Evidence and remaining work |
| --- | --- |
| First examples | The [CLI tutorial](../../docs/cli-paths/index.md) uses output from the signed release tag's macOS arm64 archive, verified against the release checksums. `bin/check-packaged-consumer` runs the Rust examples in the five locally packaged library READMEs and the core and redaction tutorials. Recheck the registry copies when each crate ships. |
| Release history | [CHANGELOG.md](../../CHANGELOG.md) records versions separately. The [facade release](https://github.com/er7-rust/er7-rust/actions/runs/52374705768) is awaiting review. Use the published version above in examples. |
| Support | [Issue templates](../../.github/ISSUE_TEMPLATE/) cover bugs and wrong claims. The chooser links to private security reporting. [MAINTAINERS.md](../../MAINTAINERS.md#what-to-expect-from-an-issue-or-pull-request) sets a one-week reading target. |
| Conduct and privacy | The [accuracy clause](../../CODE_OF_CONDUCT.md#accuracy-of-software-claims) and private reporting address are present. Follow [PHI.md](../../PHI.md) and demonstrate redaction on synthetic inputs only. |
| Trademarks | The crate names use neither word mark. Follow the [trademark policy](../../TRADEMARKS.md) when referring to HL7® v2 or the HL7® FHIR® standard. Check each draft with `bin/check-trademarks`. |
| Compiler support | All six manifests specify Rust 1.99. The [installation guide](../../INSTALL.md) explains stable minus two. |
| Dependency audits | The [weekly audit](https://github.com/er7-rust/er7-rust/actions/runs/52331332240) passed on 2026-12-28. CI also runs `cargo deny`. |
| Hosted CI | [The run for edafc1b](https://github.com/er7-rust/er7-rust/actions/runs/52374436146) passed. Of the latest 100 runs when checked, 82 passed, 17 failed, and one was cancelled. Local edits still need their own hosted run. |

## Verdict

The [path tutorial](../../docs/cli-paths/index.md) and
[redaction walkthrough](../../docs/redaction-review/index.md) reproduce
output from er7-cli 0.3.0 and er7-redact 0.10.2 respectively. The
[dependency article](../../docs/core-dependencies/index.md) uses the local
workspace, including the new archive check. Before sharing a link,
verify the public copy and its CI run. No outbound activity is recorded
by this review.

**Hold the wider documentation announcement.** The published
[core introduction](https://docs.rs/er7-core/0.1.1/er7_core/) still says
the library performs no validation. The [structural check](../../er7-core/spec/05-value-tree/index.md#56-structural-validation)
is available separately from parsing. The corrected introduction and
README examples are in the working tree. Confirm each correction on its
published page before directing readers there.

Record the first actual outreach in [NEWS.md](../../NEWS.md) and keep
the [ninety-day sequence](../../spec/promote/index.md#310-a-ninety-day-sequence)
relative to the maintainer's start date.

## Submission review

Checked on 2026-12-29. These are local drafts. Check for duplicates and
review the destination's rules again before posting.

### Awesome Rust

The [contribution guide](https://github.com/rust-unofficial/awesome-rust/blob/main/CONTRIBUTING.md)
accepts download counts as evidence of popularity. The [December 28
snapshot](../../NEWS.md#registry-snapshots) recorded **26,388** total
downloads of [er7](https://crates.io/crates/er7), above 2,000 for the
facade alone. Downloads include automated builds. A
[search of existing issues and PRs](https://github.com/rust-unofficial/awesome-rust/issues?q=er7)
found no prior submission.

Proposed PR title — **Add er7 to Parsing**. In the
[reviewed list](https://github.com/rust-unofficial/awesome-rust/blob/d81da486230c7a429b0c0b3b552b1b9fa218415e/README.md#parsing),
insert this single line between `Eliah-Lakhin/lady-deirdre` and
`firecrawl/pdf-inspector` under Libraries → Parsing.

```markdown
  * [er7-rust/er7-rust](https://github.com/er7-rust/er7-rust) [[er7](https://crates.io/crates/er7)] - Parse, query, edit, and write HL7® v2 messages in ER7 format. [![CI](https://github.com/er7-rust/er7-rust/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/er7-rust/er7-rust/actions/workflows/ci.yml)
```

Suggested PR body for the maintainer to review alongside the
[PR checklist](https://github.com/rust-unofficial/awesome-rust/blob/main/.github/pull_request_template.md).

> I maintain [er7](https://crates.io/crates/er7). It lets Rust programs
> address repeated fields by path and preserve the distinction between
> missing, empty, and explicitly null fields when editing a message.
> The crate passed 26,000 total downloads on crates.io by December 28, 2026.

### Crate of the Week

The [December 23 issue](https://github.com/rust-lang/this-week-in-rust/blob/25e8c59bcdb4b64b1bfdcc6bbea6df5a18d485e1/content/2026-12-23-this-week-in-rust.md#crate-of-the-week)
credits a self-nomination and directs suggestions to the
[Rust forum thread](https://users.rust-lang.org/t/crate-of-the-week/2704).
Check the thread for a recent nomination first. A maintainer could
demonstrate the published library with this example.

> I maintain [er7](https://crates.io/crates/er7) and would like to
> nominate it for Crate of the Week. In an HL7® v2 message, a literal
> pipe inside a value is written as `\F\` when using the usual separators.
> With `er7`, you can query the decoded value `A|B` and still write
> the original escape back out. The parser also supports messages that
> declare their own separators.

### Channels to hold or skip

- [This Week in Rust](https://github.com/rust-lang/this-week-in-rust#llm-written-articles)
  excludes LLM-written articles. Keep all three current AI-written
  walkthroughs out of newsletter submissions. The editors have also
  [closed PR submissions for Project/Tooling Updates](https://github.com/rust-lang/this-week-in-rust#projectstooling-updates).
- [Awesome Healthcare](https://github.com/kakoni/awesome-healthcare/blob/master/CONTRIBUTING.md)
  requires production use, adoption, and release quality. The registry
  counts provide no evidence of a production deployment. Hold until
  there is evidence the maintainer can share.
- [Awesome FHIR](https://github.com/fhir-fuel/awesome-FHIR) collects FHIR
  projects. Skip this listing for the current ER7 parser.

## Recording a baseline

Run `bin/adoption` after a release and before outreach. Copy the complete
table, timestamp, and distinct count to the top of
[Registry snapshots](../../NEWS.md#registry-snapshots). Keep prior entries
for comparison. The command prints Markdown and does not publish anything.
If it fails, keep the last snapshot and retry later. Run
`bin/adoption-selftest` to exercise the report offline.

Read each row separately. The same crate may depend on several members
of the workspace. The combined count deduplicates those names. Downloads
include automation. See [§3.13](../../spec/promote/index.md#313-measuring-whether-any-of-it-worked)
for the limits of these measurements.

## Re-checking this page

Re-run before acting on the verdict above if more than a few weeks have
passed since the date this page states, or after any change to
`TRADEMARKS.md`, `.github/`, or a crate's published version:

```sh
for c in er7 er7-core er7-redact serde-er7 er7-cli er7-fake; do
  mod=$(echo "$c" | tr '-' '_')
  curl -fsSL "https://docs.rs/$c/latest/$mod/" | grep -oE "$c-[0-9]+\.[0-9]+\.[0-9]+" | sort -u
done
gh run list --workflow ci.yml --limit 100 --json conclusion --jq 'group_by(.conclusion) | map({result: .[0].conclusion, count: length})'
gh run list --workflow audit.yml --limit 1
bin/check-trademarks
cargo test -p er7-cli --test main cli_path_tutorial_matches_the_binary
cargo test -p er7-redact --test main redaction_tutorial_matches_the_binary
cargo test -p er7-core --test main the_crate_has_no_runtime_dependencies
```

Compare the six reported versions with a fresh `bin/adoption` snapshot.
For package checks, follow [family policy §1.6](../../spec/01-family-policy/index.md).

A row that no longer holds is a defect in this page, reported and fixed
the same way any other stale claim in this repository is — see
[rule 3 of the professionalization spec](../../spec/professionalization/index.md).

---

HL7®, and FHIR® are the registered trademarks of Health Level Seven
International and their use of these trademarks does not constitute an
endorsement by HL7.
