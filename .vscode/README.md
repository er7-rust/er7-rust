# VS Code workspace

Open the repository root. Install the recommended extensions
(`rust-lang.rust-analyzer`, `vadimcn.vscode-lldb`).

- **Fixtures are read-only.** `er7-core/samples/*.er7` and
  `er7-redact/samples/*.er7` hold bare-CR wire bytes; a normal editor save
  can rewrite them as CRLF or add a final newline, and the round-trip tests
  then fail. Change them intentionally with a byte-aware editor.
- **Tasks** (*Tasks: Run Task*; *Run Test Task* runs the workspace tests):
  workspace tests, the parser round-trip contract, strict Clippy, fmt, the
  `-D missing-docs` rustdoc checks, and the site check/build.
- **Debugging.** *Debug parser with synthetic message* (F5, CodeLLDB on
  macOS/Linux) builds `er7-cli` with `profile.dev.debug="full"` so `parse`
  shows its locals. It clears compiler wrappers for this debug build to
  preserve source paths. Set a breakpoint on `let name = segment_name(first);`
  in [parse.rs](../er7-core/src/parse.rs), press F5, and inspect `first`.
  It should start with `MSH` and contain `SYNTHETIC`. Continue to see the
  outline of `er7-core/samples/multilingual.er7`. Windows MSVC debugging
  remains unverified.
- **Fuzzing** is a separate workspace: open `er7-core/fuzz` for it.

On macOS 27.2.1 the LLDB bundled with CodeLLDB 1.11.4 crashed while
loading debug symbols. If you see the same crash and have Xcode installed,
set `lldb.library` in your local VS Code settings to
`/Applications/Xcode.app/Contents/SharedFrameworks/LLDB.framework/LLDB`.
With this setting the debugger showed the string under `first.data_ptr`
even when the Python visualizers were unavailable.

## Reproduce a bug with synthetic data

From a fresh checkout, open the workspace root. Use **Tasks → Run Task**
for each command below.

1. Run **test: parser round-trip contract**. Check that one test ran and
   passed. Leave the sample files unchanged.
2. Run **report: synthetic outline**. For example, the field `ZTX-3`
   in the multilingual sample contains an escaped separator. The outline
   should display `A|B`. If you see a different value, record the exact
   output and the command shown in the task terminal.
3. Run **report: compiler and host** for the Rust version and host triple.
   Find the crate version in [er7-cli/Cargo.toml](../er7-cli/Cargo.toml).
4. Fill in the [bug report](../.github/ISSUE_TEMPLATE/bug_report.md) with
   the fixture name, any changes to your synthetic reproducer, and expected
   and actual results. Use only invented data. For a potential security
   issue, use the [private reporting instructions](../SECURITY.md#reporting-a-vulnerability).
