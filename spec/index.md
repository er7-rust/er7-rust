[er7-rust](../index.md) → spec

# Workspace-level specification

This is the **workspace root** of a Cargo monorepo. [`er7`](../er7/) is a
thin wrapper over [`er7-core`](../er7-core/), [`er7-redact`](../er7-redact/),
[`serde-er7`](../serde-er7/), [`er7-fake`](../er7-fake/), and
[`er7-cli`](../er7-cli/). The three original crates were each maintained separately in its own git
history before being merged in here, each still following its own
spec-driven development discipline in its own `spec/` directory.

This root `spec/` is **not** a replacement for those. It holds only the
policy that is genuinely shared across the crates, stated once so it
does not drift across restatements. Every behavioural rule, every
rule ID (`R<n>` for `er7`, `D<n>` for `er7-redact`, `S<n>` for
`serde-er7`), and every crate-specific guarantee still lives in that
crate's own `spec/index.md` — start there for anything about what a
specific crate does.

## Contents

| Section | Covers |
| ------- | ------ |
| [§1 Family policy](01-family-policy/index.md) | Dependency minimalism, the four build checks, spec-driven development, synthetic multilingual fixtures, workspace path dependencies, and CI verification of the crates.io package artifacts |
| [§2 Rust MSRV: N-2](rust-msrv-n-minus-2/index.md) | The shared minimum supported Rust version — current stable minus two releases — why the window is that wide, and what an MSRV bump implies for a release |
| [§3 Promotion](promote/index.md) | How the family reaches HL7® and Rust professionals: the channels, what each one's rules are, a ninety-day sequence, message templates, and the etiquette that keeps the project welcome in professional communities |
| [§4 HL7® trademarks and fair use](hl7-trademarks-fair-use/index.md) | What HL7 International's fair-use terms require, what counts as a "page" in a repository, where the ® goes and where it deliberately does not, and the check that enforces it |
| [§5 Professionalization](professionalization/index.md) | What "professional" means here and the nine rules that bind the maintainer to it — verified plans, accurate special files, self-declared gaps as promises, CI enforcing what documents claim, trademark discipline, plain-language patient-data answers, conduct, family harmonization, gated outreach — with a dated status table |
| [§6 Free open source funding](free-open-source-funding/index.md) | The checklist behind `.github/FUNDING.yml` and `CONTRIBUTING.md`'s "Money" section — what got set up, and what was checked and found genuinely unavailable rather than skipped |
| [§7 Trusted Publishing](trusted-publishing/index.md) | The current forge/destination support matrix, correction of the source-mirror/publisher distinction, and the explicit governance choice required before moving releases to OIDC |
| [§8 Dependabot](dependabot/index.md) | Repository-level security updates, and the `.github/dependabot.yml` manifests behind scheduled alerts — with a deliberate `open-pull-requests-limit: 0` so version updates stay a security posture, not a treadmill |
| [§9 Serial comma](serial-comma/index.md) | English-language prose in this workspace uses the serial (Oxford) comma |
| [§10 `llms.json` and `llms.txt`](llms-json-and-llms-txt/index.md) | Curated, machine-readable maps for a language model to read without crawling: repo-relative at the workspace root, absolute-URL at the published site's own root |
| [§11 Agent skills](agent-skills/index.md) | The two packaged Claude Code Skills published as top-level folders, one per audience — `er7-skill` for using the crates, `er7-rust-maintainer-skill` for changing this repository — and why they are two, not one |
| [§12 Node current version](node-current-version/index.md) | The Node.js floor for `er7-rust.github.io`, the only JavaScript project in this workspace — pinned to the current major release wherever a file already names one: CI, `package.json`'s `engines`, and local dev tool-version files |
| [§13 Monorepo GitHub Pages](monorepo-github-pages/index.md) | How `er7-rust.github.io/`, a subdirectory of this monorepo, reaches the separate, read-only `er7-rust/er7-rust.github.io` repository that actually serves the live site — `make github-pages`'s `git subtree push`, never hand-edited in the sibling repo directly |
| [§14 Special files for public repos](special-files-for-public-repos/index.md) | The canonical list of top-level markdown special files this repository carries, synced against the sibling `fhir-rust` repository's own copy, and the status table confirming each one exists |
| [§15 Software bills of materials](software-bills-of-materials/index.md) | CycloneDX format and generator pins, separate release and fuzz inventories, explicit target scope, semantic validation against Cargo metadata, CI retention, and the boundary between an inventory and provenance |
| [§16 Cryptography inventory](post-quantum-cryptography/inventory/index.md) | Where this workspace relies on cryptography, which connections negotiated a post-quantum hybrid when measured, and the check on lockfiles, following the [post-quantum cryptography guidance](post-quantum-cryptography/index.md) |
| [§17 Test and local CI optimizations](tests/optimizations/index.md) | Tiered local CI (`bin/ci-local`), changed-file scoping (`bin/ci-changes`), `nextest` `smoke` profile, wrapper sanitization, multi-mirror `pre-push` stamp deduplication, measured timings, and what stays deferred to hosted CI |
| [§18 Homebrew](homebrew/index.md) | The `er7` formula: tap, generator, publishing steps, and why plain `brew install er7` is not yet possible |
| [§19 apt](apt/index.md) | Debian packages for `er7` and `er7-redact`, their `libc6` dependency, and the signed repository |
| [§20 winget](winget/index.md) | The `er7` package for Windows: archives, manifest generator, and publishing steps |
| [§21 Podman containers](containerization-with-podman/images/index.md) | The `er7` and `er7-redact` `FROM scratch` OCI images, rootless Podman scripts, supply-chain inventory, and independence verification, following the [Podman containerization guidance](containerization-with-podman/index.md) |
| [§22 `cargo-dist`](cargo-dist/index.md) | Prebuilt archives, shell and PowerShell installers, and `cargo-binstall` metadata for `er7-cli` and `er7-redact`, built inside the hardened release workflow |
| [§23 Chocolatey](chocolatey/index.md) | The `er7` Chocolatey package for Windows: archives, `.nuspec` and install script generator, Windows CI verification, and publishing steps |
| [§24 Scoop](scoop/index.md) | The `er7` Scoop manifest for Windows: archives, `er7.json` generator, Windows CI verification, bucket layout, and publishing steps |
| [§25 Rust checked arithmetic](rust-checked-arithmetic/index.md) | No panicking, wrapping, or saturating arithmetic, and no invented fallbacks, in production code; `bin/check-arithmetic` enforces RCA-ENF-5 |

## What belongs here vs. in a crate's own spec

| Here (workspace-level) | Crate's own `spec/` |
| ----------------------- | -------------------- |
| "Why this family keeps dependencies minimal" | "Why `er7-redact` has exactly one dependency, and what it is" |
| "What the four checks are and why they run" | Rule IDs for behaviour those checks enforce |
| "What spec-driven development means, generically" | This crate's own section map and rule index |
| "Never commit real patient data" | Crate-specific safety consequences (e.g. what a redaction crate must never do with a report) |
| "The MSRV is current stable minus two" | The `rust-version` value that crate's `Cargo.toml` actually declares |

If you are about to write something that is true of one crate but not
necessarily the other two, it belongs in that crate's own `spec/`, not
here.

---

HL7®, and FHIR® are the registered trademarks of Health Level Seven
International and their use of these trademarks does not constitute an
endorsement by HL7.
