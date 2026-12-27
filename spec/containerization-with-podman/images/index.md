[er7-rust](../../../index.md) → [spec](../../index.md) → [containerization with Podman](../index.md) → images

# §21 Podman containers

This applies [the Podman containerization guidance](../index.md) to this
workspace. It defines the Open Container Initiative (OCI) images for the
`er7` (`er7-cli`) and `er7-redact` command-line tools, the rules that
govern their builds and runtime posture, the supply-chain dependency
inventory, and the independence verification record.

Status: **builds, runs, scans, and verifies locally and in CI; not yet
published to a public OCI registry.** Publishing is a maintainer-scoped
release decision ([`GOVERNANCE.md`](../../../GOVERNANCE.md#release-authority)),
matching [`spec/apt/`](../../apt/index.md).

## Rules

| ID | Rule | Enforced by |
| -- | ---- | ----------- |
| **P1** | Use rootless Podman, `Containerfile`, `.containerignore`, and OCI image/archive formats (`--format oci`, `--format oci-archive`) only — including `bin/build-linux-binaries`. Keep builds, runs, scans, and tests free of Docker and Google accounts, software, registries, and hosted services. | `bin/check-containers`, `bin/container-test-independence` |
| **P2** | Use fully qualified external image references pinned by `@sha256:<digest>` with the human-readable version recorded alongside each digest. Pin every downloaded build tool by version and SHA-256, and inventory every external dependency with its replacement. | `bin/check-containers`, `bin/container-update-digests` |
| **P3** | Build statically linked musl executables in a separate builder stage and ship them in `FROM scratch` runtime stages (`er7` as the default final stage, `er7-redact`, and `binaries` export stage) for `linux/amd64` and `linux/arm64`. Verify absence of ELF `INTERP` and `(NEEDED)` entries (preserving static-PIE ASLR) and presence of `.dep-v0` audit metadata (`cargo-auditable`). Ship only the `0555` binary, `/etc/passwd` and `/etc/group` for `65532:65532`, and `/usr/share/licenses/<image>/{LICENSE.md,THIRD-PARTY-NOTICES.txt}` — no compiler, package manager, shell, debugging tools, CA certificates, or time zone data. Use executable-form `ENTRYPOINT` (`["/usr/bin/er7"]`, `["/usr/bin/er7-redact"]`). | `Containerfile`, `bin/check-containers` |
| **P4** | Run as non-root `USER 65532:65532` inside the container in addition to rootless Podman on the host. Apply and test `--user 65532:65532 --read-only --read-only-tmpfs=false --cap-drop=ALL --security-opt=no-new-privileges --network=none --memory=64m --memory-swap=64m --cpus=1 --pids-limit=16`. Expose zero ports (any local development service must bind loopback `127.0.0.1`). Provide scratch space via `--tmpfs`, durable data via volumes, and `er7-redact --key-file` secrets via Podman `--secret` mounts; keep secrets out of the build context, layers, build arguments, CLI arguments, and logs, and never use `--privileged` or host engine sockets. | `Containerfile`, `bin/check-containers`, `bin/container-test` |
| **P5** | Test final images on each supported architecture (`linux/amd64` and `linux/arm64`) under P4 restrictions: startup and readiness (`--version`, `--help`), normal operation (`fake`, outline, `--query`, `--normalize`, redaction, and `--report` without leaked values), secret mount, `--tmpfs` atomic `-o`, durable Podman volume `-o`, read-only rootfs write refusal, `--max-bytes` refusal, and graceful closed-pipe shutdown (`SIGPIPE` exit 0). DNS and TLS are unused and verified absent under `--network=none`. | `bin/container-test`, `.github/workflows/ci.yml` |
| **P6** | Scan OS packages and application dependencies (including static Rust dependencies via `.dep-v0`) with Trivy against OCI archives using `--db-repository ghcr.io/aquasecurity/trivy-db:2` (explicitly overriding Trivy's Google `mirror.gcr.io` default). Require Trivy for both independence scans. Verify non-zero `rustbinary` package coverage before accepting zero findings. Block fixable `HIGH` or `CRITICAL` findings and known exploited vulnerabilities. Any exception for remaining unfixed `HIGH` or `CRITICAL` findings in `container-vuln-exceptions.json` requires `id`, `reason`, `owner`, `mitigation`, and a non-expired `expiry`. | `bin/container-scan`, `bin/check-containers`, `.github/workflows/audit.yml` |
| **P7** | Generate a portable `.oci.tar` OCI archive, a deterministic CycloneDX 1.7 `.cdx.json` SBOM (validated against `cargo metadata --locked --filter-platform` and checked at build time for exact Rust name and version agreement with the executable’s `.dep-v0`, including build dependencies omitted by Trivy and accounting separately for static musl), and an SLSA v1.0 / in-toto Statement v1 `.provenance.intoto.json` bound to the OCI image manifest SHA-256 digest. Sign `RELEASE-MANIFEST.json` with an independently controlled OpenSSH key (`ssh-keygen -Y sign -n er7-container`); refuse to sign without `CONTAINER_SIGNING_KEY`. Verify the signature against a separately trusted `allowed_signers` file, every inner OCI archive blob digest, and SBOM and provenance subjects before `podman load` or deployment. | `bin/container-build`, `bin/container-sign`, `bin/container-verify` |
| **P8** | Let contributors and CI build, test, scan, and verify without registry credentials. Restrict publishing to maintainer-scoped releases (`bin/container-publish`) targeting any replaceable OCI Distribution Spec registry (such as a self-hosted `zot` registry), keeping portable OCI archives and verification material for offline restore or migration. | `bin/container-publish`, `GOVERNANCE.md` |
| **P9** | Automate base-image digest update proposals via `.github/dependabot.yml` (`package-ecosystem: docker`) and `bin/container-update-digests`, triggering CI rebuilds and tests. Rescan released and current images weekly in `.github/workflows/audit.yml` even when application code has not changed. Skip release scanning only if the queried release lists zero OCI archives. Fail on query, download, missing archive or scanner errors. | `.github/dependabot.yml`, `.github/workflows/audit.yml`, `bin/container-update-digests` |
| **P10** | Enforce static container rules on every local check and CI run via `bin/check-containers` (with `bin/check-containers-selftest`). Execute and record all four independence tests via `bin/container-test-independence`. | `bin/check-containers`, `bin/container-test-independence`, `.github/workflows/ci.yml` |

## Why `FROM scratch` needs no CA certificates or time zone data

Both `er7` and `er7-redact` open no network sockets, perform no DNS lookups,
speak no TLS, and perform no local time zone conversions. Each binary reads
only a named file or standard input and writes only to standard output or
`-o`. Checking the compiled ELF confirms zero dynamic loader (`INTERP`) and
zero shared library dependencies (`NEEDED`). Including CA bundles or
`tzdata` would add unnecessary attack surface and maintenance burden.

## Supply-chain dependency inventory

Every external image, package mirror, tool download, vulnerability database,
signing tool, CI provider, and registry involved in building, verifying, or
shipping the containers:

| Dependency | Source and pin | Docker or Google? | Replacement |
| ---------- | -------------- | ----------------- | ----------- |
| Builder base image | `registry.fedoraproject.org/fedora-minimal:43@sha256:f7e60e35e2156297f38da14e5a1129a0ccfc45df8b887b722314d50eb843de86` | No | `quay.io/fedora/fedora-minimal` or a local base built with `mmdebstrap` from a signed Debian mirror (`podman import`) |
| Builder OS packages (`gcc`, `binutils`, `python3`, `tar`, `xz`, `gzip`) | Signed Fedora 43 RPM repositories verified by `/etc/pki/rpm-gpg/RPM-GPG-KEY-43-fedora`; cached offline via `bin/container-cache` and verified with `rpm --checksig` | No | Any internal Fedora mirror, or cached `.container-cache/rpms/<arch>/` |
| Rust toolchain (`1.100.1`) and musl `rust-std` | `static.rust-lang.org/dist/` tarballs pinned by exact version (matching `rust-toolchain.toml`) and SHA-256 in `Containerfile` | No | Internal HTTP mirror or cached `.container-cache/tools/` |
| `cargo-auditable` (`v0.7.8`) | `github.com/rust-secure-code/cargo-auditable` release `.tar.xz` archives pinned by exact version and SHA-256 in `Containerfile` | No | Build from vendored source, internal mirror, or cached `.container-cache/tools/` |
| Rust crate dependencies | `crates.io` / `static.crates.io`, locked by `Cargo.lock` (SHA-256 per crate); vendored offline in `.container-cache/vendor/` | No | Local `cargo vendor` directory or private Cargo registry mirror |
| Vulnerability scanner (Trivy `v0.77.0`) | Local install or pinned `github.com/aquasecurity/trivy` release tarball verified by SHA-256 in CI | No (binary) | Replace with Grype or `cargo-audit` reading `.dep-v0` / `.cdx.json` |
| Vulnerability database (`trivy-db:2`) | `ghcr.io/aquasecurity/trivy-db:2` passed explicitly via `--db-repository` | **Default flagged & overridden** — Trivy's upstream default puts `mirror.gcr.io/aquasec/trivy-db:2` first | `public.ecr.aws/aquasecurity/trivy-db:2` or a self-hosted OCI mirror (e.g., `zot`) |
| Image release signing | OpenSSH `ssh-keygen -Y sign` / `ssh-keygen -Y verify` with namespace `er7-container` and an independently controlled Ed25519 key (offline-verifiable against `allowed_signers`) | No | Any offline-verifiable signature tool (GPG, Sigstore/cosign with self-hosted keys) |
| CI runner and orchestration | GitHub Actions running repository scripts in `bin/`; all build, test, scan, sign, and verify steps live in `bin/` and work identically locally or on any runner | No | GitLab CI, Forgejo Actions (Codefloe), Woodpecker CI, or a local runner invoking the same `bin/container-*` commands |
| OCI registry | None required for building or testing. Publishing targets any OCI Distribution Spec registry via `bin/container-publish` | No | Self-hosted `zot` registry (recommended primary), Quay, Forgejo container registry, or portable `.oci.tar` archives |

> **Note on Trivy's default database repository:** Upstream Trivy checks
> `mirror.gcr.io/aquasec/trivy-db:2` before `ghcr.io/aquasecurity/trivy-db:2`
> when `--db-repository` is omitted. `bin/container-scan` always passes
> `--db-repository ghcr.io/aquasecurity/trivy-db:2` and `bin/check-containers`
> fails if any script or workflow invokes `trivy` without a non-Google
> `--db-repository`. A mirror alone does not establish independence if
> rebuilding the database requires upstream Aquasecurity infrastructure;
> `cargo deny` (backed by RustSec's git advisory database) provides an
> independent check for Rust crate advisories.

> **Note on Dependabot `docker` ecosystem:** GitHub Dependabot's
> `package-ecosystem: docker` watches `Containerfile` digest updates as a
> convenience. `bin/container-update-digests` provides a forge-independent
> equivalent that runs locally or on any CI provider.

## Building and running locally

No registry credentials are required.

```sh
bin/container-build                       # build, save .oci.tar, SBOM, provenance, SHA256SUMS
bin/container-build --platform linux/amd64
bin/container-test                        # verify P4/P5 runtime restrictions
bin/container-scan target/containers/*.oci.tar
```

Hardened execution examples matching P4:

```sh
podman run --rm --user 65532:65532 --read-only --read-only-tmpfs=false \
  --cap-drop=ALL --security-opt=no-new-privileges --network=none \
  --memory=64m --memory-swap=64m --cpus=1 --pids-limit=16 \
  localhost/er7:0.2.2 fake --seed 1 oru-r01

printf '42\n' | podman secret create er7_key -
podman run --rm -i --user 65532:65532 --read-only --read-only-tmpfs=false \
  --cap-drop=ALL --security-opt=no-new-privileges --network=none \
  --memory=64m --memory-swap=64m --cpus=1 --pids-limit=16 \
  --secret er7_key,type=mount,target=/run/secrets/key,uid=65532,gid=65532,mode=0400 \
  localhost/er7-redact:0.10.1 --key-file /run/secrets/key -r "PID-3.1 pseudonym"
podman secret rm er7_key
```

## Caching inputs and building offline

```sh
bin/container-cache                       # populate .container-cache/ (base image, signed RPMs, tools, vendor/)
bin/container-build --offline             # --no-cache --pull=never --network=none
bin/container-scan --offline target/containers/*.oci.tar
```

`.container-cache/` is gitignored except for `.container-cache/.gitkeep`. In
offline mode, `Containerfile` verifies `rpm --checksig` on every cached RPM,
verifies SHA-256 on every cached toolchain archive, and runs Cargo with
`--offline --locked` against `.container-cache/vendor/`. Host-side Cargo
metadata uses the same vendor tree with `--offline` for both musl targets.
Test with an empty `CARGO_HOME` so a populated registry cannot mask missing inputs.

## Signing, verifying, publishing, and migrating

```sh
# 1. Sign the release bundle with an independently controlled OpenSSH key
CONTAINER_SIGNING_KEY=/path/to/signing_key \
CONTAINER_SIGNER_IDENTITY=joel@joelparkerhenderson.com \
  bin/container-sign target/containers

# 2. Verify offline on another host against a separately trusted allowed_signers file
bin/container-verify --allowed-signers /path/to/trusted_allowed_signers \
  --signer joel@joelparkerhenderson.com target/containers

# 3. Publish (maintainer-scoped) to any replaceable OCI registry, e.g., self-hosted zot
bin/container-publish --registry registry.example.org/er7-rust \
  --allowed-signers allowed_signers --signer joel@joelparkerhenderson.com \
  target/containers
```

A self-hosted [`zot`](https://zotregistry.dev/) registry can serve as the
primary registry. Every release retains its portable `.oci.tar` archives,
`.cdx.json` SBOMs, `.provenance.intoto.json` provenance statements,
`RELEASE-MANIFEST.json`, and `RELEASE-MANIFEST.json.sig` so a release can be
verified, restored, or migrated to another host or registry without pulling
from the original registry.

### Responsibility for security updates

The maintainer ([`MAINTAINERS.md`](../../../MAINTAINERS.md)) owns updates to
the pinned builder base image digest, Fedora RPMs, Rust toolchain version,
`cargo-auditable` pin, and vulnerability exception reviews. Weekly automated
checks run via `.github/workflows/audit.yml` and `.github/dependabot.yml`.

## Independence test record

Executed 2026-12-25 and 2026-12-26 on macOS `arm64` (rootless Podman 6.2.1
client / 5.8.2 Fedora CoreOS 43 VM, Trivy `v0.77.0`).

| Step | Check | Status | Notes |
| ---- | ----- | ------ | ----- |
| 1 | Clean build, runtime test, and scan with Docker and Google blocked | **PASS** | Docker CLI masked via trap shim and Docker/Google registries blocked (`CONTAINERS_REGISTRIES_CONF`). Verified on both **`linux/arm64`** (`er7:0.2.2`: 2,895,485 B image / 552 KB `.oci.tar`, manifest `sha256:d1b06d80a0235c05b3321cdcf5fdf677924db3904d4d889d810543cb36b26c32`, 15 CycloneDX components; `er7-redact:0.10.1`: 927,409 B image / 398 KB `.oci.tar`, manifest `sha256:05c2b166ded830d3dcef78f145d81f99f3f82a65412702012d105167365c399d`, 3 CycloneDX components) and **`linux/amd64`** (`er7:0.2.2`: 565 KB `.oci.tar`, manifest `sha256:8a2b82a70a1faa05143d94606b3cbfe150df05e3e97c4d18c9435112bf056508`, 15 CycloneDX components; `er7-redact:0.10.1`: 405 KB `.oci.tar`, manifest `sha256:e6872e2273243d5be3fbf368288509c5c7020adae94359795aebde0f891bf8c6`, 3 CycloneDX components). Passed all P4/P5 runtime restriction tests (`bin/container-test`) on both architectures, and Trivy `v0.77.0` scan via `ghcr.io/aquasecurity/trivy-db:2` (`8` and `2` `rustbinary` packages detected via `.dep-v0` on both architectures; 0 vulnerabilities, 0 secrets, and 0 misconfigurations). |
| 2 | Cached input build with `--no-cache --pull=never --network=none` and offline scan | **PASS** | `bin/container-cache` cached the pinned base image, 30 GPG-verified Fedora 43 `arm64` RPMs, SHA-256-verified Rust `1.100.1` and `cargo-auditable` `v0.7.8` archives, and `cargo vendor --locked` crates. Full `--no-cache --pull=never --network=none` offline rebuild with all registries blocked (`location = "*"`, `blocked = true`) verified and installed all cached RPMs (`rpm --checksig` and `rpm -Uvh`), verified all 3 toolchain SHA-256 digests, compiled both static musl binaries from vendored crates, verified ELF static linkage and `.dep-v0`, and passed `bin/container-scan --offline` (`8` and `2` `rustbinary` packages, 0 findings). |
| 3 | Archive transfer, offline signature/blob/SBOM/provenance verify, `podman load`, and smoke tests with all registries blocked | **PASS** | Signed `RELEASE-MANIFEST.json` with a separate Ed25519 key (`ssh-keygen -Y sign -n er7-container`), copied only `.oci.tar` archives, `.cdx.json` SBOMs, `.provenance.intoto.json` SLSA v1 provenance statements, signature, and public `allowed_signers` to a clean staging directory, deleted local `localhost/er7:0.2.2` and `localhost/er7-redact:0.10.1` images, blocked all registries (`location = "*"`, `blocked = true`), verified offline via `bin/container-verify`, loaded via `podman load`, and passed `bin/container-test` (`linux/arm64`). |
| 4 | Remaining provider dependencies recorded | **RECORDED** | `registry.fedoraproject.org`, `static.rust-lang.org`, `github.com/rust-secure-code/cargo-auditable`, `crates.io`, `ghcr.io/aquasecurity/trivy-db:2`, and GitHub Actions CI are listed with non-Docker, non-Google replacements in the supply-chain inventory above. Native `linux/amd64` and `linux/arm64` runners also execute the full independence matrix in `.github/workflows/ci.yml`. |

---

HL7®, and FHIR® are the registered trademarks of Health Level Seven
International and their use of these trademarks does not constitute an
endorsement by HL7.
