# Homebrew

How the `er7` command ([`er7-cli`](../../er7-cli/spec/index.md)) is offered
through [Homebrew](https://brew.sh/).

Status: published; see the [tap](https://github.com/er7-rust/homebrew-tap).

## Rules

- **H1** The formula is named `er7`, lives in the tap repository
  `er7-rust/homebrew-tap` as `Formula/er7.rb`, and is installed with
  `brew install er7-rust/tap/er7`.
- **H2** It installs the prebuilt binary from the GitHub release of the tag
  `er7-cli-v<version>`, pinning each archive's SHA-256, for macOS and Linux on
  arm64 and x86-64. Installing needs no Rust toolchain.
- **H6** The formula has a bottle for each of those four platforms, holding the
  same binary. Without one Homebrew treats the formula as a build from source,
  and refuses to install it on a Mac whose Command Line Tools are out of date.
  The bottles are assets of the release `er7-<version>` in the tap repository.
  The macOS bottles are tagged `big_sur`, the oldest version Homebrew names;
  newer versions of macOS use them too. A bottle does not name the user who
  built it, and building it again on the same system gives the same file.
- **H3** `bin/homebrew-formula DIR BOTTLES` generates the formula and bottles
  from the four release archives. Before writing either, it requires exactly
  one matching entry per archive in `DIR/SHA256SUMS`. It uses the verified
  hashes in the formula and fails if any bottle checksum cannot be computed.
  `bin/homebrew-formula-selftest` tests the generator and the notices.
- **H5** `.github/workflows/release.yml` builds those archives from a signed
  tag reachable from `main`, adds `LICENSE.md` and the third-party notices
  (`bin/third-party-notices`), attests their provenance, and creates the
  release. It never replaces an existing release.
- **H7** The tap's `Test` workflow installs the published formula on each of the
  four platforms, and fails unless Homebrew says `Pouring` and `brew test`
  passes.
- **H4** Publishing the tag and the formula is a release, so the maintainer
  scopes it ([GOVERNANCE](../../GOVERNANCE.md#release-authority)).

## Publishing a version

1. Push the signed tag `er7-cli-v<version>` on the release commit. This runs
   the release workflow. (For a tag older than the workflow:
   `gh workflow run release.yml -f tag=er7-cli-v<version>`.) If GitHub has no
   macOS machine free, it cancels those builds and nothing is released; run
   `gh run rerun <run id> --failed`.
2. `gh release download er7-cli-v<version> --dir dist` downloads the archives
   and their `SHA256SUMS`. Keep them together.
3. `bin/homebrew-formula dist bottles > er7.rb`, on a checkout of that version.
   Publish the bottles and the formula of one run: macOS and Linux `tar` make
   files with different checksums.
4. `gh release create er7-<version> bottles/* -R er7-rust/homebrew-tap`
5. Commit `er7.rb` to the tap as `Formula/er7.rb`, after step 4: the formula
   names files that must exist.
6. Check that the tap's `Test` workflow, which the push starts, passes:
   `gh run list -R er7-rust/homebrew-tap`.

## homebrew-core

Plain `brew install er7` on a machine without the tap needs the formula in
[homebrew-core](https://docs.brew.sh/Package-Acceptance-Policy), which normally
requires 30 forks, 30 watchers, or 75 stars, and three times that when the
project's owner submits it. The project does not meet this today.

---

HL7®, and FHIR® are the registered trademarks of Health Level Seven
International and their use of these trademarks does not constitute an
endorsement by HL7.
