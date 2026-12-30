# er7-cli

The `er7` command: read, query, normalize, and fake HL7® v2 messages in
the ER7 pipe-hat encoding.

```sh
brew install er7-rust/tap/er7   # macOS or Linux; no Rust needed
cargo install er7-cli           # any platform with Rust

er7 message.er7                 # every value with the path that names it
er7 -q PID-5.1 message.er7      # the values at a path
er7 -n -t lf message.er7        # canonical ER7
er7 fake                        # one synthetic ADT^A01, different each time
er7 fake oru-r01 -c 10 -s 1     # ten results, repeatable
```

Without `--seed`, `er7 fake` chooses a random seed and prints it to standard
error. Use that seed, kind, count, and release to repeat the run.

[Find a misplaced field by path](../docs/cli-paths/index.md) walks through
a synthetic message, including an escaped delimiter and an explicit null.

`er7 -q` prints an explicit null (`""`, which tells the receiver to clear the
stored value) as an empty line, the same as an empty value. Add `--raw` to see
the `""`.

With `--message N`, only the selected message is parsed. Omit the option
to parse the whole batch before writing. `--max-bytes` limits the entire
input. Version 0.3 limits outline output to 64 MiB by default.
Use `--max-outline-bytes BYTES` to change that limit. If the outline exceeds
the limit, the command leaves stdout and existing output files untouched.

On Debian and Ubuntu, `er7` and `er7-redact` install with `apt` from the
signed repository at `https://er7-rust.github.io/apt`. On Windows,
`winget install er7` (awaiting Microsoft's review), `choco install er7`
(awaiting Chocolatey Community Repository submission and review), and
`scoop install er7-rust/er7` (awaiting bucket publication) are not
available yet. Use cargo until they are. The
repository's
[`INSTALL.md`](https://github.com/er7-rust/er7-rust/blob/main/INSTALL.md) has
the details.

The contract is [`spec/index.md`](spec/index.md).

---

HL7®, and FHIR® are the registered trademarks of Health Level Seven
International and their use of these trademarks does not constitute an
endorsement by HL7.
