[`er7` specification](../index.md) — section 17 of 19. Section numbers
(§17.x) are stable and cited from code, tests, and commit messages.

# 17. Open tasks (backlog)

Each task is a small, specific unit of work. A task moves into the roadmap
([§16](../16-roadmap/index.md)) when it is scheduled; it leaves this
section when it ships, and the change should leave the spec in a state
where the task is no longer needed. Completed tasks are **deleted, not
archived** — the commit history is the changelog.

Tasks are labelled `T<number>` so they can be referenced from commits and
issues. **IDs are never reused** even after a task ships, so future
references stay unambiguous.

The next task ID is **T11**. Tasks are listed **in ID order**, which is not
priority order — [§16](../16-roadmap/index.md) is where priority lives.

---

T9 and T10 come from the [audit of 2026-12-22](../../../docs/audits/2026-12-22.md).

- **T9. Say that `validate` can reject a parsed message** (finding 7). A line
  starting with the field separator, such as `|X`, parses into a segment
  with an empty name and is written back unchanged, but `validate` rejects
  it. *Done when* [§5.6](../05-value-tree/index.md) and the `validate`
  documentation say so, and a test pins both halves.
- **T10. Do not render every segment in `validate`** (finding 8).
  `check_not_blank` writes each segment to a string to see whether it is
  blank, which it can be only when its name is. *Done when* the name is
  tested first, the existing blank-segment tests still pass, and a benchmark
  in `er7-bench` records the difference.

See [§16](../16-roadmap/index.md) for what shipped and
[§18](../18-open-questions-and-divergences/index.md) for what was
considered and declined.

