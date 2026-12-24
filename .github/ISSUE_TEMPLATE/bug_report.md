---
name: Bug report
about: Something behaves wrongly — a crash, a wrong result, a round-trip loss
labels: bug
---

<!--
NEVER paste real patient data, even fragments, even redacted or "anonymized".
Reproduce with a fresh synthetic message (e.g. EVERYWOMAN^EVE, MSG00042). If your
reproduction needs data you cannot share, say so and describe its shape
instead — CONTRIBUTING.md shows how, and er7-redact --report can inspect paths
locally (no values) to help you build a synthetic reproducer.

If this is a security defect — a panic on hostile input, a value escaping a
boundary the documentation claims — do NOT open this issue. Use SECURITY.md's
private channels.
-->

**Which crate and version** (er7, er7-core, er7-redact, serde-er7, er7-cli, or er7-fake)


**What happened**


**What you expected**


**How to reproduce** (a named synthetic fixture plus the one change that shows the problem, and the command you ran; no real or redacted records)

```rust
```

**Environment** (rustc version, OS)
