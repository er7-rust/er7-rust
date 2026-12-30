# Scoop

How the `er7` command ([`er7-cli`](../../er7-cli/spec/index.md)) is offered
through [Scoop](https://scoop.sh/), a command-line installer for Windows.

Status: not available yet. The generator (`bin/scoop-manifest`), self-test
(`bin/scoop-manifest-selftest`), and Windows end-to-end test workflow
(`.github/workflows/scoop-test.yml`) are in place; publishing awaits creating
the [`er7-rust/scoop-bucket`](https://github.com/er7-rust/scoop-bucket) bucket
repository and committing the generated `bucket/er7.json` manifest.

## Rules

- **SC1** It is installed from this project's Scoop bucket with
  `scoop bucket add er7-rust https://github.com/er7-rust/scoop-bucket` and
  `scoop install er7-rust/er7`. A dedicated bucket lets the maintainer publish
  signed updates immediately without waiting for `ScoopInstaller/Main`'s
  notability requirements (the same reason Homebrew uses
  `er7-rust/homebrew-tap`). No package named `er7` existed in
  `ScoopInstaller/Main` on 2026-12-30.
- **SC2** It installs the prebuilt `er7.exe` from the GitHub release of the tag
  `er7-cli-v<version>`, pinning each archive's SHA-256 for Windows x64
  (`64bit`) and arm64 (`arm64`). Scoop extracts the ZIP into the user's Scoop
  directory and shims `er7.exe` onto `PATH` without administrator rights.
  `scoop uninstall er7` removes the extracted files and shim.
- **SC3** `er7.exe` statically links the C runtime (`+crt-static`), so the
  manifest declares no dependencies. `bin/package-windows` refuses a binary
  that needs `VCRUNTIME140.dll`.
- **SC4** Scoop consumes the same `bin/package-windows` ZIP archives built by
  `.github/workflows/release.yml` for both Windows targets
  ([Homebrew H5](../homebrew/index.md#rules), [winget W4](../winget/index.md#rules),
  and [Chocolatey CH4](../chocolatey/index.md#rules)).
- **SC5** `bin/scoop-manifest DIR OUTDIR` generates `OUTDIR/er7.json` from the
  release's ZIP archives. Before writing any file, it requires exactly one
  matching SHA-256 entry for each ZIP in `DIR/SHA256SUMS` (via
  `bin/release-checksum.sh`) and uses those verified hashes in the manifest.
  Entries for other platforms need no local archive.
  `bin/scoop-manifest-selftest` tests the generator, and
  `.github/workflows/scoop-test.yml` installs the generated manifest with
  Scoop, runs `er7`, and uninstalls it on Windows x64.
- **SC6** Publishing the manifest to `er7-rust/scoop-bucket` (or submitting it
  to `ScoopInstaller/Main`) is a release, so the maintainer scopes and executes
  it ([GOVERNANCE](../../GOVERNANCE.md#release-authority)).

## Publishing a version

1. Push the signed tag `er7-cli-v<version>` on the release commit. This runs
   the release workflow and attaches the Windows ZIP archives and `SHA256SUMS`.
2. `gh release download er7-cli-v<version> --pattern '*.zip' --pattern SHA256SUMS --dir dist`
3. `bin/scoop-manifest dist scoop`, on a checkout of that version.
4. `gh workflow run scoop-test.yml` on that version, and check that it passes.
   To do the same by hand on Windows:
   ```powershell
   scoop install .\scoop\er7.json
   er7 --version
   er7 fake
   scoop uninstall er7
   ```
5. Commit `scoop/er7.json` as `bucket/er7.json` in `er7-rust/scoop-bucket` and
   push.
6. Verify on Windows:
   ```powershell
   scoop bucket add er7-rust https://github.com/er7-rust/scoop-bucket
   scoop install er7-rust/er7
   ```
   Then remove the "not available yet" wording for Scoop from `INSTALL.md`,
   `index.md`, `er7-cli/index.md`, `er7-skill/SKILL.md`, the four `llms` files,
   `spec/scoop/index.md`, and the website's install page.
   `git grep -in 'not available yet'` finds them.

---

HL7®, and FHIR® are the registered trademarks of Health Level Seven
International and their use of these trademarks does not constitute an
endorsement by HL7.
