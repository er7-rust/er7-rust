# Maintainers and access continuity

This file is the roster, and the honest answer to the question a
procurement review asks about any software that will sit in the path of
patient data: *what happens if the person who can ship a fix is
unavailable?*

It is deliberately not aspirational. Everything below describes the project
as it is on the day you read it in git history, not a structure the project
hopes to grow into.

## Roster

| Person | GitHub | Contact | Role | Since |
|---|---|---|---|---|
| Joel Parker Henderson | [@joelparkerhenderson](https://github.com/joelparkerhenderson) | <joel@joelparkerhenderson.com> | Maintainer (sole) | 2026-08-19 |

ORCID: <https://orcid.org/0009-0000-4681-282X>. The date is when this
workspace was assembled; the three crates it absorbed are slightly older —
first published 2026-08-15, 2026-08-16, and 2026-08-17 — and their
histories are still walkable under their own directories.

**The bus factor of this project is one.** There is exactly one person who
can accept a pull request, publish a release, or change a repository
setting. No second maintainer exists, no organisation stands behind the
project, and no legal entity is a party to it. The GitHub organisation
`er7-rust` is an organisation in the GitHub sense only — it exists because
an organisation Pages site must be served from an org-owned repository, not
because there is a group behind it.

Everything else in this file follows from that sentence, and no wording
elsewhere in the repository should be read as softening it.

## Publishing identities and where they live

These are the credentials and configured identities that can put bytes in
front of a user. Naming them is the point: an inventory nobody has written
down is an inventory nobody can hand over.

| Identity | What it publishes | Held by | Recovery if the holder is unavailable |
|---|---|---|---|
| The GitHub organisation `er7-rust` and its owner account | The repository, its issues, its settings | The maintainer's GitHub account, as sole owner | None. GitHub's account-recovery process is the only route, and it is between GitHub and the account holder. |
| The crates.io Trusted Publisher identity `er7-rust/er7-rust`, workflow `publish.yml`, environment `release` | `er7`, `er7-core`, `er7-redact`, `serde-er7`, `er7-cli` (`er7-fake` is configured before its next release; see `spec/trusted-publishing/index.md` §7.5) | GitHub Actions receives a short-lived crates.io credential only after the protected environment is approved | The crates.io owner list and GitHub organisation are the recovery surfaces; both terminate at the maintainer's accounts. |
| An SSH key | Pushes to GitHub, and to the GitLab and Codefloe mirrors, which `origin` fans out to on one `git push` | The maintainer, on his own hardware | None; the key is not escrowed. A successor would use their own. |
| The same SSH key, via `make github-pages` (`make publish`) | <https://er7-rust.github.io> — pushed by `git subtree push` into the `er7-rust.github.io` repository (the `github-pages` remote), whose own workflow builds and deploys it | The maintainer | As above. Deliberately *not* a CI credential: a workflow doing this would need a token able to write another repository's workflow file, and GitHub refuses that. |
| A separate, dedicated code-signing SSH key (`SHA256:Ah1MPQNTLGuOy0JwLcU7LbnhSa7cRVqMaDggXwllRXc`) | Signs every commit and tag made from 2026-08-27 onward | The maintainer, passphrase-protected — deliberately not the same key as push authentication above, so a compromise of one does not silently compromise the other | None; not escrowed. A successor generates their own and this table, `git config user.signingkey`, and the [`allowed_signers`](allowed_signers) file all change together. |
| A separate, dedicated OpenPGP Ed25519 signing key (`82BF111F447042D14B08AF68D2724C1A0E3153FD`, created 2026-12-27, expires 2028-12-26) | Signs flat root `InRelease` and `Release.gpg` for the `er7-rust/apt` Debian and Ubuntu repository (`bin/cargo-dist-apt`, served at <https://er7-rust.github.io/apt/>; exports `er7.asc` or `er7-redact.asc`) | The maintainer, passphrase-protected on his own hardware — separate from the SSH push and SSH code-signing keys | None; not escrowed. A successor generates a new key, republishes `er7-rust/apt`, and users update `/etc/apt/keyrings/er7.asc`. |

**The honest reading of that table:** every publishing identity terminates
at one person's GitHub account or one person's hardware. There is no
signing key escrow and no second holder anywhere. Trusted Publishing
removes the durable registry secret, but not the sole-owner dependency.
That is the residual risk, and it is stated rather than mitigated, because
no mitigation is available to a one-person project without a legal entity
behind it.

**Trusted Publishing replaced the crates.io API token on 2026-11-20** —
OIDC-based, short-lived credentials are issued per approved CI run instead
of one long-lived token sitting on the maintainer's machine indefinitely.
The initial three trusted-publisher configurations (`er7`, `er7-redact`, and
`serde-er7`) and OIDC exchanges were verified and their public crate records
report `trustpub_only: true`; `er7-cli` joined on 2026-12-24; `er7-core`
joined on 2026-12-26 (`trustpub_only: true` enabled 2026-12-27); `er7-fake`
awaits its initial configuration before its next release
([§7.5](spec/trusted-publishing/index.md)); and `cargo logout` removed the
legacy local token. GitLab and Codefloe remain
source mirrors, not separate package publishers; they need no registry
credential. [`spec/trusted-publishing/index.md`](spec/trusted-publishing/index.md)
records the support matrix, governance decision, and verification evidence.

**The release-authority prerequisite is now resolved:**
[`GOVERNANCE.md`](GOVERNANCE.md) permits the manually dispatched,
environment-protected workflow for one already-scoped release, while still
forbidding publishing on any automatic trigger. The repository workflow
and GitHub environment exist, and all three hosted OIDC proofs pass. The
registry's Trusted-Publishing-only toggles and local-token removal were
completed and verified 2026-11-20.

**Commits and tags are cryptographically signed as of 2026-08-27**, with
the dedicated code-signing key in the publishing-identities table above —
`git config commit.gpgsign true` and `tag.gpgsign true`, `gpg.format ssh`,
`user.signingkey` pointed at that key's public half. It was generated
2026-08-27 to replace an earlier configuration that briefly signed with
the same key used for push authentication; keeping the two separate means
a compromised push credential does not also forge history.

The key is passphrase-protected and, as of this writing, not loaded into
an `ssh-agent` on the maintainer's machine — the first signing attempt
after generating it failed for exactly that reason
(`error: Enter passphrase for ...`), which is the honest, checkable state
rather than an assumed one. Before it can sign anything, the maintainer
runs `ssh-add ~/.ssh/<code-signing-key>` (the passphrase-protected ed25519
signing key whose SHA-256 fingerprint is listed in the table above)
once per session (or configures the agent to retain it, e.g. via macOS
Keychain with `ssh-add --apple-use-keychain`) and enters the passphrase
himself; no automation holds that passphrase, and none should.

Once unlocked, signing verifies locally against the committed
[`allowed_signers`](allowed_signers) file naming this key —
`git -c gpg.ssh.allowedSignersFile=allowed_signers log --show-signature`
and `git -c gpg.ssh.allowedSignersFile=allowed_signers tag -v <tag>` verify
signed history offline without depending on GitHub's badge.

**GitHub's "Verified" badge is live, as of commit `258f778`, 2026-08-27.**
The maintainer registered the key's public half at
<https://github.com/settings/ssh/new> as a "Signing Key" himself — that
registration needs GitHub-account access no automation here has, so it was
always his step to take, not a gap in the tooling. Confirmed by API
(`gh api repos/er7-rust/er7-rust/commits/<sha> --jq
'.commit.verification'`): `"verified": true, "reason": "valid"` on every
commit made after registration, and still correctly `"unknown_key"` on the
one commit made before it (`c8dc138`, signed under the *previous* signing
key, which was never registered and never claimed to be) — the badge
tracks the key that was actually current at signing time, not a blanket
switch.

## Rotating the signing key

Tested 2026-12-05 with throwaway keys (Git 2.56.1, OpenSSH 10.6); not yet
done with the real key. The aim is that everything signed before the change
still verifies against [`allowed_signers`](allowed_signers). Never delete or
replace the old key's line.

1. Generate the new key, passphrase-protected, and register its public half
   on GitHub as a "Signing Key". `publish.yml` requires GitHub to report the
   release commit as verified.
2. **Add the new key, signing with the old one.** Append a second line to
   `allowed_signers` with the same address and `namespaces="git"`. The old
   key vouching for the new one is the only link between them.
3. Point `user.signingkey` at the new key and load it with `ssh-add`.
4. **Close the old key, signing with the new one.** Add a limit to the old
   key's line, using the current UTC time, which must be later than the
   commit from step 2:
   `namespaces="git",valid-before="YYYYMMDDHHMMSSZ"`. In the same commit,
   update the fingerprint in the table above and in the `allowed_signers`
   header.
5. In a full checkout, run
   `bin/check-release-signers HEAD --verify-commit --tag <old-tag>`.
   This checks each change of signers, the new commit, and the old tag.
6. Leave the old public key registered on GitHub, unless it was compromised.
7. Update the commit and tag signature rows in
   [the cryptography inventory](spec/post-quantum-cryptography/inventory/index.md).

**If the old key is lost**, step 2 cannot be done. Sign with the new key and
announce the change through a route that does not depend on either key.
The release checks will stop at the missing authorization. Before resuming
releases, independently verify the new fingerprint and review and record
the new starting commit in the checker and in the release specification.

**If the old key is compromised**, `valid-before` is not enough: Git compares
it with the committer date, which the signer chooses, so a thief can backdate.
Remove the key from GitHub, and publish the commit IDs of the tags made
before the compromise, checked against a copy the thief could not have
changed. Each published crate records its commit in `.cargo_vcs_info.json`,
and crates.io does not let a published version be replaced.

**Reviewing a rotation.** Both release workflows use
[`bin/check-release-signers`](bin/check-release-signers). Each change to
`allowed_signers` must be signed by a key authorized before the change.
On a merge that changes the list, the merge signature must verify against
the first parent's list. The checker follows that history back to the
[reviewed starting commit](spec/trusted-publishing/index.md#77-authorizing-changes-to-the-signing-keys).
Review the new key's identity and any changes to the workflow, checker, or
starting commit before approval. Run `bin/check-release-signers-selftest`
to rehearse rotation using temporary keys.

## What is not here yet

Named rather than quietly omitted, because their absence is itself
information for an evaluation:

- **No second security responder.** [`SECURITY.md`](SECURITY.md) is the
  policy, and it terminates at one email address —
  <joel@joelparkerhenderson.com>. Pretending otherwise would be worse than
  saying so, which is why that file also tells a reporter to disclose
  publicly after ninety days whether or not a fix exists.
- **No release cadence commitment.** Releases happen when there is
  something to release.

## If the maintainer is unavailable

Stated plainly, so nobody has to guess:

- **Everything already published stays published.** Released versions on
  crates.io are immutable and remain downloadable. The git history, the
  specifications, and the website's source stay public.
- **Nothing new ships.** No releases, no security fixes, no answers to
  issues. This is the case [`SECURITY.md`](SECURITY.md)'s ninety-day
  disclosure clause is written for: report privately, and disclose anyway
  if nobody answers.
- **Forking is legitimate continuity.** The license is a choice of seven,
  including permissive and copyleft options, specifically so that a fork is
  straightforward under whichever terms suit the forker. See
  [`LICENSE.md`](LICENSE.md).

If you depend on this software in a clinical setting and that position is
not acceptable to you — and it is entirely reasonable for it not to be —
the mitigation is on your side, not this project's: pin an exact version,
keep a fork you can build from source, and budget for maintaining it.

The crates are built to make that cheap, and this is the one place where
the dependency policy pays off for somebody other than an auditor. `er7-core`,
which holds the logic, has zero runtime dependencies, `er7-redact` has one,
`serde-er7` has two,
and every behaviour is a numbered rule in a specification directory with a
test bound to it. A fork inherits a readable, testable artefact rather than
an archaeology project.

## What the maintainer does

- Reviews every change and directs any merge (whether performed directly
  or by an AI coding agent in a directed session); nothing merges
  automatically.
- Decides specification questions, which are the questions that decide
  behaviour. Each crate's `spec/` is canonical when it and the code
  disagree — see [§1.3](spec/01-family-policy/index.md).
- Cuts releases, one crate at a time. The six crates version
  independently; see [`CHANGELOG.md`](CHANGELOG.md).
- Is accountable for every line in the repository regardless of what tool
  helped write it. See [`AI_STATEMENT.md`](AI_STATEMENT.md).

## What to expect from an issue or pull request

**Read within a week.** That is a target, not a contract — there is one
maintainer, no team rotation, and no on-call. It is stated here instead of
left unsaid, because "someone will look at this eventually" and "nobody
knows when" read very differently to the person waiting. If a week passes
with nothing, a polite ping is not rude; it is a reasonable check that the
issue did not fall through.

A vulnerability report has its own, tighter posture — see
[`SECURITY.md`](SECURITY.md).

## Becoming a maintainer

The route is defined, it is open, and the fuller version — including what
"judgement about the specification" means in practice — is
[`GOVERNANCE.md`](GOVERNANCE.md). In short, and deliberately unglamorous:

1. Contribute. A bug report that includes a message reproducing the problem
   — synthetic, never real patient data — is as welcome as code.
2. Show sustained judgement about the specification, not just the code. In
   this project the specification is canonical; someone who can be trusted
   with it can be trusted with the rest.
3. Ask. Email <joel@joelparkerhenderson.com>.

Adding a maintainer means updating three things in one change: the roster
in this file, [`CODEOWNERS`](CODEOWNERS), and the publishing-identity table
above. A maintainer who is not in all three is not really a maintainer.

## How decisions get made

Who decides, how the specification constrains them, how a change lands,
what gets declined, and why forking is treated as legitimate continuity
rather than as a hostile act: [`GOVERNANCE.md`](GOVERNANCE.md).

## Contributing and conduct

[`CONTRIBUTING.md`](CONTRIBUTING.md) and
[`CODE_OF_CONDUCT.md`](CODE_OF_CONDUCT.md) apply across the
workspace.
