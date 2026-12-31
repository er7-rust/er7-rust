[er7-rust](../../../index.md) → [spec](../../index.md) → test and local CI optimizations

# §17 Test and local CI optimizations

This section specifies the tiered local verification workflow, changed-file scoping, wrapper sanitization, and multi-mirror pre-push deduplication for the `er7-rust` workspace.

None of these optimizations weaken any gate: `-D warnings` remains enabled on Clippy and rustdoc, `overflow-checks = true` remains enabled in `[profile.release]`, `retries = 0` remains enforced in every `cargo-nextest` profile (`.config/nextest.toml`), and the repository's trademark, cryptography, site-example, and SBOM checks remain unchanged.

## §17.1 Architecture

| Component | Path | Responsibility |
| --- | --- | --- |
| Nextest profiles | [`.config/nextest.toml`](../../../.config/nextest.toml) | Keeps `retries = 0` on `default` and `ci`; adds `smoke` (`retries = 0`, `fail-fast = true`, `status-level = "fail"`, `final-status-level = "slow"`). |
| Change classifier | [`bin/ci-changes`](../../../bin/ci-changes) | Classifies changed files (`--stdin`, `--base REF`, or working tree plus untracked) into `rust`, `crates`, `docs`, `site`, `demo`, `scripts`, `ci`, and `benches`. |
| Tiered local runner | [`bin/ci-local`](../../../bin/ci-local) | Runs `--smoke` (default), `--changed [BASE]`, `--fast`, or `--full`, with `--list`, `--keep-going`, `CARGO_NEXTEST=0`, and clean-room wrapper sanitization (`CI_KEEP_CACHE=1` opt-out). |
| Self-test suite | [`bin/test-ci-local`](../../../bin/test-ci-local) | Verifies `bin/ci-changes`, `bin/ci-local --list`, docs-only zero-Cargo skipping, wrapper sanitization, and multi-mirror `.githooks/pre-push` stamp deduplication in isolated temporary repositories. |
| Pre-push hook and installer | [`.githooks/pre-push`](../../../.githooks/pre-push), [`bin/install-hooks`](../../../bin/install-hooks) | Configures `core.hooksPath` to `.githooks` and deduplicates multi-mirror pushes via `$(git rev-parse --git-dir)/ci-local-pre-push.stamp`. |
| Make targets | [`Makefile`](../../../Makefile) | Exposes `smoke`, `test-changed`, `ci-fast`, `test-ci-local`, and `install-hooks` without altering existing targets. |

## §17.2 Changed-file classification (`bin/ci-changes`)

`bin/ci-changes` accepts `--stdin`, `--base REF`, or inspects the working tree, index, and untracked files by default. A `--base` that names no commit is an error (exit 2), and a renamed file counts under both its old and new paths. Output is emitted in `--format=env` (for shell evaluation) or `--format=human`.

1. **Workspace dependency fan-out.** A Rust, sample, or crate-spec change in `er7-core/` selects the entire workspace.
2. **Package selection outside pure docs.**
   - The `er7` facade selects itself. Changes in `serde-er7` or `er7-cli` include the facade.
   - Changes in `er7-fake` also select `er7-cli` and `er7`.
   - Changes in `er7-redact` also select `er7-redact-bench` and `er7`.
   - Changes in `er7-bench/` or `er7-redact-bench/` (outside pure docs) select `-p er7-bench` or `-p er7-redact-bench` and set `benches=true`.
   - Changes to root `Cargo.toml`, `Cargo.lock`, `clippy.toml`, `rust-toolchain.toml`, `.config/nextest.toml`, or `.cargo/*` set `rust=true` and `crates='all'`.
   - Tests include `docs/cli-paths/` and `docs/redaction-review/`, so a change to the first selects `er7-cli` and a change to the second selects `er7-redact`, both with `docs=true`.
   - Changes to `er7-rust.github.io/demo/*` or `er7-rust.github.io/src/lib/query.ts` set `site=true` and `demo=true` (while keeping `rust=false` so root-workspace crates are not rebuilt unnecessarily).
3. **Zero-Cargo non-Rust changes.** Changes restricted to top-level Markdown, `docs/` (other than the two tested tutorials above), `spec/`, `help/`, `llms.txt`, `llms.json`, skill folders, per-crate `docs/`/`AGENTS/`/`index.md`/`README.md`/`SECURITY.md`, non-demo `er7-rust.github.io/` files (`site=true`, `demo=false`), `bin/`, `Makefile`, `.githooks/` (`scripts=true`), or `.github/`/`deny.toml`/`dist-workspace.toml` (`ci=true`) keep `rust=false`, `demo=false`, and `crates=''`. In `bin/ci-local --changed`, `rust=false` with `demo=false` executes zero Cargo invocations, including version probes. This includes indirect Cargo calls from `dist plan`. Run the static distribution checks with `--skip-plan` when `rust=false`. The self-test counts calls with a discoverable nextest executable and simulates the Cargo metadata probe from `dist plan`.

## §17.3 Tiered local runner (`bin/ci-local`)

### Modes and ordering

Checks always run cheap-first and fail-fast unless `--keep-going` is supplied:

1. **`--smoke` (default):**
   - `bin/check-trademarks` (when docs, site, Rust, scripts, or CI scope applies)
   - `bin/check-links` checks relative links in tracked Markdown files (same scopes).
     Both the target and every symbolic link on the way to it must exist in
     a clean checkout. A directory counts if it contains a tracked file.
     A Markdown fragment must name a heading or anchor, using the tracked
     `README.md` for a directory.
   - `bin/check-cryptography` (when Rust, CI, or site scope applies)
   - `bin/check-arithmetic` (when Rust, site, scripts, or CI scope applies)
   - `bin/check-benchmarks` (same scopes as `check-links`)
   - `bin/adoption-selftest` (offline registry fixtures when scripts or CI scope applies)
   - `bin/check-release-signers-selftest` (disposable Git repositories and keys when scripts or CI scope applies, including `allowed_signers` changes)
   - `bin/homebrew-formula-selftest --skip-notices`, `bin/winget-manifest-selftest`, `bin/choco-package-selftest`, and `bin/scoop-manifest-selftest` check local archives for script or CI changes. Hosted CI also checks the notices, which require Cargo metadata.
   - `bin/test-coverage-selftest` and `bin/check-packaged-consumer-selftest` (offline fixtures for script or CI changes, and before a full Rust run). They invoke neither Cargo nor the coverage driver.
   - `bin/test-ci-local` (when scripts or CI scope applies, guarded against recursion)
   - `cargo fmt --all -- --check` (only when `rust=true`)
   - Single-pass `cargo clippy --locked <crate-args> --all-targets -- -D warnings` (only when `rust=true`)
   - `cargo nextest run --locked --profile smoke --lib <crate-args>` (falling back to `cargo test --locked --lib <crate-args>` when `CARGO_NEXTEST=0` or `cargo-nextest` is unavailable; only when `rust=true`)
   - Empty nextest runs fail unless all selected packages are benchmark crates or, for `--lib` only, the re-export facade. The facade has integration tests.
   - When `demo=true` (a `--changed` run touching `er7-rust.github.io/demo/*` or `er7-rust.github.io/src/lib/query.ts`, or an unscoped `--fast`/`--full` run), also run `cargo fmt --manifest-path er7-rust.github.io/demo/Cargo.toml --all -- --check` and `cargo clippy --manifest-path er7-rust.github.io/demo/Cargo.toml --locked --all-targets -- -D warnings`.
2. **`--changed [BASE]`:** Evaluates `bin/ci-changes` (with optional `BASE`) and runs the selected tier scoped to the affected crates and domains. Non-Rust changes still run the applicable script and site checks.
3. **`--fast`:** Runs everything in `--smoke`, plus `cargo nextest run --locked --profile ci <crate-args>` (all unit and integration test binaries), `cargo test --locked --doc <crate-args>`, `cargo rustdoc --locked -p <pkg> --lib -- -D warnings -D missing-docs` for each selected published crate (`er7`, `er7-core`, `serde-er7`, `er7-redact`, `er7-cli`, `er7-fake`), `pnpm demo` when `demo=true`, and `pnpm check` in `er7-rust.github.io/` when `site=true`.
4. **`--full`:** Runs everything in `--fast`, plus `cargo clippy --locked <crate-args> --all-targets --all-features -- -D warnings`, `cargo package --locked -p er7 -p er7-core -p er7-redact -p serde-er7 -p er7-fake -p er7-cli`, `bin/check-packaged-consumer`, `bin/check-site-examples`, `bin/test-coverage` (when `cargo-llvm-cov` is installed), and `pnpm build` in `er7-rust.github.io/` when `site=true`. For `--changed --full` with `rust=false` and `demo=false`, use `pnpm build:static` to prerender without rebuilding the Rust demo. The unscoped full run, `demo=true` runs, and both hosted site builds always compile and test the demo.

The [coverage gate](../../01-family-policy/index.md#12-the-four-checks)
checks complete merged line records for every expected source module.
Invalid or incomplete reports fail without printing percentages.

### Clean-room wrapper sanitization

By default, `bin/ci-local` clears ambient compiler/runner wrappers (`RUSTC_WRAPPER`, `RUSTC_WORKSPACE_WRAPPER`, `CARGO_BUILD_RUSTC_WRAPPER`, `CARGO_BUILD_RUSTC_WORKSPACE_WRAPPER`, `CARGO_BUILD_RUSTDOC`, `RUSTDOC`, `CC_KNOWN_WRAPPER_CUSTOM`, `CARGO_TARGET_*_RUNNER` values referencing `kache`, `HOST_CC`/`HOST_CXX` values referencing `kache`, and `kache` shim directories on `PATH`) so local timing and execution match clean-room builds. Set `CI_KEEP_CACHE=1` to preserve ambient wrapper settings.

### VS Code contributor checks

The parser launch uses full debug information and clears Cargo's compiler
wrappers for this build so cached source paths do not displace breakpoints.
The strict Clippy task keeps warnings fatal and hides progress updates so
the Rust problem matcher receives complete diagnostics. Reporting tasks
print compiler and host details and run the CLI on the shared synthetic
sample. See the [VS Code walkthrough](../../../.vscode/README.md).

## §17.4 Multi-mirror `pre-push` deduplication

`origin` pushes to three remotes (`github.com`, `gitlab.com`, and `codefloe.com`), so Git invokes `.githooks/pre-push` three times per `git push origin main`. To avoid repeating the full local run three times for the same revision:

- The hook computes `stamp_key` from `HEAD`, `CI_PRE_PUSH_MODE` (`smoke`, `changed`, `fast`, `full`, or `off`; default `smoke`), and a checksum of `git status --porcelain --untracked-files=all` plus tracked diffs (and a distinct `dry-run` suffix when `CI_PRE_PUSH_DRY_RUN=1`).
- After the first mirror passes, it writes `stamp_key` to `$(git rev-parse --git-dir)/ci-local-pre-push.stamp`. Subsequent mirror invocations with the same key skip execution cleanly.
- In `changed` mode without `CI_PRE_PUSH_BASE`, the base is the remote commit Git names on standard input. Without exactly one known commit there (a new branch, a deletion, several refs), the hook runs `--smoke` on everything. The base is part of `stamp_key`, as is the content of untracked files.
- The hook and `bin/test-ci-local` unset Git's repository variables (`git rev-parse --local-env-vars`): Git exports `GIT_DIR` to hooks in a linked worktree, and it would redirect the self-test's temporary repositories onto the real one.
- `CI_PRE_PUSH_NO_CACHE=1` bypasses reading the stamp file and forces a fresh run.
- `CI_PRE_PUSH_DRY_RUN=1` prints the command that would run and tests dry-run deduplication without touching the real-mode stamp.

## §17.5 Measured timings

Measured locally on `aarch64-apple-darwin` (`rustc 1.100.1`, `cargo-nextest 0.9.149`) with warm incremental `target/` artifacts using `/usr/bin/time -p`:

| Command / Mode | Scope | Wall (`real`) | `user` | `sys` | Notes |
| --- | --- | --- | --- | --- | --- |
| Baseline `cargo test --locked --workspace` (ambient `kache` env) | 359 tests + 105 doctests across 5 crates | `1.72s` | `1.13s` | `0.67s` | Includes integration binaries and doctests |
| Baseline `cargo clippy --locked --workspace --all-targets --all-features -- -D warnings` (ambient `kache` env) | All 5 workspace crates | `1.83s` | `1.33s` | `0.66s` | Combined baseline (`test` + `clippy`): `3.55s` wall, `2.46s` user, `1.33s` sys |
| Baseline `cargo test --locked --workspace` (clean-room, no `kache`) | 359 tests + 105 doctests across 5 crates | `1.18s` | `1.17s` | `0.66s` | Removing `kache` runner removes per-process wrapper overhead |
| Baseline `cargo clippy --locked --workspace --all-targets --all-features -- -D warnings` (clean-room, no `kache`) | All 5 workspace crates | `0.57s` | `0.51s` | `0.13s` | Combined clean-room baseline: `1.75s` wall |
| `bin/ci-local --smoke` (clean-room, warm, nextest `smoke` `--lib`) | Trademarks, cryptography, `test-ci-local`, `fmt`, single-pass `clippy`, 212 `--lib` unit tests | `1.73s` | `1.60s` | `1.14s` | Run 1 (`2.12s` wall) warmed `smoke` profile; run 2 `1.73s` wall (includes `bin/test-ci-local` and `fmt` in addition to `clippy` + tests) |
| `CARGO_NEXTEST=0 bin/ci-local --smoke` (clean-room, warm, `cargo test --lib`) | Same as `--smoke` using `cargo test --lib` | `1.34s` | `0.71s` | `0.52s` | Lower process-spawn overhead for fast `--lib` suites on macOS |
| `bin/ci-local --fast` (clean-room, warm) | `--smoke` plus 359 nextest tests, 105 doctests, 3 `rustdoc` checks, `pnpm check` | `6.92s` | `13.15s` | `5.97s` | Covers local PR-readiness checks |

Notice that `bin/ci-local --smoke` covers six checks (`check-trademarks`, `check-cryptography`, `test-ci-local`, `cargo fmt`, single-pass `cargo clippy`, and 212 `--lib` unit tests) in `1.73s` wall (`1.34s` with `CARGO_NEXTEST=0`), compared with `3.55s` wall for the baseline `cargo test` + `cargo clippy` pair alone under the ambient `kache` wrapper.

## §17.6 What stays deferred

To keep the default `--smoke` loop under two seconds, the following checks are deliberately deferred:

- **Deferred to `--fast` (and hosted CI):** integration test binaries (`tests/main.rs`), rustdoc doctests (`cargo test --doc`), `cargo rustdoc --lib -- -D warnings -D missing-docs` across published crates, and `pnpm check` on `er7-rust.github.io/`.
- **Deferred to `--full` (and hosted CI):** `cargo clippy --all-features`, `cargo package --locked`, `bin/check-packaged-consumer`, `bin/check-site-examples`, `bin/test-coverage` (`cargo-llvm-cov` merged LCOV 100% source-line check), and `pnpm build` on `er7-rust.github.io/`.
- **Deferred to hosted CI (`.github/workflows/ci.yml` and `audit.yml`):** Windows CLI integration tests (`windows-latest`), MSRV N-2 check (`er7/Cargo.toml` `rust-version`, runnable locally via `make ci-minimum-supported-rust-version`), nightly `er7-core/fuzz/` build and smoke runs, `cargo-deny` advisory/license/source audits, `cargo-cyclonedx` SBOM generation and `bin/check-sboms`, and Criterion benchmarks (`make test-benchmarks`).

---

HL7®, and FHIR® are the registered trademarks of Health Level Seven
International and their use of these trademarks does not constitute an
endorsement by HL7.
