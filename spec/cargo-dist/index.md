[er7-rust](../../index.md) → [spec](../index.md) → cargo-dist

# §22 `cargo-dist`

How [`er7-cli`](../../er7-cli/spec/index.md) (the `er7` command) and
[`er7-redact`](../../er7-redact/spec/10-command-line-interface/index.md) (the
`er7-redact` command) are packaged with
[`cargo-dist`](https://axodotdev.github.io/cargo-dist/) for prebuilt archives,
shell and PowerShell installers, and `cargo-binstall` metadata.

Status: **configured locally and wired into `.github/workflows/release.yml`;
hosted installers ship starting with the next tagged `er7-cli` and
`er7-redact` releases.** `er7-cli-v0.3.0` and `er7-redact-v0.10.2` predate
`dist-workspace.toml`.

## Rules

- **CD1** `dist-workspace.toml` and `[profile.dist]` (`inherits = "release"`,
  `lto = "thin"`, keeping `overflow-checks = true`) configure `cargo-dist`
  `0.33.1` for both binary crates: `er7-cli` (`er7`, tag
  `er7-cli-v<version>`) and `er7-redact` (`er7-redact`, tag
  `er7-redact-v<version>`).
- **CD2** It targets eight triples — `aarch64-apple-darwin`,
  `x86_64-apple-darwin`, `aarch64-unknown-linux-gnu`,
  `aarch64-unknown-linux-musl`, `x86_64-unknown-linux-gnu`,
  `x86_64-unknown-linux-musl`, `aarch64-pc-windows-msvc`, and
  `x86_64-pc-windows-msvc` — with `msvc-crt-static = true`,
  `precise-builds = true`, and `source-tarball = false`, producing
  `.tar.xz`/`.zip` archives, `<crate>-installer.sh`, `<crate>-installer.ps1`,
  `sha256.sum`, and `dist-manifest.json` (which `cargo-binstall` reads). The
  statically linked musl Linux archives serve both glibc and musl hosts, and
  the two `*-unknown-linux-gnu` targets also feed
  `bin/cargo-dist-apt` ([`spec/apt/`](../apt/index.md)).
- **CD3** `dist-workspace.toml` omits `ci = "github"`, so `cargo-dist` never
  replaces `.github/workflows/release.yml` with an unpinned workflow holding
  top-level `contents: write`. `.github/workflows/release.yml` installs the
  SHA-256-verified `cargo-dist` binary via `bin/install-cargo-dist`, builds
  only from SSH-verified tags under `contents: read` using the
  [authenticated signer list on main](../trusted-publishing/index.md#77-authorizing-changes-to-the-signing-keys),
  checks the tag version against `package.version` in the tagged manifest,
  generates third-party notices from the tagged Cargo dependency graph,
  attests build provenance, and keeps `er7-cli`'s existing
  `er7-<version>-<target>.{tar.gz,zip}` archives for
  [Homebrew](../homebrew/index.md) (H5), [winget](../winget/index.md) (W4),
  [Chocolatey](../chocolatey/index.md) (CH4), and [Scoop](../scoop/index.md) (SC4).
- **CD4** `bin/check-dist` and `bin/check-dist-selftest` enforce the
  configuration and verify `dist plan` for both binary crates locally and in
  `.github/workflows/ci.yml`.
- **CD5** Because `er7-cli-v0.3.0` and `er7-redact-v0.10.2` were tagged before
  `dist-workspace.toml` existed, local `dist plan` and `dist build` work from
  a checkout today, and hosted installers and `dist-manifest.json` ship
  starting with the next tagged release of each crate. Manual builds of older
  CLI tags retain their legacy archives. Older redaction tags have no binary
  release format and the workflow rejects them before building.
- **CD6** Publishing a tag and GitHub release is a release, so the maintainer
  scopes it ([GOVERNANCE](../../GOVERNANCE.md#release-authority)).

## Local verification

```sh
dist plan --tag=er7-cli-v0.3.0
dist plan --tag=er7-redact-v0.10.2
dist build --tag=er7-cli-v0.3.0 --artifacts=local --target=aarch64-apple-darwin
dist build --tag=er7-cli-v0.3.0 --artifacts=global
```

## Installing from a future tagged release

Once the next `er7-cli` or `er7-redact` release tag is built by
`.github/workflows/release.yml`, its GitHub Release attaches
`<crate>-installer.sh`, `<crate>-installer.ps1`, `sha256.sum`, and
`dist-manifest.json`:

```sh
# macOS or Linux
curl --proto '=https' --tlsv1.2 -LsSf https://github.com/er7-rust/er7-rust/releases/download/er7-cli-v<version>/er7-cli-installer.sh | sh
curl --proto '=https' --tlsv1.2 -LsSf https://github.com/er7-rust/er7-rust/releases/download/er7-redact-v<version>/er7-redact-installer.sh | sh

# Any platform with cargo-binstall
cargo binstall er7-cli
cargo binstall er7-redact
```

On Windows PowerShell:

```powershell
irm https://github.com/er7-rust/er7-rust/releases/download/er7-cli-v<version>/er7-cli-installer.ps1 | iex
irm https://github.com/er7-rust/er7-rust/releases/download/er7-redact-v<version>/er7-redact-installer.ps1 | iex
```

---

HL7®, and FHIR® are the registered trademarks of Health Level Seven
International and their use of these trademarks does not constitute an
endorsement by HL7.
