[er7-rust](../../index.md) → [spec](../index.md) → family policy

# §1 Family policy

The policy every crate in this workspace shares. Each crate's own spec
states its own specific rule (a dependency count, a rule-ID prefix, a
section map); this file states the reasoning behind the pattern once.

## §1.1 Dependency minimalism

Every crate in this family treats a dependency as an audit surface, not a
convenience. This is healthcare-adjacent code — `er7` parses HL7® v2
messages, `er7-redact` strips patient identifiers from them, `serde-er7`
carries them through JSON — and each library is meant to sit low in a stack
that a downstream integrator has to review, not just trust. A dependency is
one more thing that reviewer has to read, and one more supply-chain risk
they inherit.

That produces a specific rule per crate, not one shared number:

| Crate | Runtime dependencies | Why |
| ----- | --------------------- | --- |
| `er7-core` | **Zero.** (R25) | It is the bottom of the stack; nothing above it needs it to depend on anything. |
| `er7` | **Exactly one by default: `er7-core`.** ([spec](../../er7/spec/index.md)) | It re-exports the crates below. Each optional feature adds one of them. |
| `er7-redact` | **Exactly one: `er7-core`.** (`er7-redact` D16) | `er7-core` is the value tree being edited; there is no way to redact an HL7 message without a way to represent one. |
| `serde-er7` | **Exactly two: `serde` and `er7-core`.** (`serde-er7` S1, S2) | `serde` is the trait vocabulary this crate implements against; `er7-core` is the tree it wraps. No format crate (`serde_json`, `serde_yaml`, …) is a runtime dependency — this crate is format-agnostic by design. |
| `er7-fake` | **Exactly two: `er7-core` and `fastrand`.** ([spec](../../er7-fake/spec/index.md)) | A random number generator is not written in this workspace. |
| `er7-cli` | **Exactly three: `clap`, `er7-core`, and `er7-fake`.** | It is a program at the top of the stack, not something a library user inherits. |

A pull request that adds a dependency to any of them needs to justify
it against this table, in that crate's own spec, not just in a commit
message.

## §1.2 The four checks

Every crate in this workspace uses the same edition, the same lint
posture, and the same four commands as its definition of "done":

```sh
cargo test                                # unit, integration, and doc tests
cargo clippy --all-targets -- -D warnings # lints, including examples and tests
cargo fmt --check                         # formatting
cargo rustdoc --lib -- -D warnings -D missing-docs # every public item documented
```

Stable CI runs tests and all-target Clippy for both benchmark crates
as well as the published crates. Missing public library docs fail
the CI rustdoc step.

CI also runs the supplemental workspace coverage gate:

```sh
bin/test-coverage  # 100% merged executable lines in published src/ trees
```

This is not renamed as a fifth member of the four checks: those four are
the per-crate definition of done and need only Rust and Cargo. Coverage is
a workspace evidence gate with an additional pinned tool. It runs all targets,
excludes the two benchmark-only crates, and evaluates merged LCOV source-line
records. The merge matters because LLVM otherwise counts copies of the same
generic and linked function in every test and example binary, including
zero-test example harnesses.

For the merged LLVM report, require a complete `SF` record ending in
`end_of_record` for every Rust file under `er7-core/src`, `er7-redact/src`,
`serde-er7/src`, `er7-cli/src`, and `er7-fake/src`. Each must have at least
one `DA` entry. The facade in `er7/src` only re-exports items. If it gains
executable lines, revisit the list of covered source trees.

Count each reported executable line once. Line numbers are positive
integers within the corresponding checked-out file, even if the report
uses a different absolute root. A final line without a newline counts.
Use the innermost crate tree when a parent directory also looks like
a crate's source tree. Hit counts are nonnegative integers. A zero count fails
coverage. Reject malformed or orphaned line records, duplicate files or
lines, stale source files, and mixed workspace roots before printing any
totals. Ignore test and example files outside these trees. The LLVM
`LF` and `LH` summaries can count multiple copies of a function, so use
the merged `DA` entries for both the numerator and denominator.

Clippy's pedantic lints are on (`[lints.clippy] pedantic = "warn"`) and the
checks run with `-D warnings`, so a pedantic finding fails the build like
any other. Run them per-crate (`-p er7`, `-p er7-redact`, `-p serde-er7`)
or across the whole workspace with `--workspace`.

### No unsafe code, anywhere

**Every crate root in this workspace carries `#![forbid(unsafe_code)]`** —
all six published libraries, both binaries, every example, each benchmark crate
and its bench target, and each fuzz target.

`forbid` rather than `deny` is the point. A `deny` can be turned off by an
`#[allow(unsafe_code)]` on the next function; a `forbid` cannot be
overridden anywhere below it, so the guarantee is a property of the build
rather than a convention someone has to keep. Adding `unsafe` to any of
these crates is a compile error, not a review comment.

This costs nothing here. Nothing in an ER7 encoder needs to reach past the
borrow checker: the whole workload is reading `&str`, walking delimiters,
and building `String`s. If a future change ever seems to need `unsafe`, the
right response is to doubt the change — and, if it survives that, to argue
it into this section before removing the attribute from one crate root.

The claim is load-bearing outside the workspace too: it is one of the
checkable properties [`SECURITY.md`](../../SECURITY.md) publishes for a
reviewer, alongside the dependency counts and the absence of build
scripts.

## §1.3 Spec-driven development

All the crates use **spec-driven development**: every behavioural change
starts in that crate's own `spec/` directory, then propagates outward to
tests, code, and docs. The spec is the source of truth, not the
implementation and not this file.

1. **The `spec/` files are canonical.** When a crate's spec and its code
   disagree, the spec is right and the code is a bug — or the spec is
   right and needs updating *before* the code changes.
2. **No silent behaviour changes.** A change to observable behaviour that
   does not touch the matching `spec/` section is incomplete.
3. **Tests express the spec.** A unit test or doc-test is the executable
   form of a spec clause; each crate's testing-strategy section maps every
   rule to the test that enforces it.
4. **Docs follow the spec.** Each crate's `index.md`, `docs/**`, and
   `examples/**` are *derived* — they explain and illustrate the spec,
   they do not define it.

| Artefact | Answers | Example |
| -------- | ------- | ------- |
| `spec/**` | what the crate **does** | "an empty leaf is left empty" |
| `AGENTS/**` | how the code is **written and changed** | "use `checked_sub(1)?` so index 0 yields `None`" |
| `docs/**`, `examples/**`, `index.md` | how a caller **uses** it | "here is how to pull a patient name out of an ADT" |

Rules and tasks have stable IDs, and IDs are never reused, even after a
rule is withdrawn or a task is finished — the commit history is the
archive. Each crate uses its own letter prefix (`R` for `er7`, `D` for
`er7-redact`, `S` for `serde-er7`) precisely so a rule ID unambiguously
names both its crate and its rule; do not read an `R`-numbered guarantee
as applying to `er7-redact`, or a `D`-numbered one as applying to `er7`.

None of the crates maintains a separate `plan.md` or `tasks.md` —
each crate's own spec holds a roadmap section and an open-tasks section
with stable `T<n>` IDs, and that is the whole planning surface.

For the exact change-loop steps (edit spec → update rule index → write the
failing test → change the code → update the coverage table → update
derived docs → run the four checks → commit), and for which spec section
owns which kind of change, see the `AGENTS/spec-driven-development.md`
file inside the crate you are changing — that mapping is necessarily
crate-specific.

## §1.4 Safety: synthetic data only

No real patient data, ever, in any of the crates — not
in tests, not in samples, not in an example, not in a comment, not in a
commit message, not in a conversation pasted into an issue. A redacted
real message is still real patient data; redaction is not a reason to
relax this. Every sample message across the workspace uses obviously
fictional names (`EVERYWOMAN^EVE`, `SMITH^JOHN`, `JONES^WILLIAM`) and
obviously fake identifiers (`444333222`, `PATID1234`, `MSG00042`).

This matters most in `er7-redact`, whose entire purpose is handling
patient identifiers, and each crate's own `AGENTS/safety.md` states what
follows from this rule specifically for that crate — what it is and is not
safe to claim about its own output.

### Multilingual test data

The shared UTF-8 [fixture](../../er7-core/samples/multilingual.er7) exercises
Arabic and Japanese text, a decomposed Latin accent, and an escaped field
separator. The parser and Serde suites compare canonical ER7 bytes across
their round trips. The redaction suite checks the selected leaf and the
exact text around it. These checks cover text after decoding to UTF-8.
For a feed in another encoding, the integration must decode its bytes
before passing text to the crates. MSH-18 alone does not perform that step.

## §1.5 Workspace layout and versioning

The six published crates are members of one Cargo workspace,
sharing one root `Cargo.toml`, one workspace `Cargo.lock`, and one
`target/`. The others depend on `er7-core` via a **path**
dependency (`er7 = { package = "er7-core", path = "../er7-core", version = "0.1" }`)
so that local changes to it are picked up immediately across the workspace without a
crates.io round-trip — the `version` requirement is kept alongside the
path so the manifest is still valid once each crate is packaged and
published independently. Each crate is versioned, released, and published
to crates.io on its own schedule; the workspace does not imply lock-step
releases.

The three original crates kept their git history, preserved via `git subtree`
when they were merged into this workspace. Publishing one crate does not
require publishing the others.

## §1.6 Release artifacts are built in CI

The four checks exercise the workspace checkout, where `er7-redact` and
`serde-er7` see the local `er7-core` path dependency and every test file is
available. A crates.io release is a different build surface: Cargo applies
each manifest's `include` list, strips the path part of a published
dependency, resolves its version requirement from the registry, and builds
from the resulting archive.

CI therefore packages every publishable crate in **one** invocation, then
builds a consumer against the result:

```sh
cargo package --locked -p er7 -p er7-core -p er7-redact -p serde-er7 -p er7-fake -p er7-cli
bin/check-packaged-consumer
```

For `er7-core`, `bin/check-packaged-consumer` checks the normalized
manifest in the archive for [R25](../../er7-core/spec/15-dependencies-and-build/index.md).
All normal, development, and build dependency tables must be empty,
including target-specific and optional entries. Building a consumer on
one platform alone would miss dependencies on another platform.

For both installable commands, `bin/check-packaged-consumer` reads the
normalized `Cargo.toml` inside each `.crate` and requires
`[profile.release] overflow-checks = true` (RCA-ENF-4). The root profile
covers workspace builds. A standalone `cargo install` uses the package's
own profile, so each binary crate repeats the setting. Consumers building
a library as a dependency choose their own profile.

**Each crate declares the first `er7-core` version whose behaviour it
relies on** (`version = "0.1"` beside the path), not `"0"`. With `"0"`, a
sibling published while the workspace `er7` held unreleased changes would
resolve to an older registry `er7` with different behaviour. The audit of
2026-11-25 found exactly that: six MSH-2 characters gave `BadHeader` in the
workspace and were accepted by registry `er7` 0.3.0. A real minimum means
crates.io cannot hand a downstream user that combination.

That is also why the packaging is one invocation. Until the new `er7-core` is
published, crates.io does not have the version the siblings require, and
packaging a sibling alone fails to resolve it. Packaging them together
lets Cargo verify each against the packaged `er7-core`.
`bin/check-packaged-consumer` then unpacks the archives and builds both
a combined consumer against the packaged `er7-core` and one isolated consumer
per direct dependent (`er7`, `er7-redact`, `serde-er7`, `er7-fake` and
`er7-cli`). Pin each to the minimum version of `er7-core` in its normalized
manifest. Identify the package even when the dependency has a different
local name. Before running examples, inspect `Cargo.lock`.
The combined consumer must resolve each of the six crates exactly once
from its local archive at the workspace version. Each minimum consumer
must use the local sibling and exactly one core package at the declared
minimum. The facade uses its default features. The CLI also needs the
packaged `er7-fake` at its workspace version. Check the crates.io source
explicitly. Another registry cannot stand in for crates.io.
Each minimum uses crates.io unless it equals the packaged version
and the crates.io index confirms that version has yet to be published.
A yanked version, a failed index lookup, or a resolution failure for a
published version fails the check. The smoke tests check the MSH-2
header decision and a round trip through each crate. Generate and parse a
seeded synthetic message with `er7-fake`. Exercise `er7_cli::run` by piping
the output of `fake` through `--normalize` and querying its test flag.

The combined consumer also runs the Rust examples from the five
library READMEs and the core and redaction usage tutorials. Read the Markdown from
the extracted packages. Each document gets its own fallible function
and its examples run in order, with no implicit variables. Run from the
extracted `er7-redact` directory so the redaction examples read the
shipped synthetic message and policy. Separate transcript tests cover
the [query](../../er7-cli/spec/index.md#123-the-outline) and
[redaction](../../er7-redact/spec/10-command-line-interface/index.md#102-which-policy-runs)
commands.

Exercise these checks offline with `bin/check-packaged-consumer-selftest`,
including duplicate packages, wrong sources, missing dependencies, and
the six top-level and target-specific cases for R25.

Publish dependencies first. Wait for each required version to appear in
the crates.io index before dispatching a dependent release. This includes
`er7-core` before its dependents, `er7-fake` before `er7-cli`, and optional
dependencies before the `er7` facade. See [§7.6](../trusted-publishing/index.md#76-publish-workspace-dependencies-before-dependent-sibling-crates).

This is deliberately a package-build invariant, not a substitute for the
four checks. The integration suites are not part of the published archives;
they run against the workspace earlier in CI. The package job proves the
complementary facts: each archive can be assembled from its allow-listed
files, its normalized manifest is valid, and the code that actually ships
builds against the registry dependencies a downstream user will receive.

---

HL7®, and FHIR® are the registered trademarks of Health Level Seven
International and their use of these trademarks does not constitute an
endorsement by HL7.
