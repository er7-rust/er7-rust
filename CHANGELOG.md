# Changelog

Notable changes to this workspace, newest first.

The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/)
loosely, with one deliberate departure: **this workspace has no single
version number.** The crates version independently on crates.io, so each
entry below is dated and names the crate versions that carried it. `cargo`
resolves per crate; a date here is what a person needs to line up "the
release where X changed" with what is in their `Cargo.lock`.

Every crate follows [Semantic Versioning](https://semver.org/). While a
crate is `0.x`, a minor bump is the one allowed to break — including a
raised minimum supported Rust version, which is always a breaking change
and never lands in a patch
([`spec/rust-msrv-n-minus-2/index.md`](spec/rust-msrv-n-minus-2/index.md)).

## Unreleased

- `er7-core`, `serde-er7` and `er7-fake` require Rust 1.99, up from 1.98. No
  release of those three carries this yet.
- **The query and redaction benchmark figures of 2026-12-27 are withdrawn.**
  They were measured on a busy machine. `bin/check-benchmarks` now fails on a
  published interval wider than 20% of its estimate.
- CI and `bin/ci-local` run `bin/check-arithmetic`, which refuses saturating,
  wrapping, and overflowing calls in production code. A change to a tutorial
  that a test includes now runs that test. `bin/ci-local --full` says when it
  skips coverage, and the release workflow warns when it skips a smoke test.
- Coverage checks now reject malformed, duplicate, and incomplete line
  records before reporting a percentage. Local CI runs coverage and
  package self-tests on script and workflow changes without building Rust.
- The site example check now builds pending and published versions in
  separate directories. The published run resolves the entire crate family
  from crates.io. Package checks verify each expected crate's source and
  version before running examples.
- Added a [redaction walkthrough](docs/redaction-review/index.md) with
  six tested commands. Corrected report excerpts and coverage examples.
  The packaged consumer runs the redaction tutorial on the shipped samples.
- Documented [how to check the core dependency tree](docs/core-dependencies/index.md).
  Packaging checks now reject dependencies in the normalized core manifest,
  including target-specific entries.
- Added a [command-line walkthrough](docs/cli-paths/index.md) for a
  misplaced field. Tests compare its transcript with the binary and run
  Rust examples from packaged library READMEs and the core tutorial.
- Clarified structural validation, canonical round trips, and the limits
  of redaction in the core documentation and public project descriptions.
- Crate and binary release checks now verify each change to
  `allowed_signers` against the previous list. The binary workflow
  checks the signed tag against the package version in the tagged manifest.
- Added `bin/adoption` for a dated snapshot of public downloads and
  reverse dependencies. No visitor analytics scripts were added.
- Corrected the installation and batch examples. Package checks now run
  the downstream guide's recipes and the site's error classification example
  against both the advertised and pending versions during a release.
- Added a browser demo on the paths page. It runs `er7-core` locally
  through WebAssembly and compares raw and decoded values in a synthetic
  message. The navigation now scrolls away to keep linked headings visible.
- Expanded the Rust API guide and crate selector to cover all six crates.
  The packaged examples now exercise bounded batch reading, structural
  validation, and a synthetic message redacted before a JSON round trip.
- Fixed APT staging so unfinished builds cannot add local packages to a
  later release. Verification checks both architectures and compares each
  index entry with its archive. Binary releases generate licence notices
  from the tagged sources.
- Restored zero Cargo calls for non-Rust changes in `bin/ci-local --changed`.
  Added VS Code reporting tasks and preserved parser source paths when
  debugging with compiler caches installed.
- Added `cargo-dist` (`0.33.1`) configuration (`dist-workspace.toml`,
  `[profile.dist]` inheriting `overflow-checks = true`,
  `bin/install-cargo-dist` with pinned SHA-256 digests, `bin/check-dist`, and
  `bin/check-dist-selftest`) across eight targets (macOS, Linux gnu and musl,
  and Windows msvc on arm64 and x86-64) and wired `cargo-dist` archives, shell
  and PowerShell installers, and `dist-manifest.json` (`cargo-binstall`) for
  both `er7-cli` and `er7-redact` into the hardened
  `.github/workflows/release.yml` workflow without replacing it
  ([`spec/cargo-dist/`](spec/cargo-dist/index.md)).
- Switched Debian and Ubuntu `apt` packaging to `bin/cargo-dist-apt`
  targeting `er7-rust/apt` (<https://er7-rust.github.io/apt>, flat DEB822
  `Suites: ./`, OpenPGP Ed25519 key
  `82BF111F447042D14B08AF68D2724C1A0E3153FD`), added `[package.metadata.deb]`
  to `er7-cli` (`er7`) and `er7-redact` (`er7-redact`) with
  `depends = "libc6"`, rewrote `bin/check-apt` and `bin/apt-selftest` to
  test packaging configuration and multi-package `cargo-dist-apt` publishing,
  retired `bin/build-deb`, `bin/build-apt-repository`,
  `bin/build-linux-binaries`, and the in-monorepo `static/apt/` layout, and
  updated installation docs, `MAINTAINERS.md`, `SECURITY.md`, the
  cryptography inventory, the site, and all four `llms` maps
  ([`spec/apt/`](spec/apt/index.md)).
- Updated workspace `Cargo.lock` (`cc` `1.16.0`, `libc` `0.2.192`,
  `proc-macro2` `1.0.112`, `thiserror` `2.0.24`, and `thiserror-impl`
  `2.0.24`), `er7-core/fuzz/Cargo.lock` (`cc` `1.16.0`, `libc` `0.2.192`),
  and website dependencies (`@sveltejs/kit` `3.7.0`, `svelte` `5.63.0`,
  `vite` `8.4.6`, `@sveltejs/adapter-static` `4.0.2`,
  `@sveltejs/ts-content-mapper` `0.2.2`, `@sveltejs/vite-plugin-svelte`
  `7.4.0`, `svelte-check` `4.8.2`, and the Lily Design System packages).
- Present-tense project documents, specs, `AI_STATEMENT.md` (1.12.0),
  `er7-rust-maintainer-skill`, `INSTALL.md`, `index.md`, the website
  (including `/about/`, `/security/`, `/install/`, and `schema.ts`), and both
  `llms.{txt,json}` maps now consistently describe all six published crates
  (`er7`, `er7-core`, `er7-redact`, `serde-er7`, `er7-cli`, and `er7-fake`),
  the current Trusted Publishing configuration state, nine fuzz targets, the
  five-crate executable-source coverage gate, and the `apt` and Podman
  installation paths.
- Rootless Podman `FROM scratch` OCI container recipes (`Containerfile`,
  `bin/container-*`, and `bin/check-containers`) build, test, scan, sign, and
  offline-verify static non-root (`65532:65532`) `er7` and `er7-redact` images
  for `linux/amd64` and `linux/arm64`
  ([`spec/containerization-with-podman/images/index.md`](spec/containerization-with-podman/images/index.md),
  rules P1–P10).
- The Homebrew formula has bottles, so `brew install er7-rust/tap/er7` no longer
  fails on a Mac whose Command Line Tools are out of date.
- Install directions for Homebrew and winget in `INSTALL.md`, the READMEs, the
  website, `llms.txt`, and `llms.json`.
- The publish workflow compiles and tests in one job and publishes from
  another, so third-party build code never runs beside the publishing token.
  It refuses a version whose signed tag is missing.
- A new fuzz target, `redact`, checks that redaction keeps every segment,
  writes text that parses, and reports exactly what changed.
- CI compares `rust-version` across every workspace member and makes an SBOM
  for each of the six published crates.

## 2027-01-01, `er7-cli` 0.4.1

- **`er7`:** typed with no arguments at a terminal, the command prints its help
  and exits 0, where it used to wait for input. Piped and redirected input is
  outlined as before.

## 2027-01-01, `er7-redact` 0.11.0, `er7-cli` 0.4.0 and `er7` 0.10.0

- **`er7-redact`: the built-in policy no longer keeps the month and day of a
  date that is not written year-first.** `first 4` kept `0615` of
  `06151961`. A new `year` action keeps the year of a year-first date and
  clears anything else, and the built-in date rules use it. Breaking:
  `Action` has a new variant, and reports now say `year`. A policy file that
  says `first 4` behaves as before, so change those lines to `year`.
- **`er7-redact`: the command warns about a misspelled segment name.** A
  segment sent as ` PID` or `pid` is reached by no `PID` rule, so the
  built-in policy wrote the patient's name out and said nothing. The values
  are still not redacted, and the exit code is still 0; there is now a line on
  standard error.
- **`er7-redact`: the command warns about an option that does nothing**, such
  as `--terminator` with `--report`, or a key that no action uses. The output
  and the exit code are as before.
- **`er7` command:** `--help` and the specification say that `--query --raw` writes
  control characters as they are.
- `er7` 0.10.0: the `cli` feature now requires `er7-cli` 0.4, and the `redact`
  feature now requires `er7-redact` 0.11. **Breaking**, because of the new
  `Action` variant. With no features, only the minimum Rust version changes.
- **Breaking:** `er7`, `er7-cli` and `er7-redact` require Rust 1.99, up from
  1.98 (the N-2 policy; current stable is 1.101).
- `cargo install er7-cli` and `cargo install er7-redact` now build with release
  overflow checks. Versions 0.3.0 and 0.10.2 did not.
- Every library and binary denies the checked-arithmetic lints outside tests
  (RCA-ENF-1), and `clippy.toml` bans `unwrap_or_default` and `clamp`
  (RCA-ENF-2). No behaviour changes.

## 2026-12-29, `er7` 0.9.0

- The `cli` feature now requires `er7-cli` 0.3, and the `redact` feature
  now requires `er7-redact` 0.10.2 or later in the 0.10 series. The default
  feature set is unchanged.

## 2026-12-27, `er7-cli` 0.3.0 and `er7-redact` 0.10.2

- `er7-cli` limits outline output to 64 MiB by default. Use
  `--max-outline-bytes BYTES` to set a different limit. Oversized outlines
  fail before writing. `--max-bytes` still limits input independently.
- `er7-cli` validates every supplied `--message`, `--terminator` and
  `--max-bytes`. `er7-redact` validates every `--key`. A later setting
  can no longer hide a malformed value.
- `er7-redact` now matches repeated values ending in Greek sigma even
  when punctuation changes how the surrounding text lowercases. The
  known-value sweep compares `Σ`, `σ` and `ς` alike in notes and local
  segment names (D23).

## 2026-12-26, `er7-core` 0.1.1 and `serde-er7` 0.7.1

- `er7-core`: `Message::validate` no longer writes out every segment to look
  for blank ones. Its documentation now says that it rejects one kind of
  parsed message, a line with no segment name.
- `serde-er7`: updated documentation for `er7`'s `er7-core` split and added
  unit-test coverage for the 4 KiB preallocation cap (§5.5).

## 2026-12-25, `er7-redact` 0.10.1 and `er7-cli` 0.2.2

- `er7-redact --report` and `--uncovered` use short labels for non-standard
  segment names as they build each row. This avoids copying a long name
  for every field. Rust callers can use `Redactor::redact_with_shareable_report`
  and `Redactor::shareable_uncovered` for the same behaviour.
- Both commands escape line breaks in file names and unknown options,
  including Unicode line and paragraph separators. The `er7` outline and
  decoded queries also escape those separators. Raw queries preserve them.

## 2026-12-25, `er7` 0.8.0

- **Breaking:** the `redact` feature requires `er7-redact` 0.10, which refuses a
  policy file with a lone carriage return. Version 0.7 used 0.9, which could skip
  the rules after one.
- With no features, nothing changes.

## 2026-12-25, `er7-redact` 0.10.0

- **Breaking:** the command and `Policy::parse` refuse a policy file with any
  line break other than LF or CRLF, and a `--rule` with any at all (D28). A lone
  carriage return used to hide every rule after it when the line had a comment,
  and became part of the replacement text when it did not, so values the policy
  named were written out with no error or warning. Save policy files with LF or
  CRLF.
- A segment name that `mask`, `first`, or `last` cannot write gets a placeholder
  that a second pass keeps, such as `XXXXXXXX` for `mask X` in place of
  `REDACTED`.
- `Redactor::redact_without_report` redacts without building the report, which
  can be far larger than the message. The command uses it unless `--report` is
  given.
- The warning about a policy that cannot redact now speaks only of ER7 messages.
  It could appear beside a masked payload that is not ER7.
- A line break or other control character in a file name is escaped in an error
  message, which stays on one line.
- The FAQ said to test `--report` for empty output. That misses a batch in which
  nothing changed, which still has headings. Look for the expected paths under
  each message's heading.

## 2026-12-24, `er7-cli` 0.2.1

- `er7 fake` without `--seed` names its random seed on standard error, so that
  `--seed` can repeat the run exactly. Standard output is unchanged.

## 2026-12-24, `er7` 0.7.0

- **Breaking:** the `redact` feature requires `er7-redact` 0.9, which refuses a
  mistyped policy line such as `pid-5 clear`. Version 0.6 used 0.8, which
  accepts that line and redacts nothing for it. A policy file can no longer name
  a segment that is not three characters.
- **Breaking:** the `cli` feature requires `er7-cli` 0.2, which refuses an option
  that has no effect.
- With no features, nothing changes.

## 2026-12-24, `er7-redact` 0.9.1

- `--key-file <FILE>` reads the pseudonym key from a file, which keeps it out of
  the process list and shell history. An unusable `--key` is no longer repeated
  in the error message.
- The command warns on standard error when a `--policy` or `--rule` rule names a
  segment that is nowhere in the input, such as `PDI-5` for `PID-5`, which used
  to leave the name in place without a word. Segments that the built-in policy
  names cause no warning.
- It also warns when the policy cannot redact anything. An empty policy file
  used to write every message out unchanged without a word.
- The exit code and standard output are unchanged. A script that treats any text
  on standard error as a failure will notice.

## 2026-12-23, `er7-cli` 0.2.0

- **Breaking:** an option that would have no effect is an error (C6). `--raw`
  with `--normalize`, and `--terminator` without `--normalize`, were accepted
  and ignored; remove the option from any script that passes it.
- The outline and `--query` escape the Unicode characters that reorder text, so
  a terminal cannot show a value in a false order.
- Releases include Windows archives for x64 and arm64, and
  `bin/winget-manifest` writes the winget package from them.

## 2026-12-22, `er7-redact` 0.9.0

### Fixed

- **Breaking:** a policy file or `--rule` line naming a segment that is not
  the standard three-character shape is an error (D27). A mistyped directive
  (`rejct mask`) or a lowercase name (`pid-5 clear`) used to load as a rule
  that never matched, so nothing was redacted and the run exited 0.
  `Rule::new` and `Policy::with` still accept any name; `Display` writes
  such a rule as `<unwritable>`.
- The `er7-redact` command no longer prints the first word of input it cannot
  read. A three-letter name in capitals used to be printed (D26).

## 2026-12-22

- The Homebrew formula installs prebuilt binaries from the GitHub release,
  built by `.github/workflows/release.yml`; each archive and the Debian
  package carry third-party licence notices (`bin/third-party-notices`).

`er7` 0.6.0, `er7-core` 0.1.0, `er7-redact` 0.8.0, `serde-er7` 0.7.0,
`er7-fake` 0.1.0, `er7-cli` 0.1.0.

### Added

- **Breaking:** `er7` is a thin wrapper over the new `er7-core`, with
  `redact`, `serde`, `fake`, `cli`, and `full` features. `er7-redact` and
  `serde-er7` build on `er7-core`, so use them with `er7` 0.6.
- `er7-cli` (new crate): the `er7` command, its arguments read by `clap`.
- `er7-fake` (new crate): synthetic messages, and the `er7 fake` command.
- `bin/homebrew-formula`: generates the Homebrew formula for `er7-cli`
  ([`spec/homebrew/`](spec/homebrew/index.md)).
- `bin/build-linux-binaries`, `bin/build-deb`, `bin/build-apt-repository`:
  build an `er7` Debian package and signed apt repository
  ([`spec/apt/`](spec/apt/index.md)). Not yet published.

### Changed

- **Breaking:** `er7` is now a library only; its `er7` binary moved to
  `er7-cli`. The next `er7` release therefore needs a minor version bump.
  Existing options, output, and exit codes are unchanged. A file literally
  named `fake` must now be written `./fake` or `-- fake`, and some
  argument errors are worded differently.

### Fixed

- Local CI: a pre-push hook run from a linked worktree could write into the
  real repository; a misspelled `--changed` base, a file renamed out of a
  crate, and the hook's `changed` mode each skipped checks; a benchmark-only
  change failed the run.

## 2026-12-20 — `er7` 0.5.4, `serde-er7` 0.6.3, and `er7-redact` 0.7.4

Synchronized maintenance patch releases across all three crates. No API,
wire-shape, CLI, or redaction-policy behavior changed; `er7-redact` keeps
its minimum requirement `er7 = "0.5.3"`.

### Changed

- `serde-er7`: folded `tests/spec_links.rs` into `tests/main.rs`
  (`tests/spec_links/mod.rs`) and updated rustdoc specification tag links to
  `serde-er7-v0.6.3`.
- Workspace & CI: updated `Cargo.lock` (`autocfg 1.5.2`, `cc 1.14.0`,
  `find-msvc-tools 0.1.18`) and `er7/fuzz/Cargo.lock` (`cc 1.14.0`,
  `find-msvc-tools 0.1.18`, `getrandom 0.4.4`, `jobserver 0.1.36`,
  `r-efi 7.2.0`); updated `dtolnay/rust-toolchain` (PR #12), pinned
  `cargo-llvm-cov` `0.9.4`, and `actions/upload-pages-artifact` `5.0.1`;
  refreshed `spec/post-quantum-cryptography/inventory/index.md` with
  2026-12-20 measurements.
- Local CI and testing optimizations ([`spec/tests/optimizations/index.md`](spec/tests/optimizations/index.md)):
  - Added `[profile.smoke]` (`retries = 0`, `fail-fast = true`, `status-level = "fail"`, `final-status-level = "slow"`) to `.config/nextest.toml` while keeping `retries = 0` in `[profile.default]` and `[profile.ci]`.
  - Added `bin/ci-changes` to classify changed files (`--stdin`, `--base REF`, or working tree plus untracked) with `er7` dependency fan-out and zero-Cargo skipping for docs/site-only changes.
  - Added `bin/ci-local` (`--smoke` default, `--changed [BASE]`, `--fast`, `--full`, `--list`, `--keep-going`, `CARGO_NEXTEST=0`, and clean-room `kache` wrapper sanitization unless `CI_KEEP_CACHE=1`).
  - Added `bin/test-ci-local`, `.githooks/pre-push` (4-mirror stamp deduplication in `$(git rev-parse --git-dir)/ci-local-pre-push.stamp`), `bin/install-hooks`, and `Makefile` targets (`smoke`, `test-changed`, `ci-fast`, `test-ci-local`, `install-hooks`).
- Site (`er7-rust.github.io`): upgraded to TypeScript `7.1.2` with
  `svelte-check` `4.8.1` and `@sveltejs/ts-content-mapper` `0.2.1`, updated
  SvelteKit (`3.5.3`), Svelte (`5.61.1`), Vite (`8.4.4`), and Lily Design
  System packages, added the 7-way SPDX `license` field to `package.json`,
  and added Schema.org JSON-LD entity and FAQ markup (`src/lib/schema.ts`).

## 2026-12-15 — `er7` 0.5.3, `serde-er7` 0.6.2, and `er7-redact` 0.7.3

**`er7` is published first**: `er7-redact` now requires `er7 = "0.5.3"`.
`serde-er7` 0.6.2 is a synchronized patch release updating its rustdoc spec
tag links with no wire-shape or API changes.

### Added

- `er7` and `er7-redact` commands (2026-12-15): `--max-bytes <BYTES>` caps the
  number of bytes read from `FILE` or standard input, stopping at `BYTES + 1`
  bytes and exiting 1 before modifying `-o` (`er7` §12.1/§12.4, `er7-redact`
  §10.1/§10.4).
- `er7` (2026-12-15): added the `batch_readers` fuzz target in `er7/fuzz/`
  (eight targets total), deterministic generated property tests, and CLI golden
  snapshot tests across `er7` and `er7-redact`.

### Fixed

- `er7-redact` (2026-12-15): segment-name redaction under a rejecting posture
  or the known-value sweep decodes ER7 escapes before matching or applying
  actions, compares against decoded text so a second pass is idempotent
  (`D10`, `D23`), and assigns a safe placeholder when a replacement starts with
  a UTF-8 byte order mark (`'\u{feff}'`, `D1`, §4.4).
- `er7` (2026-12-15): `split_messages` and `read_messages` retire the previous
  message's field separator when opening a bare `MSH` segment, and
  `MessageReader::next` classifies buffered `MSH` boundaries once (`R21`,
  `R27`, §9.2).
- `er7` and `er7-redact` commands (2026-12-15): temporary-file creation uses
  checked addition (`checked_add`) rather than saturating arithmetic.

## 2026-12-15 — `er7` 0.5.2 and `er7-redact` 0.7.2

The built-in policy still names 77 positions. The pseudonym function is
unchanged. The `er7-redact` command uses the batch reader fix in `er7`
0.5.2, now its minimum dependency.

### Fixed

- `er7-redact`: `Action::Null` on a field, repetition, or component now
  collapses only when at least one descendant leaf carries text; containers
  holding only empty and explicit-null leaves are left untouched.
- `er7-redact`: `Policy::Display` now writes `unrecognised  <unwritable>` when
  `Policy::unrecognised` is `Unrecognised::Apply(Action::Keep)`, matching its
  fail-closed `Error::NoReplacement` runtime behavior.
- `er7-redact`: rewriting a non-standard segment name never collides with a
  surviving segment ID, a standard three-character segment ID, or a segment ID
  named by a rule. Placeholder selection accounts for labels kept by custom
  actions, known-value matches, and explicit nulls. A segment whose rendered
  line becomes blank after redaction receives a placeholder so it survives
  reparsing.
- `er7-redact` checks fewer candidates when many known values share a
  first word. The first matching value in collection order still wins.
- `er7`: `split_messages` and `read_messages` retire closed `FHS`/`BHS`/`MSH`
  separators when consuming `BTS` and `FTS` trailers or opening a new header, so
  subsequent standalone messages keep local segments such as `BTS!LOCAL`.
- `er7` and `er7-redact` commands: flush standard output before returning
  success so buffered CR-terminated write errors are reported (exit 1) while
  keeping `BrokenPipe` as exit 0.

## 2026-12-05 — `er7` 0.5.1, `serde-er7` 0.6.1, `er7-redact` 0.7.1

**`er7` is published first**: `er7-redact` now requires `er7 = "0.5.1"`.

Fixes for the 2026-12-03 audit. Four change behaviour a caller might rely
on: `er7 -o` needs a writable directory, `validate()` rejects segments that
would be dropped as blank, `uncovered` can list a new kind of path, and a
redacted segment name can be written as `REDACTED`.

### Fixed

- `er7-redact`: rewriting a non-standard segment name no longer changes how
  its fields are redacted and written. `reject replace MSH` could leave a
  field untouched. A name that would be blank, or a header or envelope name,
  is now written as `REDACTED`, so `reject clear` no longer drops a segment.
- `er7-redact`: `Policy::append` no longer switches off a rejecting default
  when the appended posture is `Reject(Keep)`.
- `er7`: `split_messages` and `read_messages` no longer drop a local segment
  such as `BTS-LOCAL|1` as a batch envelope, or split a message at
  `MSH-LOCAL`.
- `er7` command: `-o` replaces the file in one step, so a failed write leaves
  the old content. The destination's directory must now be writable.
- `er7-redact`: a whole-segment rule that spells a directive, such as one for
  a segment named `REJECT`, is written as `<unwritable>`, so a saved policy no
  longer reloads without it.
- `er7`: `Message::validate` accepts a later header's field 2 as `parse`
  stores it, and now rejects a segment that would be dropped as a blank line.
- `er7-redact`: `uncovered` and `--uncovered` now list a non-standard segment
  name that no rule names, as a path with no field.
- `serde-er7`: specification links in the generated documentation point at the
  release's tag instead of at paths that do not exist there.

## 2026-12-03 — `er7` 0.5.0, `serde-er7` 0.6.0, `er7-redact` 0.7.0

**`er7` is published first**: both siblings now require `er7 = "0.5"`.

### Breaking behaviour

- `er7-redact`: the default policy, `Policy::patient_identifiers()`, names
  more positions (77 rules, up from 40). Beyond those listed below it adds
  `NK1-12.1`, `13`, `26`, `33.1`, `38`, `40`, `41`; `PV1-44` and `45` (to the
  year), `50.1`, `52`; and `GT1-16` to `18`, `19.1`, `42`, `45`, `46`, `51`, `56`.
- `er7-redact`: `null` rules no longer write `""` into empty fields,
  repetitions, or components.
- `er7-redact`: the known-value sweep requires a word boundary only beside an
  alphanumeric edge of the value, so it now catches `Tel(919)379-1212`.
- `er7`: `Error::MissingHeader` carries at most 8 characters of the name it
  found.
- `serde-er7`: deserialization rejects invalid separators and trailing
  positional elements; wrong-length errors have new text.

### Fixed and changed

- `er7-redact`: `""` is ordinary text when `"` is a message delimiter.
- `er7-redact`: a written-out policy can no longer reload as a different
  one; a value a policy line cannot hold is written as `<unwritable>`, which
  fails to load.
- `er7-redact` CLI: `--output` replaces the file atomically (the output
  directory must be writable); `-k` is documented as visible in `ps`.
- Both CLIs no longer panic on non-UTF-8 arguments.
- `er7` CLI: an outline label that no path can spell now starts with `!`.
- `er7`: `Message::validate` also requires the written header to parse back
  to the same separators.
- `serde-er7`: struct keys may be given as bytes or a field index. Tests use
  `postcard` in place of the unmaintained `bincode` (RUSTSEC-2025-0141).

### Also in this release

- `er7::escape::unescape` now borrows text containing only literal escape
  sequences, including formatting commands and local extensions.
- Formatting an `er7::Message` or `serde_er7::Message` with `Display`
  writes directly to the destination, avoiding a temporary copy of the
  complete message.
- `serde-er7` reuses owned strings when deserializing subcomponents, saving
  one allocation and text copy per nonempty leaf when consuming a JSON value.
- `er7-redact` now calls a custom action once per rule application to a
  leaf. The known-value sweep learns from the actual edit. Returning
  `None` on the first call fails redaction and preserves the input message.
- `er7-redact` adds `shareable_paths` for formatting multiple paths from
  one message. The CLI uses it in `--report` and `--uncovered` to avoid
  rescanning the message for every row.
- With `--message N`, the `er7` and `er7-redact` CLIs now identify the
  selected message by its original batch number in errors. The redactor
  uses that number in `--report` and `--uncovered` comments as well.
- `er7::read_messages` retries interrupted reads, preserving partial lines
  and messages. At the first EOF it delivers any buffered final message
  and stops reading the source. `MessageReader` now implements `FusedIterator`.
- `er7` preserves bare `MSH`, `FHS`, and `BHS` segments in fragments and
  message bodies. Their field lists are empty, so writing them back keeps
  the field separator absent.
- The `er7` CLI now includes the component index in outline labels for
  fields such as `ZXX|A&B`, so each label can retrieve its displayed
  subcomponent with `--query`. Labelling repeated segments takes two
  passes over the message.
- `er7` now honors repetition, component, and subcomponent indices on header
  delimiter fields. For example, `MSH-2[2]` returns no match. Queries and
  `Segment::first_value` read existing delimiter leaves literally.
- `er7-redact` now finds eligible overlapping whole-word matches in the
  known-value sweep. Under a rejecting default, each unnamed leaf receives
  only the default action, even when its output contains a known value.
- `serde-er7` caps untrusted sequence preallocations (`Field`, `Repetition`,
  `Component`) to bound memory on malformed binary inputs, validates
  deserialized `Separators` via `er7::Separators::validate()`, rejects
  trailing elements in positional sequences, deserializes map keys without
  allocating temporary `String`s, and derives `Copy`/`Default` on `Strict<T>`
  with `Display` for `Strict<T>` and `Separators`.
- `er7-redact` now redacts unnamed non-standard segment names under a
  rejecting posture and in the known-value sweep, maps `first N`/`last N`
  to `replace REDACTED` during the known-value sweep, indexes
  punctuation-prefixed known values (such as phone numbers) by their first
  alphanumeric run for linear-time matching, keeps empty leaves empty under
  `reject null` (D3), restricts D5 field-2 delimiter skipping to segment 0,
  redacts `Redactor`'s pseudonym key in `Debug`, strips a leading UTF-8 BOM
  in `Policy::parse`, rejects `unrecognised null` as `Error::BadPolicy` and
  fails closed on `Unrecognised::Apply(Action::Null)` instead of passing raw
  payloads through, fails closed when conflicting CLI posture flags are
  combined, scrubs non-standard leading tokens from `MissingHeader` CLI
  diagnostics, supports `--` end-of-options, and skips running `redact`
  during CLI `--uncovered`.
- `er7-redact` expands `Policy::patient_identifiers()` from 40 to 57 rules
  across seven segments (`PID`, `NK1`, `PV1`, `GT1`, `IN1`, `IN2`, `MRG`),
  adding `PID-40`, `NK1-16`/`30`/`31`/`32`/`37`, `IN2-1.1`/`2`/`61.1`/`63`,
  and `MRG-1.1`–`6.1`/`7`.
- `er7` adds `Message::validate(&self) -> Result<(), ValidationError>` as an
  opt-in structural check (verifying `Separators::validate()`, header
  agreement, segment names, and absence of unescaped structural delimiters or
  line endings in raw leaves), inherited by `serde_er7::Message` via `Deref`.
- `er7` adds `MessageReader::with_max_message_bytes` to bound untrusted
  streaming input, validates `MSH`/`FHS`/`BHS` prefixes and strips a leading
  UTF-8 BOM in `Separators::from_header`, treats non-ASCII local segments
  consistently with `Separators::validate()`, guards `Subcomponent::value`
  when `"` is a delimiter, aligns `Message` MSH convenience accessors with
  R22, distinguishes numeric overflow in `Path` parsing, escapes all control
  characters in CLI outline and header output, preserves raw tabs under
  `--query --raw`, and supports `--` end-of-options.

## 2026-11-27 — `er7` 0.4.0, `serde-er7` 0.5.0, `er7-redact` 0.6.0

**`er7` is published first**: both
siblings now require `er7 = "0.4"`, so neither can be published (or
resolved by a downstream user) against an older `er7` with different
behaviour (family-policy §1.6).

### Changed

- `er7` (behaviour change): `escape`, and so `Subcomponent::set`, now
  encodes text that is exactly `""` as `\X2222\` (with the message's own
  escape character), so it reads back as two quote characters rather than
  the explicit null (R14). **Migration:** code that wrote a null with
  `set(NULL, ..)` must assign `raw = NULL.to_string()` instead, and only
  when `"` is not one of the message's delimiters (spec §5.3).
- `er7-redact` (breaking): `mask "` (or any action producing the text
  `""`) no longer writes an explicit null that a receiver would act on as
  "clear this value". A `null` action on a message that uses `"` as a
  delimiter used to write two field or component breaks and shift every
  later value; `Redactor::redact` now fails closed with the new
  `Error::NullUnrepresentable { path }` and leaves the message as passed
  in (D25). The CLI reports it and exits 1. `Error` gains a variant, so
  exhaustive matches must add it.
- `er7-redact` CLI: `--report` and `--uncovered` no longer copy a segment
  ID that is not the standard three-character shape (`ZSMITHJOHN`, a
  lowercase name, non-ASCII text). Such an ID is sender text and could carry
  patient detail, so it is written as `<segment-label-N>` (D26, spec §10.3).
  The library's `Change::path` is unchanged.
- `er7-redact`: new `shareable_path(&path, &message)` and
  `is_standard_segment_id(id)` apply the same rule for callers. The `path`
  in `Error::NoOutput` and `Error::NullUnrepresentable` now uses it too, so
  an error message never copies a non-standard segment ID.
- `er7-redact`: the known-value sweep collects values from the message as
  it arrived, as spec §2.10 always said. A later rule naming the same
  position used to learn an earlier rule's replacement (`replace TOKEN`
  then `clear` also cleared an unrelated `TOKEN` elsewhere). Nothing is
  collected when the sweep is off.
- `er7-redact` CLI: a policy file's `known-values off` is honoured. The
  CLI's neutral start used to force the sweep on for every run, so
  `known-values off` showed as `on` in `--show-policy` and swept anyway.
  The first `--policy` file now decides. Later files and the built-in
  starting policies can still only turn it on (spec §10.2).
- `er7-redact`: the known-value sweep no longer collects a value that its
  own action leaves unchanged. Running a policy over its own output used
  to learn the first run's output (`ABCD` after `first 4`) and truncate
  unrelated text. A replay is now a no-op (D10, spec §3.6). A custom
  action may be called once more per named leaf, to check whether it
  changes the value.
- `serde-er7`: `Message`, `Segment`, and `Separators` now also deserialize
  from a positional sequence (S14, spec §2.3). A format that writes structs
  as sequences, such as bincode, now round-trips; it used to fail with
  `invalid type: sequence, expected a Message object`. `Strict<Message>`
  reads nested values strictly in that form too. The serialized shape is
  unchanged. A JSON array of field values is now accepted as input as well.
  `bincode 1.3.3` is a dev-dependency only.
- `er7-redact` docs: the pseudonym docs no longer claim that data sets
  redacted under different keys "cannot be joined". They now say a
  pseudonym is deterministic for a key and value, and that a changed key is
  no assurance against linkage through the fields left in place (spec
  §7.2). The algorithm is unchanged. The usage guide and the site tutorial
  now say what positional redaction covers before their first step about
  sharing.
- `er7-redact` (security, performance): the known-value sweep is no longer
  quadratic. A message with 100,000 repetitions of `PID-3` took about
  9 minutes under the default policy; it now takes 0.17 s. The CLI only
  computes the uncovered list for `--uncovered` (batch peak memory
  115 → 73 MiB). See BENCHMARKS.md.
- `serde-er7` (performance): serialization borrows the tree instead of
  cloning every level, which halves peak memory and is about 20× faster on
  a large message. The output is byte-identical.

- All crates: the license option `CC-BY-NC-SA-4.0` is replaced by
  `CC-BY-SA-4.0` in the SPDX expression, `LICENSE.md` files, `LICENSES/`,
  and the documentation.
- `er7`: `Separators::from_header` (and so message parsing) now rejects an
  MSH-2 with more than five encoding characters with `Error::BadHeader`
  instead of silently ignoring the extras (RCA-IN-1). A short MSH-2 still
  takes the standard delimiters for the absent ones (RCA-IN-3).
- `er7-redact`: `Action::Last` no longer uses a subtraction fallback;
  behaviour is unchanged.
- `er7-redact` (breaking): `Redactor::unrecognised` now returns
  `Result<Option<String>, Error>`. A policy whose `unrecognised` is
  `Apply(action)` with an action that writes nothing (`keep`, `null`, a
  custom action returning `None`; reachable only via the public field) used
  to return the payload unredacted; it now fails closed with the new
  `Error::NoReplacement { action }` (RCA-IN-2, RCA-IN-6). The CLI reports it
  and exits 1. `Error` gains a variant, so exhaustive matches must add it.
- `er7-redact` (breaking): `Redactor::redact` now returns
  `Result<Report, Error>` instead of `Report`. An action that writes nothing
  for a leaf that carries text (a custom action returning `None`; `Keep`
  and `Null` are unaffected) used to leave the original, possibly PHI, text
  in the message; it now fails closed with the new
  `Error::NoOutput { action, path }` (RCA-IN-2, RCA-IN-6). The call is
  atomic: on `Err` the message is untouched and unredacted, so do not write
  it out. The CLI reports `message N: ...`, writes nothing and exits 1.
  Callers add `?` or `.unwrap()`; exhaustive matches on `Error` must add the
  variant. Spec §9.2 ("redaction itself cannot fail") is rewritten to match.

## 2026-11-17 — `er7` 0.3.0, `serde-er7` 0.4.0, `er7-redact` 0.5.0

### Changed

- **Breaking, all three crates: the MSRV moved from N-2 at the time, 1.96,
  to 1.98** (current stable is 1.100). `rust-version` bumped in each
  `Cargo.toml`; docs and CI references updated. Verified with
  `cargo +1.98 check --workspace --all-targets`.
- Dependency refresh (`cargo update`, website lockfile). No API or behavior
  changes.

## 2026-10-16 — `er7` 0.2.2, `serde-er7` 0.3.1, `er7-redact` 0.4.1

### Changed

- Dependency refresh only (`cargo update`; benchmark crates move to
  `criterion` 0.8). No API or behavior changes.

## 2026-09-02 — `serde-er7` 0.3.0

### Added

- **`Strict<T>` (`T` in `Message`, `Segment`, `Separators`): opt-in
  `deny_unknown_fields`-style deserialization.** The plain types keep
  rule S8's tolerance unconditionally — deserializing `Message`, `Segment`,
  or `Separators` directly still ignores a key it does not recognize, the
  same as before this release. `Strict<T>` is a separate, additive entry
  point for a caller who wants the opposite for one particular call, such
  as validating a hand-written JSON fixture: it reports an unrecognized
  key with `serde::de::Error::unknown_field`, naming the key and what it
  could have meant, instead of ignoring it. Strictness nests —
  `Strict<Message>` also catches a typo inside a segment or the separators
  object it contains, not only at the top level. Two distinct things
  improve over the plain type: a typo on a *required* key now names the
  actual mistake instead of a generic "missing field" that never mentions
  it, and a typo on the one *optional* key this crate has
  (`Separators::truncation`) is caught at all, where the plain type
  silently defaults it to `None`. Follows the same `Deref`/`DerefMut`/
  `From`-both-ways convention every other wrapper type in this crate
  carries, plus a delegating `Serialize`. S13,
  [`serde-er7` §11](serde-er7/spec/11-strict-mode/index.md). New example:
  `examples/catch_a_typo_with_strict.rs`.

## 2026-08-30 — `er7-redact` 0.4.0

### Changed

- **Breaking: `Action` gained a ninth variant, `Custom(CustomAction)`.**
  `Action` is not `#[non_exhaustive]` (spec §13.1 lists adding a variant as
  breaking), so a caller matching it exhaustively needs a new arm.
  `Action::custom(f)` is the usual way to reach it: the same signature as
  `Action::apply` itself (`&str, u64) -> Option<String>`), because it runs
  through that same call — a rule naming a position with a custom action
  runs at exactly the point a built-in one would. `CustomAction` is a
  newtype around `Arc<dyn Fn(&str, u64) -> Option<String> + Send + Sync>`,
  with hand-written `Debug` (a fixed placeholder — nothing truthful to
  print about a closure), `Clone` (an `Arc` clone), and `PartialEq`/`Eq`
  (`Arc::ptr_eq` — identity, not behavior, since there is no general way to
  compare closures). `Display` writes the fixed placeholder `<custom>`,
  which is not a §6.2 keyword and does not re-parse to an equal policy — a
  real, permanent exception to that guarantee, alongside the pre-existing
  empty-`Replace`/clear one, since a closure has no text to spell.
  Idempotence (D10) is not claimed for it either: provable for the
  built-in eight because this crate wrote all eight; a caller's own
  closure is the caller's property to prove. D24,
  [`er7-redact` §3.8](er7-redact/spec/03-actions/index.md). Closes T2.

### Added

- **`er7-redact`: `examples/date_shift_with_a_custom_action.rs`.** T5
  asked for a ninth built-in action — parse an HL7® timestamp, shift it by
  a per-patient offset derived from the pseudonym key, write it back at
  the same precision — and was declined as a built-in on the same grounds
  as pattern matching ([§16.2](er7-redact/spec/16-open-questions-and-declined-decisions/index.md)):
  it would be the first action whose correctness depends on timestamp
  *format* knowledge (leap years, variable precision) rather than
  redaction logic. `Action::custom` (D24, shipped alongside it) answers
  T5's three open questions for free — where the per-patient key comes
  from, what happens to an unparseable timestamp, whether parsing a
  timestamp crosses the "no dictionary knowledge" line — so the example
  builds the whole thing on published API: a from-scratch
  proleptic-Gregorian calendar, verified round-trip correct for 146,000
  consecutive days, and a per-patient offset from this crate's own
  `pseudonym()`. Documentation only; no API surface changed beyond D24
  itself.
  [`er7-redact` §14.4](er7-redact/spec/14-roadmap/index.md).

## 2026-08-29 — `er7` 0.2.1

Patch: purely additive, no existing signature changed.

### Added

- **`Segment::first_value(field, component, &separators) -> Option<String>`
  (R26).** The decoded text of one field's first repetition and
  subcomponent, treating an empty result as absent — the same three things
  `Message::query` does, scoped to a segment already in hand rather than
  searched for by path. Raised by the `hl7-2-5-to-xml-using-rust` and
  `hl7-2-5-to-json-using-rust` port (T5, shipped in 0.1.0): both wrote the
  identical eight-line helper to read `OBX-2` while iterating a message's
  own `OBX` segments, evidence [`er7` §10.2](er7-core/spec/10-msh-conveniences/index.md)
  asks for before adding a convenience. [`er7` §5.4](er7-core/spec/05-value-tree/index.md).
  Closes T8.

## 2026-08-29 — `er7` 0.2.0, `serde-er7` 0.2.0, `er7-redact` 0.3.0

All three minor releases, for the same reason: the workspace MSRV moved,
which never lands in a patch. `er7-redact` carries two more breaking
changes of its own on top of that.

### Changed

- **Breaking, all three crates: the MSRV moved from N-3 to N-2 — 1.95 to
  1.96.** `rust-version` bumped in each `Cargo.toml`; nothing else in the
  workspace's own CI needed to change, since the `msrv` job already reads
  the pinned value from `er7/Cargo.toml` at run time and cross-checks the
  other two crates agree, rather than carrying a second hard-coded copy.
  Verified against the real `1.96` toolchain, not just declared:
  `cargo +1.96 check --workspace --all-targets` and
  `cargo +1.96 test --workspace` both clean.
  [`spec/rust-msrv-n-minus-2/index.md`](spec/rust-msrv-n-minus-2/index.md).
- **Breaking, `er7-redact` only: a value found at a named position is now
  redacted wherever else it appears, by default.** `Policy` gained a new
  public field, `search_known_values` (defaults to `true`), which breaks
  a struct literal built from `Policy`'s old field set — the same trap
  every other all-`pub`-fields struct in this family carries. More than
  the field: `Redactor::redact` on an existing policy can now change a
  leaf it left alone before, wherever that leaf repeats a value already
  found at a named position, case-insensitively and only as a whole word.
  The policy file format gained a fourth reserved word, `known-values
  on`/`known-values off`, to turn it off for a policy that should only
  ever redact by position. D23,
  [`er7-redact` §2.10](er7-redact/spec/02-redaction-model/index.md).
  Closes T1.

### Added

- **`er7-redact`: `Redactor::uncovered`, and the CLI's `--uncovered`
  flag.** Reports every leaf that carries text and is named by no rule —
  the set a rejecting posture already computes internally to decide what
  to blank, now exposed on its own, and independent of the policy's
  posture. Additive; does not change what an existing caller's `redact`
  does. D22, [`er7-redact` §2.9](er7-redact/spec/02-redaction-model/index.md).
  Closes T6.
- **`er7`: `examples/build_a_message.rs`**, showing why there is still no
  builder API — `parse_with` is the builder for anything already
  expressible as ER7 text, which an ACK almost always is. Documentation
  only; no API surface changed.
  [`er7` §5.5](er7-core/spec/05-value-tree/index.md). Closes T7.

## 2026-08-26 — `er7` 0.1.4, `serde-er7` 0.1.4, `er7-redact` 0.2.2

Metadata only. **No API changed**, no `Error` variant was added, and no
command-line option or outline label format moved, so all three are patch
releases under
[`er7` §14.2](er7-core/spec/14-compatibility-and-versioning/index.md).

### Changed

- **Every crate description now carries the verbatim HL7® trademark
  disclaimer**, followed by "This project is an independent work." — the
  three-part shape the family converged on, applied here by owner
  directive. A crates.io page has no shared footer, so rule T2 of
  [`spec/hl7-trademarks-fair-use/`](spec/hl7-trademarks-fair-use/index.md)
  needs the disclaimer in the description itself; `bin/check-trademarks`
  now enforces exactly that for every publishable crate (verified by
  breaking one description and watching the check fail).

### Fixed

- **A latent race in both CLI test helpers**, which CI caught on the 0.1.3
  release commit while ten local runs had passed. A run that fails while
  reading its arguments exits before it reads standard input at all, which
  closes the pipe the test is still writing to; the helper treated that
  `BrokenPipe` as fatal instead of as the command behaving correctly. Test
  code only — `tests/` does not ship in any published crate, so this rides
  along rather than motivating the release.

## 2026-08-26 — `er7` 0.1.3, `serde-er7` 0.1.3, `er7-redact` 0.2.1

Documentation, policy, and build posture. **No API changed**, no `Error`
variant was added, and no command-line option or outline label format
moved, so all three are patch releases under
[`er7` §14.2](er7-core/spec/14-compatibility-and-versioning/index.md).

What reaches a user of the published crates: the `®` on the first use of a
word mark in every doc comment and both `--help` outputs, a trademark
notice in each crate's rendered documentation and README, the corrected
crate descriptions on crates.io, and `#![forbid(unsafe_code)]` on every
crate root.

### Added

- **`#![forbid(unsafe_code)]` on every crate root** — the three libraries,
  both binaries, all 17 examples, the benchmark crate and its bench target,
  and all three fuzz targets. `forbid` rather than `deny`, so an
  `#[allow(unsafe_code)]` further down cannot reopen it: `unsafe` is now a
  compile error rather than a review comment. Verified by inserting one and
  watching the build fail. Policy and reasoning in
  [§1.2](spec/01-family-policy/index.md), with each crate's own build
  section pointing at it.
- **[`SECURITY.md`](SECURITY.md)**: how to report a vulnerability, and what
  is honestly promised about handling one. It names three in-scope
  categories — denial of service through parsing, redaction failure, and
  silent corruption — and lists six documented limitations that are
  explicitly *not* vulnerabilities, each pointing at the spec section that
  records the reasoning. It publishes six checkable properties (no
  `unsafe`, no build scripts, no I/O from library code, and the dependency
  counts) with the command that confirms each, and discloses the one place
  message-derived bytes reach an error string:
  `er7::Error::MissingHeader` carries the leading alphanumeric run of the
  first line, so logging that error logs it. Disclosure is coordinated with
  a ninety-day deadline that applies **whether or not a fix exists**,
  because a one-maintainer project is exactly the kind that might go quiet.
- **[`GOVERNANCE.md`](GOVERNANCE.md)**: who decides, and what constrains
  them. It names the model — a single maintainer — rather than describing
  committees that do not exist, and then sets out the five checkable
  constraints that make that survivable, the strongest being that the
  specification is the authority: an argument citing a rule ID is one the
  person holding the merge button cannot wave away. Also the three groups
  most declines fall into, release authority, the layer boundary with the
  sibling `hl7-rust` project, and why forking is treated as legitimate
  continuity rather than a hostile act.
- **[`CONTRIBUTING.md`](CONTRIBUTING.md)** at the workspace root: how to
  help with time, with code, or with money. It leads with never pasting
  patient data — and points at `er7-redact --report`, which prints paths
  and actions with no values, as the thing to attach instead. It has a
  table of eight ways to help that need no Rust, the checks to run before a
  pull request, and a **Money** section that names the donation channels
  and then says what money does *not* buy: no support, no service level, no
  feature, no influence over the specification, and no fix for a bus factor
  of one.

  The near-empty per-crate `CONTRIBUTING.md` files now defer to it rather
  than restating it, and [`MAINTAINERS.md`](MAINTAINERS.md) and
  [`AI_STATEMENT.md`](AI_STATEMENT.md) point at the root file.
- **[`RFC.md`](RFC.md)**: twelve questions this project genuinely cannot
  answer for itself, because it is one maintainer with no production
  traffic. Each question names the specification section that records it
  and says what a real answer would change — from "does the value tree
  match the messages you actually receive" to "is the zero-dependency
  stance load-bearing, or is it theatre". It also lists the feedback that
  cannot be acted on, and the decisions already made with reasoning
  attached, so that a "no" can be argued with rather than repeated.
- **Five new website pages**, so the documents an evaluation asks for are
  readable without cloning the repository:
  [`/install/`](https://er7-rust.github.io/install/),
  [`/comparison/`](https://er7-rust.github.io/comparison/),
  [`/benchmarks/`](https://er7-rust.github.io/benchmarks/),
  [`/news/`](https://er7-rust.github.io/news/), and
  [`/trademarks/`](https://er7-rust.github.io/trademarks/). Install,
  Comparison, and Benchmarks joined the header navigation; News and
  Trademarks are in the footer, which also now carries the trademark
  disclaimer on every page of the site. `sitemap.xml` lists all fifteen
  routes.
- **A trademark policy, applied across the whole tree**
  ([`spec/hl7-trademarks-fair-use/index.md`](spec/hl7-trademarks-fair-use/index.md)).
  HL7® is someone else's word mark, and HL7 International's fair-use terms
  ask for the ® on a mark's first use per page and for a disclaimer
  wherever the marks appear. Rules T1–T6 state what that means here, §4.3
  defines what a "page" is in a repository, and `bin/check-trademarks` —
  also `make check-trademarks` — enforces T1, T2, and T3 so the rule
  cannot drift.

  Applied to every Markdown file, every website route, every Rust doc
  comment, the three crate descriptions, and both `--help` outputs.
  Deliberately *not* applied to sample messages, error strings, citation
  blocks, code identifiers, or crates.io keywords; §4.3 and §4.5 say why.
  [`TRADEMARKS.md`](TRADEMARKS.md) is the canonical notice.
- **[`spec/promote/index.md`](spec/promote/index.md)**: researched
  channels for reaching HL7 and Rust professionals — the HL7 Zulip, the
  Mirth and InterSystems communities, This Week in Rust, trade press,
  conferences — with a ninety-day sequence, message templates, and the
  etiquette rules that keep the project welcome in professional
  communities.
- **[`COMPARISONS.md`](COMPARISONS.md)**: interface engines, HAPI and the
  mature libraries, the other Rust HL7 crates with their crates.io figures,
  the `hl7-rust` sibling family, and hand-rolled pipe splitting — including
  four cases where you should choose something else.
- **[`BENCHMARKS.md`](BENCHMARKS.md)**: measured figures with confidence
  intervals, on a named machine and toolchain, from benchmarks in this
  repository that anyone can run — plus the optimisation history and four
  rules for how not to read the numbers.
- **[`INSTALL.md`](INSTALL.md)**, **[`NEWS.md`](NEWS.md)**,
  **[`MAINTAINERS.md`](MAINTAINERS.md)**,
  **[`AI_STATEMENT.md`](AI_STATEMENT.md)**,
  **[`LICENSE.md`](LICENSE.md)** at the workspace root,
  **`CITATION.cff`** (with ORCID), **`CODEOWNERS`**, and this file.

### Changed

- [`SECURITY.md`](SECURITY.md)'s "no `unsafe`" row is now a compiler
  guarantee rather than an observation, and its verification command
  changed accordingly — `grep -rn unsafe` now matches the `forbid`
  attributes themselves, so the row says to expect exactly those.
- Three broken in-page anchors fixed, found while link-checking the new
  files: `er7` §2 pointed at §2.8 for its sources when they are §2.9, and
  two `er7-redact` anchors omitted the trailing rule ID that GitHub keeps
  in a heading's slug.
- [`MAINTAINERS.md`](MAINTAINERS.md) no longer says there is no published
  security policy, because there now is one. The gap it discloses in that
  place is narrower and truer: no *second* security responder.
- The root [`index.md`](index.md) now indexes the project-level documents
  above, so a reader landing on the repository finds them without hunting.
- The site's `version` constant was stale at 0.1.1 and now reads 0.1.2, and
  the about page's stated MSRV was stale at 1.85 and now reads 1.95 — the
  N-3 policy's actual floor. Its test count moved 126 → 127.
- The three crate `description` fields now read "HL7® v2". This is
  published metadata, so it reaches crates.io on the next release of each
  crate rather than immediately.

## 2026-08-25

Documentation only.

- The website's source lives in this repository, at
  `er7-rust.github.io/`, and the root documentation now says so rather
  than implying a sibling repository.
- Every specification section moved into a directory of its own, so a
  section can grow an example or a diagram without becoming a second file
  in a flat list.

## 2026-08-24

### Added

- **The website's history merged into this monorepo.** A change to a
  crate's public surface and the page that teaches it can now land in one
  commit, so a page that still documents a removed API is a broken change
  rather than a follow-up.
- **`make publish`**: one command that pushes the monorepo and then splits
  the site subdirectory out to the repository GitHub Pages deploys from.
  Forgetting the second push was the easy mistake, and it is now guarded:
  a dirty tree or a branch other than `main` stops the whole thing before
  the first push happens.

### Changed

- The site's deploy moved off Node 20.
- The accept-by-default and reject-by-default postures of a redaction
  policy are now documented on the website, not only in the spec.

## 2026-08-23 — `er7-redact` 0.2.0

### Changed

- **Breaking.** A policy now states its posture explicitly: accept by
  default, or reject by default. `Policy::accept_all()` runs its rules over
  a message and leaves everything else alone; `Policy::all_but_the_header()`
  rejects every value that no rule accepts, keeping `MSH` intact. The
  second is the one to reach for when the message is unfamiliar, because
  the failure mode of a missed rule is a redacted value rather than a
  leaked one.

  This is why the release is `0.2.0` and not `0.1.3`: existing policies
  must now say which posture they mean.

## 2026-08-21 — `serde-er7` 0.1.2

### Changed

- The minimum supported Rust version is pinned at 1.95 in the manifest,
  matching the other two crates.

## 2026-08-20 — `er7` 0.1.2, `er7-redact` 0.1.2

### Added

- **Fuzz targets** for `er7`: `parse_roundtrip`, `escape_roundtrip`, and
  `query_paths`, under [`er7/fuzz/`](er7-core/fuzz/).
- **Criterion benchmarks**, in the unpublished workspace member
  [`er7-bench/`](er7-bench/) — deliberately not in `er7` itself, so that
  `er7` can keep both `[dependencies]` and `[dev-dependencies]` empty.
  Figures in [`BENCHMARKS.md`](BENCHMARKS.md).

### Changed

- **`query` no longer walks the whole message to return one value.** It
  returns on first match. Measured against a 402-segment message, this cut
  `query/field` by 85% and `query/subcomponent` by 92%: a single lookup is
  now effectively independent of message length.
- The minimum supported Rust version policy — current stable minus three
  releases — is pinned across the workspace as `rust-version = "1.95"`.

### Fixed

- A second input file on the command line is now reported as an error
  rather than silently ignored while the tool read standard input instead.

## 2026-08-19 — The workspace

### Added

- **Three separate repositories became one Cargo workspace**, with their
  histories preserved and still walkable under their own directories.
  `er7-redact` and `serde-er7` now reach `er7` through a path dependency,
  so a change to `er7` is picked up by its siblings immediately, without
  publishing.
- **A workspace-level specification** at [`spec/`](spec/): the dependency,
  testing, safety, and MSRV policy that all three crates genuinely share,
  stated once so it cannot drift across three restatements.

### Fixed

- Source links, example filenames, and `CITATION.cff` targets that the
  merge had made stale or ambiguous.

## 2026-08-18 — `er7` 0.1.1, `er7-redact` 0.1.1, `serde-er7` 0.1.1

### Changed

- **Clippy's pedantic lints are on across all three crates**, and the
  checks run with `-D warnings`, so a pedantic finding fails the build like
  any other. Turning them on found 48, 34, and 5 issues respectively; all
  are fixed.
- **Every specification rule is now bound to the test that enforces it**,
  and the coverage table that states so is itself enforced by a test.

## 2026-08-17 — `er7-redact` 0.1.0

First release. Remove patient detail from an ER7 message without changing
its shape: same segments, same fields, same components, same delimiters, so
every path that resolved to a value still resolves to one.

## 2026-08-16 — `serde-er7` 0.1.0

First release. Serialize and deserialize `er7` message trees through Serde,
so a parsed message can flow through JSON, YAML, or any other Serde data
format and come back out unchanged.

## 2026-08-15 — `er7` 0.1.0

First release. Parse, query, edit, and write HL7 v2 messages in the ER7
pipe-hat encoding, with zero dependencies.

---

HL7®, and FHIR® are the registered trademarks of Health Level Seven
International and their use of these trademarks does not constitute an
endorsement by HL7.
