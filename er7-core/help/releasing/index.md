[er7](../../index.md) → [help](../) → releasing

# Release checklist

A tick-box copy of [`AGENTS/release.md`](../../AGENTS/release.md), which
has the reasoning. Versioning rules are
[spec §14](../../spec/14-compatibility-and-versioning/index.md).

**This checklist is the readiness criteria [`GOVERNANCE.md`'s Release
authority](../../../GOVERNANCE.md#release-authority) refers to.** As of
2026-09-02, once the maintainer has scoped and named a release (what
changes, what version), an agent working in this repository may work
through §§1–4 below, decide the release meets them, and carry out §5
itself — the maintainer no longer has to tick every box personally before
the protected publish workflow runs. Scoping and naming the release in the
first place stays the maintainer's alone; see
[`AI_STATEMENT.md`](../../../AI_STATEMENT.md#6-human-oversight) for the full
disclosure.

## 1. Decide the version

- [ ] Classify the change against
  [spec §14.2](../../spec/14-compatibility-and-versioning/index.md).
- [ ] Did a public struct gain a field? All fields are `pub`, so that breaks
      struct literals — **breaking**.
- [ ] Did `Error` gain a variant? Callers match exhaustively — **breaking**.
- [ ] Assess any changes to CLI options, exit codes, or outline labels
      separately for [`er7-cli`](../../../er7-cli/spec/index.md).
- [ ] Did any rule in [spec §1.4](../../spec/01-purpose-and-scope/index.md)
  change
      what it guarantees? **Breaking**, even with an identical signature.

## 2. Check the repository

- [ ] `cargo test` — clean.
- [ ] `cargo clippy --all-targets -- -D warnings` — clean.
- [ ] `cargo fmt --check` — clean.
- [ ] `cargo rustdoc --lib -- -D warnings -D missing-docs` — clean.
- [ ] Every rule in §1.4 appears in the §13.1 coverage table; the only
      permitted gap is R24.
- [ ] Behaviour changed since the last release has a matching `spec/` edit.
- [ ] `spec/17-open-tasks/index.md`: shipped tasks deleted, "next task ID"
  correct.
- [ ] `spec/16-roadmap/index.md`: shipped items gone.
- [ ] `index.md`, `docs/**`, `examples/**` still read true.
- [ ] Every example still runs: `cargo build --examples`.

## 3. Set the version

- [ ] `Cargo.toml` — `version = "x.y.z"`.
- [ ] `spec/index.md` — "Applies to: er7-core x.y.z".
- [ ] `CITATION.cff` — if the description or authors changed.

## 4. Verify the package

- [ ] `cargo package --list` — shows `src/`, `Cargo.toml`, `README.md`,
      `LICENSE.md`, `index.md`, and nothing surprising.
- [ ] `cargo package --locked` — succeeds. This also confirms the crate
      builds with no dependencies (R25); the protected workflow repeats
      Cargo's publish dry-run against the normalized package.
- [ ] From the green CI run for this release commit, retain
      `er7-core-<version>-x86_64-unknown-linux-gnu.cdx.json` from the
      `cyclonedx-sboms` artifact. Attach that file if a GitHub Release is
      created; the `er7-fuzz` document is maintenance evidence, not an
      `er7` release SBOM (workspace spec §15).

## 5. Commit, tag, publish

- [ ] `git add -A && git commit -m "Release x.y.z"`
- [ ] `git tag -s er7-core-vx.y.z -m "Release x.y.z"` — put the release summary
      in the tag annotation; there is no CHANGELOG file. The tag
      must be signed, and the `er7-core-` prefix is required: `publish.yml`
      looks for the signed tag `<crate>-v<version>`.
- [ ] `git push && git push origin er7-core-vx.y.z`
- [ ] Dispatch `.github/workflows/publish.yml` with `operation=publish`,
      `crate=er7-core`, the exact version and full release-commit SHA, and the
      confirmation phrase `publish er7-core x.y.z`; approve the protected
      `release` environment and retain the successful run URL.

## 6. Afterwards

- [ ] <https://docs.rs/er7-core> built. A failure is almost always a doc-test or
      an intra-doc link.
- [ ] <https://crates.io/crates/er7-core> shows the right description, keywords,
      categories, and license.
- [ ] `spec/16-roadmap/index.md` updated if priorities moved.
