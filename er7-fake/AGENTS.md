# AGENTS.md

This is `er7-fake`, one crate of the `er7-rust` workspace. The workspace's
[`AGENTS.md`](../AGENTS.md) applies.

- The contract is [`spec/index.md`](spec/index.md) (rule IDs `F1–F5`).
  Change the spec first, then the tests, then the code.
- Test with `cargo test -p er7-fake`; lint with
  `cargo clippy -p er7-fake --all-targets -- -D warnings`.
- Synthetic data only.
