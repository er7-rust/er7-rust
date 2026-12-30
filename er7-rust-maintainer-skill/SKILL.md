---
name: er7-rust-maintainer-skill
description: Technical implementation skill for working ON the er7-rust repository itself (the er7, er7-core, er7-redact, serde-er7, er7-cli, and er7-fake crates, and the er7-rust.github.io site) — not for using the crates as a dependency. Use when implementing a task from a crate's spec, fixing a bug in this repository, changing behavior in er7-core/src, er7-redact/src, serde-er7/src, er7-cli/src, or er7-fake/src, editing a spec/ file, preparing a release, or reviewing a pull request against this repository's own conventions.
---

# er7-rust-maintainer-skill — change this repository correctly

This skill is for **changing** the `er7-rust` workspace itself. If the task
is instead using `er7`, `er7-core`, `er7-redact`, `serde-er7`, `er7-cli`,
or `er7-fake` as a dependency in some other project, that is `er7-skill`, not
this one.

**This file is a Skill-shaped index, not a duplicate of the repository's
own guidance.** The workspace already documents itself exhaustively in
`AGENTS.md` and `spec/`, at the workspace root and inside each crate; this
skill's job is to get an agent to the right one of those files fast,
plus name the handful of rules that are easy to violate by skipping
straight to the code.

## Read this first, in order

1. **The workspace root** [`AGENTS.md`](../AGENTS.md) — the crate
   layout, the non-crate directories (the website, this skill folder, and
   `er7-skill`), and where workspace-level policy lives
   ([`spec/01-family-policy/index.md`](../spec/01-family-policy/index.md)).
2. **The crate you are actually touching** — `er7/AGENTS.md`,
   `er7-core/AGENTS.md`, `er7-redact/AGENTS.md`, `serde-er7/AGENTS.md`,
   `er7-cli/AGENTS.md`, or `er7-fake/AGENTS.md`. Each is a self-
   contained entry point: project snapshot, documentation map, the rules
   that bind every change in that crate, and links to its own topical
   guides (`AGENTS/architecture.md`, `AGENTS/safety.md`,
   `AGENTS/spec-driven-development.md`, and siblings). **Do not guess a
   crate's conventions from another crate** — read that crate's own file.
3. **If the change is to the website**, `er7-rust.github.io/AGENTS.md`.

## Repo layout (verified)

- Cargo workspace (`Cargo.toml`, resolver 2): `er7`, `er7-core`, `er7-redact`, `serde-er7`, `er7-cli`, and `er7-fake`, plus `er7-bench` and `er7-redact-bench` (criterion). Toolchain pinned in `rust-toolchain.toml` (1.101.0 with clippy, llvm-tools, rustfmt); crates declare `rust-version` (1.99, N-2 policy: `spec/rust-msrv-n-minus-2`).
- Each crate has `AGENTS.md`, `AGENTS/*.md` topic guides (architecture, conventions, release, safety, spec-driven-development, testing, workflows), `spec/`, `docs/`, `examples/`, `fuzz/` (`er7-core/fuzz/`), `tests/`.
- Workspace-level specs: `spec/` (family-policy, agent-skills, rust-checked-arithmetic, trusted-publishing, hl7-trademarks-fair-use, software-bills-of-materials, tests/optimizations, ...). Plan/tasks: `plan.md`, `tasks.md`; per-crate backlog in `er7-core/spec/17-open-tasks`, `er7-redact/spec/15-open-tasks`, and `serde-er7/spec/09-roadmap-and-open-questions`.
- Site: `er7-rust.github.io/` (pnpm; `make site-dev`, `make site-check`; standalone WebAssembly path demo in `er7-rust.github.io/demo/`; deployed by `er7-rust.github.io/.github/workflows/deploy.yml`).
- Scripts in `bin/`: `adoption`, `adoption-selftest`, `apt-selftest`, `cargo-dist-apt`, `check-apt`, `check-containers`, `check-containers-selftest`, `check-cryptography`, `check-dist`, `check-dist-selftest`, `check-links`, `check-links-selftest`, `check-packaged-consumer`, `check-packaged-consumer-selftest`, `check-release-signers`, `check-release-signers-selftest`, `check-sboms`, `check-site-examples`, `check-trademarks`, `choco-package`, `choco-package-selftest`, `ci-changes`, `ci-local`, `container-build`, `container-cache`, `container-publish`, `container-scan`, `container-scan-release`, `container-sign`, `container-test`, `container-test-independence`, `container-update-digests`, `container-verify`, `generate-sboms`, `homebrew-formula`, `homebrew-formula-selftest`, `install-cargo-dist`, `install-hooks`, `make-ci-minimum-supported-rust-version`, `make-github-pages`, `package-windows`, `release-checksum.sh`, `scoop-manifest`, `scoop-manifest-selftest`, `test-benchmarks`, `test-ci-local`, `test-coverage`, `test-coverage-selftest`, `third-party-notices`, `winget-manifest`, `winget-manifest-selftest`.
- CI: `.github/workflows/{ci,audit,publish,release,winget-test,choco-test,choco-publish,scoop-test}.yml` (and `er7-rust.github.io/.github/workflows/deploy.yml`).

## Make targets

`make help` lists them: `smoke`, `test-changed`, `ci-fast`, `test-ci-local`, `install-hooks`, `check-trademarks`, `check-links`, `check-cryptography`, `check-containers`, `check-apt`, `check-dist`, `check-site-examples`, `test-coverage` (100% published-source line coverage via cargo-llvm-cov), `ci-minimum-supported-rust-version` (N-2 and N-1), `github-pages` / `publish` (push monorepo, then split the site subdir to the `github-pages` remote), `site-dev`, `site-check`, `test-benchmarks`.

## The one discipline that binds every change

**Spec-driven development.** Behavior lives in a crate's `spec/`
directory before it is implemented:

1. Edit the matching `spec/` section to describe the target behavior.
2. Update that crate's rule index if you added or changed a rule
   (`R<n>`, never reused).
3. Write or update tests that encode the new clauses.
4. Edit the code until the new tests pass and the old ones still do.
5. Update the coverage table that maps every rule to a test.
6. Update derived docs (`index.md`, `docs/**`, `examples/**`, rustdoc
   examples) so they read consistently with the new spec text.
7. Run the four checks (below).
8. Commit, naming the spec section and, if it closes one, the task ID
   (`T<n>`, also never reused — delete the task from `spec/**/open-tasks/`
   in the same change that ships it).

A behavioral change that does not touch the matching `spec/` file is
incomplete, full stop — this applies even to a change that looks small
from the diff.

## The four checks

Run these — workspace-wide, or scoped to the crate you touched with
`-p <crate>` — before treating any change as finished:

```sh
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
cargo fmt --check
for c in er7 er7-core er7-redact serde-er7 er7-cli er7-fake; do
    cargo rustdoc --lib -p "$c" -- -D warnings -D missing-docs
done
```

## Rules that are easy to violate by skipping straight to the code

- **Never put real patient data anywhere in this repository** — not in a
  test, a sample, an example, a comment, or a commit message. All test
  data is synthetic (`SMITH^JOHN`, `MSG00042`, `444333222`). If a user
  pastes a real message to reproduce a bug, rebuild it as a synthetic
  message with the same shape.
- **Never collapse absent, empty, and explicit null.** `is_empty()` and
  `is_null()` must never both be true for the same node; an accessor
  returns `None` for absent, never a default.
- **Never corrupt a message on the way back out.** No trimming,
  normalizing, case-folding, or "fixing" at parse or render time —
  `parse(text).to_er7() == text` for canonical input, always.
- **Do not add a dictionary, a validator, or a transport** to `er7` or
  `er7-redact`. Both crates are deliberately *not* those things; a task
  that seems to need one belongs in a layer above.
- **Dependencies are an audit surface.** Do not add one without the user
  asking for it — check each crate's own dependency count before
  proposing a change that would raise it.
- **If you mention `HL7`, `FHIR`, or `CDA` anywhere**, run
  `bin/check-trademarks` before finishing: the first use of a mark in
  prose on a page needs `®` immediately after it, and the page needs the
  disclaimer verbatim. This applies to every Markdown file, website
  route, Rust doc comment, and crate `description` — including a new file
  you just added.
- **`tasks.md` and `plan.md`** hold workspace-level professionalization
  work only; per-crate roadmaps and backlogs live in each crate's own
  `spec/**/roadmap/` and `spec/**/open-tasks/` — do not add a crate-
  specific task to the workspace files or vice versa.

## Release process

Publishing is only via `.github/workflows/publish.yml` (workflow_dispatch, crates.io Trusted Publishing): inputs `operation` (verify|publish), `crate`, exact `version`, exact 40-char `commit` SHA on main, and a typed confirmation `<operation> <crate> <version>`; a publish needs the signed tag `<crate>-v<version>` pushed first; the maintainer approves the `release` environment after the build job passes. When a release bumps a workspace dependency crate ahead of a sibling that depends on it (such as `er7-core`, or `er7-cli` and `er7-redact` ahead of `er7`), publish and index the dependency on crates.io before dispatching `publish.yml` for the dependent crate ([`spec/trusted-publishing/index.md`](../spec/trusted-publishing/index.md) §7.6). Crates version independently (no workspace version); `CHANGELOG.md` has dated per-crate entries under `## Unreleased`.

Each crate's own `AGENTS/release.md` (or `help/releasing/`) has the
checklist: version bump rules (a `0.x` minor bump is the one allowed to
break), `CHANGELOG.md`'s per-crate-dated entry format, and what
the protected manual publish workflow requires. Cutting a release is a
deliberate decision, not a mechanical consequence of a task closing — say so rather than
publishing as a side effect of finishing a task. That decision — what
ships, and what version it gets — stays the maintainer's alone,
unconditionally. What an agent *may* now be directed to do, once the
maintainer has made that decision: judge whether the scoped release meets
this project's own stated readiness criteria (the four checks, spec/code/
test agreement, correct SemVer classification, a clean
`cargo package --list`), and, combined with the publish authority
[`GOVERNANCE.md`](../GOVERNANCE.md)'s "Release authority" section
describes, dispatch that workflow for it. Deciding that a crate should
release *at all* is not part of that delegation.

---

HL7®, and FHIR® are the registered trademarks of Health Level Seven
International and their use of these trademarks does not constitute an
endorsement by HL7.
