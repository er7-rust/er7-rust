[er7-rust](../../index.md) → [spec](../index.md) → trusted publishing

# §7 Trusted Publishing

Trusted Publishing is a secure way to publish Rust crates from supported
CI/CD platforms without manually managing API tokens. It uses OpenID
Connect (OIDC) to verify that a workflow is running from a configured
repository, then provides a short-lived token for publishing.

Instead of storing a long-lived API token, Trusted Publishing allows the
selected release workflow to authenticate directly with crates.io using a
cryptographically signed token that proves the workflow's identity.

The project adopted Trusted Publishing on 2026-11-20 after explicitly
changing the release-authority rule described below. Support on source-code
mirrors is not a prerequisite: crates are published once to crates.io, not
once per forge.

## §7.1 The release-authority prerequisite

Recorded 2026-08-28, while propagating this intent into
[`MAINTAINERS.md`](../../MAINTAINERS.md) and
[`SECURITY.md`](../../SECURITY.md): Trusted Publishing authenticates a
*CI workflow run* to crates.io. It has no meaning for `cargo publish` run
locally, at a terminal, which is what actually happens in this workspace
today — [`GOVERNANCE.md`](../../GOVERNANCE.md) states it as a rule, not
a habit.

Adopting Trusted Publishing as it exists today would therefore mean
moving the publish step into a CI job first — a governance change, not
a credential swap. This section's stated intent is not withdrawn by that
finding; it is a real prerequisite the original intent did not name, so that
whoever picks this up next does not have to rediscover it before
deciding whether the governance change is one this project actually
wants to make, separately from wanting the credential improvement.

**Updated 2026-09-02: this gap did not close, though a related one
did.** [`GOVERNANCE.md`](../../GOVERNANCE.md) now lets the maintainer
direct an AI coding agent to run `cargo publish` for a release he has
decided on, rather than only ever typing it himself. That is not the
change this section is about: an agent running the command locally, on
the maintainer's own machine, on his direction, is still not a CI
workflow authenticating to crates.io over OIDC — the distinction this
section draws (local terminal vs. CI job) survives unchanged; only which
hands are allowed at the local terminal has widened. Trusted
Publishing's actual prerequisite is still open.

**Updated again, later the same day: which hands widened further, the
distinction did not.** [`GOVERNANCE.md`](../../GOVERNANCE.md) now also
lets an agent working in this repository decide that a specific,
already-scoped release is ready to publish: for `er7` and `er7-redact`,
it may work through the readiness checklist each crate's own
`help/releasing/index.md` states (`serde-er7` has no checklist of its
own yet — its release still leans on the four checks and
`cargo package --list` directly), decide the release meets it, and carry
out the publish step itself — the
maintainer no longer has to tick every box personally before
`cargo publish` runs. That is still a decision made locally, by whoever
the maintainer has directed, against this project's own stated criteria —
not a CI workflow's own judgment, and not authenticated to crates.io by
anything but the same long-lived token this section is about in the first
place. Trusted Publishing's prerequisite — moving the publish step into
an authenticated CI job — is unaffected by either widening and remains
exactly as open as §7.1 originally found it.

## §7.2 Support matrix re-evaluation and decision

Re-evaluated 2026-11-19 against the crates.io team's current
[documentation](https://crates.io/docs/trusted-publishing) and
[development update](https://blog.rust-lang.org/2026/01/21/crates-io-development-update/):

| Surface | Current status | Relevance here |
| ------- | -------------- | -------------- |
| GitHub Actions | Supported | GitHub is the canonical repository and already runs this workspace's CI. |
| GitLab.com CI/CD | Supported in public beta | The GitLab repository is a source mirror; it does not need a second publishing job. |
| Codefloe/Forgejo | Not supported by crates.io | The Codefloe repository is also a source mirror, so this does not prevent a GitHub release job from eliminating the crates.io API token. |
| crates.io | Supported destination | This is the only package registry to which the workspace's Rust crates publish. |
| npm | Not a release destination | The website's private JavaScript dependencies are build inputs; this project does not publish an npm package. |

The previous requirement that every mirror support Trusted Publishing was
therefore based on a false equivalence between *mirroring source* and
*publishing a package*. A GitHub-only release authority would remove the
long-lived crates.io token; no corresponding token is needed by either
mirror.

The governance choice was:

1. Keep publishing locally and accept the long-lived maintainer token; or
2. amend [`GOVERNANCE.md`](../../GOVERNANCE.md) to permit a manually
   dispatched GitHub Actions release job for one maintainer-scoped crate,
   version, and commit, protected by a release environment, with OIDC as
   its only crates.io credential.

Option 2 was selected 2026-11-19. It preserves the existing
rule that no push, merge, tag, or schedule autonomously publishes, while
removing a credential that remains useful between releases.

## §7.3 Activation and verification

The repository side is implemented in
[`.github/workflows/publish.yml`](../../.github/workflows/publish.yml).
The workflow has only a manual trigger; requires an exact crate, manifest
version, full commit SHA, operation, and matching confirmation phrase;
offers a verification operation that proves OIDC without publishing;
requires the commit to be signed and reachable from `main`; repeats the
four checks and package verification; obtains a short-lived token only
after those checks; and publishes exactly one crate only when the publish
operation was explicitly selected. A publish also requires the signed tag
`<crate>-v<version>` to exist and to name that commit, because published
documentation links to it. Third-party action code in this
privileged path is pinned to immutable commits.

GitHub environment `release` was created 2026-11-19 with `main`'s protected
branch policy and Joel Parker Henderson as required reviewer. The workflow
is configured on crates.io for all three crates as
`er7-rust/er7-rust`, `publish.yml`, environment `release` (configuration
IDs 35314, 35315, and 35316). Three non-publishing hosted runs proved the
complete protected path, including token exchange and automatic
revocation:

- [`er7`](https://github.com/er7-rust/er7-rust/actions/runs/44564934519)
- [`er7-redact`](https://github.com/er7-rust/er7-rust/actions/runs/44564934596)
- [`serde-er7`](https://github.com/er7-rust/er7-rust/actions/runs/44564934930)

The owner enabled crates.io's Trusted-Publishing-only mode for all three
crates on 2026-11-20. The public crate records independently reported
`trustpub_only: true` for `er7`, `er7-redact`, and `serde-er7`; publishing
with an API token is therefore rejected rather than merely discouraged.
`cargo logout` then removed the legacy token from the maintainer's local
Cargo credential file.

The active release path is now only the protected manual workflow. A
release operator dispatches `publish.yml` with one exact crate, version,
full signed commit SHA, and the matching confirmation phrase. The workflow
repeats the checks and package dry-run in its `build` job, before the
protected `release` environment can issue a short-lived OIDC credential. No push, tag,
schedule, or other workflow completion can publish a crate.

## §7.4 Building is separate from publishing

Recorded by the 2026-12-22 audit (`docs/audits/2026-12-22.md`, folded into [`tasks.md`](../../tasks.md#audit-2026-12-22-commit-82456ec) and removed),
finding 3. `publish.yml` used to have one job, which held `id-token: write`
while it ran `cargo test`, `cargo clippy`, and `cargo install
cargo-cyclonedx`. Those run third-party code, which could have requested the
crates.io token itself. The environment approval came before the job started,
so it did not prevent this.

There are now two jobs:

1. **Build**, without `id-token` or the `release` environment: validate the
   inputs, run the checks, package the crate, generate the SBOM, and upload
   both with their checksums.
2. **Publish**, with the `release` environment and `id-token`: check the
   checksums, package the release commit again and require the same bytes,
   attest, exchange the token, and publish. It compiles nothing, and installs
   nothing but the Rust toolchain.

Approval is now asked for after the build has passed. The three hosted proofs
in §7.3 are of the earlier single job.

The `er7-cli` 0.2.0 [run of
2026-12-24](https://github.com/er7-rust/er7-rust/actions/runs/51356107428)
passed the build job, the checksum and same-bytes checks, attestation, and the
token exchange. crates.io then refused the upload (§7.5).

**Done 2026-12-24:** the `er7` 0.7.0 [run](https://github.com/er7-rust/er7-rust/actions/runs/51600170880)
passed through both jobs and published the crate.

## §7.5 Each new crate needs its own configuration

`er7-core`, `er7-cli`, and `er7-fake` were first published on 2026-12-22 by
hand. On 2026-12-24 crates.io refused `er7-cli` 0.2.0 with "The provided access
token is not valid for crate `er7-cli`"; the configuration was then added, and
the crate was published (`trustpub_only: true`). On 2026-12-26 the
configuration was added for `er7-core`, [`er7-core` 0.1.1](https://github.com/er7-rust/er7-rust/actions/runs/52004294247)
published through `publish.yml`, and on 2026-12-27 `trustpub_only: true` was
enabled on `er7-core` as well. `er7-fake` still needs its configuration and
`trustpub_only` toggle before its next release.

After the first publication of a new crate, the owner adds the configuration
in the crate's settings on crates.io: `er7-rust/er7-rust`, `publish.yml`,
environment `release`. Then the owner turns on Trusted-Publishing-only mode.

**A `verify` run does not show that this was done.** The token exchange
succeeds if any crate trusts the workflow, as it did in the refused run. Only a
publication, or the crate's settings page, shows it for one crate.

## §7.6 Publish workspace dependencies before dependent sibling crates

When a release bumps a crate alongside a sibling crate in this workspace that
depends on it (for example, `er7-core` ahead of `serde-er7`, or `er7-cli` and
`er7-redact` ahead of the `er7` facade), publish the dependency and wait for it
to appear in the crates.io index before dispatching `publish.yml` for the
dependent crate. `publish.yml` packages the crate in `build` and repackages the
same commit in `publish`, requiring identical `.crate` bytes. On 2026-12-26
[`serde-er7` 0.7.1](https://github.com/er7-rust/er7-rust/actions/runs/52004308153)
ran `build` before `er7-core` 0.1.1 was in the crates.io index and `publish`
seven seconds after `er7-core` 0.1.1 landed; Cargo embedded the new registry
entry in the repackaged `Cargo.lock`, tripping the same-bytes check before any
token exchange. A fresh dispatch ([`52018110304`](https://github.com/er7-rust/er7-rust/actions/runs/52018110304))
after `er7-core` 0.1.1 was indexed passed both jobs and published `serde-er7`
0.7.1.

## §7.7 Authorizing changes to the signing keys

Use the first committed `allowed_signers` at
`ed5b284c3ff3ba30a370ee3558f17bd714512a9a` as the reviewed starting
point. Its signing key matches the fingerprint in
[MAINTAINERS.md](../../MAINTAINERS.md#rotating-the-signing-key).
Changing this starting point requires independent maintainer review.

Before trusting a signer list, [the checker](../../bin/check-release-signers)
walks changes to that path along the selected revision's first-parent
history. Each change must have an SSH signature accepted by the preceding
list. For a merge, the merge commit authorizes any difference from its
first parent. Reject missing history, deletion, symlinks, and unsigned
changes, even if a later commit restores the file. Read the regular file
from Git objects throughout. Use Git's signature verification and its
support for time limits on keys.

For both operations, `publish.yml` uses the checker from the workflow's
revision on `main`. Verify the selected release commit against its
authenticated list. For publication, also verify the tag against that
list and require it to name the selected commit. Keep GitHub verification,
CI and protected approval as separate requirements. For prebuilt binaries,
`release.yml` authenticates the list at its checkout of `main` before
using it for the signed tag, including rebuilds of older tags.

Run `bin/check-release-signers-selftest` offline with disposable keys.
Exercise the two-step rotation, rejected changes, merge history and
commit and tag checks without using a maintainer key.
