[`er7-redact` specification](../index.md) — section 15 of 17. Section
numbers (§15.x) are stable and cited from code, tests, and commit messages.

# 15. Open tasks

The backlog. Task IDs are stable and **never reused**, even after a task
is finished or withdrawn. When a task is finished, delete it from this
section in the same change that ships the work — the commit history is the
archive — and name the `T<n>` in the commit message.

The next task ID is **T17**.

## T16. A date that is not year-first keeps its month and day

The built-in policy applies `first 4` to `PID-7`, `PID-29`, `NK1-16`,
`PV1-44`, `PV1-45`, `GT1-8`, and `IN1-18`. That is the year only when the
value is written year-first. From `06151961` it keeps `0615`, and from
`15/06/1961` it keeps `15/0`. [§3.1](../03-actions/index.md) says so; whether
the built-in policy should instead clear a value that does not start with a
plausible year is undecided. Doing it changes what the built-in policy removes
(more, never less) and needs either a new action or a change to `first`
([§13](../13-compatibility-and-versioning/index.md)).

The tested multilingual matching boundaries from T7 are in
[§2.10](../02-redaction-model/index.md#210-known-values-wherever-they-appear-d23).

---

HL7®, and FHIR® are the registered trademarks of Health Level Seven
International and their use of these trademarks does not constitute an
endorsement by HL7.