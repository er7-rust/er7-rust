# apt (Debian and Ubuntu)

How the `er7` command ([`er7-cli`](../../er7-cli/spec/index.md)) and the
`er7-redact` command ([`er7-redact`](../../er7-redact/spec/10-command-line-interface/index.md))
are packaged as Debian packages and published to a flat DEB822 `apt`
repository via [`bin/cargo-dist-apt`](../../bin/cargo-dist-apt).

Status: **published at <https://er7-rust.github.io/apt> (`er7-rust/apt`) and
verified in CI.**

## Rules

- **A1** Both binary crates declare `[package.metadata.deb]` for `amd64`
  (`x86_64-unknown-linux-gnu`) and `arm64` (`aarch64-unknown-linux-gnu`):
  `er7-cli` builds Debian package `er7` (`/usr/bin/er7`), and `er7-redact`
  builds Debian package `er7-redact` (`/usr/bin/er7-redact`). Both declare
  `section = "utils"`, `priority = "optional"`, `depends = "libc6"`, and
  `license-file = ["LICENSE.md", "0"]`.
- **A2** `bin/cargo-dist-apt` builds the `dist`-profile Linux binaries via
  `cargo dist build` ([`spec/cargo-dist/`](../cargo-dist/index.md)), packages
  those exact unstripped binaries with `cargo deb --no-build --no-strip
  --profile dist`, names the files for
  the Debian package (`er7_<version>_<arch>.deb`, not `er7-cli_`), preserves
  previous `.deb` releases from `origin/main`
  (`dpkg-scanpackages --multiversion`), and generates a flat DEB822 repository
  (`Suites: ./`, `Origin: er7-rust`, `Label: er7-rust`) in `er7-rust/apt`.
  Start from an empty staging directory or a clean checkout of the same
  repository. Bring it up to date before building. Reject local changes,
  including stray packages, so a previous build cannot silently enter the index.
- **A3** Repository metadata (`Release.gpg` and `InRelease`) is signed with the
  OpenPGP Ed25519 key `82BF111F447042D14B08AF68D2724C1A0E3153FD` (exported as
  `er7.asc` or `er7-redact.asc` for the most recently published package),
  and each Git commit in `er7-rust/apt` is signed (`git commit -S`). No private
  key is ever committed.
- **A4** `bin/check-apt` and `bin/apt-selftest` verify the Cargo and `dist`
  metadata, multi-package `bin/cargo-dist-apt` execution, GPG signatures,
  SHA-256 package indexes, and absence of private key material in local and
  hosted CI. Verification uses an isolated GPG home. Every staged package
  must appear exactly once in the index, with both architectures present for
  each version. The package name, version, architecture, and dependency fields
  must agree with the Debian archive.
- **A5** Publishing is a release, so the maintainer scopes it
  ([GOVERNANCE](../../GOVERNANCE.md#release-authority)).

## Installing

```sh
sudo install -d -m 0755 /etc/apt/keyrings
curl -fsSL https://er7-rust.github.io/apt/er7.asc |
    sudo tee /etc/apt/keyrings/er7.asc >/dev/null
sudo chmod 644 /etc/apt/keyrings/er7.asc

cat <<SOURCES | sudo tee /etc/apt/sources.list.d/er7.sources >/dev/null
Types: deb
URIs: https://er7-rust.github.io/apt
Suites: ./
Signed-By: /etc/apt/keyrings/er7.asc
SOURCES

sudo apt update
sudo apt install er7
sudo apt install er7-redact   # optional
```

Check the downloaded signing key with:

```sh
gpg --show-keys /etc/apt/keyrings/er7.asc
```

Its primary fingerprint must be `82BF111F447042D14B08AF68D2724C1A0E3153FD`.
Upgrade with `sudo apt update && sudo apt install --only-upgrade er7 er7-redact`,
and remove with `sudo apt remove er7 er7-redact`.

## Publishing a version

1. One-time setup: create the empty `er7-rust/apt` repository on GitHub and
   enable GitHub Pages deploying from branch `main`, root folder `/`.
2. Ensure `rustc` from `rustup` precedes any Homebrew `rustc` on `PATH`, and
   unlock both the SSH commit-signing key and GPG key
   `82BF111F447042D14B08AF68D2724C1A0E3153FD`.
3. Publish each binary crate from the workspace root (older `.deb` files are
   restored automatically from `origin/main`):

   ```sh
   PATH="$HOME/.cargo/bin:$PATH" bin/cargo-dist-apt \
       --gpg-key-id 82BF111F447042D14B08AF68D2724C1A0E3153FD \
       --tag er7-cli-v<version>

   PATH="$HOME/.cargo/bin:$PATH" bin/cargo-dist-apt \
       --gpg-key-id 82BF111F447042D14B08AF68D2724C1A0E3153FD \
       --tag er7-redact-v<version>
   ```

   (`bin/cargo-dist-apt` runs on Linux and on macOS with GNU `dpkg`, `zig`,
   `cargo-dist`, `cargo-deb`, and `cargo-zigbuild`.)
4. Verify the staged repository directory:

   ```sh
   bin/check-apt --verify-repo target/apt
   ```

5. In a clean rootless Podman Debian container (using a non-Docker,
   digest-pinned image such as `public.ecr.aws/debian/debian`), follow the
   DEB822 install steps above and run `er7 fake` and `er7-redact --help`.

Note: because `bin/cargo-dist-apt` updates `README.md` and `index.html` to
describe the most recently published package, publish `er7-cli` after
`er7-redact` when you want the landing page to feature `sudo apt install er7`.

## The Debian archive

Plain `apt install er7` on a fresh system needs the package in Debian itself:
an intent-to-package bug, a source package built from Debian's own crates, and
a sponsoring Debian developer. That has not been started.

---

HL7®, and FHIR® are the registered trademarks of Health Level Seven
International and their use of these trademarks does not constitute an
endorsement by HL7.
