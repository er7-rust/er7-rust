# Tasks

Execution checklist; rationale and workstreams live in [`plan.md`](plan.md).
A `[x]` here means the work is **verified done**, not intended — check items
off in the same change that completes them, with the evidence named.

Per-crate engineering tasks stay in the crate specs
(`er7-core/spec/17-open-tasks/`, `er7-redact/spec/15-open-tasks/`,
`serde-er7/spec/09-roadmap-and-open-questions/`); this file holds the
workspace-level professionalization work only.

## Done (verified 2026-08-26, the state this file starts from)

- [x] Three crates released independently on crates.io (er7 0.1.2,
      serde-er7 0.1.2, er7-redact 0.2.0), recorded in `CHANGELOG.md`.
- [x] Root document set exists and is substantive: GOVERNANCE.md, SECURITY.md,
      LICENSE.md, CONTRIBUTING.md, MAINTAINERS.md, AI_STATEMENT.md,
      TRADEMARKS.md, RFC.md, CODEOWNERS, CITATION.cff, NEWS.md,
      COMPARISONS.md, BENCHMARKS.md, INSTALL.md, CHANGELOG.md.
- [x] Trademark fair use is specified (`spec/hl7-trademarks-fair-use/`) and
      mechanically checked (`bin/check-trademarks`, rules T1/T2/T3), with a
      mark-by-mark TRADEMARKS.md.
- [x] PHI claims in `er7-redact` are scoped honestly and consistently:
      "a starting point, not a compliance certification" in the spec,
      SECURITY.md, and the CLI usage text; pseudonyms documented as not a
      security primitive.
- [x] SECURITY.md documents checkable properties with the commands that check
      them, a disclosed leak path (`er7::Error::MissingHeader`), and a 90-day
      coordinated-disclosure deadline.

## Next up

Grouped by `plan.md` workstream. Order within a group is priority order.

### Remaining work, 2027-01-01

Released and verified: `er7-redact` 0.11.0, `er7-cli` 0.4.1 and `er7` 0.10.0
are on crates.io; Homebrew offers `er7` 0.4.1
([tap tests](https://github.com/er7-rust/homebrew-tap/actions/runs/53174621228)
passed on all four platforms); the site was deployed at `c7e93a6`.

- [ ] **Maintainer: follow the WinGet request through approval.**
      [microsoft/winget-pkgs#515470](https://github.com/microsoft/winget-pkgs/pull/515470)
      is open and offers 0.3.0. Submit the newer version after it merges
      ([the WinGet checklist](spec/winget/index.md)).
- [ ] **Re-measure the query and redaction benchmarks on a quiet machine.**
      The figures of 2026-12-27 stay withdrawn (`BENCHMARKS.md`).
- [ ] **Maintainer scope: release `er7-core`, `serde-er7` and `er7-fake`.**
      Their Rust 1.99 requirement and the changes of 2026-12-31 are
      unreleased (`CHANGELOG.md`, "Unreleased").
- [ ] **Maintainer decision: merge the audit report.** The branch
      `audit-2026-12-31` adds `docs/audits/2026-12-31.md` and is not on
      `main`.
- [ ] **Maintainer decision: bare `er7-redact` at a terminal.** It waits on
      standard input, while a bare `er7` now prints help.

### Local handoff, 2026-12-29

At handoff, `main` has eight local commits from `5b2a181` through
`b8f0455` above `origin/main` at `edafc1b`. Review them with
`git log --oneline edafc1b..b8f0455`. No push, publication, or external
submission was made in this pass.

- [x] **Verify the latest changes.** Scoped local CI passed. Both saved
      LLVM reports gave 7,087/7,087 lines. All six package consumers,
      38 documentation examples, and 12 offline package tests passed.
      The five isolated consumers used crates.io `er7-core` 0.1.0.
      The coverage and package changes are in `7ae825d` and `b8f0455`.
- [x] **Resume locally with a fresh site example run.** Verified on
      2026-12-29 after the two-day crates.io publish-age cooldown expired:
      `bin/check-site-examples` passed with normal resolver settings
      (no publish-age override) for both local archives (`er7` 0.9.0,
      `er7-redact` 0.10.2, `serde-er7` 0.7.1) and crates.io (`er7` 0.8.0,
      `er7-redact` 0.10.2, `serde-er7` 0.7.1) — 3 programs, 17 snippets,
      8 skill recipes, and the combined `fake, redact, serde` feature
      example in each run.
- [x] **Review pass and Rust MSRV N-2 update (2026-12-29).** Added license,
      MSRV, Clippy pedantic lints, and `cargo deny`/`fmt`/`clippy`/MSRV
      CI gates for `er7-rust.github.io/demo/`; scoped `bin/ci-changes` and
      `bin/ci-local` for site demo edits (with `bin/test-ci-local` coverage);
      synced `llms.{txt,json}`, `/getting-started/` metadata, and both
      `SKILL.md` files; fixed serial-comma omissions in recent prose;
      re-measured post-quantum TLS 1.3 and SSH in
      `spec/post-quantum-cryptography/inventory/index.md`; and updated Rust
      MSRV from 1.98 to 1.99 (current stable 1.101.0) across all ten
      manifests and active docs, verified on Rust 1.99 and 1.100 via
      `make ci-minimum-supported-rust-version`.
- [ ] **Maintainer review.** Reconcile local `main` with `origin/main`
      (`9ca4fcf..62df5a3`, toolchain 1.101.0), push `main`, and deploy the
      site with `make github-pages`. Follow the
      [release handoff](#release-handoff-2026-12-27) for binary release
      versions, OCI signing, and Homebrew and WinGet distribution. The
      Windows run predates `e637559`. Verify the updated checksum workflow
      on Windows after push.

### Packaging review, 2026-12-28 (commit `287160f`)

- [x] **Preserve published Debian packages on subsequent builds.**
      A stray package reached the local test remote before the fix.
      `bin/apt-selftest` now rejects a dirty checkout and exercises a fresh
      checkout and a fast-forward across three releases. All earlier packages
      stayed byte-identical. The checker verifies index coverage, both
      architectures, and archive control fields with an isolated GPG home.
      `bin/check-apt --verify-repo target/apt` passed for all four real packages.
- [x] **Generate notices from the signed source.** The release workflow now
      runs the generator inside the tagged tree. Checked notices for both
      crates, both distribution plans, and a local macOS arm64 `er7-redact`
      archive, report, checksum, and global installer build. Hosted installers
      still await the next binary tags.
- [x] **Keep non-Rust local checks free of Cargo calls.** A wrapper recorded
      ten Cargo calls across two `dist plan` invocations. `bin/test-ci-local`
      reproduced the regression with a metadata probe. The test now passes
      for docs, configuration, and Rust changes. A separate instrumented
      `bin/ci-local --changed HEAD` run with `dist` installed recorded zero
      calls for this non-Rust change set. Hosted CI still checks both plans.
- [x] **Verify the workspace.** All 511 tests, all-target all-feature Clippy,
      formatting, and strict rustdoc for the six published crates passed.

### Release handoff, 2026-12-27

- [x] Signed `1b5276b` and the tags `er7-cli-v0.3.0`, `er7-redact-v0.10.2`,
      and `er7-v0.9.0`. Pushed main and all three tags to GitHub, GitLab,
      and Codefloe. [Release CI](https://github.com/er7-rust/er7-rust/actions/runs/52036036848)
      passed, including package verification, coverage, Windows, and both
      container architectures. All 511 workspace tests and 7 additional
      facade checks passed locally. Checked both lockfiles and the site
      without dependency cooldowns. No updates or open Dependabot alerts
      were found in the main repository.
- [x] [Pages deployment](https://github.com/er7-rust/er7-rust.github.io/actions/runs/52036353707)
      published `66c3bf6`. Verified the home, CLI, news, and benchmark pages live.
- [x] **Verify dependency releases.** The protected jobs for
      [er7-cli 0.3.0](https://github.com/er7-rust/er7-rust/actions/runs/52036574707)
      and [er7-redact 0.10.2](https://github.com/er7-rust/er7-rust/actions/runs/52036578901)
      succeeded. Both versions were available and unyanked on crates.io on
      2026-12-28. The [CLI](https://docs.rs/er7-cli/0.3.0/er7_cli/) and
      [redaction](https://docs.rs/er7-redact/0.10.2/er7_redact/) docs returned HTTP 200.
- [x] **Verify the facade locally.** Checked the commit and tag signatures
      against `allowed_signers`, package contents, and all four checks on the
      tagged source, including seven all-feature tests. For `cargo package --locked -p er7`
      only, used `CARGO_RESOLVER_INCOMPATIBLE_PUBLISH_AGE=allow` to resolve
      the two dependencies within the local two-day cooldown. The unpacked
      archive built and passed its doctest with all features against crates.io.
- [x] **Start the protected facade release.** Dispatched
      [run 52374705768](https://github.com/er7-rust/er7-rust/actions/runs/52374705768)
      for `er7 0.9.0` from `1b5276bd4d0eda29c96c577073fd1ebd188521a9`
      on 2026-12-28. The build passed.
- [x] **Keep install instructions usable during review.** The site advertises
      the published `er7` 0.8.0 and records the staged 0.9.0 in
      `pendingVersions`. The package check verifies both dependency sources
      and runs the website examples and the eight downstream guide recipes
      against each version. The recipes cover absent, empty, and null fields,
      bounded batches, and a redacted JSON round trip.
- [x] **Isolate published examples from local packages.** On 2026-12-29
      verified separate lockfiles for local 0.9.0 and published 0.8.0.
      The published run previously patched in local versions of the other
      crates. Both runs passed three programs, 17 snippets, eight recipes,
      and the combined feature example with identical synthetic inputs.
      The local two-day Cargo age limit blocked fresh resolution of
      `er7-redact` and `serde-er7`. Used a temporary offline registry
      lockfile for that run, matching all 12 third-party versions and
      checksums to the archive build. No age override ships in the check.
      All three package consumers and nine offline self-tests passed.
- [x] **Maintainer review for er7 0.9.0.** Approved and completed on
      2026-12-29 ([run 52374705768](https://github.com/er7-rust/er7-rust/actions/runs/52374705768)
      succeeded). Verified `er7` 0.9.0 on crates.io and HTTP 200 at
      <https://docs.rs/er7/0.9.0/er7/>. Set `versions.er7` to `0.9.0` and
      cleared `pendingVersions` in `er7-rust.github.io/src/lib/site.ts`;
      updated `CHANGELOG.md`, `NEWS.md` (with the `2026-12-29 22:49 UTC`
      registry snapshot), `er7-rust.github.io/src/routes/news/+page.svelte`,
      `plan.md`, and `help/outreach/index.md`.
- [x] **Verify overflow checks for standalone commands** (Claude handoff
      `edafc1b`). On 2026-12-28, packaged each binary crate separately from
      the checkout and ran `cargo install --locked --offline --path` on
      the unpacked archives outside the workspace. Both binary compiler
      invocations included `-C overflow-checks=on`. All three packaged
      consumers passed. The CI check now rejects missing or disabled
      overflow checks in either normalized binary manifest.
- [x] **Verify every dependent at its declared minimum core version.**
      On 2026-12-29 the packaged facade, redaction, Serde, fake generator
      and CLI each passed against crates.io `er7-core` 0.1.0. All five
      lockfiles matched the registry archive checksum. The CLI generated
      a seeded message, normalized it byte for byte and queried `MSH-11`.
      The combined consumer passed 38 documentation examples against
      the six workspace archives. Twelve offline self-tests passed.
      A separate Cargo fixture also resolved the local fake generator
      alongside a simulated unpublished core.
- [x] **Maintainer scope for the next er7-cli and er7-redact releases.**
      Done 2027-01-01 with `er7-cli` 0.4.0 and `er7-redact` 0.11.0.
      The registry archives for `er7-cli 0.3.0` and `er7-redact 0.10.2`
      predate the standalone release profiles added in `287160f`.
      Choose new versions and release both to ship those profiles.

- [ ] **OCI distribution.** Both [CI transfer bundles](https://github.com/er7-rust/er7-rust/actions/runs/52036036848)
      verified with their ephemeral test keys. Configure the release registry
      and a separate release signer, sign and verify the bundles, then use
      `bin/container-publish` per [the container specs](spec/containerization-with-podman/images/index.md).
- [x] **Finish the [CLI binary release](https://github.com/er7-rust/er7-rust/actions/runs/52036064792).**
      Run `52036064792` completed `success` on 2026-12-27 (`01:31:31Z`);
      verified [GitHub Release `er7-cli-v0.3.0`](https://github.com/er7-rust/er7-rust/releases/tag/er7-cli-v0.3.0)
      serves all six platform archives and `SHA256SUMS`.
- [x] **Prepare Homebrew and WinGet for 0.3.0 locally.** Verified all six
      archives against `SHA256SUMS`, generated the matching formula and four
      bottles from the release tag, and checked the formula syntax and bottle
      hashes. Parsed all three generated manifests and verified both ZIP hashes.
- [x] **Verify WinGet 0.3.0 on Windows x64.** On 2026-12-28,
      [run 52374668035](https://github.com/er7-rust/er7-rust/actions/runs/52374668035)
      validated the manifests, installed the released ZIP, checked the
      version, generated and queried a synthetic message, and uninstalled it.
- [x] **Check release archives before generating Homebrew and WinGet files.**
      On 2026-12-29 both generators accepted copies of the 0.3.0 ARM archives
      under x86-64 filenames. Both now reject the swap against `SHA256SUMS`.
      With the original six archives, the formula, four bottles and three
      manifests matched the previous output byte for byte under both
      macOS `sh` and `dash`. The ZIP-only run also passed with `sha256sum`
      and a CRLF checksum list. Both generator self-tests run in local CI.
- [x] **Publish Homebrew and submit WinGet for 0.3.0.** Done 2027-01-01: the tap
      has since moved to 0.4.1, and the WinGet request is tracked above.
      To regenerate the files, check out the release tag, download the public
      archives, and verify them. Use a fresh directory
      for the bottles and keep the matching formula from the same invocation.

      ```sh
      gh release download er7-cli-v0.3.0 --dir dist
      (cd dist && shasum -a 256 -c SHA256SUMS)
      bin/homebrew-formula dist bottles > er7.rb
      gh release create er7-0.3.0 bottles/* -R er7-rust/homebrew-tap --title "er7 0.3.0" --notes "Homebrew bottles for er7 0.3.0"
      bin/winget-manifest dist winget
      ```

      Commit `er7.rb` as `Formula/er7.rb` in the tap, push and verify
      all four [Homebrew tests](https://github.com/er7-rust/homebrew-tap/actions).
      Submit the three tested manifests to
      `microsoft/winget-pkgs` under `manifests/e/er7-rust/er7/0.3.0/`.
      Follow [the WinGet checklist](spec/winget/index.md) through approval.
- [ ] **Maintainer: publish Chocolatey package `er7` `0.3.0` (`spec/chocolatey/`).**
      `choco-test.yml` run `52791003555` passed on Windows x64 on 2026-12-30.
      Dispatch `.github/workflows/choco-publish.yml` (`version=0.3.0`,
      `confirmation="publish er7 0.3.0"`) and approve the protected `release`
      environment, then follow [the Chocolatey checklist](spec/chocolatey/index.md)
      through moderator approval.
- [ ] **Maintainer: publish Scoop manifest `er7` `0.3.0` (`spec/scoop/`).**
      After `scoop-test.yml` passes on Windows x64, run `bin/scoop-manifest dist scoop`,
      create `er7-rust/scoop-bucket` (if not yet created), commit
      `scoop/er7.json` as `bucket/er7.json`, and follow
      [the Scoop checklist](spec/scoop/index.md).

### Audit, 2026-12-26 (commit `a6c9516`)

Letters refer to `docs/audits/2026-12-26.md` (folded here and removed).
The P0 miss also reproduced on `8abbb05`, before the December 22 crate split.

- [x] **P0 A. Fix repeated values ending in Greek sigma.** Verified 2026-12-27.
      `cli_sweeps_sigma_before_punctuation`, `multilingual_known_values_in_notes`
      and `sigma_matches_in_local_segment_names` failed before the D23 fix and
      passed afterwards. The default CLI now redacts both PID-5 and NTE-3 in
      the audit example and reports both paths. Adjacent letters still prevent
      a whole-word match.
- [x] **P1 B. Bound outline memory.** The CLI checks the byte cost of
      each segment before repeating labels. `cli_limits_outline_bytes_before_writing`
      covers the 64 MiB default, exact limits, multibyte labels, stdout
      and preservation of an existing file. `--max-bytes` limits input.
- [x] **P1 C. Fail required container scans.** `bin/check-containers-selftest`
      covers missing Trivy, failed release lookup, malformed and empty
      asset lists, failed or partial downloads, and scanner failure.
- [x] **P1 D. Compare the SBOM with embedded Rust packages.** Builds check
      names and versions against `.dep-v0`, with static musl accounted for
      separately. Same-count name and version mutations fail.
- [x] **P1 E. Use vendored host metadata offline.** Tested both musl
      targets with an empty Cargo home. Regenerated inventories matched
      the four saved archives using their recorded dependency revisions.
- [x] **P1 F. Repair the Criterion commands.** Saved and compared the
      `audit-dec27` baseline for `query/first_note` and `redact/small`
      on the two named benchmark targets.
- [x] **P1 G. Correct benchmark comparisons.** The December 25 refresh
      (`1c0243f`) repeated the earlier lookup claim. Distinct notes now
      verify first and last hits. Both redaction cases retain reports and
      inputs through timing. Remeasured on December 27 and updated
      `BENCHMARKS.md` and the site with intervals and lookup costs.
- [x] **P1 H. Count Cargo calls for docs-only changes.** `bin/test-ci-local`
      records zero calls with nextest present, including both `er7-fake`
      entry pages. The nextest probe runs only for Rust changes.
- [x] **P2.** Specified and tested selected-message parsing. Coverage
      rejects an omitted `er7-core/src/message.rs`. Corrected crate
      guidance, CLI version checking, fuzz target lists and the description
      of how the known-value index chooses a word.

### Review of Claude-coauthored changes, 2026-12-12 to 2026-12-26

- [x] **P1 I. Restore repeated option validation** (`b2ed7d1`).
      `cli_checks_every_setting` covers invalid earlier message, terminator
      and byte limits, and preserves repeated queries.
- [x] **P1. Restore repeated redaction key validation** (`852ea75`).
      `cli_checks_overridden_keys_without_echoing_them` checks failure
      without disclosing either key.
- [x] **P1. Limit nextest’s empty-run exception** (`b2ed7d1`).
      `bin/test-ci-local` checks benchmark crates, the facade’s empty
      library suite and failures for unexpectedly empty runs.
- [x] **Consolidate redaction entry points** (`7302e89`, `fee2059`).
      One implementation handles all report modes. Integration tests
      compare output and check rollback after an earlier edit succeeds.
- [x] **Keep unrelated changes independently reviewable.** `CONTRIBUTING.md`
      now explains how to split refactors, CLI behavior, packaging and CI
      into testable commits and compare behavior on identical inputs.
      The 223-file change in `b2ed7d1` combined all four.

### Remaining release and packaging follow-ups, 2026-12-26

- [x] **Finish the `er7-cli` `0.2.2` GitHub Release and Homebrew tap formula
      (`spec/homebrew/`).** Reran `release.yml` run `51831487690` (all 6
      targets + `publish the GitHub release` succeeded), generated all four
      bottles with `bin/homebrew-formula`, uploaded release `er7-0.2.2` on
      `er7-rust/homebrew-tap`, pushed `Formula/er7.rb` (`52acd97`), and
      verified `er7-rust/homebrew-tap` `Test` run `51987242305` passed on all
      four platforms (`ubuntu-24.04-arm`, `ubuntu-latest`, `macos-15-intel`,
      and `macos-latest`).
- [x] **Update outdated Cargo and website dependencies (cooldown skipped).**
      Updated root `Cargo.lock` (`cc` `1.16.0`, `libc` `0.2.192`,
      `proc-macro2` `1.0.112`, `thiserror` `2.0.24`, `thiserror-impl`
      `2.0.24`), `er7-core/fuzz/Cargo.lock` (`cc` `1.16.0`, `libc` `0.2.192`),
      and `er7-rust.github.io` (`@sveltejs/kit` `3.7.0`, `svelte` `5.63.0`,
      `vite` `8.4.6`, `@sveltejs/adapter-static` `4.0.2`,
      `@sveltejs/ts-content-mapper` `0.2.2`, `@sveltejs/vite-plugin-svelte`
      `7.4.0`, `svelte-check` `4.8.2`, and the four Lily Design System
      packages) in commit `19697de`. Verified with `bin/check-cryptography`,
      both offline `cargo deny` checks, `cargo test`/`clippy`/`fmt`/`rustdoc`,
      clean `cargo package --locked` across all six crates,
      `bin/check-site-examples`, `pnpm check` (0 errors, 0 warnings),
      `pnpm build`, `ci.yml` run `51991044470`, and live Pages deploy
      `51991132975`.
- [x] **Validate and submit `er7-rust.er7` `0.2.2` to `microsoft/winget-pkgs`.**
      `winget-test.yml` run `51987862705` passed on Windows x64 (`er7 --version`,
      `er7 fake --seed 1`, `er7 --query MSH-9`, uninstall); ARM64 executable
      was built and smoke-tested in `release.yml` job `160734282875`. Opened
      [microsoft/winget-pkgs#518247](https://github.com/microsoft/winget-pkgs/pull/518247)
      (commit `fca8b60`: 3 added files, 57 additions, 0 deletions).
- [x] **Bump, tag, push, and dispatch `er7-core 0.1.1` and `serde-er7 0.7.1`.**
      Signed release commit `19697de` (`8639a3a` + dependency updates), signed
      tags `er7-core-v0.1.1` and `serde-er7-v0.7.1` verified against
      `allowed_signers` and pushed to all three mirrors, `ci.yml` run
      `51991044470` passed, website Pages deploy `51991132975` succeeded and
      serves `2026-12-26 · er7-core 0.1.1 · serde-er7 0.7.1`, and `publish.yml`
      runs were dispatched:
      [`er7-core 0.1.1` (`52004294247`)](https://github.com/er7-rust/er7-rust/actions/runs/52004294247)
      and
      [`serde-er7 0.7.1` (`52004308153`)](https://github.com/er7-rust/er7-rust/actions/runs/52004308153).
- [x] **Verify er7-core 0.1.1.** Run `52004294247` succeeded (`trustpub_only: true`
      enabled on crates.io on 2026-12-27). Verified crates.io (`0.1.1`) and
      docs.rs (`HTTP 200`) on 2026-12-27.
- [x] **Approve and verify the replacement [serde-er7 0.7.1 run](https://github.com/er7-rust/er7-rust/actions/runs/52018110304).**
      The first run (`52004308153`) failed the same-bytes package comparison
      because `er7-core 0.1.1` entered the crates.io index between `build`
      and `publish` ([`spec/trusted-publishing/`](spec/trusted-publishing/index.md)
      §7.6). Replacement run `52018110304` succeeded on 2026-12-27; verified
      <https://crates.io/crates/serde-er7/0.7.1> (`trustpub_only: true`) and
      <https://docs.rs/serde-er7/0.7.1/serde_er7/> (`HTTP 200`).

### Documentation and spec harmonization, 2026-12-26

- [x] **Harmonize six-crate, coverage, Trusted Publishing, `apt`, and Podman
      claims across root documents, specs, the maintainer skill, the site, and
      both `llms.{txt,json}` maps.** Updated `index.md`, `CITATION.cff`,
      `AI_STATEMENT.md` (1.12.0), `SECURITY.md` (including both six-crate grep
      commands and `er7-cli`'s three dependencies), `MAINTAINERS.md`,
      `GOVERNANCE.md` (six-crate `rustdoc` loop), `NEWS.md` (boilerplate and
      facts only; dated entries untouched), `docs/which-crate/index.md`,
      `spec/01-family-policy/index.md`,
      `er7-core/spec/13-testing-strategy/index.md`,
      `er7-redact/spec/11-testing-strategy/index.md`,
      `spec/post-quantum-cryptography/inventory/index.md`,
      `spec/trusted-publishing/index.md`,
      `er7-rust-maintainer-skill/SKILL.md`,
      `er7-rust.github.io/src/routes/{news,getting-started,install}/+page.svelte`,
      `llms.{txt,json}`, `er7-rust.github.io/static/llms.{txt,json}`, and
      `spec/llms-json-and-llms-txt/index.md`. Verified with JSON validation,
      `bin/check-trademarks`, `bin/check-links-selftest`, `bin/check-links`,
      `bin/check-cryptography`, `bin/check-containers-selftest`,
      `bin/check-containers`, the updated `SECURITY.md` grep commands,
      `bin/test-ci-local`, `bin/ci-local --fast`, and `pnpm check && pnpm build`.
- [x] **Update `INSTALL.md`, `index.md`, and website `/about/`, `/security/`,
      `/install/`, and `schema.ts`.** Added `apt` and Podman rows to
      `INSTALL.md` and `index.md`; fixed `/about/` dependency claim,
      `er7-core/spec/` phrasing, and measured `er7-core` test count (`164`:
      76 unit, 23 integration, 65 doc); updated `/security/` to nine fuzz
      targets plus `FROM scratch` Podman container recipes; aligned `/install/`
      verification and uninstall instructions with `INSTALL.md` (removing
      unused `version` import); and listed all six crates in `schema.ts`
      `homeJsonLd`. Verified with `bin/check-trademarks`,
      `bin/check-links-selftest`, `bin/check-links`,
      `bin/check-containers-selftest`, `bin/check-containers`,
      `cargo package --locked` across all six crates,
      `bin/check-site-examples`, and `pnpm check && pnpm build`.

### Podman containerization, 2026-12-25

- [x] **Implement `spec/containerization-with-podman/index.md` (§21, P1–P10).**
      Added `Containerfile` (Fedora Minimal 43 digest-pinned builder, SHA-256-pinned
      Rust `1.100.1` and `cargo-auditable` `v0.7.8`, `FROM scratch` non-root
      `65532:65532` static musl runtime stages for `er7` and `er7-redact`),
      `.containerignore`, `container-vuln-exceptions.json`, `.container-cache/.gitkeep`,
      [`spec/containerization-with-podman/images/index.md`](spec/containerization-with-podman/images/index.md),
      `bin/check-containers`, `bin/check-containers-selftest`, `bin/container-build`,
      `bin/container-cache`, `bin/container-test`, `bin/container-scan`,
      `bin/container-sign`, `bin/container-verify`, `bin/container-publish`,
      `bin/container-update-digests`, and `bin/container-test-independence`.
      Migrated `bin/build-linux-binaries` from Docker/`docker.io` to rootless Podman,
      extended `bin/third-party-notices` to support `er7-redact`, and wired static
      checks, multi-arch independence jobs, transfer verification, weekly rescanning,
      and Dependabot `docker` digest updates into `.github/workflows/ci.yml`,
      `.github/workflows/audit.yml`, `.github/dependabot.yml`, `Makefile`,
      `bin/ci-changes`, `bin/ci-local`, and `bin/test-ci-local`. Verified locally
      (2026-12-25 / 2026-12-26): `linux/arm64` independence suite **PASS** across
      all steps — Step 1 (`er7` 2.9 MB / 552 KB `.oci.tar`, `8` `rustbinary`
      packages; `er7-redact` 927 kB / 398 KB `.oci.tar`, `2` `rustbinary` packages;
      0 Trivy findings via `ghcr.io/aquasecurity/trivy-db:2`), Step 2 (full
      `bin/container-cache` + `--no-cache --pull=never --network=none` offline
      rebuild + offline Trivy scan), Step 3 (Ed25519 sign, transfer, delete local
      images, block all registries, verify signature/inner blobs/SBOM/provenance,
      `podman load`, and smoke test), and Step 4 (remaining providers recorded).
      `linux/amd64` build, hardened runtime tests, and Trivy scan also **PASS**
      (`er7` 565 KB `.oci.tar`, `8` `rustbinary` packages; `er7-redact` 405 KB
      `.oci.tar`, `2` `rustbinary` packages; 0 findings).
- [ ] **Maintainer: publish the `er7` and `er7-redact` OCI container images
      (`spec/containerization-with-podman/images/`).** Needs a maintainer-chosen
      replaceable OCI registry (such as self-hosted `zot`) and an independently
      controlled `CONTAINER_SIGNING_KEY`.
- [x] **Check Monday's scheduled Dependabot run and apply the fallback.**
      On 2026-12-28 [run 52345446441](https://github.com/er7-rust/er7-rust/actions/runs/52345446441)
      still reported `403 * egress not allowlisted registry.fedoraproject.org`
      after `c44708e`. Removed the Docker job and anonymous registry entry.
      The [weekly container audit](https://github.com/er7-rust/er7-rust/actions/runs/52331332240)
      passed the rescan and `bin/container-update-digests --check`.
      Both container policy checks passed locally.

### Audit, 2026-12-25 (commit `61a20ac`)

From `docs/audits/2026-12-25.md` (folded here and removed); bracketed
numbers are its findings.

- [x] **Refuse a policy line break other than LF or CRLF [1].** Rule D28.
- [x] **Correct the advice to test a report for empty output [2].**
- [x] **Redact without building a report nobody reads [3].** The audit's 12,014
      byte example needs 4.6 MB rather than 22 MB.
- [x] **`er7-redact` T15: the same for `--report` and `--uncovered` [3].**
- [x] **Choose segment name placeholders that a second pass keeps [4].** A
      temporary fuzz assertion found no other case in 187,634 runs.
- [x] **Correct the fuzz target's claim about empty reports [5].**
- [x] **Correct the warning about a policy that cannot redact [6].**
- [x] **Keep diagnostics on one line whatever a file name holds [7].**
- [x] **Make the coverage and link checks independent of the machine [8].**
- [x] **Publish `er7-redact` 0.10.0, then `er7` 0.8.0, which requires it [1].**
      Both published 2026-12-25, and tested from crates.io.

### Audit, 2026-12-22 (commit `82456ec`)

From `docs/audits/2026-12-22.md` (folded here and removed); bracketed
numbers are its findings. Tasks with an ID are specified, with their "done
when", in the crate's own spec.

**To finish the current release:**

- [x] **Publish `er7` 0.6.0 [5].** Done 2026-12-24.
      `er7/index.md`, `er7-skill/SKILL.md`, and the live website already tell
      readers to use 0.6, which crates.io did not have at 22:05 UTC on
      2026-12-22. The other five crates are published.
- [x] **Push signed tags for `er7-core` 0.1.0, `er7-fake` 0.1.0,
      `er7-redact` 0.8.0, and `serde-er7` 0.7.0 [11].**
- [x] **Have `publish.yml` refuse a version that has no tag [11].**
- [x] **Push the signed tag `er7-v0.6.0` [11].** Pushed 2026-12-23, on the
      commit the waiting publish run uses.

**For `er7-redact` 0.9.0:**

- [x] **`er7-redact` T8: refuse a policy segment name that cannot be
      standard [1].** Rule D27.
- [x] **`er7-redact` T9: decide how to show a rule that matched nothing
      [1].** The maintainer chose a warning on 2026-12-23. The command names
      each segment that is nowhere in the input. Ships in 0.9.1, which also
      warns about a policy that redacts nothing.
- [x] **`er7-redact` T10: never print the first word of unreadable input
      [2].** The matching statement in `SECURITY.md` is now true.
- [x] **Publish `er7-redact` 0.9.0 [1].** Done 2026-12-24.
- [x] **Publish an `er7` release that requires `er7-redact` 0.9 [1].** Done
      2026-12-24, as `er7` 0.7.0. The install pages now say to use 0.7 for
      redaction.

**After that:**

- [x] **Run `publish.yml` once with `verify` [3].** Not needed: the split into
      a build job and a publish job published four releases on 2026-12-24. See
      [`spec/trusted-publishing` §7.4](spec/trusted-publishing/index.md).
- [x] **`er7-redact` T11: fuzz redaction [4].**
- [x] **`er7-redact` T12: repeat the mutation run [4].**
- [x] **Run `cargo mutants` on `er7-cli` and `er7-fake` [4].** Recorded in each
      crate's spec, with new runs of `er7-core` and `serde-er7`.
- [x] **`er7-redact` T14: document dropped batch envelopes [9].**
- [x] **`er7-redact` T13: `--key-file` [6].**
- [x] **Publish `er7-redact` 0.9.1, then the site.** Done 2026-12-24.
- [x] **`er7-core` T9 and T10: document what `validate` rejects, and stop it
      rendering every segment [7, 8].**
- [x] **`er7-cli` CT2: escape direction controls in the outline [9].**
- [x] **`er7-cli` CT1: ignored options are errors [9].** Breaking, so the
      version is 0.2.0.
- [x] **Compare `rust-version` across all eight manifests in CI [10].** See
      [`spec/rust-msrv-n-minus-2`](spec/rust-msrv-n-minus-2/index.md).
- [x] **Turn signing off before the commit in `bin/test-ci-local` [12].** It
      was one line too late, so the pre-push hook failed without a loaded key.
- [x] **Cover all six published crates in `bin/generate-sboms` and
      `bin/check-sboms`, and add `er7-cli` to the rustdoc step of
      `bin/ci-local` [10].**
- [x] **Correct the website's dependency statements and crate count [13].**
- [x] **Publish the site.** Published 2026-12-23 at the maintainer's request,
      before `er7-redact` 0.9.0 was on crates.io, so it says so.
- [x] **Remove the "Not on crates.io yet" notice and publish the site
      again.** Done 2026-12-24.
- [x] **Correct documents that predate the `er7-core` split [10].** The
      rustdoc loop in `CLAUDE.md`; the crate count and the dependency
      paragraph in `AGENTS.md`; the `er7-cli` source path in `SECURITY.md`,
      `er7-cli/spec/`, `er7-core/spec/index.md`, and
      `er7-core/AGENTS/architecture.md`; the no-I/O statement in
      `SECURITY.md`; and `er7/samples` and `er7/fuzz` in `.vscode/README.md`.
- [x] **Replace the Codeberg mirror with Codefloe.** `codeberg.org/er7-rust`
      returned 404, so every `git push origin` ended in an error, and
      `INSTALL.md` linked there. On 2026-12-23 the maintainer chose
      `codefloe.com/er7-rust`, which `origin` already pushed to.

### Command line and fake data, 2026-12-21

- [x] **`er7-cli` and `er7-fake` crates; `er7 fake` works.** The binary moved
      from `er7` to `er7-cli` (`clap`); the earlier CLI tests moved with it.
      Specs: `er7-cli/spec/` (C1–C5) and `er7-fake/spec/` (F1–F4).
- [x] **Review of the local CI scripts (commit `0012059`).** Fixed, with
      `bin/test-ci-local` cases: the self-test wrote into the real
      repository when the hook ran from a linked worktree; `--changed` with
      a bad base, a rename out of a crate, and the hook's `changed` mode
      skipped checks; a benchmark-only change failed on "no tests to run".
      CI now runs the self-test.
- [x] **Publish `brew install er7-rust/tap/er7`.** 0.1.0 on 2026-12-22 and
      0.2.0 on 2026-12-23. 0.2.1 on 2026-12-24, with bottles; the tap tests each
      version on macOS and Linux.
- [x] **Maintainer: publish the apt repository (`spec/apt/`).** Done
      2026-12-28. Created `er7-rust/apt` (GitHub Pages from `main`, `/`),
      published signed commits `a70a6ab` (`er7-redact` `0.10.2`, `amd64` and
      `arm64`) and `2d51e3c` (`er7` `0.3.0`, `amd64` and `arm64`) via
      `bin/cargo-dist-apt` with OpenPGP Ed25519 key
      `82BF111F447042D14B08AF68D2724C1A0E3153FD`, passed
      `bin/check-apt --verify-repo target/apt`, confirmed live HTTP 200 on
      `https://er7-rust.github.io/apt/{InRelease,er7.asc,er7-redact.asc,Packages}`,
      and verified `apt-get install -y er7 er7-redact` (including signature
      fingerprint check, `er7 --version`, `er7 fake --seed 1 oru-r01`,
      `er7-redact --version`, and `er7-redact --report`) in a clean rootless
      Podman Debian bookworm `arm64` container.
- [ ] **Maintainer: publish `winget install er7` (`spec/winget/`).**
      `er7-cli` `0.2.0` passed `winget-test.yml` and was submitted on
      2026-12-23 (`microsoft/winget-pkgs#515470`); `er7-cli` `0.2.2` passed
      `winget-test.yml` (`51987862705`) and was submitted on 2026-12-26
      (`microsoft/winget-pkgs#518247`). Both PRs were still open on 2026-12-29.
      After moderator approval, verify `winget install er7` and remove
      the "not available yet" wording (`spec/winget/`, step 6).
- [x] **Maintainer: configure Trusted Publishing for `er7-cli`, then run the
      0.2.0 publish job again.** Done 2026-12-24.
- [x] **Maintainer: configure Trusted Publishing and `trustpub_only` for
      `er7-core`.** Configured on 2026-12-26 (`er7-core 0.1.1` published via
      run `52004294247`); `trustpub_only: true` enabled and verified on
      crates.io on 2026-12-27.
- [ ] **Maintainer: configure Trusted Publishing and `trustpub_only` for
      `er7-fake`** before its next release; the 2026-12-29 registry check
      still reports `trustpub_only: false` on `er7-fake`
      ([`spec/trusted-publishing` §7.5](spec/trusted-publishing/index.md)).
- [x] **Release 2026-12-22.** `er7` became a facade over `er7-core`; versions
      `er7` 0.6.0, `er7-core`/`er7-fake`/`er7-cli` 0.1.0, `er7-redact` 0.8.0,
      `serde-er7` 0.7.0. The tags and SBOMs exist; Trusted Publishing for the
      last two crates is the task above.
### Maintenance, dependency, and release pass, 2026-12-20

- [x] **Fold `serde-er7` integration tests into one binary.** Moved
      `serde-er7/tests/spec_links.rs` to `serde-er7/tests/spec_links/mod.rs`
      and declared `mod spec_links;` in `serde-er7/tests/main.rs`; updated
      `serde-er7/AGENTS/release.md` and `spec/tests/optimizations/index.md`.
- [x] **Update Rust lockfiles, CI pins, and PQC inventory.** Updated root
      `Cargo.lock` (`autocfg 1.5.2`, `cc 1.14.0`, `find-msvc-tools 0.1.18`)
      and `er7/fuzz/Cargo.lock` (`cc 1.14.0`, `find-msvc-tools 0.1.18`,
      `getrandom 0.4.4`, `jobserver 0.1.36`, `r-efi 7.2.0`), passed
      `bin/check-cryptography` and both `cargo deny` checks, bumped
      `dtolnay/rust-toolchain` to `d915a31d` (PR #12), `cargo-llvm-cov` to
      `0.9.4`, and `actions/upload-pages-artifact` to `184611a9` (`v5.0.1`).
      Re-measured `spec/post-quantum-cryptography/inventory/index.md` on
      2026-12-20 (OpenSSL 4.1.1, OpenSSH 10.6p2): `registry.npmjs.org` TLS
      1.3 now negotiates `X25519MLKEM768` and `codefloe.com` SSH now
      negotiates `mlkem768x25519-sha256`; `github.com` and `api.github.com`
      HTTPS still refuse the hybrid. Verified `cargo +{1.98,1.99,1.100.1}
      check --locked --all-targets --workspace` and
      `make ci-minimum-supported-rust-version`.
- [x] **Upgrade site dependencies and add Schema.org JSON-LD markup.**
      Added the 7-way SPDX `"license"` field to
      `er7-rust.github.io/package.json`, pinned `.tool-versions` to
      `node 26.15.1`, upgraded SvelteKit (`3.5.3`), Svelte (`5.61.1`),
      Vite (`8.4.4`), Lily Design System packages (`svelte-headless 0.23.0`,
      `svelte-share-picker 0.3.3`, `svelte-text-size-picker 0.4.1`,
      `svelte-theme-picker 0.6.1`), and TypeScript 7.1 (below). Added
      `src/lib/schema.ts` emitting `WebSite`, `Person`, `SoftwareSourceCode`,
      and matching `FAQPage` JSON-LD on `/`, `/er7-redact/`, `/serde-er7/`,
      and `/about/` (with a visible `<details class="faq-item">` FAQ section).
- [x] **Sync skills, clean stale temp dir, and verify agent-file sizes.**
      Updated `er7-rust-maintainer-skill/SKILL.md` (`ci-changes`, `ci-local`,
      `test-ci-local`, `install-hooks`, `tests/optimizations`),
      `er7-skill/SKILL.md` (`--max-bytes`), and `plan.md`; deleted stale
      `/tmp/er7-audit-20261207.ioYiFm`; confirmed every `AGENTS.md`,
      `CLAUDE.md`, and `AGENTS/*` file is under 40 KB (largest: 13.4 KB).
- [x] **Publish the scoped `er7` 0.5.4, `serde-er7` 0.6.3, and `er7-redact` 0.7.4 releases and site.**
      Signed commit `de587bc` and signed tags `er7-v0.5.4`, `serde-er7-v0.6.3`,
      and `er7-redact-v0.7.4` passed
      [CI](https://github.com/er7-rust/er7-rust/actions/runs/50597567419).
      Protected `publish.yml` workflows published
      [`er7` 0.5.4](https://github.com/er7-rust/er7-rust/actions/runs/50602160740),
      [`serde-er7` 0.6.3](https://github.com/er7-rust/er7-rust/actions/runs/50602173730),
      and [`er7-redact` 0.7.4](https://github.com/er7-rust/er7-rust/actions/runs/50602187067)
      after maintainer-directed approval of the `release` environment, and all
      three versions are live in the crates.io sparse index. The
      [Pages deployment](https://github.com/er7-rust/er7-rust.github.io/actions/runs/50602067222)
      published subtree `15f7d4e`. Pushed `main` and tags to `github.com`,
      `gitlab.com`, and `codefloe.com` (`codeberg.org:er7-rust/er7-rust.git`
      returned `Forgejo: Cannot find repository: er7-rust/er7-rust`).

### Follow-up audit and backlog pass, 2026-12-15

- [x] **Fix segment-name escape/BOM handling (`er7-redact` §4.4, D1/D10/D23) and
      bare-`MSH` separator retirement (`er7` §9.2, R21/R27).** Regression
      tests in `er7-redact/tests/main.rs` and `er7/tests/main.rs` failed before
      the fixes and pass afterwards; CLI `create_temporary` uses `checked_add(1)`
      with no `saturating_*` in production code, and `bin/test-coverage` clears
      `kache` wrapper environment variables locally.
- [x] **Align Conduct, synthetic-data, skill, and `llms` documentation.**
      Upgraded `er7-rust.github.io/CODE_OF_CONDUCT.md` to Contributor Covenant
      3.0, removed all "redact first" real-message guidance in favor of
      synthetic-only reproductions across root/site/issue templates, refreshed
      `RFC.md`/`/rfc/`, `plan.md`, `index.md`, `er7-redact/index.md`,
      `er7-rust-maintainer-skill/SKILL.md`, and synced both root and site
      `llms.txt`/`llms.json`.
- [x] **Advance Testing and Security backlog items.** Added `batch_readers` in
      `er7/fuzz/` (eight fuzz targets total, `AI_STATEMENT.md` 1.10.0), zero-dep
      deterministic property tests (`er7/tests/main.rs`), CLI golden snapshot
      tests (`er7/tests/main.rs`, `er7-redact/tests/main.rs`), `--max-bytes <BYTES>`
      input-size caps in both CLIs (`er7` §12.1/§12.4, `er7-redact` §10.1/§10.4),
      and `## Allocation and complexity bounds` in `SECURITY.md`. Published
      source line coverage via `bin/test-coverage`: 6,657/6,657 (100.00%).
- [x] **Publish the scoped `er7` 0.5.3, `serde-er7` 0.6.2, and `er7-redact` 0.7.3 releases and site.**
      Signed commit `543d6db` and signed tags `er7-v0.5.3`, `serde-er7-v0.6.2`,
      and `er7-redact-v0.7.3` passed
      [CI](https://github.com/er7-rust/er7-rust/actions/runs/49638806963).
      Protected `publish.yml` workflows published
      [`er7` 0.5.3](https://github.com/er7-rust/er7-rust/actions/runs/49656362962),
      [`serde-er7` 0.6.2](https://github.com/er7-rust/er7-rust/actions/runs/49656387544),
      and [`er7-redact` 0.7.3](https://github.com/er7-rust/er7-rust/actions/runs/49675499939)
      after maintainer approval of the `release` environment, and all three
      versions are live in the crates.io sparse index. The
      [Pages deployment](https://github.com/er7-rust/er7-rust.github.io/actions/runs/49641538454)
      published subtree `74fe285`. Pushed `main` and tags to `github.com`,
      `gitlab.com`, and `codefloe.com` (`codeberg.org:er7-rust/er7-rust.git`
      returned `Forgejo: Cannot find repository: er7-rust/er7-rust`).

### Handoff, 2026-12-15

The December 7 audit fixes, site onboarding, and CI changes landed in
`08d21f5`. The checkout was clean at `8abbb05` before this follow-up.
The three hosted runs before this follow-up (48519671635, 48520399123,
and Dependabot run 49345135857) failed. The last failed only `cargo deny`.

- [x] **Resolve the December 10 dependency blocker locally.**
      `cargo update -p serde_json -p serde` respected the two-day minimum
      age and moved `serde_json` to 1.0.157 (RUSTSEC-2026-0649 and
      RUSTSEC-2026-0650) and `serde`, `serde_core`, and `serde_derive` to
      1.0.230. Both workspace and fuzz `cargo deny check` runs passed,
      as did `bin/check-cryptography`.
- [x] **Preserve existing segment occurrences during redaction.** The
      December 7 fix predicted which labels would survive. Three new
      regressions in `er7-redact/tests/main.rs` failed before the fix
      and pass with placeholder selection based on actual results.
      They cover custom actions, unchanged sweep matches, and an
      explicit-null label. See `er7-redact` §4.4 and §16.14.
- [x] **Check package sources as well as versions.** The new
      `python3 bin/check-packaged-consumer-selftest` checks both source
      directions and the unpublished-version decision. A failed registry
      resolution alone can no longer select the local archive. The
      packaged consumer passed for local 0.5.1 and registry 0.5.1
      (`er7-redact`) and 0.5.0 (`serde-er7`).
- [x] **Verify hosted CI on the follow-up commit.** All ten jobs passed
      on `e5ce3bc` in [run 49429921176](https://github.com/er7-rust/er7-rust/actions/runs/49429921176).
- [x] **Publish the approved patches and site.** Both signed tags point
      to `895830b`, which passed [CI](https://github.com/er7-rust/er7-rust/actions/runs/49430714027).
      The protected workflows published
      [`er7` 0.5.2](https://github.com/er7-rust/er7-rust/actions/runs/49431233356)
      first, then [`er7-redact` 0.7.2](https://github.com/er7-rust/er7-rust/actions/runs/49432214381).
      The maintainer approved both releases and directed the agent to
      submit the second deployment approval. `serde-er7` remains at 0.6.1.
      Verified both registry checksums, archived source files, commit IDs,
      CycloneDX inventories, and versioned docs.rs pages. The
      [Pages deployment](https://github.com/er7-rust/er7-rust.github.io/actions/runs/49435936858)
      published subtree `1cf19bb`. The live news and redaction pages show
      both versions.
- [x] **TypeScript 7 for the site.** Upgraded on 2026-12-20 to
      `typescript 7.1.2`, `svelte-check 4.8.1`, and devDependency
      `@sveltejs/ts-content-mapper 0.2.1` (configured via `contentMappers`
      in `er7-rust.github.io/tsconfig.json`). `pnpm check` passed with 0
      errors and 0 warnings, and `pnpm build` prerendered all routes cleanly.

**Local verification.** The four checks passed across the workspace.
`bin/test-coverage` reported 6,567/6,567 published lines with the local
compiler cache disabled and a fresh coverage target. The cached run
split `serde-er7` paths between the checkout and `/src`. The site passed
`pnpm check` (zero warnings and errors), `pnpm build`, and
`bin/check-site-examples` (2 programs and 15 snippets).

**Waiting on the maintainer** (details in the sections below):

- Decide: whether `publish.yml`
  should check `allowed_signers` changes against the previous version;
  GitHub's classical TLS key exchange.
- Assess backups, key storage, and any encrypted-mail key.
- Find a second security responder.

**Waiting on conditions:** benchmarks need a quiet machine (M-16); debug
launch checks need VS Code and Windows.

On 2026-12-10, Dependabot PRs #10 and #11 (`actions/setup-node` 7.2.0, pinned
to `8fccf151`) were applied by hand and closed; the site moved to
`@sveltejs/kit` 3.5.2 and `vite` 8.4.2; private vulnerability reporting
was switched on for `er7-rust.github.io` (it was already on here).

### Codex audit, 2026-12-07 (commit `00b55fc`)

Assessed and fixed 2026-12-07; the report (`docs/audits/codex/2026-12-07.md`)
was then folded here and removed. All nine findings held and are fixed
below, with regression tests written first and specs updated:

- [x] **1. High, `er7-redact`: `Action::Null` could broaden a component clear
      to the entire field.** `null_does_not_collapse_a_container_of_only_empty_and_null_leaves`
      verifies field, repetition, and component containers holding only empty
      and explicit-null leaves stay untouched while positive cases collapse.
- [x] **2. High, `er7-redact`: saving `Unrecognised::Apply(Action::Keep)`
      reloaded as `Pass`.** `Unrecognised::Display` now writes `<unwritable>`,
      pinned by `saving_an_unrecognised_keep_action_writes_unwritable`.
- [x] **3. High, `er7` and `er7-redact` CLIs: buffered stdout could lose
      CR-terminated output on exit 0.** `write_to` now flushes stdout and
      applies `BrokenPipe` handling to both write and flush, pinned by
      `cli_reports_a_failed_stdout_flush_on_cr_output` and `FailingWriter`
      flush tests in both binaries.
- [x] **4. Medium, `er7-redact`: rewritten segment names could collide with
      existing or rule-named paths.** `placeholder_segment_name` avoids
      standard 3-character IDs, original IDs, and rule-named IDs (`REDACTED`,
      `REDACTED2`, …), pinned by
      `a_rewritten_segment_name_never_collides_with_existing_or_rule_paths`.
- [x] **5. Medium, `er7`: batch readers kept using a closed batch's trailer
      delimiter.** `Boundaries` now tracks and retires open `FHS`, `BHS`, and
      `MSH` scopes when consuming `BTS` and `FTS` trailers or new headers,
      pinned by `batch_readers_retire_trailer_delimiters_when_envelopes_close`.
- [x] **6. Medium, `er7-redact`: clearing the last visible value in a
      whitespace-named segment erased it on reparse.** `redact_in_place`
      assigns a safe placeholder segment name when a previously non-blank
      segment renders blank, pinned by
      `clearing_the_last_visible_value_preserves_a_whitespace_delimited_segment`.
- [x] **7. Medium, workspace: `bin/check-packaged-consumer` missed the
      minimum `er7` version for `serde-er7`.** Rewrote
      `bin/check-packaged-consumer` to run both the combined current consumer
      and isolated `er7-redact` and `serde-er7` consumers pinned to each
      sibling's declared minimum `er7` version, asserting the resolved `er7`
      version and `registry+` source in `Cargo.lock` whenever that floor is
      already on crates.io (falling back to `[patch.crates-io]` only for an
      unpublished pre-release version bump). Verified `packaged consumer
      (current): ok` (`0.5.1`), `packaged consumer (er7-redact min er7 0.5.1):
      ok` (registry), and `packaged consumer (serde-er7 min er7 0.5.0): ok`
      (registry).
- [x] **8. Medium, site & docs: redaction tutorial invited committing a
      redacted real message.** Updated `er7-rust.github.io/src/routes/er7-redact/+page.svelte`
      and aligned `er7-redact/docs/usage/index.md`, `er7-redact/spec/01-purpose-and-scope/index.md`,
      `CONTRIBUTING.md`, `RFC.md`, `docs/getting-started/index.md`, and
      `docs/which-crate/index.md` to start from synthetic fixtures and direct
      contributors to recreate real bugs with invented values.
- [x] **9. Low, site: tutorial omitted `IN2` and `MRG` from the 77-position
      built-in policy summary.** Updated `/er7-redact/` (and `RFC.md`,
      `er7-redact-bench/benches/er7-redact.rs`) to list all seven segment types
      and link to the normative spec table.

### Test automation & CI performance, 2026-12-07

From `docs/audits/codex/testing.md` (folded here and removed). Implemented in
`.github/workflows/ci.yml` on 2026-12-07 and validated across all 34 `bash -n`
run blocks:

- [x] **Conditional runner disk cleanup.** `checks`, `msrv`, and `fuzz` skip
      `rm -rf` / `docker image prune` when root already has >= 20 GiB free.
- [x] **Parallel fuzz smoke workers.** `fuzz` runs the 7 targets across two
      worker groups with per-target corpora and logs, failing if any target
      fails.
- [x] **Cached pinned tool binaries.** `coverage` caches `cargo-llvm-cov 0.9.1`
      and `packages` caches `cargo-cyclonedx 0.5.10`, verifying the installed
      version before reusing.
- [x] **Verify hosted CI speedup after the next push.** Compared the five
      most recent green `ci.yml` runs (`49430714027`, `49436206183`,
      `49638806963`, `49681852550`, `50462521103`) against the 2026-12-07
      baseline (median 4m 51s / 291 s elapsed, fuzz 288 s, coverage 64 s,
      packages 85 s): median elapsed dropped to `158 s` (run `50462521103`:
      174 s), fuzz median `151 s` (across 8 targets, `239,541`–`744,816`
      executions/target in run `50462521103`), coverage median `16 s`, and
      packages median `86 s`.

### Codex audit, 2026-12-03 (commit `4b8635f`)

Assessed 2026-12-04; the report was then removed from `docs/audits/`. All
nine findings hold: 1–3 and 5–8 reproduced through the public API with
synthetic data, 4 reproduced with a file-size limit (a 301-byte input was left
at 0 bytes), and 9 confirmed in the source. `cargo test --locked
--workspace` passed 431 tests, so none of these had a covering test.

**Fixed 2026-12-04 and released 2026-12-05: all nine**, each with a
test that failed first. For 1–4: `a_redacted_segment_name_keeps_the_segment_and_its_fields`,
`batch_readers_keep_local_segments_that_begin_like_an_envelope`,
`appending_a_rejecting_keep_posture_does_not_switch_rejection_off`,
`a_failed_output_write_leaves_the_destination_alone`. For 5–9:
`a_rule_that_spells_a_directive_never_reloads_as_one`,
`validate_accepts_a_later_header_as_parsed`,
`validate_refuses_a_segment_that_would_be_dropped_as_blank`,
`uncovered_reports_an_unnamed_nonstandard_segment_name`, and
`specification_links_in_rustdoc_resolve`. Specs and `CHANGELOG.md` are
updated. The workspace passes 444 tests, clippy, fmt, strict rustdoc, and
100% line coverage. The three published crates also pass on Rust 1.98.1.

**Follow-up the same day.** Probing found two gaps left by the first fixes
of 1 and 2: a local segment such as `MSH--X|1` was still dropped, and a
custom replacement such as `MSH-` or `BTS ` still made a redacted name read
as an envelope. Both are fixed, test first. The workspace then passed 445
tests, clippy, fmt, and strict rustdoc; the published crates passed on Rust
1.99.1; and the seven fuzz targets ran 45 seconds each with no finding (none
covers the batch readers). Spec §9.2 names the two shapes the readers still
read differently from `parse`. The entries below describe each defect as it
was found.

**Released 2026-12-05** as patch releases, the maintainer's choice:
`er7` 0.5.1, `serde-er7` 0.6.1, `er7-redact` 0.7.1, published from
`232b6a5` (runs
[47469713718](https://github.com/er7-rust/er7-rust/actions/runs/47469713718),
[47505502520](https://github.com/er7-rust/er7-rust/actions/runs/47505502520),
[47505505888](https://github.com/er7-rust/er7-rust/actions/runs/47505505888)),
tagged, visible in the crates.io index, and built on docs.rs. The `release`
approvals for the last two were submitted by an agent on the maintainer's
instruction. The site was deployed with `make publish` afterwards.
`CHANGELOG.md` names the four changes in behaviour.

- [x] **1. High, `er7-redact`: renaming a segment changes how its fields are
      treated.** `reject_the_rest` calls `is_header()` after
      `redact_segment_name` has rewritten the name (`src/redact.rs`), and
      `er7/src/render.rs` also keys off the new name. Reproduced:
      `reject replace MSH` on `SYNTHETIC LABEL|AAA|BBB` writes
      `MSHAAAMSH`, so `AAA` survives; `reject clear` empties the name, and
      a segment with no fields then disappears on reparse. Fix: take the
      header role from the original name for the whole pass, and give a
      redacted name a non-empty form that is never `MSH`, `FHS`, `BHS`,
      `BTS`, or `FTS`, including after the known-value sweep. Test that
      segment count and field positions survive a reparse.
- [x] **2. High, `er7`: both batch readers drop a local segment such as
      `BTS-LOCAL|1`.** `segment_name` (`src/parse.rs`) stops at the first
      non-alphanumeric, so the line reads as the `BTS` trailer;
      `er7::parse` keeps it. Fix: one boundary function that tracks the
      field separator declared by the latest header, used by
      `split_messages` and `MessageReader`; keep support for a header that
      changes delimiters. Test both against `parse`.
- [x] **3. High, `er7-redact`: `Policy::append` can switch off a rejecting
      default.** A `posture` field set to `Reject(Keep)` ranks as strict as
      any rejection (`src/policy.rs`), and the redactor reads it as accept.
      Reproduced: `ZZZ|SECRET` survives `all_but_the_header` after the
      append. Fix: normalize both postures to `Accept` before comparing, and
      store the normalized value. Test each side of the merge.
- [x] **4. High, `er7` CLI: a failed `-o` write destroys the destination.**
      `write_output` (`src/main.rs`) calls `std::fs::write`. Fix: follow
      `er7-redact`'s `write_file` (sibling temporary file, then rename;
      direct write for devices and pipes). Test that the old bytes remain
      after a failure, not only the exit status.
- [x] **5. Medium, `er7-redact`: a saved policy can lose a rule.** A
      whole-segment rule for a segment named `REJECT` formats as a posture
      line; reloading gave zero rules, an accepting posture, and no error.
      Fix: in `writable_path`, write `<unwritable>` for a whole-segment path
      that matches any directive word, ignoring case. Test the library round
      trip and `--show-policy` then `--policy`.
- [x] **6. Medium, `er7`: `validate()` rejects a later header.**
      `MSH|^~\&|A` then `BHS|^~\&|B` round-trips, yet fails at `BHS-2`
      (`src/message.rs`). Fix: treat field 2 of every header as literal,
      still rejecting line endings, the field separator, and a malformed
      shape. Test parse, validate, render.
- [x] **7. Medium, `er7`: `validate()` accepts a segment that vanishes on
      reparse** (fieldless, name one space). Fix: reject a segment whose
      whole rendered line would be dropped as blank. Test that an accepted
      tree keeps its segment count.
- [x] **8. Medium, `er7-redact`: `uncovered` ignores a nonstandard segment
      name.** A standalone label gives no `--uncovered` row although
      `reject clear` redacts it. Fix: report a segment-level path, with the
      redactor's naming and empty/null rules and the shareable label in CLI
      output; document the row type in the spec.
- [x] **9. Low, `serde-er7`: relative `../spec/…` links break in generated
      rustdoc** (`src/strict.rs`, `message.rs`, `segment.rs`,
      `separators.rs`). Fix: link to version-matched repository URLs or
      published pages, and check a generated page's links in the docs build.

### Post-quantum cryptography, 2026-12-04

Guidance: [`spec/post-quantum-cryptography`](spec/post-quantum-cryptography/index.md).

- [x] **Inventory, measurement, and lockfile check** — see the
      [inventory](spec/post-quantum-cryptography/inventory/index.md);
      `bin/check-cryptography` runs in CI.
- [ ] **Decide about `github.com` and `api.github.com`**, which refused
      `X25519MLKEM768` on 2026-12-04, 2026-12-20, and 2026-12-29 (along with
      `ghcr.io` on 2026-12-29). SSH covers `git`; `gh` and the web still use
      classical key exchange. Keep tokens short-lived, and measure again.
- [x] **Measure `registry.npmjs.org` again**, which negotiated only TLS 1.2
      (the same again later on 2026-12-04, and again on 2026-12-07:
      `X25519MLKEM768` with TLS 1.3 returned alert 70 `protocol version` and
      default handshake negotiated TLS 1.2 / `ECDHE-ECDSA-CHACHA20-POLY1305`;
      recorded in the cryptography inventory §16.3).
- [ ] **Maintainer: assess backups, key storage, and any encrypted-mail key**
      offered under `SECURITY.md`.
- [x] **Write down how to rotate the signing key** while older signed tags
      still verify (2026-12-05: `MAINTAINERS.md`, "Rotating the signing key";
      tested with throwaway keys).
- [x] **Authenticate changes to `allowed_signers`.** Verified locally
      2026-12-29. Both release workflows apply [§7.7](spec/trusted-publishing/index.md#77-authorizing-changes-to-the-signing-keys).
      `bin/check-release-signers-selftest` exercises authorization by the
      previous list, including merges, reversions, and expiry. In isolated
      clones the workflow checks accepted the signed `er7-v0.9.0` and
      `er7-cli-v0.3.0` tags using local GitHub API fixtures. Hosted
      verification awaits a new run with the updated workflows.
- [ ] **Review the inventory by 2027-12-29** (re-measured and updated
      2026-12-29).

### Production readiness review, 2026-11-19

- [x] **Verify coverage reporting against the input tree.** Two D22
      regressions failed on the previous implementation. One asserted the
      exact remaining gaps under nested `null` rules, and the other detected
      a custom action running during inspection. Both pass with the read-only
      walk. See the [coverage table](er7-redact/spec/11-testing-strategy/index.md).
- [x] **Exercise one synthetic multilingual message across all three
      crates.** The parser and Serde tests compare ER7 bytes. The redactor
      checks the exact masked output, change path, and shape after reparsing.
      See the [fixture contract](spec/01-family-policy/index.md#multilingual-test-data).
- [x] **Repair local toolchain verification.** The Make target now finds
      the installed script and accepts a patch-specific toolchain. The
      workspace tests and fuzz-manifest compile checks passed locally on
      Rust 1.98 and 1.99.1. A 2026-11-20 follow-up made selection probe
      matching rustup entries, so an interrupted `1.99` alias no longer
      hides the healthy installed `1.99.1` toolchain.
- [x] **Verify the stable CI changes on a hosted runner.** The stable job
      passed at `fe4a903`, including both benchmark crates and all three
      strict rustdoc commands. The MSRV job also passed using Rust 1.98.
      [Hosted workflow](https://github.com/er7-rust/er7-rust/actions/runs/44499021467)
- [x] **Document multilingual redaction limits for integrators (T7).**
      `multilingual_known_values_in_notes` checks the original field and
      the note in ten cases. The [policy guide](er7-redact/docs/policies/index.md#values-found-elsewhere)
      gives the observed outcomes for accents, dotted I, short CJK text,
      and adjacent letters.
- [x] **Prove CLI portability.** Run both binaries' integration suites
      on Windows and Linux with synthetic UTF-8 paths, piped input,
      exact CR/LF/CRLF output, and an invalid UTF-8 input that must fail
      before an existing output file is written. Record the runner and
      commands before describing platform coverage in the install guide.

      **Linux verified 2026-11-19.** In a `rust:1.100.0-slim` Linux
      container, `cargo test --locked -p er7 -p er7-redact --test main`
      passed all 22 parser and 29 redactor integration tests. The
      `windows-cli` job passed on `windows-latest` at commit `fe4a903`
      using `cargo +stable test --locked -p er7 -p er7-redact --test main`.
      [Windows job log](https://github.com/er7-rust/er7-rust/actions/runs/44499021467/job/135473563198)
- [x] **Reconcile the conduct documents.** The Covenant 3.0 text includes
      the claim-accuracy clause required by professionalization rule 7.
      The private reporting address matches the published maintainer
      roster, and the escalation link points to the conduct enforcement
      section of GOVERNANCE.md.
- [x] **Build the artifacts that would actually ship.** Added the shared
      package-build invariant in family-policy §1.6 and a CI job running
      `cargo package --locked` for all three publishable crates. The exact
      commands passed locally: 69 files for `er7`, 66 for `er7-redact`,
      and 49 for `serde-er7`; each normalized archive then compiled.
- [x] **Improve coverage where it represented untested public behavior.**
      Measured all publishable crates with `cargo llvm-cov --workspace
      --exclude er7-bench --exclude er7-redact-bench --all-targets`.
      Added `every_wrapper_converts_and_mutates_through`, a black-box S11
      test covering both conversion directions and mutable dereferencing
      across all eight `serde-er7` wrappers and all supported `Strict<T>`
      reverse conversions. Added `wrong_json_kinds_report_each_expected_shape`
      to verify useful type-mismatch diagnostics across all eight wrappers.
      The follow-up pass completed executable-line coverage across all three
      published `src/` trees: 4,078/4,078 merged LCOV lines (100.00%) on
      2026-11-20. It added public/error/CLI edge cases, removed impossible
      fallback branches, and introduced `bin/test-coverage`, `make
      test-coverage`, and a pinned hosted CI gate. The gate uses merged
      source-line records because the ordinary summary double-counts linked
      and generic functions across zero-test example and integration binaries;
      no published source module is excluded. Hosted run
      [44684724056](https://github.com/er7-rust/er7-rust/actions/runs/44684724056)
      passed the new coverage job and every existing CI job.
- [x] **Finish the SvelteKit 3 migration audit.** Reviewed the generated
      migration findings on 2026-11-20: `page.url` is only read, never
      mutated, and the static site does not depend on cross-origin asset
      access during development. No `@migration-task` comments remain.
      `pnpm check` completed with zero errors and warnings, and `pnpm build`
      prerendered the complete static site successfully. The generated
      `er7-rust.github.io/MIGRATION_TASKS.md` was then removed as its own
      final instruction requires.

### Audit backlog, 2026-11-25

From the three archived audits (`docs/audits/`, now removed; their content is
carried here). The Mistral audit's proposal to collect redacted real messages
is declined: family policy §1.4 requires synthetic data only.

#### VS Code contributor audit (gpt-6-2-astra-high)

- [x] **Protect wire-format fixtures during editor saves.** On 2026-12-28,
      VS Code 1.150.0 in a fresh clone refused typing in the `adt_a08.er7`
      samples under both `er7-core` and `er7-redact`. The same command
      edited a scratch `.er7` outside the sample directories.
- [x] **One reproduction recipe.** `CONTRIBUTING.md` and the bug template
      now ask for a named synthetic fixture, the one change that shows the
      problem, and the command, and no redacted real records.
- [x] **Align contributor checks with CI.** Checklist uses `--locked`,
      `-D missing-docs` for all three libraries, and
      `make ci-minimum-supported-rust-version` instead of a hard-coded MSRV;
      `.vscode/tasks.json` mirrors the commands.
- [x] **Verify coverage evidence before reporting totals.** On 2026-12-29,
      `bin/test-coverage` measured 7,087/7,087 lines across 27 files in
      `er7-core`, `er7-redact`, `serde-er7`, `er7-cli` and `er7-fake`.
      Local cargo-llvm-cov 0.9.2 and CI's pinned 0.9.4 agreed. Seven
      damaged copies of real reports failed without printing totals.
      `bin/test-coverage-selftest` passed with both system awk and GNU awk.
      The fixtures also cover missing modules, mixed source roots, an
      uncovered line and executable code appearing in the facade.
- [x] **Check LCOV line numbers against the checkout.** A hit moved to
      line 999999 of a 1002-line file still gave 100% before the fix.
      The checker now rejects it without printing totals. Both LLVM
      reports still give 7,087/7,087, including copies under nested
      `er7/src` and `er7-core/src` paths. A temporary checkout without
      the final newline accepted line 1002 and rejected line 1003.
- [x] **Exercise offline checks after script changes.** Coverage and
      package self-tests now run for changes to scripts and workflows
      without invoking Cargo. `bin/test-ci-local` checks the selected steps
      and records attempted Cargo calls. `bin/ci-local --changed` passed.
- [x] **Build the site on pull requests.** `site` job in
      `.github/workflows/ci.yml` runs frozen install, `pnpm check`,
      `pnpm build`. Site `AGENTS.md` now says SvelteKit 3. Hosted run pending.
- [x] **Verify the parser debug launch (F5).** On macOS 27.2.1 arm64,
      VS Code 1.150.0 launched the named configuration through its debug API
      with CodeLLDB 1.11.4 and Xcode LLDB 2103.0.37.1. It stopped at
      `er7-core/src/parse.rs:63`, exposed `first` with the synthetic MSH
      header, and printed the multilingual outline on continue (exit 0).
      Clearing compiler wrappers fixed the remapped breakpoint path.
      Bundled LLDB crashed loading symbols. The [workspace guide](.vscode/README.md)
      records the tested Xcode workaround.
- [ ] **Windows MSVC debug launch.** Document and verify on Windows before
      advertising it.
- [x] **Strict docs check was a no-op; fixed 2026-11-25.** Each library's
      `#![warn(missing_docs)]` overrode CI's `-D missing-docs`, so an
      undocumented `pub fn` passed. All three now `#![deny(missing_docs)]`;
      a probe `pub fn` fails `cargo rustdoc --lib -- -D missing-docs` in
      each crate, and the real trees pass. Family policy §1.2 updated.
- [x] **Negative tests for the new checks.** In an isolated clone on
      2026-12-28, the VS Code Clippy task failed with exit 101 for `1 == 1`.
      The rust-analyzer 0.3.3162 problem matcher and Next Problem command
      navigated to the injected line in `er7-fake/src/lib.rs`. A type error in
      a page failed the site job at `pnpm check` on 2026-12-24 (run 51572617580).
- [x] **Exercise the VS Code bug report tasks in a fresh clone.** On 2026-12-28,
      the parser round-trip test, synthetic outline, and compiler and host
      tasks all exited 0. The [walkthrough](.vscode/README.md) points to the
      fixture, expected field value, version, and issue template.
- [ ] **First-time contributor walkthrough.** Have a new contributor
      independently complete a sample bug report using the checkout and the
      VS Code tasks.

#### Workspace audit (mistral-medium-3-5-high), synthetic-data-compatible items

Open, unprioritized beyond the order given; many overlap tasks elsewhere in
this file, so check before starting one.

- [x] **Refresh the outreach prerequisites.** On 2026-12-29, checked
      [all six current docs.rs builds](help/outreach/index.md), registry
      records, the latest audit and the most recent 100 CI runs. The
      checklist distinguishes local README fixes from published copies.
- [x] **Write the week 3 CLI article locally.** The [path tutorial](docs/cli-paths/index.md)
      reproduces a shifted field with six synthetic lines. Captured five
      transcripts from the checksum-verified macOS arm64 CLI 0.3.0.
      `cli_path_tutorial_matches_the_binary` checks the commands, blank
      lines and absence of output. The package check also runs 31 Rust
      blocks from five READMEs and the core tutorial.
      All 512 workspace tests, formatting, all-feature Clippy, strict
      rustdoc, three packaged consumers, site examples, Svelte checks
      and the static build passed locally.
- [x] **Prepare the week 6 redaction article locally.** Captured six
      [commands](docs/redaction-review/index.md) with er7-redact 0.10.2
      from crates.io. `redaction_tutorial_matches_the_binary` checks both
      reports and the policy file round trip. Corrected the sample report,
      set ID and mask examples. Added tests for the sweep length threshold
      and how policy files and inline rules handle `#`.
      All 515 workspace tests passed. The three
      packaged consumers passed, including 38 Rust examples in the combined
      consumer. Svelte checks, the site build and site examples passed.
- [x] **Prepare the week 9 dependency article locally.** Verified the
      [core and facade trees](docs/core-dependencies/index.md) and R25
      test. The archive check accepted the actual core manifest and
      rejected six local mutations covering normal, development and build
      dependencies at the top level and under a Windows target.
- [x] **Review submission rules and prepare local drafts.** On 2026-12-29
      checked the [venues and drafts](help/outreach/index.md#submission-review)
      against their current rules. The Awesome Rust entry adds one line in
      alphabetical order under Parsing at upstream revision `d81da48`.
      The proposed nomination's escape example round-tripped with the
      published `er7` 0.8.0 using both pipe and asterisk field separators.
      No external submissions were made.
- [ ] **Promotion.** Follow the [ninety-day sequence](spec/promote/index.md#310-a-ninety-day-sequence).
      Review the Awesome Rust and Crate of the Week drafts before submitting.
      Hold Awesome Healthcare pending evidence of production use. Skip
      lists for the HL7® FHIR® standard for this ER7 parser and keep the
      AI-written articles out of This Week in Rust.
- [x] Onboarding docs, done 2026-11-26 in the workspace `docs/`:
      `getting-started` (every output captured from a real run),
      `which-crate`, `hl7-v2-for-rust-developers` (with a typed-view example
      that was run), and a Rust-oriented `glossary`. A new `er7` FAQ entry
      covers reading and adding repetitions; custom delimiters were already
      covered. Linked from the root README. Added to the site at
      `/getting-started/` on 2026-12-07 (checked by `pnpm check`, `pnpm build`,
      and `bin/check-site-examples`). Original:
      "parse your first message in 5 minutes" tutorial;
      HL7® v2 primer for Rust developers; "which crate do I need?" decision
      tree; FAQ on repeating fields and custom delimiters; Rust-oriented
      glossary.
- [x] Trusted Publishing for crates.io (done 2026-11-20; see `.github/workflows/publish.yml` and the detailed entry below).
- [x] Testing: ~~more fuzz targets (invalid escapes, malformed MSH, repeating
      fields)~~ done 2026-11-26 (`escape_custom_delimiters`, `malformed_header`,
      `repeating_fields`; `er7` spec §13.6) and expanded 2026-12-15 with
      `batch_readers` (8 targets total); deterministic zero-dependency
      round-trip, query, and batch-reader property suite added 2026-12-15 in
      `er7/tests/main.rs` (`generated_messages_round_trip_and_agree_across_queries_and_batch_readers`,
      preserving R25); CLI golden snapshot tests added 2026-12-15 in
      `er7/tests/main.rs` (`cli_snapshots_pin_outline_query_normalize_and_errors`)
      and `er7-redact/tests/main.rs` (`cli_snapshots_pin_redact_report_uncovered_policy_and_errors`);
      ~~`cargo-mutants` run on the suite~~ done for `er7`
      2026-11-26 (`er7` spec §13.6: 8 gaps closed, 2 equivalent mutants left);
      `er7-redact` done the same day (its spec §11.6: 9 gaps closed, 9
      equivalent mutants left), and `serde-er7` too (its spec §7.6: 3 gaps
      closed, none left).
- [x] **Stream large batches.** Verified 2026-12-28. The existing
      `er7::read_messages` iterator (`er7-core` §9.5, R27) supports parsing
      one message at a time. The new `/api/#streaming` example sets a
      per-message limit, parses and validates two messages in an envelope,
      and runs in `bin/check-site-examples`. The core test
      `max_message_bytes_bounds_lines_and_messages` covers the limit.
- [x] **Errors and API.** Reviewed 2026-12-28. Keep the four variants
      under [core §11.3](er7-core/spec/11-error-handling/index.md#113-adding-a-variant).
      Splitting header or path failures would break exhaustive matches.
      Callers control logging. The `/api/#errors` example exercises each
      variant and returns fixed labels without including sender text.
- [x] Security: ~~documented review of parsing for allocation/DoS vectors~~
      done 2026-12-15 in `SECURITY.md` (`## Allocation and complexity bounds`;
      quadratic known-value sweep fixed 2026-11-26 and improved 2026-12-15 —
      values with identical words but different punctuation can still cause
      quadratic work, see `BENCHMARKS.md`), ~~input-size limits in the CLIs~~
      done 2026-12-15 (`--max-bytes <BYTES>` in `er7` §12 and `er7-redact` §10);
      completed 2026-12-28 with a `SECURITY.md` for each published crate.
      Each points to the shared private reporting policy and explains what
      synthetic details to include. `bin/test-ci-local` verifies docs-only
      classification for all six paths.
- [x] **Unified API guide.** Done locally 2026-12-28. `/api/` maps six
      crates to their docs.rs references, Cargo features, and Rust paths.
      The getting-started and workspace selectors cover the same six.
      `bin/check-site-examples` runs the structural validation example
      with defaults and the synthetic admission → redaction → JSON
      round trip with just `fake`, `redact`, and `serde` enabled on `er7`.
- [x] **Browser demo.** Verified locally 2026-12-28. `/paths/#try` runs
      the published `er7-core` on a fixed synthetic message. The input
      accepts paths only. `pnpm demo` compiles WebAssembly and runs three
      Node tests covering raw and decoded values, null, empty, absent,
      occurrence indices, repetitions, malformed paths, and the input limit.
      Headless Chrome verified the desktop and mobile layouts, no requests
      on query changes, and the fallbacks with JavaScript disabled and with
      the module missing. The site build runs these Node tests before
      prerendering. Client-side search stays outside the site's scope.
- [x] **Registry measurement.** `bin/adoption` reports recent and total
      downloads and distinct reverse dependents for six published crates.
      The [first snapshot](NEWS.md#registry-snapshots) on 2026-12-28
      counted 11 distinct dependent crates outside the workspace.
      CI runs `bin/adoption-selftest` offline. Visitor tracking is excluded
      by [site policy](er7-rust.github.io/spec/index.md) §6.
- [x] Roadmap IDs from crate specs: D24, D25, S10, R26, R27 (implemented and enforced in each crate's spec and test suite).
- Not adopted: SOC 2 / HIPAA whitepapers (overclaims for this project's
  scope; see `PHI.md`), opt-in error telemetry, and a real-message corpus.
  The earlier decision on Serde was superseded by the `er7` wrapper.
  Its `serde` feature re-exports the independent `serde-er7` adapter (W3).

#### Project audit (gpt-6-2-astra, 2026-11-25, commit 9ad74d8)

From `docs/audits/gpt-6-2-astra/` (now removed). All 344 workspace tests
passed while the first four findings below failed focused checks; checks
were clippy, fmt, rustdoc, `pnpm check`/`build`, coverage self-test and
trademarks, all passing. Each finding needs a regression test written
first. File references are to the audited checkout.

- [x] **High: text can acquire explicit-null semantics.** Done
      2026-11-26: `er7::escape` writes the exact text `""` as `\X2222\`
      (R14); `escapes_the_null_text_so_it_stays_text` and
      `masking_with_quotes_never_writes_an_explicit_null` check the wire
      round trip with `\` and `?` as escape character. A null is still
      written by assigning `NULL`; the migration note is in CHANGELOG.md.
      Original finding: `Action::Mask('"')`
      on `ZXX|AB` renders `ZXX|""`, which reparses with `field(1).is_null()`
      true, so a receiver may clear a stored value. Fix at the core text
      setter (`er7/src/message.rs`, `er7/src/escape.rs`) so every text-writing
      action benefits, for example by hex-escaping the two quote bytes. Keep
      a deliberate way to write an explicit null and document migration.
      Test decoded text **and** raw null status after a full wire round
      trip, including a non-default escape character.
- [x] **High: CLI overrides a standalone policy's `known-values off`.**
      Done 2026-11-26: spec §10.2 says the first file decides when there
      is no built-in start. `cli_follows_the_first_policy_files_known_values_line`
      checks the shown policy and the output for no files, one file off,
      two files off, both on/off orders, `--accept-all`, and
      `--all-but-the-header`. Original finding:
      `known-values off` plus `ZXX-1 clear` shows `known-values  on` under
      `--show-policy` and turns `ZXX|SAMPLE|SAMPLE` into `ZXX||` instead of
      `ZXX||SAMPLE`. Every CLI starting policy enables the sweep and append
      ORs the flags (`er7-redact/src/main.rs`, `policy.rs`, spec §6.3). Use
      the first file's parsed settings as the initial policy; keep the
      stricter combination for later files and built-in policies. Tests: no
      files, one file off, two files off, both on/off orders; assert shown
      policy and output.
- [x] **High: known-value sweep learns intermediate replacements.** Done
      2026-11-26: `Pass` collects from the original message by position,
      and skips collection when the sweep is off.
      `known_values_are_learned_from_the_original_message` covers rule-after-rule
      and a null collapse, with exact output and report rows. Original
      finding:
      `replace TOKEN` then `clear` on field 1 of `ZXX|ORIGINAL|TOKEN` also
      clears field 2. Collect known values from the original message already
      held by the transactional redactor (`er7-redact/src/redact.rs`, spec
      §2.10); preserve first-match order; skip collection when the sweep is
      off. Fixture includes an unrelated occurrence of the intermediate
      replacement and a second occurrence of the original; assert final
      values and report rows.
- [x] **High for binary consumers: `serde-er7` fails a bincode round trip.**
      Done 2026-11-26: rule S14. Each of the three visitors has a `visit_seq`
      that shares how the value is built with the map form, and passes strict
      mode down. `round_trips_through_bincode` covers four samples, a
      truncation character, and an explicit null, read plainly and
      strictly, comparing ER7 bytes. `strict_reads_positional_sequences_too`
      and `short_sequences_are_invalid_length_errors` cover the edges. The
      roadmap entry in spec §9 is corrected. The sibling-resolution half of
      the audit's "downstream round trips" entry is still open. Original
      finding:
      Bincode 1.3.3 serializes (190 bytes) but `Message` deserialization
      fails with `invalid type: sequence, expected a Message object ...`.
      Add `visit_seq` to the `Message`, `Segment` and `Separators` visitors
      (`serde-er7/src/{message,segment,separators}.rs`), sharing
      construction with the map path; cover ordinary and `Strict<Message>`
      reads. Keep bincode test-only; reuse the multilingual fixture, compare
      rendered ER7 bytes, add optional-truncation and explicit-null cases;
      JSON wire shape and unknown-key behavior unchanged. Update the
      roadmap rationale in `serde-er7/spec/09-...` that JSON covers every
      shape.
- [x] **Before next release: sibling packages can resolve different parser
      behavior.** Done 2026-11-26. The versions are bumped to `er7` 0.4.0,
      `er7-redact` 0.6.0, and `serde-er7` 0.5.0, and both siblings require
      `er7 = "0.4"`. CI packages all three in one call, then runs
      `bin/check-packaged-consumer`: the normalized packages against the
      packaged `er7`, checking the header decision and a round trip.
      Family-policy §1.6 and both sibling release guides say to publish
      `er7` first. Original finding ("Before next release: sibling packages can resolve different parser
      behavior.** `er7-redact` and `serde-er7` declare `er7` as path plus
      version `"0"`; on the checkout six MSH-2 encoding characters give
      `BadHeader`, on registry `er7` 0.3.0 the header is accepted (the
      changelog lists the change as unreleased). Release core first and
      declare its first compatible version in each sibling manifest. Add a
      consumer fixture run against the normalized package and the minimum
      core version covering the header decision and a round trip, in
      `.github/workflows/ci.yml`/`publish.yml`. Keep the archive-build job
      and independent releases.
- [x] **Onboarding docs on site & CI check for site examples** (done 2026-12-07):
      added `/getting-started/` presenting all four `docs/` onboarding pages on
      `er7-rust.github.io`, and added `bin/check-site-examples` (wired into
      `.github/workflows/ci.yml` `packages` job and `Makefile`) to extract and
      run all site Rust examples against the packaged crates; verified with
      `pnpm check` (0 errors and 0 warnings), `pnpm build` (22 routes
      prerendered), and `bin/check-site-examples` (`site examples: ok (2
      programs, 15 snippets)` across 8 routes). (Original partial
      close-out from 2026-11-27: `src/lib/site.ts` `versions` map, tutorial
      crate-dependency note, `pnpm check`/`build`; re-checked 2026-12-07.)
      Original note: **Before next site deploy: site mixes three release states.** Done
      2026-11-27. `src/lib/site.ts` has a `versions` map (er7 0.4.0,
      er7-redact 0.6.0, serde-er7 0.5.0); the install, er7-redact and
      serde-er7 pages show them, and the redaction tutorial says `er7` must
      be a direct dependency. The built home page shows v0.4.0. The
      tutorial snippet compiles and runs in a consumer crate against the
      workspace crates (same code as the published ones); the local cargo
      min-publish-age guard blocked resolving 0.4.0 from crates.io until
      2026-11-29, so re-run it against crates.io then. `pnpm check` and
      `pnpm build` are clean. Still open: put the onboarding docs on the
      site, and a CI check that compiles site examples.
- [x] **Redaction tutorial and pseudonym wording.** Done 2026-11-26.
      A "What this covers" paragraph comes before the first sharing step
      in `docs/usage` §1 and in the site tutorial's step 1. The categorical
      claim is replaced in spec §7.2, `Redactor::with_key`, `pseudonym.rs`,
      the linkage example, the usage guide, and the site. `pnpm check` and
      `pnpm build` are clean. Original finding: State the scope of
      positional editing before the tutorial's first "share the message"
      step. In `er7-redact/spec/07-pseudonyms/` and `src/pseudonym.rs`,
      replace the categorical claim that differently keyed datasets cannot
      be joined with: deterministic output for a given key and decoded
      value; a changed key gives no assurance about linkage through other
      retained fields. Frozen algorithm unchanged.
- [x] **Feature-combination tests.** Done 2026-11-26:
      `the_swept_positions_depend_only_on_original_named_values` (D23) varies
      the earlier rules' replacements over 64 generated combinations and
      requires the same swept rows. `map_and_positional_codecs_compose_in_one_round_trip`
      (S10 with S14) chains JSON and bincode over every sample. Both are
      recorded in the rule tables (er7-redact §11.1, serde-er7 §7). Original
      finding: Beyond the four regressions above, add
      a property that the sweep's learned set depends only on the original
      named leaves and the policy, and make the map and positional codecs
      part of one `serde-er7` round-trip test. Record the obligations in the
      rule indexes.
- [x] **Measure allocation on user paths.** Done 2026-11-26; numbers in
      BENCHMARKS.md ("Peak memory and time on large inputs"). Measuring
      found a quadratic known-value sweep. With the default policy, a
      message with 100,000 repetitions took about 9 minutes, which made
      it a DoS vector. It is fixed with a first-word index: 0.17 s now.
      `the_known_value_index_matches_what_a_full_scan_would` checks the
      index against a full scan. The uncovered list is only computed for
      `--uncovered`. Serde serialization borrows through the private
      `src/borrow.rs`, with no new public types and byte-identical output.
      All-or-nothing batch output is unchanged. Original finding: The CLI computes and retains an
      uncovered-path list for every message even when only writing ER7;
      Serde serialization deep-clones segments and fields and clones
      descendants again. Benchmarks predate the November transactional copy
      and omit Serde. Record peak memory and time for a synthetic batch and
      a large repeated-field message, compare normal CLI output with
      `--uncovered`, compute gap lists only in the mode that consumes them,
      and measure private borrowing serializers before adding public
      wrapper types. Acceptance: all-or-nothing batch output and the public
      wire shape unchanged. Update `BENCHMARKS.md`.

#### Release audit (gpt-6-2-astra-high, 2026-11-26, commit 9bb5794)

From `docs/audits/gpt-6-2-astra-high.md` (now removed). That file was a
summary only; the full report it linked to was not in the tree, so the
original reproduction inputs are lost. Each finding below was re-checked
on 2026-11-26 against the debug `er7-redact` CLI with synthetic input
(`H` = `MSH|^~\&|A`), and is marked reproduced or not. The audit
recommends holding the next `er7-redact` release on the first three.
Write each regression test first.

- [x] **Release blocker: an explicit null cannot be written when `"` is a
      delimiter.** Done 2026-11-26: `er7` spec §5.3 says such a message
      cannot carry a null. `er7-redact` checks before each of its four
      null-writing sites and returns `Error::NullUnrepresentable` (D25).
      `a_null_fails_closed_when_quote_is_a_delimiter` covers field,
      repetition, component, and subcomponent, and the CLI exits 1.
      Original finding: *Reproduced.* `MSH"^~\&"A` + `ZXX"X"Y` with
      `-r 'ZXX-1 null'` writes `ZXX""""Y`: the null's two quotes are field
      separators, so on reparse `Y` moves from field 2 to field 4.
      Writing `NULL` into `raw` (`er7-redact/src/redact.rs` `leaf`, and
      every `raw = NULL` caller) assumes `"` is not structural. In `er7`,
      decide and specify (§5.3, §3.3) what null means under such a delimiter
      set; in `er7-redact`, fail the message transactionally with a typed
      error when null cannot be represented rather than emit a shifted
      message. Tests: render, reparse, assert field positions, decoded text,
      and null status. This finding and the next share one fix site and
      should land together.
- [x] **Release blocker: masking text can produce an explicit null.**
      Done 2026-11-26 with the entry above.
      *Reproduced* (already tracked above as "text can acquire explicit-null
      semantics"; this audit confirms it): `H` + `ZXX|AB` with
      `-r 'ZXX-1 mask "'` writes `ZXX|""`. Close both entries together.
- [x] **Release blocker: `--report` and `--uncovered` copy segment labels
      verbatim.** Done 2026-11-26: rule D26 (spec §10.3). The CLI writes a
      non-standard ID as `<segment-label-N>`; see
      `segment_labels_are_standard_ids_or_placeholders` and
      `cli_report_and_uncovered_never_copy_a_nonstandard_segment_id`. The
      wording in the usage guide, `index.md`, SECURITY.md, and spec §8.2 now
      says that `Change::path` keeps the ID as sent. Follow-up below.
      Original finding: *Reproduced.* `H` + `ZSMITHJOHN|x` prints
      `ZSMITHJOHN[1]-1[1].1.1` under both flags. A segment ID is arbitrary
      sender text (R6 keeps unknown segments as data), so a crafted or
      malformed message can carry patient detail into output that
      `er7-redact/docs/usage/index.md:185` and `SECURITY.md:171` call safe
      to paste into a ticket. Define a support-safe label format (for
      example, pass through only `[A-Z][A-Z0-9]{2}` and replace anything
      else with a placeholder plus its ordinal), test with synthetic marker
      text in the label, and correct both documents' wording.
- [x] **Follow-up to D26: error messages still print the segment ID as
      sent.** Done 2026-11-26: the new public `shareable_path` is used by
      both error variants and by the CLI;
      `errors_never_copy_a_nonstandard_segment_id` covers it. Original
      finding: `Error::NoOutput` and `Error::NullUnrepresentable` build
      their `path` from the raw ID, and the CLI prints it on stderr, which
      also ends up in tickets and CI logs. Apply the same placeholder rule
      when building those paths, or in the CLI's error formatter, and add a
      test with a synthetic marker in the segment ID.
- [x] **Release blocker: known-value sweep interactions.** Verified
      2026-11-28. D23 regressions check exact wire output and ordered report
      rows for all three findings. `known_values_are_learned_from_the_original_message`
      covers intermediate replacements. `the_sweep_leaves_the_rejecting_postures_output_alone`
      covers a default replacement that equals a known value, including a
      leaf that already held the replacement. `the_sweep_checks_overlapping_occurrences_at_word_boundaries`
      covers an eligible overlapping match, alphanumeric neighbours that
      rule it out, and first-collected precedence with two matching values.
- [x] **Before promising safe retries: redaction is not idempotent.**
      Done 2026-11-26 with the second option: the sweep skips a value its
      own action leaves unchanged (spec §2.10, §3.6).
      `a_second_pass_changes_nothing_with_the_sweep_on` replays six
      built-in actions on their own output. §3.6 states the remaining
      limit, two rules on one position. Original finding:
      *Reproduced.* `-r 'ZXX-1 first 4'` on `ZXX|ABCDEFGH|ABCD WXYZ` gives
      `ZXX|ABCD|ABCD WXYZ`; running the same policy on that output gives
      `ZXX|ABCD|ABCD`. The second pass learns `ABCD` as a known value and
      its sweep truncates the neighbouring field. Either document that a
      policy must be applied to original input only (spec §2.10, CLI usage,
      the redaction tutorial), or make the sweep skip a value its own
      action leaves unchanged. Test replay from both original and
      previously redacted input.
- [x] **Before dependent releases: downstream round trips.** Done
      2026-11-26: bincode with S14, and the packaged consumer with
      family-policy §1.6. Bincode
      `Message` reads and siblings resolving a registry `er7` with
      different MSH-2 behaviour. Both are already tracked above. The audit's
      completion criterion adds that both are tested against the
      *normalized packages* (`cargo package` output) and the *minimum
      declared* `er7` version, not the workspace path dependency.

### Security audit (antigravity, 2026-11-30, commit 2df5194)

Findings were re-checked against the tree on 2026-12-03. Both critical
findings and the high ones are fixed and shipped in `er7` 0.5.0,
`serde-er7` 0.6.0, and `er7-redact` 0.7.0 (see `CHANGELOG.md`). What is
still open, or was decided against:

Checked again 2026-12-04, then the report was removed from `doc/audits/`.
Run through the public API or the CLIs with synthetic data, these no longer
reproduce: C-2, H-1 to H-4, H-6, H-7, H-9, M-1 to M-3, M-5, M-7, M-9, M-11,
and the listed policy-file cases of L-4. M-10's missing rules are in
`patient_identifiers` (77 rules), and what it leaves out is in spec §5. The
CI, workflow, Dependabot, skill, and script changes (H-10, H-11, M-14,
M-15, M-17) were confirmed by reading the files, not by running them in CI,
and C-1, M-4, M-8, M-12, and M-13 by the source, the documentation, and the
passing tests. M-6's `value` is fixed; `is_null` takes no delimiters and its
documentation says so. `bincode`, listed as
open in the report, is gone. Not every low-severity documentation item was
re-read, and coverage figures were not re-measured.

- The report marks L-5 partly fixed. Its non-atomic `-o` write is fixed in
  `er7-redact` only; the `er7` CLI is item 4 of the Codex audit above.

- [x] **Low: `SECURITY.md` misdescribes what `Error::MissingHeader`
      carries.** It says the leading ASCII-alphanumeric run of the first
      line. The code takes the Unicode alphanumeric run, cut to 8 characters
      (spec §4). Up to 8 characters of sender text, such as the start of a
      surname, still reach the `er7` CLI's error; `er7-redact` prints none.
      Say both in `SECURITY.md`. Done 2026-12-04.

**Advice on what stays open.** Fix the Codex items first. Then decide H-5,
together with Codex item 3, since both are about `Policy::append` weakening
a policy; the safer rule is that appending never moves from `Refuse` to
`Pass` unless the appended policy says so explicitly. Measure the H-4
residual in the benchmarks before changing it. Leave the H-7 default
unlimited until a breaking release, and say in the docs to set it for
untrusted streams.

- [x] **Re-run the benchmarks on a quiet machine and update
      `BENCHMARKS.md`** (M-16). Done 2026-12-25. Overflow checks cost nothing
      measurable; the known-value search is what made redaction slower.
- [x] **`Policy::append` still overwrites `unrecognised`** (H-5). The
      maintainer decided on 2026-12-24 to keep it (`er7-redact` spec §16.15).
- [x] **Reduce comparisons for values sharing a first word** (H-4).
      Measured before and after on 2026-12-15. At 4,096 values and notes
      the Criterion estimate fell from 54.6 ms to 2.46 ms. The regression
      `shared_first_words_do_not_crowd_one_bucket` checks distribution,
      UTF-8 offsets, boundaries, and collection order. See
      [the benchmark and remaining limits](BENCHMARKS.md#many-collected-values-sharing-one-word-2026-12-15).
- [x] **Streaming limit is opt-in (docs guidance added 2026-12-07)** (H-7):
      `MessageReader::with_max_message_bytes`; the default stays unlimited
      until a breaking release, and `er7/docs/usage/index.md`,
      `docs/hl7-v2-for-rust-developers/index.md`, `/getting-started/`, and
      `/api/` now advise calling it on untrusted streams.
- Declined: `CODEOWNERS` keeps an email address (M-18, deliberate); a
  signed-tag match in `publish.yml` (M-14; the signed commit is checked
  against GitHub and `allowed_signers`).
- Deferred: extra trait impls on the `serde-er7` wrappers (L-1, spec §9).

### Remaining declared gaps

- [x] **Generate standards-based SBOMs without conflating build surfaces.**
      Completed 2026-11-19 with spec §15,
      `bin/generate-sboms`, and
      `bin/check-sboms`. Pinned `cargo-cyclonedx 0.5.10` emits CycloneDX
      1.7 JSON for each normalized package plus the separate fuzz
      workspace. Generation uses the explicit
      `x86_64-unknown-linux-gnu` target because testing `--target all`
      exposed target-disabled packages as required components. The checker
      compares every component list with `cargo metadata --locked
      --filter-platform`, excluding dev edges while retaining build edges.
      Local evidence: four documents passed; component counts were 0
      (`er7`), 1 (`er7-redact`), 3 (`serde-er7`), and 8 (`er7-fuzz`). CI
      retains them as `cyclonedx-sboms`; release guides
      identify the matching crate file. The spec and `SECURITY.md`
      explicitly decline to call this provenance, an attestation, or a
      vulnerability scan. Hosted run
      [44535412441](https://github.com/er7-rust/er7-rust/actions/runs/44535412441)
      and its
      [package job](https://github.com/er7-rust/er7-rust/actions/runs/44535412441/job/135599381897)
      proved package creation, generation, semantic checking, and upload
      together. Downloaded artifact `14536940589` independently passed
      `bin/check-sboms`; GitHub recorded digest
      `sha256:2b9e007ce657b22a45d24705aaafd8366cd29d59f342b482bd4c692e2954f3d0`.
- [ ] **Add a second security responder.** This needs a real person who has
      agreed to the role and a private reporting route they control; it
      cannot be closed by adding an unowned alias or naming somebody without
      consent. Update `SECURITY.md`, `MAINTAINERS.md`, and the conduct
      escalation path together when that person exists.
- [x] **Activate and verify Trusted Publishing.** Re-evaluate
      the forge/destination support matrix, then decide explicitly whether
      releases may move from the local, maintainer-scoped workflow into a
      manually dispatched OIDC-authenticated CI job. Matrix re-evaluation
      completed 2026-11-19: crates.io supports GitHub Actions and
      GitLab.com (public beta), but not Codeberg/Forgejo; only GitHub needs
      publishing authority because GitLab and Codeberg are source mirrors,
      not registry destinations. `spec/trusted-publishing/index.md` §7.2
      corrects the earlier premise. The protected, manually dispatched
      GitHub workflow was selected and implemented 2026-11-19, the
      governance rule now permits it, and GitHub environment `release`
      requires maintainer review and a protected branch. Crates.io
      configuration IDs 35314–35316 now trust that exact identity. The
      non-publishing verification runs for
      [`er7`](https://github.com/er7-rust/er7-rust/actions/runs/44564934519),
      [`er7-redact`](https://github.com/er7-rust/er7-rust/actions/runs/44564934596),
      and
      [`serde-er7`](https://github.com/er7-rust/er7-rust/actions/runs/44564934930)
      each passed the protected gate, checks, package build, OIDC exchange,
      token assertion, and revocation without publishing. The crates.io
      owner settings were completed 2026-11-20. Public API records then
      independently reported `trustpub_only: true` for all three crates,
      so API-token publishing is rejected. `cargo logout` removed the
      legacy local token, and the credential inventory and release guides
      now describe only the protected manual OIDC path. §7.1 records why
      this was a governance change rather than merely a credential
      substitution.

### Released 2026-12-03

- [x] **`er7` 0.5.0, `serde-er7` 0.6.0, `er7-redact` 0.7.0** published from
      `86df323` (runs
      [47117550351](https://github.com/er7-rust/er7-rust/actions/runs/47117550351),
      [47119914348](https://github.com/er7-rust/er7-rust/actions/runs/47119914348),
      [47120411732](https://github.com/er7-rust/er7-rust/actions/runs/47120411732)),
      tagged, and visible in the crates.io index. The `release` environment
      approvals were submitted by an agent on the maintainer's instruction.
      The site was deployed with `make publish` afterwards.

### Earlier handoff, 2026-11-20

No implementation or documentation edit is left in flight. Every locally
actionable workspace backlog item is complete, including 100% executable
published-source line coverage and the enforced Trusted Publishing
transition. The local close-out baseline is: all workspace tests, strict
clippy, formatting, strict rustdoc for all three libraries, Rust 1.98 and
1.99.1 workspace/fuzz-manifest checks, trademark rules, Svelte autofixer,
site type-check/build, and `bin/test-coverage` at 4,078/4,078 lines.

The resume point is the one unchecked item above: appoint a second security
responder. It is intentionally waiting on a real person's informed consent
and private reporting route. Do not close it with an invented identity or
unowned alias; when a person accepts, update `SECURITY.md`, `MAINTAINERS.md`,
and the conduct escalation path together, then repeat the close-out gates.

### In flight — land it first

- [x] **Commit the trademark-compliance sweep** — landed 2026-08-26
      (® on first prose use, disclaimer in pages, doc-comments, manifests,
      CLI usage; anchor fixes; site copy; 104 modified files, plus the
      `#![forbid(unsafe_code)]` posture and its family-policy section
      that travelled with it). `bin/check-trademarks` and the four checks
      all ran green immediately before the commit; the `# Trademarks`
      rustdoc sections were moved to sit right after each crate's opening
      summary, and the root `index.md` carries the notice near the top.

### Security and supply chain

- [x] **Stand up CI at the repository root** — done 2026-08-26:
      `.github/workflows/ci.yml` runs the four checks from
      `spec/01-family-policy/index.md` §1.2, an MSRV 1.95 build, and
      `bin/check-trademarks`; MAINTAINERS.md "What is not here yet" and
      AI_STATEMENT.md §7/§12 updated in the same change. YAML validated
      locally. Fuzz smoke was deliberately left out (next item, since
      done). **The first hosted run went green 2026-08-26** (run
      32987307797, head `77ad805`, all four jobs — the four checks, MSRV,
      fuzz smoke, trademarks — after GitHub Actions' outage that day
      delayed the push event by half an hour); the "not yet proven"
      wording in MAINTAINERS.md, SECURITY.md, GOVERNANCE.md,
      AI_STATEMENT.md, and plan.md was retired in the same change that
      records this.
- [x] **Add a fuzz smoke run to CI** — done 2026-08-26: a `fuzz` job in
      `.github/workflows/ci.yml` (nightly toolchain with the `rustfmt,
      clippy` components named explicitly — the `snomed-rust` job broke
      without them — then fmt, clippy, `cargo fuzz build`, and a 20-second
      seed run of each of the three targets). Verified locally first:
      fmt required reformatting `query_paths.rs` (done in the same
      change), clippy was clean, and all three targets built and ran a
      5-second smoke on nightly-aarch64-apple-darwin without findings.
- [x] **Turn on the repository-side security settings** — done 2026-08-26
      (not previously listed here, surfaced by SECURITY.md itself: it
      offered GitHub private vulnerability reporting while the setting
      was off). Enabled and verified by GET: private vulnerability
      reporting, dependency alerts, automated security fixes, and secret
      scanning; `.github/dependabot.yml` added with
      `open-pull-requests-limit: 0` on the cargo entries so dependabot
      opens security PRs only (the `fhir-rust` posture — its first hour
      with default limits opened 47 version-bump PRs). SECURITY.md
      records the correction in the same change.
- [x] **Tag releases and sign commits/tags going forward; record the
      posture change in MAINTAINERS.md** — tagging was already the
      practice (`er7-v0.1.3`/`serde-er7-v0.1.3`/`er7-redact-v0.2.1`,
      `er7-v0.1.4`/`serde-er7-v0.1.4`/`er7-redact-v0.2.2`, both release
      rounds tagged at the time). Signing itself landed 2026-08-27: SSH
      signing (`gpg.format ssh`), `commit.gpgsign`/`tag.gpgsign` both
      true, set with the maintainer's own existing key rather than a key
      generated on his behalf — asked first, since a signing identity is
      not this agent's to choose. Verified end to end on a scratch branch
      and tag before touching real history: `git log --show-signature`
      and `git tag -v` both report "Good \"git\" signature" against an
      `allowed_signers` file, then the branch and tag were deleted.
      **One piece stays open, and is named rather than implied closed**:
      GitHub's own "Verified" badge needs this key registered there
      specifically as a *signing* key, separate from its existing
      authentication registration, and that registration needs an
      interactive `admin:ssh_signing_key` OAuth grant this agent's `gh`
      session does not have and cannot request on the maintainer's
      behalf. `MAINTAINERS.md` names the exact command
      (`gh auth refresh -h github.com -s admin:ssh_signing_key` then
      `gh ssh-key add`) or the manual alternative
      (github.com/settings/ssh/new, key type "Signing Key"). Commits
      before that step sign and verify locally but show as unverified on
      GitHub; commits after it will not. MAINTAINERS.md, SECURITY.md,
      `plan.md`, and `spec/professionalization/index.md` rule 3's status
      row all corrected in the same change, narrowing "no signed commits"
      to the true, narrower gap rather than leaving the broader claim
      standing next to a contradicting local git config.

      **Superseded the same day.** The maintainer generated a dedicated,
      passphrase-protected code-signing key
      (`SHA256:Ah1MPQNTLGuOy0JwLcU7LbnhSa7cRVqMaDggXwllRXc`) rather than
      continuing to sign with the push-authentication key above, and asked
      for it to be wired in. `user.signingkey` and `allowed_signers` now
      point at it instead. The first signing attempt with it failed
      exactly as expected — `error: Enter passphrase for ...`, because the
      key is not loaded into an `ssh-agent` — which is recorded rather
      than papered over: nothing here holds that passphrase, and signing
      does not work again until the maintainer runs `ssh-add` himself.
      The maintainer unlocked the key himself (`ssh-add
      --apple-use-keychain`, in his own terminal — the passphrase never
      reached this agent) and registered its public half with GitHub as a
      signing key at <https://github.com/settings/ssh/new>, both outside
      this agent's reach by design. **GitHub's "Verified" badge is live
      the same day**: `gh api repos/er7-rust/er7-rust/commits/258f778
      --jq '.commit.verification'` returns `"verified": true, "reason":
      "valid"`; the one earlier commit signed under the *previous* key
      (`c8dc138`) correctly still reads `"unknown_key"`, since that key
      was never registered and never claimed to be. MAINTAINERS.md's
      publishing-identities table gained its own row for the new key,
      separate from the push-authentication one, and its "What is not
      here yet" list dropped the badge bullet entirely rather than
      reword it, since the gap it named no longer exists. SECURITY.md,
      `plan.md`, and `spec/professionalization/index.md` rule 3's status
      row corrected to match in the same change.

      One process note worth recording plainly: the first attempt at
      this used `git commit --allow-empty` on a scratch branch to test
      the newly-unlocked key, not realising the real staged edits to
      MAINTAINERS.md and tasks.md were still staged and would ride along
      into that "test" commit — `--allow-empty` permits a commit with no
      diff, it does not make one empty. Deleting the scratch branch
      afterward orphaned that commit along with the real edits. Recovered
      cleanly because the commit object was still reachable by SHA
      (`git cat-file -t <sha>` confirmed it, `git checkout <sha> --
      MAINTAINERS.md tasks.md` restored the exact content) before it was
      re-committed for real — nothing was lost, but the near-miss is
      worth naming so the next scratch-branch test in this repository
      commits to a path outside the working tree, or stashes first.
- [x] **Add dependency auditing (`cargo deny`: advisories, licenses, bans,
      sources) on push plus a weekly cron** — done 2026-08-27: `deny.toml`
      at the root (found by cargo-deny from either workspace, since it
      walks up), allow-listing exactly the licenses this dependency tree
      carries — the workspace's own five, plus Unicode-3.0
      (`unicode-ident`, reached through criterion's `serde_derive`) and
      NCSA (`libfuzzer-sys`, in `er7/fuzz`'s separate workspace) — with
      `sources.unknown-registry`/`unknown-git` set to `deny` rather than
      the generated template's `warn`. `ci.yml` gained a `deny` job (two
      `EmbarkStudios/cargo-deny-action@v2` steps, one per manifest) on the
      existing push/PR trigger; a new `.github/workflows/audit.yml` reruns
      the same check on a Monday cron plus `workflow_dispatch`, matching
      `dependabot.yml`'s day. Along the way, fixed a real finding: the
      fuzz workspace's `er7 = { path = ".." }` had no version bound, so
      `bans.wildcards = "deny"` (raised from the template's `allow`) failed
      it — every other workspace member already pins `version = "0"`
      alongside its path dependency, and `er7/fuzz/Cargo.toml` now does
      too. `er7/fuzz/Cargo.toml` also gained the same `description` and
      five-license `license` field every other crate in the family
      carries, which `licenses.private.ignore = false` now verifies
      instead of skipping. All four categories pass, in both workspaces,
      confirmed by running `cargo deny check` directly (not just planned
      through CI) before committing. `plan.md` workstream 3 and
      `SECURITY.md`'s checkable-properties table updated in the same
      change; "no `cargo deny`/`cargo audit`" dropped from the still-open
      list, SBOM stays open.
- [x] **Add `.github/ISSUE_TEMPLATE/` and a stated issue-response
      expectation** — done 2026-08-27: `bug_report.md` and
      `wrong_claim.md`, plus `config.yml` routing security reports to
      GitHub's private advisory form (verified enabled by
      `gh api repos/er7-rust/er7-rust/private-vulnerability-reporting`
      before linking it) and everything else to
      [`MAINTAINERS.md`](MAINTAINERS.md). Adapted from the sibling
      `hl7-rust` repository's three-file set rather than invented
      independently, per rule 8's "sync from the repository that owns the
      canonical copy" — trimmed for this repo's shape (three crates, no
      transports, so the environment question drops the
      transport-specific parenthetical `hl7-rust` carries). The response
      expectation itself is new prose, not copied: a "What to expect from
      an issue or pull request" section in `MAINTAINERS.md`, stating the
      same one-week target `hl7-rust`'s `config.yml` already implied but
      had not written down as prose anywhere in that repository either —
      worth carrying back there.

### Governance

- [x] **Put the code of conduct at the root** — done 2026-08-26:
      `git mv er7/CODE_OF_CONDUCT.md CODE_OF_CONDUCT.md`, the three links
      in GOVERNANCE.md, CONTRIBUTING.md, and MAINTAINERS.md repointed
      (verified by `grep -rn er7/CODE_OF_CONDUCT`: zero hits outside the
      site copy, which keeps its own), and the claim-accuracy clause
      adapted from the `fhir-rust` version ("One Addition Specific to
      This Project").
- [x] **Upgrade the root CODE_OF_CONDUCT.md from Contributor Covenant 2.0
      to 2.1** — done 2026-08-27, resolving the decision this item
      previously deferred: `spec/professionalization/index.md` rule 7
      names 2.1 as the family's own requirement, not an externally imposed
      one, and nothing in this repository's history recorded 2.0 as a
      deliberate choice — it was a plain gap, not a declined decision. The
      official 2.1 text was fetched and diffed against 2.0 rather than
      paraphrased from memory: the only substantive change is "caste,
      color," added to the Pledge's list of protected characteristics;
      everything else, including this project's own claim-accuracy clause
      and the maintainer-email reporting path, is unchanged. The
      Attribution section's version number and URL updated to match.
      `spec/professionalization/index.md` rule 7's status row and
      `spec/special-files-for-public-repos/index.md`'s note both updated
      in the same change.

### Compliance — licensing and trademarks

- [x] **Add `LICENSES/` with the full text of all five licenses** — done
      2026-08-26: the five texts copied from `fhir-rust/LICENSES/` (REUSE
      convention, one file per SPDX identifier), and `LICENSE.md`'s table
      now links each local text ahead of the URL, with a note on why a URL
      alone was not sufficient (MIT, Apache-2.0, and BSD-3-Clause require
      the text to travel with the software).
- [x] **Fix the `CITATION.cff` license fields and add the missing file** —
      done 2026-08-26: `license` is now the five-identifier CFF list (the
      `fhir-rust`/`snomed-rust` convention) in the root file *and* in
      `er7/` and `er7-redact/`, all of which said "See license file";
      `version`/`date-released` added everywhere (the root names all three
      crate versions, since the workspace has no single number);
      `serde-er7/CITATION.cff` created, crate-scoped. The two pre-existing
      per-crate files were also invalid YAML (unquoted `title:` scalars
      containing ": ") — fixed; all four now parse (`python3 -c
      "yaml.safe_load"` on each).

### Privacy and patient data

- [x] **Add root `PHI.md`** — done 2026-08-26: privacy-officer Q&A built
      from the spec's own claims (§1.3's whole-data-set framing, D14's
      "starting point, not a compliance certification", §7's FNV-1a
      pseudonym caveats), with the 18-identifier Safe Harbor table drawn
      row by row from `er7-redact/spec/05-built-in-policies/index.md`
      §5.1/§5.4 — categories 12–18 honestly marked untouched, dates
      marked materially incomplete, free text named as the structural
      gap per §14.2, and the §164.514(c) derived-code problem with
      pseudonyms stated.

### Outreach

- [x] **Add `.github/FUNDING.yml`** — done 2026-08-26: the three
      URL-addressable routes from CONTRIBUTING.md's "Money" section
      (PayPal, Venmo, linktr.ee) as `custom:` entries, and only those —
      no GitHub Sponsors, because CONTRIBUTING.md does not list one. Bank
      transfer is arranged by email and has no URL, which the file's
      comment records. YAML validated with `yaml.safe_load`.
- [x] **Add the governance surface to the site** — done 2026-08-26: five
      new routes in `er7-rust.github.io/src/routes/` (`/security/`,
      `/governance/`, `/maintainers/`, `/rfc/`, `/ai-statement/`), each a
      summary of its root document that names the root file as canonical
      and links it, in the same hero/section/prose shape as the existing
      routes; all five linked from the shared footer. `pnpm check` green
      (308 files, 0 errors, 0 warnings); `bin/check-trademarks` green.
      The pages go live on the next `make publish` of the site.
- [x] **Write `help/outreach/index.md` at the workspace level** — done
      2026-08-27, now that CI and the conduct file (both closed
      2026-08-26) had unblocked it: `help/index.md` and
      `help/outreach/index.md`, matching the per-crate `help/` pattern
      and the sibling `hl7-rust` repository's shape. Kept narrower than
      `hl7-rust`'s version on purpose — this repository already has
      `spec/promote/index.md` (the full channel research, written earlier
      in this project's history), so the new file holds only the
      prerequisite gate rule 9 actually asks for, and links out for
      everything else rather than duplicating it. Nine prerequisites
      checked against the tree that day (docs.rs 200 for all three crates
      — caught and fixed a `curl` check that used the crate name instead
      of the module name, which under-reported two of the three as 404;
      `bin/check-trademarks`; the issue templates and `cargo deny` work
      landed the same day). Verdict: every prerequisite met or not
      applicable, including the trademark row, closed here without ever
      needing the written-clearance step `hl7-rust` is still waiting on,
      since no name in this workspace uses a word mark. `AGENTS.md` gained
      a pointer to `help/`; `plan.md` workstream 5 and
      `spec/professionalization/index.md` rule 9's status row updated in
      the same change. No promotion has started — the gate opening is not
      a decision to walk through it.

### Audit and harmonization

- [x] **Re-sync `spec/special-files-for-public-repos/index.md`** — done
      2026-08-26: the four missing entries added (CODE_OF_CONDUCT.md,
      PHI.md, LICENSES/, FUNDING.yml), the two typos fixed
      ("optimizaiton" → "optimization", "Prker" → "Parker", plus a third
      the task did not name: "summries" → "summaries"), and a status
      section added, adapted to this repository (all files exist as of
      2026-08-26; the Covenant 2.0-vs-2.1 mismatch stated honestly). One
      local addition kept: TRADEMARKS.md, which the canonical list omits
      but this repository carries.
- [x] **Per-crate document parity** — resolved 2026-08-26 by recording
      the decision the item offered: the root-level CONTRIBUTING.md,
      CODE_OF_CONDUCT.md, and SECURITY.md cover all three crates, and
      each crate's README now says so in a short "Contributing, conduct,
      and security" section (absolute GitHub links, so the section
      survives on crates.io). No copies were made — one copy cannot
      drift, which is the same reasoning `er7/CONTRIBUTING.md` already
      states; that file stays as the one existing pointer.

### Audit: stale claims found by re-checking, not by assumption

Three items closed 2026-08-27 by re-verifying earlier status rows against
the live tree, per rule 2 of the professionalization spec ("every
countable claim is re-verified when cited") rather than trusting a prior
pass:

- [x] **Correct `spec/professionalization/index.md` rules 2, 4, and 8** —
      all three had been sitting at "Partly met" citing gaps that were
      already closed elsewhere in this file. Rule 2 said the special-files
      list was missing four entries from the canonical `fhir-rust` copy;
      diffed line by line and found exactly one, a missing "2.1" on the
      CODE_OF_CONDUCT.md entry — fixed in both files. Rule 4 said CI "has
      not yet had a hosted run"; `gh run list` shows 13 runs, 12 green.
      Rule 8 pointed at rules 2 and "per-crate document parity" as open,
      both of which this file already shows closed. All three now read
      **Met**.
- [x] **Correct "exactly one green run" everywhere it was still claimed**
      — MAINTAINERS.md, SECURITY.md, `plan.md`, and AI_STATEMENT.md all
      said CI had a track record of one run, dated 2026-08-26. By
      2026-08-27 that was 13 runs, 12 green, with the one failure
      (`61eb30d`) already root-caused and fixed the same day it happened
      (`574daaf`) — a real track record, not a stronger version of the
      same claim. The bullet was removed outright from MAINTAINERS.md's
      and SECURITY.md's "what is not here" lists (the gap it named no
      longer exists) and replaced with a positive, evidence-cited row in
      SECURITY.md's checkable-properties table. AI_STATEMENT.md's own
      §13 names exactly this trigger — "a claim in this document stops
      being true" — for an off-cycle revision, so §7 and §12 were
      corrected and the document bumped 1.2.0 → 1.3.0 with an Annex A
      entry, rather than edited silently.
- [x] **Investigate the low-severity Dependabot alert flagged, but not
      chased down, at the end of the previous session** — `cookie` in
      `er7-rust.github.io`'s npm tree. Root cause, from Dependabot's own
      job log rather than guessed: `cookie` is a transitive dependency of
      `@sveltejs/kit`, which still declares `cookie: '^0.6.0'` even in its
      latest published release (`2.70.3`, checked via `npm view
      @sveltejs/kit@latest dependencies`) — upstream has not shipped a fix
      yet, which is exactly why Dependabot's own three automatic-fix
      attempts all failed with `security_update_not_possible` rather than
      opening a PR. **Not fixed here.** Forcing `cookie` to `0.7.0+` via a
      `pnpm.overrides` entry would run SvelteKit's server-side cookie
      handling against a dependency version it was not tested with, to
      close a hole that is very likely unreachable anyway: this site is
      prerendered by `adapter-static` with no server at runtime
      (`vite.config.ts` says so explicitly), so the vulnerable code path
      — cookie name/path/domain validation in server-side request
      handling — never executes in production. That trade is not this
      agent's to make unilaterally; the alert is left open, and whether to
      dismiss it (with this reasoning) or wait for an upstream fix is the
      maintainer's call.

### Requested directly, outside `plan.md`'s workstreams

- [x] **Free CI disk headroom: clean each crate's `target/` after
      processing, and strip preinstalled runner bloat** — done 2026-08-28.
      Two changes to `.github/workflows/ci.yml`:
      1. **The `checks` job split into two phases with a `cargo clean`
         between them.** `er7-bench`'s only dev-dependency is criterion,
         which alone pulls in roughly 50 transitive crates that the three
         published crates' own test/clippy/doc steps never touch. Measured
         with a clean `target/` before each, not estimated: phase 1 alone
         (the three published crates, all four checks) peaks at 226 MiB;
         phase 2 alone (`er7-bench`, criterion and all) peaks at 215 MiB;
         the old single-phase shape, run fresh with nothing scoped or
         cleaned, peaked at 391 MiB — splitting roughly halves the job's
         peak footprint rather than summing the two. A package-scoped
         `cargo clean -p er7-bench` was tried first and rejected: measured
         at only ~330 MiB freed of the ~1.8 GiB a long-lived local
         `target/` had accumulated over this session's own work, because a
         package-scoped clean does not walk into its exclusive dependency
         tree — it leaves criterion's own compiled output sitting there.
      2. **A "free preinstalled runner bloat" step**, first in the
         `checks`, `msrv`, and `fuzz` jobs (not `trademarks` or `deny`,
         neither of which compiles anything): removes the .NET SDK,
         Android SDK, GHC, CodeQL, PowerShell, and cached Node modules the
         standard `ubuntu-latest` image ships preinstalled and this
         workflow never touches, plus pruning cached Docker images. Every
         removal is `|| true`-guarded so a path that has moved in a future
         runner-image update fails silently rather than breaking the job
         — a real maintenance risk of hardcoding paths from an external
         image, named rather than hidden. `df -h /` before and after, in
         every job that runs it, so the effect is verifiable in the run
         log rather than assumed to have worked — and on this change's own
         first hosted run (`33149419145`, `ba0e1e2`, all five jobs green),
         it was: **87G available before, 109G after, in all three jobs**
         that run it — roughly 21 GiB of headroom this workflow was never
         using, freed before a single line of this workspace's own code
         gets checked out. That number is larger than the few hundred
         megabytes the `target/`-splitting change above recovers; the
         runner-bloat step is the one doing most of the actual work here,
         and this file says so rather than letting the more interesting
         engineering (the phase split) read as the bigger win.

      Deliberately **not** a third-party disk-cleanup action
      (`jlumbroso/free-disk-space` and similar exist and are well known):
      the job is a dozen lines of `rm -rf` against well-documented paths,
      and this workspace's own stated position on dependencies — an audit
      surface, not a convenience — applies to CI tooling as much as to
      published crates. Written inline, so the whole thing is readable in
      `ci.yml` without trusting an external action's own supply chain.

      Verified locally before trusting it on a hosted runner: both phases
      of the `checks` split ran for real (`cargo test`/`clippy`/`rustdoc`
      per phase, matching what the workflow now runs, not a paraphrase of
      it), and every `run:` block in the file was checked with `bash -n`
      via a small script that parses the workflow YAML and syntax-checks
      each step — a `rm -rf` typo would previously not have been caught
      until it reached a hosted runner.

- [x] **Implement `spec/free-open-source-funding/index.md`** — done
      2026-08-28. Two of its five items were genuinely achievable; the
      other three were checked, not assumed, and one turned out to
      already be true.
      - **GitHub Sponsors was already set up** — confirmed via GitHub's
        GraphQL API (`hasSponsorsListing: true` for `joelparkerhenderson`)
        before doing anything, rather than trusting that a
        `github.com/sponsors/<user>` URL resolving to 200 meant a real
        listing existed (it can return 200 either way). Surfaced it:
        `.github/FUNDING.yml` gained `github: joelparkerhenderson`, and
        `CONTRIBUTING.md`'s "Money" table gained the row.
      - **Open Collective is genuinely not achievable here, and is not
        pretended to be.** Checked against Open Collective's own GraphQL
        API: an account exists at `joelparkerhenderson`, but as an
        `INDIVIDUAL` — a personal contributor profile, not a fundable
        project collective — and no collective exists at `er7-rust` at
        all. Creating a real one needs the maintainer's own sign-in and a
        fiscal-host choice, which is not a decision this agent makes on
        his behalf. The sibling `fhir-rust` repository hit the identical
        wall on the identical spec item and left a clear, honest write-up
        of exactly this reasoning — read first, and the finding here
        matches it rather than rediscovering it independently. Recorded
        as a stated absence, not a silent one, in `CONTRIBUTING.md`,
        `.github/FUNDING.yml`'s own comments, and `NEWS.md`.
      - **`.github/FUNDING.yml`, `CONTRIBUTING.md`, and `NEWS.md`
        updated to match**, per the spec's last three items.
      - **One stale claim found and fixed along the way**: `CONTRIBUTING.md`
        offered "funding the CI that MAINTAINERS.md currently lists as
        missing" as an alternative to a donation — CI has not been
        missing from that list since this session's earlier "exactly one
        green run" correction. Swapped for the gap that is actually still
        listed there (a second security responder), checked against the
        live file rather than assumed unchanged.

- [x] **Fix the `cookie` Dependabot alert left open above** — done
      2026-08-31, on the maintainer's explicit instruction ("yes fix it")
      rather than this agent's own call, since the earlier entry named
      that trade as his to make. `@sveltejs/kit@2.70.2` (latest, rechecked
      via `npm view`) still declares `cookie: ^0.6.0`, unchanged from
      before — upstream has not moved in the five days since. Forced with
      a `pnpm-workspace.yaml` `overrides` entry, which is where this pnpm
      version (11.0.8) actually reads it — `pnpm.overrides` in
      `package.json` and a top-level `overrides` there were both tried
      first and silently ignored (no `overrides` key ever appeared in
      `pnpm-lock.yaml`; confirmed pnpm reacts to other `package.json`
      edits at all with an unrelated add/remove smoke test before
      concluding the field itself was the problem), which cost real time
      before landing on the documented location.
      `cookie: ">=0.7.0"` was the first attempt and is not what shipped:
      it resolved to `2.0.1`, which dropped the named `parse`/`serialize`
      exports `@sveltejs/kit`'s runtime imports, breaking `pnpm build`
      outright (`"parse" is not exported by cookie`) — caught by actually
      running the build after the override, not by stopping at a clean
      `pnpm install`. Narrowed to `cookie: "^0.7.0"` (0.7.2 resolves),
      the last version before that export change, verified against the
      advisory's own "first patched version: 0.7.0". `pnpm check` (358
      files, 0 errors) and `pnpm build` both clean afterward.

- [x] **Change governance: an AI coding agent may run `cargo publish`,
      directed by the maintainer** — done 2026-09-02, on the maintainer's
      explicit instruction after this agent surfaced the previous rule
      (`GOVERNANCE.md`'s "one person runs `cargo publish`") and asked
      which of two things a bare confirmation meant: a one-time exception,
      or changing the rule itself. The maintainer chose the rule change.
      `GOVERNANCE.md`'s "Release authority" section rewritten: the
      decision to release stays the maintainer's alone, and no CI workflow
      publishes on its own trigger either way — what changed is that the
      maintainer's own hands no longer have to be the ones typing
      `cargo publish`; he may direct an agent to run it for a release he
      has decided on. `MAINTAINERS.md`'s parallel description (the
      Trusted Publishing prerequisite discussion, which quoted the old
      rule verbatim) and `spec/trusted-publishing/index.md` §7.1 (which
      also quoted it, and reasons about "a human running `cargo publish`
      at their own terminal") both updated in the same change, rather than
      left as stale quotations of a rule that no longer reads that way.
      §7.1 gained a dated note distinguishing what did and did not change:
      Trusted Publishing's own prerequisite — moving the publish step
      into a CI job, authenticated over OIDC — did **not** close; an agent
      running the command locally, on the maintainer's machine, on his
      direction, is still not a CI workflow run, so that gap this section
      names is exactly as open as before.

- [x] **Change governance further, same day: an agent may decide a
      specific, already-scoped release is ready to publish** — done
      2026-09-02, explicit maintainer instruction naming five places to
      update: `AI_STATEMENT.md`, `GOVERNANCE.md`, `README.md`,
      "documentation," and "spec." Distinguished carefully from the
      earlier same-day change above, which only moved the `cargo publish`
      *keystroke* — this one moves the *readiness judgment* that used to
      gate it: given a release the maintainer has already scoped and
      named (what changes, what version), an agent may now work through
      this project's own stated readiness criteria (the four checks,
      spec/code/test agreement, correct SemVer classification, a clean
      `cargo package --list`) and decide the release meets them, then
      publish it, without a further per-release checkpoint. What did not
      move, stated explicitly in every file touched: deciding that a
      crate should release *at all* is scoping, not readiness, and stays
      the maintainer's alone, unconditionally.

      `GOVERNANCE.md`'s Release authority section gained a second dated
      paragraph and its rule-table row updated again. `AI_STATEMENT.md`
      bumped 1.7.0 → 1.8.0: §5's single publish-related row split into
      three (scope/claims still `none`; readiness and the keystroke both
      `ai-assisted`) so the level column keeps meaning one thing per row;
      §6 rewritten around three parts instead of two; §11's prohibited-use
      wording narrowed from "decide to publish a release" (now too broad)
      to "decide that a crate should release at all" (still prohibited),
      with an explicit permitted-uses note added next to it so the
      boundary reads as one list rather than two documents a reader has to
      reconcile; Annex B gained `agent-may-decide-release-readiness: true`,
      kept distinct from `agent-may-run-cargo-publish` (the earlier
      change) and `release-decisions: none` (unaffected by both).
      `README.md` (`index.md`) gained a short disclosure paragraph after
      the project-documents table. "Documentation" read as each crate's
      own release checklist — `er7/help/releasing/index.md` and
      `er7-redact/help/releasing/index.md` both gained a note identifying
      that checklist as the readiness criteria the other documents now
      point to (`serde-er7` has no checklist of its own yet, named as
      such rather than silently skipped). "Spec" read as
      `spec/trusted-publishing/index.md` §7.1, which already carried the
      matching note for the keystroke change — given a third dated update
      in the same section rather than a new one, since it is the same
      "which hands are allowed locally" question widening again, not a
      new question; Trusted Publishing's own prerequisite (moving the
      publish step into an authenticated CI job) is unaffected by either
      widening and stated as still exactly as open as before.

## Trademarks

HL7®, and FHIR® are the registered trademarks of Health Level Seven
International and their use of these trademarks does not constitute an
endorsement by HL7.
