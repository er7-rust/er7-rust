[er7-rust](../../index.md) → [spec](../index.md) → dependabot

# §8 Dependabot

- Enable GitHub Dependabot security updates at the repo level.
- Enable GitHub Dependabot `.github/dependabot.yml` for scheduled update
  PRs.

Implemented 2026-08-26; `tasks.md` carries the verified-done record. Two
things, not one, and they are independent:

**Repository-level security updates** — Dependabot alerts, automated
security fixes, private vulnerability reporting, and secret scanning —
are a GitHub setting, not a file in this repository, and confirmed live
by re-checking the API rather than trusting the earlier record: `GET
/repos/er7-rust/er7-rust` reports `dependabot_security_updates` and
`secret_scanning` both `enabled`; `GET .../automated-security-fixes`
reports `enabled: true`; `GET .../private-vulnerability-reporting`
reports `enabled: true`.

[`.github/dependabot.yml`](../../.github/dependabot.yml) checks GitHub
Actions in both workflow directories weekly. It also registers the root
Cargo workspace, the separate `er7-core/fuzz` and website `demo` workspaces,
and the site's npm dependencies. Those four entries set `open-pull-requests-limit: 0`
to suppress routine version updates while retaining security updates.

On 2026-12-28 the [scheduled Docker check](https://github.com/er7-rust/er7-rust/actions/runs/52345446441)
still received HTTP 403 from Dependabot's proxy for the Fedora registry
after adding an anonymous registry entry. The [weekly container audit](../../.github/workflows/audit.yml)
checks the builder digest directly under [P9](../containerization-with-podman/images/index.md).
