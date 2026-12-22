# Homebrew

How the `er7` command ([`er7-cli`](../../er7-cli/spec/index.md)) is offered
through [Homebrew](https://brew.sh/).

Status: published; see the [tap](https://github.com/er7-rust/homebrew-tap).

## Rules

- **H1** The formula is named `er7`, lives in the tap repository
  `er7-rust/homebrew-tap` as `Formula/er7.rb`, and is installed with
  `brew install er7-rust/tap/er7`.
- **H2** It builds `er7-cli` from the source archive of the tag
  `er7-cli-v<version>`, with the committed `Cargo.lock`, and pins the
  archive's SHA-256. It does not depend on any crate being on crates.io first
  for `er7` or `er7-fake`, which come from the same archive.
- **H3** `bin/homebrew-formula TARBALL` generates the formula; it is not
  edited by hand. `bin/homebrew-formula-selftest` tests the generator.
- **H4** Publishing the tag and the formula is a release, so the maintainer
  scopes it ([GOVERNANCE](../../GOVERNANCE.md#release-authority)).

## Publishing a version

1. Push the signed tag `er7-cli-v<version>` on the release commit.
2. Download GitHub's archive of that tag, not a local `git archive`:
   `curl -fLO https://github.com/er7-rust/er7-rust/archive/refs/tags/er7-cli-v<version>.tar.gz`
3. `bin/homebrew-formula er7-cli-v<version>.tar.gz > er7.rb`
4. Commit it to the tap as `Formula/er7.rb`.
5. Check: `brew install er7-rust/tap/er7 && brew test er7`.

## homebrew-core

Plain `brew install er7` on a machine without the tap needs the formula in
[homebrew-core](https://docs.brew.sh/Package-Acceptance-Policy), which normally
requires 30 forks, 30 watchers, or 75 stars, and three times that when the
project's owner submits it. The project does not meet this today.

---

HL7®, and FHIR® are the registered trademarks of Health Level Seven
International and their use of these trademarks does not constitute an
endorsement by HL7.
