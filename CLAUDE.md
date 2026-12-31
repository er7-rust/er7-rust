# CLAUDE.md

See **[AGENTS.md](AGENTS.md)** — that file holds the canonical agent
instructions for this workspace, and [`spec/`](spec/) holds the policy
genuinely shared by the crates. Keeping the guidance in one place
avoids the copies drifting apart.

If your change is specific to one crate, go straight to that crate's own
`CLAUDE.md` / `AGENTS.md` (`er7/`, `er7-core/`, `er7-redact/`,
`serde-er7/`, `er7-cli/`, `er7-fake/`) — this file
covers only the workspace as a whole.

Before finishing any change, run the four checks, either workspace-wide or
scoped to the crate you touched with `-p <crate>`:

```sh
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
cargo fmt --check
for c in er7 er7-core er7-redact serde-er7 er7-cli er7-fake; do
    cargo rustdoc --lib -p "$c" -- -D warnings -D missing-docs
done
```

The first command builds no optional feature of the `er7` facade, so it skips
that crate's feature tests. After changing the facade or what it re-exports,
also run `cargo test -p er7 --all-features`, as CI does.
