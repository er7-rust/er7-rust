[AGENTS.md](../AGENTS.md) → release

# Release

How a version gets cut and published. The versioning rules themselves are
[`spec/14-compatibility-and-versioning/index.md`](../spec/14-compatibility-and-versioning/index.md);
this file is the procedure. A tick-box copy is in
[`help/releasing/index.md`](../help/releasing/index.md).

## Deciding the version

Read [§14.2](../spec/14-compatibility-and-versioning/index.md) and classify
the change. The traps specific to this crate:

- **All tree fields are `pub`**, so adding a field to `Message`, `Segment`,
  `Field`, `Repetition`, `Component`, `Subcomponent`, `Separators`,
  `RenderOptions`, or `Path` breaks struct literals. Breaking.
- **`Error` is matched exhaustively**, so a new variant is breaking
  ([§11.3](../spec/11-error-handling/index.md)).
- **The CLI is versioned with the library**
  ([§12.5](../spec/12-command-line-interface/index.md)): removing an
  option, changing an exit code, or changing the outline's label format is
  breaking.
- **Changing what a rule guarantees** is breaking even if the signature is
  identical. Rule IDs are the unit of contract, not function names.

While the crate is `0.x`, Cargo treats `0.1.y → 0.2.0` as the breaking
bump.

## Before releasing

1. **The four checks are clean** ([`workflows.md`](workflows.md)).
2. **Every rule has a test.** Compare the rule index (`spec/01` §1.4)
   against the coverage table (`spec/13` §13.1); the only permitted gap is
   R24.
3. **The spec matches the code.** Any behaviour changed since the last
   release has a matching `spec/` edit.
4. **`spec/17-open-tasks/index.md` reflects reality.** Tasks that shipped
   are deleted; the "next task ID" line is right.
5. **`spec/16-roadmap/index.md` reflects reality.** Items that shipped are
   gone.
6. **The docs still read true** — `index.md`, `docs/**`, `examples/**`.
7. **`spec/index.md` states the version it applies to.**

## Releasing

```sh
# 1. Set the version
$EDITOR Cargo.toml                # version = "x.y.z"
$EDITOR spec/index.md             # "Applies to: er7-core x.y.z"
$EDITOR CITATION.cff              # if the description or authors changed

# 2. Verify
cargo test
cargo clippy --all-targets -- -D warnings
cargo fmt --check
cargo rustdoc --lib -- -D warnings -D missing-docs
cargo package --list              # Check what will ship

# 3. Build the normalized package
cargo package --locked

# 4. Commit and tag
git add -A
git commit -m "Release x.y.z"
git tag -s er7-core-vx.y.z -m "Release x.y.z"   # signed, and prefixed with the crate
git push && git push origin er7-core-vx.y.z

# 5. Publish through the protected, manual OIDC workflow
release_commit="$(git rev-parse HEAD)"
gh workflow run publish.yml -f operation=publish -f crate=er7-core \
  -f version=x.y.z -f commit="$release_commit" \
  -f confirmation='publish er7-core x.y.z'
```

Approve the `release` environment, then retain the successful workflow URL
as release evidence. The workflow repeats all checks and Cargo's publish
dry-run before it obtains a short-lived crates.io credential.

**Who may dispatch step 5.** Scoping and naming a release — what changes go
in it, what version number it gets — is the maintainer's decision alone,
unconditionally. Once he has made that decision, he may direct an AI
coding agent to judge whether the release is ready (steps 1-2 above,
`cargo package --list`, correct SemVer classification) and to dispatch the
protected publish workflow, without a further per-release checkpoint. See
[`GOVERNANCE.md`](../../GOVERNANCE.md)'s "Release authority" section for
the full policy, and [`AI_STATEMENT.md`](../../AI_STATEMENT.md) §5, §6,
and §11 for what oversight this still requires and what remains outside
it — deciding that this crate should release *at all* is not part of the
delegation.

## Checking what ships

`cargo package --list` should show `src/`, `Cargo.toml`, `README.md`,
`LICENSE.md`, and nothing surprising — matching `Cargo.toml`'s own
`include` list, which also ships `spec/**`, `examples/**`, `samples/**`,
and `index.md`. `samples/` ships because the integration tests
`include_str!` them; `target/` never does.

The published crate must build with **no network and no dependencies**
(R25). `cargo package --locked` verifies that locally, and the protected
workflow repeats Cargo's publish dry-run before authentication.

## After releasing

1. Confirm <https://docs.rs/er7-core> built. A docs.rs failure is almost always a
   doc-test or an intra-doc link, both of which
   `cargo rustdoc --lib -- -D warnings -D missing-docs` would have caught locally.
2. Confirm <https://crates.io/crates/er7-core> shows the right description,
   keywords, categories, and license.
3. Open the next cycle by editing
   [`spec/16-roadmap/index.md`](../spec/16-roadmap/index.md) if the
   priorities moved.

## No changelog file

The commit history is the changelog. Commit messages cite the spec section
they changed (`§6.2`) and the task they close (`T4`), which is what makes
the history readable without a second file to keep in sync. If a release
needs a summary, write it in the git tag annotation.
