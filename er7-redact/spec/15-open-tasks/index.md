[`er7-redact` specification](../index.md) — section 15 of 17. Section
numbers (§15.x) are stable and cited from code, tests, and commit messages.

# 15. Open tasks

The backlog. Task IDs are stable and **never reused**, even after a task
is finished or withdrawn. When a task is finished, delete it from this
section in the same change that ships the work — the commit history is the
archive — and name the `T<n>` in the commit message.

- **T15: build report paths without a copy of the segment name in each.**
  `--report` and `--uncovered` need memory that grows with the square of a long
  non-standard segment name and its number of fields
  ([audit of 2026-12-25](../../../docs/audits/2026-12-25.md), finding 3).
  `--max-bytes` limits the input and not this. *Done when* both commands need
  memory in proportion to their input and output, the library's owned paths still
  work, and their output is unchanged.

The next task ID is **T16**.

The tested multilingual matching boundaries from T7 are in
[§2.10](../02-redaction-model/index.md#210-known-values-wherever-they-appear-d23).

---

HL7®, and FHIR® are the registered trademarks of Health Level Seven
International and their use of these trademarks does not constitute an
endorsement by HL7.
