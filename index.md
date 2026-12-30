# er7-rust

A Cargo workspace holding six Rust crates for working with HL7® v2
messages in the **ER7** pipe-hat encoding — each independently versioned
and published, sharing this repository and one workspace `Cargo.toml`.

HL7®, and FHIR® are the registered trademarks of Health Level Seven
International and their use of these trademarks does not constitute an
endorsement by HL7. See [`TRADEMARKS.md`](TRADEMARKS.md).

| Crate | What it does |
| ----- | ------------- |
| [`er7`](er7/) | A thin wrapper over the family: parsing by default, the rest behind feature flags |
| [`er7-core`](er7-core/) | The logic: parse, query, edit, and write ER7 messages, with zero dependencies |
| [`er7-redact`](er7-redact/) | Redact patient detail from an ER7 message without changing its shape |
| [`serde-er7`](serde-er7/) | Serialize and deserialize ER7 message trees with Serde |
| [`er7-cli`](er7-cli/) | The `er7` command, including `er7 fake` |
| [`er7-fake`](er7-fake/) | Synthetic HL7 v2 messages for tests and demonstrations |

Every other crate depends on `er7-core` via a path dependency, so a
change to `er7-core` in this workspace is picked up by its siblings immediately,
without publishing.

Each crate has its own README, specification, examples, and tests — start
in that crate's own directory for anything crate-specific. This root only
holds what the six genuinely share: see
[`spec/01-family-policy/index.md`](spec/01-family-policy/index.md) for the
shared dependency, testing, and safety policy, and [`AGENTS.md`](AGENTS.md)
for agent guidance on the workspace as a whole.

The whole family, and the boundary between the layers, is documented at
<https://er7-rust.github.io/ecosystem/>.

Two packaged [Claude Code Skills](https://code.claude.com/docs/en/skills)
ship alongside the crates, for the two different audiences that read this
repository: [`er7-skill/`](er7-skill/) teaches an AI coding agent how to
*use* these crates correctly in some other project — ER7 concepts and
terminology, which crate to reach for, the round-trip and
absent/empty/null rules that are easy to get wrong, and worked recipes for
parsing, editing, batch input, and redaction. [`er7-rust-maintainer-skill/`](er7-rust-maintainer-skill/)
teaches an agent how to *change* this repository itself — spec-driven
development, the four checks, and the safety rules, packaged from this
repository's own `AGENTS.md` files rather than duplicating them. Drop
either into a project's own `.claude/skills/` to use it there.

## New here?

[`docs/`](docs/index.md) is the on-ramp:
[your first message in 5 minutes](docs/getting-started/index.md),
[find a misplaced value with the CLI](docs/cli-paths/index.md),
[review a redaction policy](docs/redaction-review/index.md),
[check the parser's dependencies](docs/core-dependencies/index.md),
[which crate do I need?](docs/which-crate/index.md),
[HL7 v2 for Rust developers](docs/hl7-v2-for-rust-developers/index.md),
and a [glossary](docs/glossary/index.md) mapping HL7 terms to Rust types.

## Install

```sh
brew install er7-rust/tap/er7  # the `er7` command, on macOS or Linux
cargo install er7-cli          # the `er7` command, on any platform with Rust
cargo add er7                  # the library
```

On Debian and Ubuntu, `er7` and `er7-redact` install with `apt` from the
signed repository at `https://er7-rust.github.io/apt` (see
[`INSTALL.md`](INSTALL.md#apt-debian-and-ubuntu)). On Windows,
`winget install er7` (awaiting Microsoft's review), `choco install er7`
(awaiting Chocolatey Community Repository submission and review), and
`scoop install er7-rust/er7` (awaiting bucket publication) are not
available yet. Use cargo until they are.

[`INSTALL.md`](INSTALL.md) covers the crates, the two binaries, `apt`, and
rootless Podman `FROM scratch` container builds, the requirements, and
building from source.

## Building

```sh
cargo build --workspace
cargo test --workspace
```

The four checks that define "done" for any change are in
[§1.2 of the family policy](spec/01-family-policy/index.md).

## Project documents

The questions an evaluation asks, answered in one place each:

| Document | Answers |
| -------- | ------- |
| [`INSTALL.md`](INSTALL.md) | How do I install and run this? |
| [`docs/`](docs/index.md) | Where do I start learning the crates, path syntax, and ER7 concepts? |
| [`CONTRIBUTING.md`](CONTRIBUTING.md) | How do I help — with time, with code, or with money? |
| [`CODE_OF_CONDUCT.md`](CODE_OF_CONDUCT.md) | What community standards and claim-accuracy rules govern participation? |
| [`RFC.md`](RFC.md) | What does this project want to learn, and what feedback would change it? |
| [`SECURITY.md`](SECURITY.md) | How do I report a vulnerability, and what is in scope? |
| [`PHI.md`](PHI.md) | What HIPAA identifiers does `er7-redact`'s default policy cover or leave untouched? |
| [`GOVERNANCE.md`](GOVERNANCE.md) | Who decides what happens to this project, and how? |
| [`NEWS.md`](NEWS.md) | What is new, where do updates appear, and who do I contact about press? |
| [`CHANGELOG.md`](CHANGELOG.md) | What changed, change by change, across six independently versioned crates? |
| [`COMPARISONS.md`](COMPARISONS.md) | How does this compare to interface engines, HAPI, the other Rust crates — and when should I choose one of those instead? |
| [`BENCHMARKS.md`](BENCHMARKS.md) | How fast is it, measured how, on what? |
| [`MAINTAINERS.md`](MAINTAINERS.md) | Who is behind this, and what happens if they are unavailable? |
| [`AI_STATEMENT.md`](AI_STATEMENT.md) | How is this software built, and what oversight is on it? |
| [`LICENSE.md`](LICENSE.md) | Under which of the seven licenses may I use it? |
| [`CITATION.cff`](CITATION.cff) | How do I cite it? |
| [`TRADEMARKS.md`](TRADEMARKS.md) | Whose trademarks are these, and what does this project claim about them? |
| [`spec/`](spec/index.md) | What policy do the crates share, and why? |

**On AI oversight, specifically:** the maintainer alone decides what a
crate does and what a released version claims — an agent scopes nothing
on its own. As of 2026-09-02, an agent working in this repository (this
project uses Claude Code and Codex) may, once the maintainer has scoped and
named a release, judge whether it meets this project's own stated readiness
criteria and dispatch the protected manual publish workflow, without a
further per-release checkpoint. See
[`GOVERNANCE.md`'s Release authority](GOVERNANCE.md#release-authority)
for the rule and [`AI_STATEMENT.md`](AI_STATEMENT.md#6-human-oversight)
for the full disclosure.

## License

This workspace is multi-licensed: **MIT OR Apache-2.0 OR BSD-3-Clause OR
GPL-2.0-only OR GPL-3.0-only OR OGL-UK-3.0 OR CC-BY-SA-4.0**, at your option. See
[`LICENSE.md`](LICENSE.md). Each published crate also carries its own
`LICENSE.md` with the same seven licenses, because a crate published to
crates.io must carry its license with it.

Copyright © Joel Parker Henderson <joel@joelparkerhenderson.com>
