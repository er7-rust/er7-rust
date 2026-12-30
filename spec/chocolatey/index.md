# Chocolatey

How the `er7` command ([`er7-cli`](../../er7-cli/spec/index.md)) is offered
through [Chocolatey](https://chocolatey.org/), a Windows package manager.

Status: not available yet. The generator (`bin/choco-package`), self-test
(`bin/choco-package-selftest`), and Windows end-to-end test workflow
(`.github/workflows/choco-test.yml`) are in place; the first submission to the
[Chocolatey Community Repository](https://community.chocolatey.org/) awaits a
maintainer release push and moderator review.

## Rules

- **CH1** It is installed with `choco install er7`. The package identifier is
  `er7` on the Chocolatey Community Repository. No other package used that
  identifier on 2026-12-30.
- **CH2** It installs the prebuilt `er7.exe` from the GitHub release of the tag
  `er7-cli-v<version>`, pinning each archive's SHA-256
  (`checksumType64 = 'sha256'`) for Windows x64 (`AMD64`) and arm64 (`ARM64`),
  and failing on unsupported architectures. It is a portable ZIP package:
  `Install-ChocolateyZipPackage` extracts `er7.exe` into the package's `tools`
  directory, Chocolatey shims `er7.exe` onto `PATH`, and `choco uninstall er7`
  removes the extracted files and shim.
- **CH3** `er7.exe` statically links the C runtime (`+crt-static`), so the
  package declares no dependencies. `bin/package-windows` refuses a binary that
  needs `VCRUNTIME140.dll`.
- **CH4** Chocolatey consumes the same `bin/package-windows` ZIP archives built
  by `.github/workflows/release.yml` for both Windows targets
  ([Homebrew H5](../homebrew/index.md#rules), [winget W4](../winget/index.md#rules)).
- **CH5** `bin/choco-package DIR OUTDIR` generates `OUTDIR/er7.nuspec` and
  `OUTDIR/tools/chocolateyinstall.ps1` from the release's ZIP archives. Before
  writing any file, it requires exactly one matching SHA-256 entry for each ZIP
  in `DIR/SHA256SUMS` (via `bin/release-checksum.sh`) and uses those verified
  hashes in `chocolateyinstall.ps1`. Entries for other platforms need no local
  archive. `bin/choco-package-selftest` tests the generator, and
  `.github/workflows/choco-test.yml` packs the `.nupkg`, installs it from a
  local source, runs `er7`, and uninstalls it on Windows x64.
- **CH6** Publishing the `.nupkg` to the Chocolatey Community Repository is a
  release, so the maintainer scopes and approves it
  ([GOVERNANCE](../../GOVERNANCE.md#release-authority)). The Chocolatey API key
  (`CHOCOLATEY_API_KEY`) is stored as a GitHub Actions secret (never committed
  to the repository), and `.github/workflows/choco-publish.yml` isolates
  `choco push` behind the protected `release` environment after verifying the
  signed tag and testing the packed `.nupkg` on Windows x64 without secret
  access.

## Publishing a version

1. Push the signed tag `er7-cli-v<version>` on the release commit. This runs
   the release workflow and attaches the Windows ZIP archives and `SHA256SUMS`.
2. `gh release download er7-cli-v<version> --pattern '*.zip' --pattern SHA256SUMS --dir dist`
3. `bin/choco-package dist choco`, on a checkout of that version.
4. `gh workflow run choco-test.yml` on that version, and check that it passes.
   To do the same by hand on Windows:
   ```powershell
   choco pack choco/er7.nuspec --outputdirectory nupkg
   choco install er7 --source nupkg -y
   er7 --version
   er7 fake
   choco uninstall er7 -y
   ```
5. Dispatch the protected publish workflow from `main` (and approve the
   `release` environment in GitHub Actions):
   ```sh
   gh workflow run choco-publish.yml --ref main \
     -f version=<version> \
     -f confirmation="publish er7 <version>"
   ```
   Or push manually from Windows using a local API key:
   ```powershell
   choco push nupkg/er7.<version>.nupkg --source https://push.chocolatey.org/ --api-key $env:CHOCOLATEY_API_KEY
   ```
   Automated validation and a community moderator then review the submission.
6. When it is approved, verify `choco install er7`. Then remove the
   "not available yet" wording for Chocolatey from `INSTALL.md`, `index.md`,
   `er7-cli/index.md`, `er7-skill/SKILL.md`, the four `llms` files,
   `spec/chocolatey/index.md`, and the website's install page.
   `git grep -in 'not available yet'` finds them.

---

HL7®, and FHIR® are the registered trademarks of Health Level Seven
International and their use of these trademarks does not constitute an
endorsement by HL7.
