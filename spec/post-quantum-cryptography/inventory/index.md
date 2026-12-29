[er7-rust](../../../index.md) → [spec](../../index.md) → [post-quantum cryptography](../index.md) → inventory

# §16 Cryptography inventory

This applies [the post-quantum cryptography guidance](../index.md) to this
workspace. It records where cryptography is used, who owns each use, and what
was measured. It is not a statement that anything here resists a quantum
computer, and no cryptographer or security officer has reviewed it.

## §16.1 What the code does itself

The six published crates open no connection, and they encrypt, sign, and
verify nothing. There is no key exchange, no TLS stack, no database (so no
PostgreSQL), and no pinned curve list to remove.

The one hash-like function is `er7-redact`'s pseudonym (FNV-1a). It is not
cryptographic, [SECURITY.md](../../../SECURITY.md) says so, and a quantum
computer changes nothing about that. Its weakness is a classical one.

## §16.2 Uses

"Later" means a forgery becomes possible once a large quantum computer
exists. "Now" means traffic recorded today could be read then. The project
owner is the maintainer (see [MAINTAINERS.md](../../../MAINTAINERS.md)).

| Use | Algorithm | Other end | At risk | Note |
| --- | --------- | --------- | ------- | ---- |
| Commit and tag signatures, [`allowed_signers`](../../../allowed_signers) | Ed25519 (SSH signature) | Anyone who verifies | Later | Long-lived. The file can list more than one key |
| OCI container release manifest signatures ([`spec/containerization-with-podman/images/`](../../containerization-with-podman/images/index.md) P7, `bin/container-sign`, `er7-container` namespace) | Ed25519 (SSH signature) | Anyone who verifies (`bin/container-verify`) | Later | Shares [`allowed_signers`](../../../allowed_signers) with commit and tag signatures |
| Debian `apt` repository signatures ([`spec/apt/`](../../apt/index.md), `er7-rust/apt`, `er7.asc` / `er7-redact.asc`, `82BF111F447042D14B08AF68D2724C1A0E3153FD`) | Ed25519, SHA-512 (OpenPGP v4) | `apt` on Debian and Ubuntu | Later | Long-lived (expires 2028-12-26). Replaced by republishing `er7-rust/apt` via `bin/cargo-dist-apt` and updating `/etc/apt/keyrings/er7.asc` |
| `git` over SSH to the three forges | See §16.3 | GitHub, GitLab, Codefloe | Host keys: later | Key exchange measured as hybrid |
| `git` and `gh` over HTTPS, GitHub private vulnerability reports | TLS | GitHub | **Now** | `github.com` and `api.github.com` refused the hybrid (§16.3). Tokens and unpublished reports cross these |
| Container builder and vulnerability-database pulls | TLS | `registry.fedoraproject.org`, `ghcr.io` | `ghcr.io`: **Now** (public images/DB); Fedora: No, as measured | `registry.fedoraproject.org` negotiated the hybrid; `ghcr.io` refused it (§16.3) |
| Cargo downloads and publishing | TLS | crates.io | No, as measured | Hybrid |
| Site dependencies | TLS | registry.npmjs.org | No, as measured | Hybrid (re-measured 2026-12-20) |
| Published site | TLS | GitHub Pages | No, as measured | Public content |
| Release attestations, [`publish.yml`](../../../.github/workflows/publish.yml) | Sigstore, classical signatures | GitHub | Later | Theirs |
| Trusted Publishing identity | Signed OIDC token | GitHub and crates.io | Later | Theirs; short-lived |
| Package integrity, lockfiles, SBOMs | SHA-256, SHA-512 | | No | |
| Security reports by encrypted mail | A key provided on request | Reporter | **Now**, if the key is RSA or elliptic curve | No key is published |
| Maintainer's backups, key storage, and account sign-in | Not recorded | | Not assessed | Outside this repository |

## §16.3 Measured

Re-measured on 2026-12-29 from one macOS machine, with OpenSSL 4.1.1 and
OpenSSH 10.6p2 (previous measurements: 2026-12-04 with OpenSSL 4.1.0,
2026-12-20 with OpenSSL 4.1.1). A result holds for that day and that
network path.

| Host | TLS 1.3 with `X25519MLKEM768` | SSH key exchange |
| ---- | ------------------------------ | ---------------- |
| `github.com` | Refused (2026-12-04, 2026-12-20, 2026-12-29) | `mlkem768x25519-sha256` |
| `api.github.com` | Refused (2026-12-04, 2026-12-20, 2026-12-29) | |
| `ghcr.io` | Refused (2026-12-29) | |
| `gitlab.com` | Negotiated | `mlkem768x25519-sha256` |
| `codefloe.com` | Negotiated | `mlkem768x25519-sha256` (was `sntrup761x25519-sha512@openssh.com` on 2026-12-04) |
| `crates.io`, `index.crates.io`, `static.crates.io` | Negotiated | |
| `static.rust-lang.org`, `docs.rs`, `er7-rust.github.io` | Negotiated | |
| `registry.npmjs.org` | Negotiated (refused and negotiated TLS 1.2 on 2026-12-04 and 2026-12-07; negotiated `X25519MLKEM768` on 2026-12-20 and 2026-12-29) | |
| `registry.fedoraproject.org` | Negotiated (2026-12-29) | |

To measure one host again:

```sh
openssl s_client -connect github.com:443 -tls1_3 -groups X25519MLKEM768 </dev/null 2>&1 | grep -i group
ssh -v -o BatchMode=yes git@github.com true 2>&1 | grep 'kex: algorithm'
```

CI runners' connections were not measured.

## §16.4 Cryptographic dependencies

No lockfile in the published crates' trees holds a cryptographic library.

| Package | Where | Why it is listed |
| ------- | ----- | ---------------- |
| `getrandom` | `er7-core/fuzz/Cargo.lock` only | Reads operating system randomness, reached through the fuzzing build tools. Not published |

[`bin/check-cryptography`](../../../bin/check-cryptography) reads
`Cargo.lock`, `er7-core/fuzz/Cargo.lock`, and the site's `demo/Cargo.lock`
and `pnpm-lock.yaml`, and
fails if one of them holds a package on its list that this table does not
name. CI runs it. It knows only the names on its list, so a library that is
not on the list passes: add the name when one is found.

Adding a row is a review, not a formality. Follow the
[guidance's rules](../index.md#rules): no cryptography of our own, and no
pinned key exchange groups.

## §16.5 Order of work

| Step | State on 2026-12-29 |
| ---- | ------------------- |
| Inventory | This page (updated 2026-12-29 with OCI container signing, container registry TLS, and fresh TLS/SSH measurements) |
| Upgrade | Nothing in the code to upgrade. The measured gaps are on other people's servers |
| Remove pinned curve lists | None found |
| Measure | §16.3 (re-measured 2026-12-29); not CI, not repeated automatically |
| Re-wrap long-lived keys and backups | Not assessed |
| Make signatures replaceable | [Rotation instructions](../../../MAINTAINERS.md#rotating-the-signing-key) and [release checks](../../trusted-publishing/index.md#77-authorizing-changes-to-the-signing-keys) require the preceding signer list to authorize each change. |
| Move signatures | Waits for Git, the forges, and crates.io |
| Review | Yearly, next by 2027-12-29, or when a dependency or a signing tool changes |

What is still open is in [tasks.md](../../../tasks.md).

---

HL7®, and FHIR® are the registered trademarks of Health Level Seven
International and their use of these trademarks does not constitute an
endorsement by HL7.
