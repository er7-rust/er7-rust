# AGENTS.md

This is `er7-cli`, one crate of the `er7-rust` workspace. The workspace's
[`AGENTS.md`](../AGENTS.md) applies.

- The contract is [`spec/index.md`](spec/index.md) (rule IDs `C1–C6`).
  Change the spec first, then the tests, then the code.
- Test with `cargo test -p er7-cli`; lint with
  `cargo clippy -p er7-cli --all-targets -- -D warnings`.
- Synthetic data only.
