# Plan — `er7` Rust workspace

Goal: a production-grade, spec-driven Rust workspace for the ER7 encoding of
HL7® v2 — the `er7` facade, the zero-dependency `er7-core` parser,
`serde-er7`, `er7-redact`, `er7-cli`, `er7-fake`, and the isolated
`er7-bench` and `er7-redact-bench` crates —
professionalized for its real audience: healthcare professionals and the
engineers who serve them, worldwide, in settings where a wrong claim has
clinical cost.

Method: **specification-driven development.** Behavior lives in per-crate
`spec/` directories before it is implemented; cross-cutting policy lives in
the workspace `spec/` (family policy, trademark fair use, MSRV N−2). Per-crate
roadmaps and open tasks stay where they are
(`er7-core/spec/16-roadmap/`, `er7-core/spec/17-open-tasks/`,
`er7-redact/spec/14-roadmap/`, `15-open-tasks/`,
`serde-er7/spec/09-roadmap-and-open-questions/`) — this file holds only what
none of them can: the workspace-level professionalization work. Execution
items live in [`tasks.md`](tasks.md), where a `[x]` means verified, not
intended.

## Production readiness review, 2026-11-19

The three libraries have executable rule indexes and independent release
contracts. This review found two places where the existing checks gave
incomplete evidence for an integrator.

- **Can an operator trust the coverage report?** A field-level `null`
  rule caused `--uncovered` to list leaves the rule actually covered.
  The library inspection also invoked custom callbacks. Coverage now
  reads the original positions, with regression tests for both cases.
- **Which text survives the full pipeline?** A shared synthetic message
  now checks UTF-8 text across parsing, JSON, and selective redaction.
  Ten known-value cases now show when a note survives despite redaction
  of the named field, including different accent representations and
  CJK text below the length threshold or adjacent to another letter.
  See the [policy guide](er7-redact/docs/policies/index.md#values-found-elsewhere).

For release verification, stable CI now includes the redaction benchmark
crate and fails on missing public library documentation. Both CLI
integration suites passed on Linux with Rust 1.100.0 and on a native
Windows runner with stable Rust. Evidence and commands are in the
[production readiness checklist](tasks.md#production-readiness-review-2026-11-19).

The next pass closed two release-evidence gaps. CI now assembles and builds
the exact crates.io archive for each publishable crate, rather than waiting
for `cargo publish` to discover an include-list or normalized-manifest
failure. A workspace coverage baseline then found 93.29% line coverage but
an unevenly tested public ergonomics surface in `serde-er7`; one black-box
conformance test now executes both conversions and mutable dereferencing
for every wrapper. A second black-box test checks that every wrapper's
deserializer identifies its expected shape when the input has the wrong
JSON kind. Line coverage rose to 96.05%, and function coverage from 88.56%
to 95.46%, without adding a percentage-only test or a runtime dependency.

The 2026-11-20 pass completed that work instead of treating the baseline as
the finish line. Tests now cover every error variant, wrapper conversion,
duplicate/missing Serde key, raw query depth, escape selector, CLI argument
and file-I/O failure, redaction no-op, nested null, unrecognised-payload, and
closed-pipe branch. Impossible indexing fallbacks were replaced by direct
iteration, and an unreachable policy parser branch was removed. The merged
LCOV result then was **4,078/4,078 executable lines** across three
published source trees.

On 2026-12-29 the [coverage check](spec/01-family-policy/index.md#12-the-four-checks)
measured **7,087/7,087 executable lines** across 27 Rust files in five
published crates. The sixth crate re-exports their APIs. CI pins
cargo-llvm-cov 0.9.4. The check counts merged line records because the
summary can count copies of functions linked into multiple binaries. It
rejects incomplete records and duplicate lines before displaying a percentage.

## Where the workspace stands (2026-12-29)

Six crates publish independently. The [changelog](CHANGELOG.md) records
released versions. The [release handoff](tasks.md#release-handoff-2026-12-27)
tracks each release through publication and post-publication site updates.
`er7` 0.9.0 published on 2026-12-29, and the site now advertises `er7` 0.9.0
with no pending workspace versions.

The original three crates switched to Trusted Publishing only in November.
The owner removed the legacy local token. Since the December split,
`er7-cli` and `er7-core` have also enabled that mode. Before the next
`er7-fake` release, the owner needs to configure its publisher and enable
`trustpub_only` on crates.io. See [the per-crate procedure](spec/trusted-publishing/index.md#75-each-new-crate-needs-its-own-configuration).
Only the protected GitHub workflow publishes packages. The other source
mirrors need no publishing credentials.

[SECURITY.md](SECURITY.md) documents the reporting process. Recruiting a
second security responder remains open.

## Audit response, 2026-12-22

The 2026-12-22 audit (`docs/audits/2026-12-22.md`, folded into `tasks.md` and removed) found that a misspelled policy rule
could silently leave patient data in the output. The [completed checklist](tasks.md#audit-2026-12-22-commit-82456ec)
records the fixes, tests, and release evidence.

- `er7-redact` 0.9.0 rejects malformed segment names in policy files and
  command-line rules and keeps unreadable input out of diagnostics.
  `Rule::new` still accepts non-standard names for programmatic use.
  Version 0.9.1 added warnings for unmatched segment names and policies
  that redact nothing.
- The maintainer published `er7` 0.6.0 and completed the missing signed tags.
  The [release workflow](spec/trusted-publishing/index.md) checks the tag
  and separates compilation from the job that has publishing credentials.
- Redaction fuzzing and mutation tests across the crates now complement
  line coverage. The follow-up work also covered command-line errors,
  validation costs, and documentation of the crate split.

## Workstreams — professionalization (2026-08 onward)

Six workstreams, shared with the sibling repositories (`hl7-rust`,
`fhir-rust`, `snomed-rust`, `openehr-rust`) so the family converges on one
posture. Open items for each are in `tasks.md`.

1. **Governance.** GOVERNANCE.md, MAINTAINERS.md, and RFC.md exist and are
   candid about the single-maintainer model. The placement gap is closed
   (2026-08-26): the code of conduct now lives at `/CODE_OF_CONDUCT.md`,
   where GitHub's community-health detection reads it, with a
   claim-accuracy clause added and the three linking documents repointed.
   Upgraded to Contributor Covenant 2.1 (2026-08-27), matching what
   `spec/professionalization/index.md` rule 7 initially named, and later
   upgraded to Contributor Covenant 3.0.

2. **Compliance — licensing and trademarks.** One of the strongest of the
   repositories here: TRADEMARKS.md, a checker, and an in-flight sweep
   extending coverage to rustdoc and crate metadata. The checker now runs
   in CI (`.github/workflows/ci.yml`) as well as from `make
   check-trademarks`, and the sweep landed 2026-08-26. The `LICENSES/`
   directory initially landed 2026-08-26 with five texts and now holds all
   seven full license texts.

3. **Security and supply chain.** SECURITY.md is the family's best (in-scope
   categories, documented non-vulnerabilities with spec citations, a
   disclosed leak path, a 90-day disclosure deadline). CI now exists
   (`.github/workflows/ci.yml`, 2026-08-26): the four checks in
   `spec/01-family-policy/index.md` §1.2, an MSRV build, and the trademark
   checker — and, since later the same day, a fuzz smoke job (nightly,
   build plus a brief run of each target). The first hosted run went
   green 2026-08-26, all four jobs. As of 2026-08-27, `cargo deny` covers
   advisories, licenses, bans, and sources for both workspaces (the root
   one and `er7-core/fuzz/`'s own), on every push via `ci.yml`'s `deny` job and
   again every Monday via `audit.yml` regardless of whether anything
   pushed. Also 2026-08-27: commit and tag signing is on, with a
   dedicated code-signing key kept separate from the push-authentication
   one, and GitHub's "Verified" badge went live the same day once the
   maintainer registered that key's public half himself — confirmed by
   `commit.verification.verified: true` via the API on every commit made
   after registration.

   Release checks also verify changes to `allowed_signers` with the
   preceding list. The [rotation policy](spec/trusted-publishing/index.md#77-authorizing-changes-to-the-signing-keys)
   covers both crate publication and binary rebuilds. Maintainers review
   each incoming key and the starting point for this history.

   CI packages all six crates together with `cargo package --locked`.
   This lets a crate resolve unpublished siblings from their archives.
   The package job checks the normalized manifests, builds downstream
   consumers, and runs the site examples. During a pending release the
   examples also run against the advertised library versions, resolving
   every dependency from the registry.

   CycloneDX SBOMs closed the remaining inventory gap 2026-11-19. The
   package CI job now emits a checked CycloneDX 1.7 document for each
   normalized crates.io package plus a separate fuzz-workspace document,
   using pinned `cargo-cyclonedx 0.5.10`. The generator uses one explicit
   target instead of the misleading `--target all` result observed during
   implementation, and `bin/check-sboms` requires exact agreement with
   Cargo's target-filtered normal/build dependency graph. The documents
   remain inventories, explicitly not provenance, attestations, or
   vulnerability scans. Hosted run
   [44535412441](https://github.com/er7-rust/er7-rust/actions/runs/44535412441)
   then proved the complete package, generation, semantic-check, and
   upload path against the committed workspace and fuzz lockfiles; its
   downloaded four-file artifact independently passed `bin/check-sboms`.

4. **Privacy and patient data.** `er7-redact` is a PHI tool, and its claims
   are scoped correctly — "a starting point, not a compliance certification"
   appears in the spec, SECURITY.md, and the CLI usage text. As of
   2026-08-26 the dispersed claims are consolidated in a root `PHI.md` a
   privacy officer can read, including the explicit HIPAA Safe Harbor
   18-identifier coverage/non-coverage table (with categories 12–18 and
   free text honestly marked as uncovered).

5. **Outreach.** The site (`er7-rust.github.io/`, in-repo) publishes
   trademarks, news, and comparison pages, and — as of 2026-08-26 — the
   governance surface too: security, governance, maintainers, RFC, and
   AI-statement routes, each summarizing its root document and naming it
   as canonical (live on the next site publish). CONTRIBUTING.md's
   "Money" section's donation routes are surfaced by
   `.github/FUNDING.yml` as of 2026-08-26.
   The [outreach review](help/outreach/index.md) distinguishes the six
   published versions from locally tested documentation. The
   [CLI](docs/cli-paths/index.md) and [redaction](docs/redaction-review/index.md)
   articles have tested transcripts. The [dependency article](docs/core-dependencies/index.md)
   covers the parser's source and package checks.
   The [submission review](help/outreach/index.md#submission-review)
   covers the forum nomination, directory listings, and newsletter rules.
   Publication and channel submissions remain separate decisions.
   `spec/free-open-source-funding/index.md` closed 2026-08-28: GitHub
   Sponsors was already live and is now surfaced in `FUNDING.yml` and
   `CONTRIBUTING.md`; Open Collective was checked against its own API and
   found genuinely unavailable without the maintainer's own sign-in,
   matching what the sibling `fhir-rust` repository already found on the
   same spec item — stated as an absence, not silently skipped.

6. **Audit and harmonization.** No findings register and no plan/tasks
   history — this file and `tasks.md` are the start. Family conventions to
   converge on: the canonical special-files list (re-synced with the
   `fhir-rust` version 2026-08-26), and per-crate document parity (resolved
   2026-08-26: `serde-er7/` has a CITATION.cff, and every crate README
   records that the root conduct/contributing/security documents cover it —
   one copy, so nothing drifts).

## Open decisions (awaiting a call, not code)

- ~~**Free-text scanning in `er7-redact`**~~ **Shipped 2026-08-29**, as
  `Policy::search_known_values` (D23) — a value found at a named position
  is now redacted wherever else it appears, on by default. No longer open;
  see `er7-redact/spec/14-roadmap/index.md` §14.2 and closed task T1.
- **CI hosting shape** — decided by doing, 2026-08-26: one root workflow
  (`.github/workflows/ci.yml`, no containers), per-crate lanes declined.
  Fuzz smoke joined it later the same day (nightly toolchain, its own
  job, since `er7-core/fuzz/` is its own workspace).

## Non-goals (for now)

- No new crates until the professionalization workstreams are closed.
- No interface-engine ambitions; parsing, mapping, and redaction only.

## Risks & watch items

- ~~The trademark sweep is committed, but the *published* crates predate
  it: the compliance posture in crate doc-comments and manifests reaches
  crates.io only with each crate's next release.~~ **Stale as of
  2026-09-02, and had been since 2026-08-29.** The sweep landed
  2026-08-26 (`2215514`); every crate's *next* release already carries it
  — `er7` 0.2.1, `serde-er7` 0.2.0, and `er7-redact` 0.3.0 all published
  2026-08-29, three days after, and today's `serde-er7` 0.3.0 and
  `er7-redact` 0.4.0 releases confirm it again. Checked against crates.io
  version timestamps directly (`GET /api/v1/crates/<c>/versions`), not
  assumed from the CITATION.cff dates this file otherwise cites — a claim
  found stale while looking at something else, per rule 2 of
  `spec/professionalization/index.md`, not a scheduled audit of this
  line.
- SECURITY.md's "checkable properties" now have a CI workflow behind them:
  its first hosted run went green 2026-08-26, and as of 2026-09-02 it has
  44 runs, 43 green (`gh run list -R er7-rust/er7-rust --workflow=ci.yml
  --limit 200 --json conclusion`), with the one failure — the same
  `61eb30d` flaky CLI-test race — root-caused and fixed the same day it
  happened. No longer a single-run proof of concept — and this line has
  now been re-checked four times in one day (34, 39, 43, 44), entirely
  from this session's own pushes; nothing here says it stopped moving.
- Pseudonyms in `er7-redact` are FNV-1a and documented as not a security
  primitive — any outreach that touches de-identification must repeat that
  framing, not soften it.

## Trademarks

HL7®, and FHIR® are the registered trademarks of Health Level Seven
International and their use of these trademarks does not constitute an
endorsement by HL7.
