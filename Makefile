# The site lives in this monorepo at $(SITE)/ and is published by splitting
# that subdirectory out onto the er7-rust.github.io repository, whose own
# workflow builds it and ships it to Pages. Publishing is therefore two
# pushes, and forgetting the second one is the easy mistake this file exists
# to stop.

SITE := er7-rust.github.io

.DEFAULT_GOAL := help

.PHONY: help
help:
	@echo 'smoke              run fast local smoke checks (bin/ci-local --smoke)'
	@echo 'test-changed       run local CI checks scoped to changed files'
	@echo 'ci-fast            run local fast CI (smoke + integration, doctests, rustdoc, site check)'
	@echo 'test-ci-local      run self-tests for bin/ci-changes, bin/ci-local, and pre-push hook'
	@echo 'install-hooks      configure git core.hooksPath to .githooks'
	@echo 'check-trademarks  enforce the HL7 fair-use rules across the tree'
	@echo 'check-links       require every relative Markdown link to resolve'
	@echo 'check-cryptography  require the inventory to name cryptographic packages'
	@echo 'check-arithmetic  refuse saturating and wrapping calls in production code'
	@echo 'check-benchmarks  refuse a published benchmark figure with a wide interval'
	@echo 'check-containers  enforce Podman container policy invariants (spec §21)'
	@echo 'check-apt         verify Debian apt packaging configuration and repository checks (spec §19)'
	@echo 'check-dist        verify cargo-dist configuration and release plans (spec §22)'
	@echo 'check-site-examples compile and run site Rust examples against packaged crates'
	@echo 'test-coverage    require 100% published-source line coverage'
	@echo 'ci-minimum-supported-rust-version  check the two supported older Rust minors'
	@echo 'github-pages  push the monorepo, then publish the site (publish: same thing)'
	@echo 'site-dev    run the site locally at http://localhost:5173'
	@echo 'site-check  type-check the site, as CI does'
	@echo 'test-benchmarks  run the Criterion benchmarks'

.PHONY: smoke
smoke:
	@bin/ci-local --smoke

.PHONY: test-changed
test-changed:
	@bin/ci-local --changed

.PHONY: ci-fast
ci-fast:
	@bin/ci-local --fast

.PHONY: test-ci-local
test-ci-local:
	@bin/test-ci-local

.PHONY: install-hooks
install-hooks:
	@bin/install-hooks

# Rules T1, T2, and T3 of spec/hl7-trademarks-fair-use/index.md, enforced
# across every page in the tree. Run it with the four cargo checks.
.PHONY: check-trademarks
check-trademarks:
	@bin/check-trademarks

.PHONY: check-links
check-links:
	@bin/check-links

# spec/post-quantum-cryptography/inventory/index.md. Run it after a lockfile change.
.PHONY: check-cryptography
check-cryptography:
	@bin/check-cryptography

# spec/rust-checked-arithmetic/index.md, RCA-ENF-5.
.PHONY: check-arithmetic
check-arithmetic:
	@bin/check-arithmetic

# BENCHMARKS.md: no published interval wider than 20% of its estimate.
.PHONY: check-benchmarks
check-benchmarks:
	@bin/check-benchmarks

# spec/containerization-with-podman/images/index.md (rules P1-P10).
.PHONY: check-containers
check-containers:
	@bin/check-containers

# spec/apt/index.md (rules A1-A5).
.PHONY: check-apt
check-apt:
	@bin/check-apt

# spec/cargo-dist/index.md (rules CD1-CD6).
.PHONY: check-dist
check-dist:
	@bin/check-dist

# Compile and run every Rust snippet on the site against packaged crates.
.PHONY: check-site-examples
check-site-examples:
	@bin/check-site-examples

# Merged executable-line coverage across the published crates. Requires
# cargo-llvm-cov and the llvm-tools-preview rustup component; CI installs both.
.PHONY: test-coverage
test-coverage:
	@bin/test-coverage

# The remote is named github-pages (git@github.com:er7-rust/er7-rust.github.io.git),
# matching the sibling repositories' own convention rather than this one's
# former idiosyncratic "site". The guards (dirty tree, branch other than
# main) and the push-origin-first step live in the script, not here —
# see bin/make-github-pages for the reasoning.
.PHONY: github-pages
github-pages:
	@bin/make-github-pages

# Kept as an alias: every doc written before this target's rename
# (CHANGELOG.md, MAINTAINERS.md, tasks.md, CONTRIBUTING.md) says
# "make publish" verbatim, and a historical CHANGELOG entry is not
# something to go back and edit.
.PHONY: publish
publish: github-pages

.PHONY: site-dev
site-dev:
	cd $(SITE) && pnpm dev

.PHONY: site-check
site-check:
	cd $(SITE) && pnpm check

# Check and test on the minimum supported Rust version (N-2) and on N-1.
.PHONY: ci-minimum-supported-rust-version
ci-minimum-supported-rust-version:
	bin/make-ci-minimum-supported-rust-version

# Run the criterion benchmarks.
.PHONY: test-benchmarks
test-benchmarks:
	bin/test-benchmarks
