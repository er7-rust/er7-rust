# winget

How the `er7` command ([`er7-cli`](../../er7-cli/spec/index.md)) is offered
through [winget](https://learn.microsoft.com/windows/package-manager/), the
Windows Package Manager.

Status: not available yet. `er7-cli` 0.2.0 is the first release with Windows
archives. Its manifest was submitted to Microsoft on 2026-12-23, and on
2027-01-01 the request was updated to 0.3.0. It awaits review
([microsoft/winget-pkgs#515470](https://github.com/microsoft/winget-pkgs/pull/515470)).

## Rules

- **W1** It is installed with `winget install er7`. The package identifier is
  `er7-rust.er7`, in Microsoft's community repository. winget installs by an
  exact identifier, name, or moniker, so the package's name and moniker are both
  `er7`. No other package used either on 2026-12-23. If one ever does, winget
  asks for the identifier: `winget install --id er7-rust.er7`.
- **W2** It installs the prebuilt `er7.exe` from the GitHub release of the tag
  `er7-cli-v<version>`, pinning each archive's SHA-256, for x64 and arm64. It
  is a portable package: no installer runs, and no administrator rights are
  needed.
- **W3** `er7.exe` contains the C runtime, so the package depends on no other.
  `bin/package-windows` refuses a binary that needs `VCRUNTIME140.dll`.
- **W4** `bin/package-windows TARGET OUTDIR` builds each archive: `er7.exe`,
  `LICENSE.md`, and the third-party notices. The release workflow
  ([Homebrew H5](../homebrew/index.md#rules)) runs it for both targets, and CI
  runs it for x64.
- **W5** `bin/winget-manifest DIR OUTDIR` generates the manifest from the
  release's ZIP archives. Before writing any file it requires exactly one
  matching entry for each ZIP in `DIR/SHA256SUMS`. It uses those verified
  hashes in the installer manifest. Entries for other platforms need no
  local archive. `bin/winget-manifest-selftest`
  tests the generator, and `.github/workflows/winget-test.yml` installs, runs,
  and removes the released package on Windows x64. GitHub does not offer winget
  on arm64, so that package is only checked by the release build.
- **W6** Submitting the manifest is a release, so the maintainer scopes it
  ([GOVERNANCE](../../GOVERNANCE.md#release-authority)).

## Publishing a version

1. Push the signed tag `er7-cli-v<version>` on the release commit. This runs
   the release workflow.
2. `gh release download er7-cli-v<version> --pattern '*.zip' --pattern SHA256SUMS --dir dist`
3. `bin/winget-manifest dist winget`, on a checkout of that version.
4. `gh workflow run winget-test.yml` on that version, and check that it passes.
   To do the same by hand on Windows: `winget validate winget`, then, from a
   terminal with administrator rights,
   `winget settings --enable LocalManifestFiles`, then
   `winget install --manifest winget` and `er7 fake`.
5. In a fork of [`microsoft/winget-pkgs`](https://github.com/microsoft/winget-pkgs),
   add the three files as `manifests/e/er7-rust/er7/<version>/` and open a pull
   request. The first one asks its author to accept Microsoft's contributor
   agreement. Automated checks and a moderator then review it.
6. When it is merged, check `winget install er7`. Then remove the
   "not available yet" wording from `INSTALL.md`, `index.md`,
   `er7-cli/index.md`, `er7-skill/SKILL.md`, the four `llms` files, and the
   website's install page. `git grep -in 'not available yet'` finds them.

---

HL7®, and FHIR® are the registered trademarks of Health Level Seven
International and their use of these trademarks does not constitute an
endorsement by HL7.
