[`er7-redact` specification](../index.md) — section 15 of 17. Section
numbers (§15.x) are stable and cited from code, tests, and commit messages.

# 15. Open tasks

The backlog. Task IDs are stable and **never reused**, even after a task
is finished or withdrawn. When a task is finished, delete it from this
section in the same change that ships the work — the commit history is the
archive — and name the `T<n>` in the commit message.

Tasks T9 and T11 to T14 come from the [audit of 2026-12-22](../../../docs/audits/2026-12-22.md), whose finding
numbers are given in brackets. They are in priority order. The next task ID
is **T15**.

- **T9. Decide how the CLI shows a rule that matched nothing [1].** D27
  cannot catch `PDI-5`, which has the standard shape. D8
  ([§2.5](../02-redaction-model/index.md)) rules out a warning today.
  *Done when* §2.5 and [§10.4](../10-command-line-interface/index.md)
  either specify a line on standard error for each rule that matched no
  segment in the whole input, with a test, or record why not in
  [§16](../16-open-questions-and-declined-decisions/index.md).
- **T11. Fuzz redaction [4].** *Done when* a fuzz target checks, for generated
  messages and policies, that `redact` keeps the segment count, leaves the
  message alone on error, writes output that parses, and reports a change
  exactly when there is one, and CI runs it with the other targets.
- **T12. Repeat the mutation run [4].** The last was 2026-11-26. *Done when*
  [§11](../11-testing-strategy/index.md) records a new run and each
  survivor has a test or a reason.
- **T13. Read the pseudonym key from a file [6].** `--key` is visible in `ps`
  and in shell history. *Done when* `--key-file <FILE>` is specified in
  §10, giving both options is an error, no diagnostic prints the key, and
  [§7](../07-pseudonyms/index.md) still says the hash is not a security
  primitive.
- **T14. Say that batch envelope lines are dropped [9].** *Done when* §10 and
  the FAQ's batch answer say that `FHS`, `BHS`, `BTS`, and `FTS` are not
  written.

The tested multilingual matching boundaries from T7 are in
[§2.10](../02-redaction-model/index.md#210-known-values-wherever-they-appear-d23).

---

HL7®, and FHIR® are the registered trademarks of Health Level Seven
International and their use of these trademarks does not constitute an
endorsement by HL7.
