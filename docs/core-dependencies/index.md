[er7-rust](../../index.md) → [docs](../index.md) → dependencies

# Why er7-core has no dependencies

Open the [workspace lockfile](../../Cargo.lock) and search for
`criterion`. It is there. Now look at the
[parser manifest](../../er7-core/Cargo.toml). Its dependency table is
empty. What will an application that parses HL7® v2 messages actually
pull into its build?

## Start with the package you use

Run the following commands at the root of this checkout. Cargo prints
library names here, so the package `er7-core` appears as `er7_core`.
Include build and test dependencies and ask about every target.

```console
$ cargo tree --quiet --locked -p er7-core --target all --all-features --edges normal,build,dev --format '{lib}'
er7_core
```

The only line is the root. Parsing a message, querying a field and
writing it back use Rust's standard library. Core declares no other
crates, including for its tests. A fresh checkout can still need registry
access to resolve the other packages in the workspace.

Now look at the library most examples import as `er7`. Limit the tree
to direct, normal dependencies so you see what the facade selects.

```console
$ cargo tree --quiet --locked -p er7 --edges normal --depth 1 --format '{lib}'
er7
└── er7_core
```

Enable its Serde integration and run the same check.

```console
$ cargo tree --quiet --locked -p er7 --features serde --edges normal --depth 1 --format '{lib}'
er7
├── er7_core
└── serde_er7
```

The extra branch belongs to the facade. Remove `--depth 1` to see what
`serde_er7` brings in. If you use these crates in an application, run
`cargo tree` from that application too. Other dependencies can enable
features on the same crate.

## What the empty table costs

Consider a field containing `A\F\B`. With the usual separators the
decoded value is `A|B`. Splitting after decoding would put `B` into
the next field. The parser keeps the encoded spelling and decodes the
value when requested.

The [escape iterator](../../er7-core/src/escape.rs) reads the escape
character from the message and walks slices of the input string.
`unescape` can borrow a string that needs no changes using
`std::borrow::Cow`. The project owns the logic that decides what to
do with incomplete escapes and undecodable bytes. It also owns the
[rules for those cases](../../er7-core/spec/06-escape-sequences/index.md).
Every consumer inherits both the behavior and the maintenance decisions.

Benchmarks need statistics and fuzzers need a runtime. The
[benchmark crate](../../er7-bench/Cargo.toml) depends on Criterion
and on core. The [fuzz targets](../../er7-core/fuzz/Cargo.toml) have
their own workspace. Neither adds a dependency to the parser.

## Check the rule before shipping

Run the [integration test](../../er7-core/tests/main.rs) directly.

```sh
cargo test --locked -p er7-core --test main the_crate_has_no_runtime_dependencies -- --exact
```

It inspects dependency tables in the source manifest and checks the
`er7-core` entry in the shared lockfile. Counting packages in the whole
file would make an update to a benchmark look like a parser change.

Cargo rewrites manifests when packaging. From a clean checkout, run
the [release checks](../../spec/01-family-policy/index.md#16-release-artifacts-are-built-in-ci)
to inspect what a consumer receives.

```sh
cargo package --locked -p er7 -p er7-core -p er7-redact -p serde-er7 -p er7-fake -p er7-cli
bin/check-packaged-consumer
```

The second command parses the archived core manifest. It would reject
a build dependency for Windows even on a Mac, or an optional dependency
that the default build never compiles. The check enforces
[rule R25](../../er7-core/spec/15-dependencies-and-build/index.md#151-zero-dependencies-r25).
It leaves reviewers free to ask the separate question of whether the
parser handles their inputs correctly.

---

HL7®, and FHIR® are the registered trademarks of Health Level Seven
International and their use of these trademarks does not constitute an
endorsement by HL7.
