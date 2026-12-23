[`er7-redact` specification](../index.md) — section 15 of 17. Section
numbers (§15.x) are stable and cited from code, tests, and commit messages.

# 15. Open tasks

The backlog. Task IDs are stable and **never reused**, even after a task
is finished or withdrawn. When a task is finished, delete it from this
section in the same change that ships the work — the commit history is the
archive — and name the `T<n>` in the commit message.

Task T9 comes from the [audit of 2026-12-22](../../../docs/audits/2026-12-22.md), whose finding
number is given in brackets. The next task ID
is **T15**.

- **T9. Decide how the CLI shows a rule that matched nothing [1].** D27
  cannot catch `PDI-5`, which has the standard shape. D8
  ([§2.5](../02-redaction-model/index.md)) rules out a warning today.
  *Done when* §2.5 and [§10.4](../10-command-line-interface/index.md)
  either specify a line on standard error for each rule that matched no
  segment in the whole input, with a test, or record why not in
  [§16](../16-open-questions-and-declined-decisions/index.md).

The tested multilingual matching boundaries from T7 are in
[§2.10](../02-redaction-model/index.md#210-known-values-wherever-they-appear-d23).

---

HL7®, and FHIR® are the registered trademarks of Health Level Seven
International and their use of these trademarks does not constitute an
endorsement by HL7.
