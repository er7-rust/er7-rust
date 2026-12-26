# apt (Debian and Ubuntu)

How the `er7` command ([`er7-cli`](../../er7-cli/spec/index.md)) is offered as
a Debian package.

Status: **not yet available.** No package repository has been published.

## Rules

- **A1** The package and the command are both named `er7`, for `amd64` and
  `arm64`, versioned `<er7-cli version>-1`.
- **A2** The binary is statically linked (musl), so the package has no
  dependencies and one file serves every Debian and Ubuntu release.
- **A3** The repository is signed; `bin/build-apt-repository` refuses to build
  without `APT_SIGNING_KEY`. The private key is never committed.
- **A4** `bin/apt-selftest` tests the package and repository builders.
- **A5** Publishing is a release, so the maintainer scopes it
  ([GOVERNANCE](../../GOVERNANCE.md#release-authority)).

## Installing, once published

```sh
sudo install -d -m 755 /etc/apt/keyrings
sudo curl -fsSLo /etc/apt/keyrings/er7.asc https://er7-rust.github.io/apt/er7.asc
echo "deb [signed-by=/etc/apt/keyrings/er7.asc] https://er7-rust.github.io/apt stable main" |
    sudo tee /etc/apt/sources.list.d/er7.list
sudo apt update
sudo apt install er7
```

## Publishing a version

1. `bin/build-linux-binaries target/deb`, on the release commit.
2. `for a in amd64 arm64; do bin/build-deb target/deb/$a/er7 $a target/deb/debs; done`
3. `APT_SIGNING_KEY=<key id> bin/build-apt-repository target/deb/apt target/deb/debs/*.deb`
4. Copy `target/deb/apt` to the site so it is served at
   <https://er7-rust.github.io/apt/>.
5. In a clean rootless Podman Debian container (for example, built from a
   signed Debian mirror with `mmdebstrap` and loaded with `podman import`, or
   a fully qualified, digest-pinned non-Docker image), follow the steps above
   and run `er7 fake`.

The repository holds only the versions passed in step 3.

## The Debian archive

Plain `apt install er7` on a fresh system needs the package in Debian itself:
an intent-to-package bug, a source package built from Debian's own crates, and
a sponsoring Debian developer. That has not been started.

---

HL7®, and FHIR® are the registered trademarks of Health Level Seven
International and their use of these trademarks does not constitute an
endorsement by HL7.
