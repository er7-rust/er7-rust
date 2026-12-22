# er7 specification

[er7-rust](../../index.md) → [er7](../index.md) → spec

`er7` is a facade over the family. The encoding rules (R-numbered) are in
[`er7-core`'s specification](../../er7-core/spec/index.md).

| ID | Rule | Tests (`tests/main.rs`) |
| -- | ---- | ----------------------- |
| W1 | The crate root re-exports `er7-core`; this crate holds no logic | `root_re_exports_core` |
| W2 | With default features the only dependency is `er7-core`, which has none | `default_features_add_only_core` |
| W3 | `redact`, `serde`, `fake`, and `cli` each add one module of the same name; `full` adds all four | `redact_feature`, `serde_feature`, `fake_feature`, `cli_feature` |

Sibling crates depend on `er7-core`, never on `er7`, so the features cannot
form a dependency cycle. The `er7` binary is built by `er7-cli` only: a second
target of that name would collide in the workspace.

---

HL7®, and FHIR® are the registered trademarks of Health Level Seven
International and their use of these trademarks does not constitute an
endorsement by HL7.
