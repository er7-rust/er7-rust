<script lang="ts">
  import { links } from '#lib/site.js';
  import type { PageData } from './$types';

  let { data }: { data: PageData } = $props();

  const boilerplate = `ER7 Rust is an open-source Cargo workspace of six Rust crates for
HL7® v2 messages in the ER7 pipe-hat encoding: er7-core parses, queries, edits,
and writes them with zero runtime dependencies; er7 wraps er7-core and exposes
the rest behind feature flags; er7-redact applies a redaction policy while
retaining field numbers; serde-er7 carries a message tree through
JSON, YAML, or any other Serde data format; er7-cli provides the er7 command;
and er7-fake generates synthetic messages. It is multi-licensed under MIT,
Apache-2.0, BSD-3-Clause, GPL-2.0-only, GPL-3.0-only, OGL-UK-3.0, or
CC-BY-SA-4.0, at the user's option, and is maintained by Joel Parker
Henderson. https://er7-rust.github.io`;
</script>

<svelte:head>
  <title>{data.title}</title>
  <meta
    name="description"
    content="Announcements, project status, where updates appear, and press contacts for the ER7 Rust crate family."
  />
</svelte:head>

<section class="hero">
  <p class="hero-eyebrow">News</p>
  <h1>News</h1>
  <p class="hero-tagline">
    Announcements, project status, where updates appear, and press contacts. Not a changelog: this
    is what is worth telling someone who is not reading diffs.
  </p>
</section>

<section class="section">
  <h2 class="section-heading">Status at a glance</h2>
  <div class="table-wrap">
    <table class="table">
      <tbody>
        <tr><th>First published</th><td>2026-08-15; the workspace was assembled 2026-08-19</td></tr>
        <tr><th>Crates</th><td>Six, versioned and published independently</td></tr>
        <tr><th>Maturity</th><td><code>0.x</code>. New, and the API may still break in a minor bump.</td></tr>
        <tr><th>Maintainers</th><td>One. The bus factor is stated plainly in <code>MAINTAINERS.md</code>.</td></tr>
        <tr><th>Scope</th><td>ER7 encoding and <a href="/api/#validation">structural validation</a>. Profile validation, transport, and conversion to the HL7® FHIR® standard are outside its scope.</td></tr>
        <tr><th>Runtime dependencies</th><td><code>er7-core</code> none; <code>er7</code> only <code>er7-core</code> unless a feature is on</td></tr>
        <tr><th>Rust</th><td>Current stable minus two releases; today 1.99</td></tr>
        <tr><th>License</th><td>MIT, Apache-2.0, BSD-3-Clause, GPL-2.0-only, GPL-3.0-only, OGL-UK-3.0, or CC-BY-SA-4.0</td></tr>
      </tbody>
    </table>
  </div>
  <p><a href="{links.repository}/blob/main/NEWS.md#registry-snapshots">Registry snapshots for all six crates</a></p>
</section>

<section class="section">
  <h2 class="section-heading-eyebrow">2027-01-01 · er7-cli 0.4.1</h2>
  <div class="prose">
    <p>
      Typed with no arguments at a terminal, <code>er7</code> now prints its help instead of
      waiting for input. Pipelines behave as before.
    </p>
  </div>
</section>

<section class="section">
  <h2 class="section-heading-eyebrow">2027-01-01 · er7-redact 0.11.0 · er7-cli 0.4.0 · er7 0.10.0</h2>
  <div class="prose">
    <p>
      The built-in redaction policy no longer keeps the month and day of a date that is not
      written year-first. A new <code>year</code> action keeps the year of a year-first date and
      clears anything else. A policy file of your own that says <code>first 4</code> behaves as
      before, so change those lines to <code>year</code>. <code>er7-redact</code> also warns about
      a misspelled segment name and about an option that does nothing. All three releases require
      Rust 1.99.
    </p>
    <p>
      Rust code that matches on every <code>Action</code> needs an arm for <code>Year</code>. If
      you use the <code>cli</code>, <code>redact</code>, or <code>full</code> feature, update
      <code>er7</code> to 0.10.
    </p>
  </div>
</section>

<section class="section">
  <h2 class="section-heading-eyebrow">2026-12-29 · er7 0.9.0</h2>
  <div class="prose">
    <p>
      The <code>cli</code> feature now requires <code>er7-cli</code> 0.3, and the
      <code>redact</code> feature now requires <code>er7-redact</code> 0.10.2 or later in the 0.10
      series. If you use the <code>cli</code>, <code>redact</code>, or <code>full</code> feature,
      update <code>er7</code> to 0.9. With no features, nothing changes.
    </p>
  </div>
</section>

<section class="section">
  <h2 class="section-heading-eyebrow">2026-12-27 · er7-cli 0.3.0 · er7-redact 0.10.2</h2>
  <div class="prose">
    <p>
      Redaction now catches repeated names ending in Greek sigma even when punctuation changes.
      The <code>er7</code> command stops before writing an outline larger than 64 MiB.
      Use <code>--max-outline-bytes</code> for larger exports. Both commands reject malformed
      settings even when a later option replaces them. See the
      <a href="/install/">installation guide</a> for both commands.
    </p>
  </div>
</section>

<section class="section">
  <h2 class="section-heading-eyebrow">2026-12-26 · er7-core 0.1.1 · serde-er7 0.7.1</h2>
  <div class="prose">
    <p>
      <code>er7-core</code>&rsquo;s <code>Message::validate</code> checks whether a segment name is
      blank before rendering the segment to look for blank lines, and its documentation now notes
      that a parsed line with no segment name (<code>|X</code>) round-trips unchanged while failing
      <code>validate</code>. <code>serde-er7</code> updates its dependency documentation for the
      <code>er7-core</code> split and adds test coverage for its 4 KiB preallocation cap.
    </p>
  </div>
</section>

<section class="section">
  <h2 class="section-heading-eyebrow">2026-12-25 · er7-redact 0.10.1 · er7-cli 0.2.2</h2>
  <div class="prose">
    <p>
      Redaction reports use less memory on messages with long, non-standard segment names.
      Both commands keep errors on one line even when a file name contains a Unicode line
      or paragraph separator. The <code>er7</code> outline and decoded queries escape those
      separators too. Use <code>--query</code> with <code>--raw</code> to read the text as sent.
    </p>
  </div>
</section>

<section class="section">
  <h2 class="section-heading-eyebrow">2026-12-25 · er7 0.8.0 · er7-redact 0.10.0</h2>
  <div class="prose">
    <p>
      A policy file with lone carriage returns, the line ending of old Mac files and of ER7 itself,
      could lose the rules after one, so values those rules named were left in the output with no error or
      warning. Such a file is now an error. Upgrade from any earlier version, save policy files with
      LF or CRLF line endings, and check the output of any policy that is refused, since an earlier
      version may have skipped some of its rules.
    </p>
    <p>
      The <code>redact</code> feature of <code>er7</code> now uses <code>er7-redact</code> 0.10. If you
      use the <code>redact</code> or <code>full</code> feature, change the version to 0.8. With no
      features, nothing changes.
    </p>
  </div>
</section>

<section class="section">
  <h2 class="section-heading-eyebrow">2026-12-24 · er7 0.7.0 · er7-cli 0.2.0 · er7-redact 0.9.1</h2>
  <div class="prose">
    <p>
      The <code>redact</code> feature of <code>er7</code> now uses <code>er7-redact</code> 0.9, which
      refuses a mistyped policy line instead of redacting nothing for it. If you use the
      <code>redact</code>, <code>cli</code>, or <code>full</code> feature, change the version to 0.7.
      With no features, nothing changes.
    </p>
  </div>
</section>

<section class="section">
  <h2 class="section-heading-eyebrow">2026-12-22 · er7-redact 0.9.0</h2>
  <div class="prose">
    <p>
      A mistyped policy line such as <code>rejct mask</code> or <code>pid-5 clear</code> used to load
      as a rule that never matched, so nothing was redacted. It is now an error. The
      <code>er7-redact</code> command also no longer prints the first word of input it cannot read.
      Upgrade from any earlier version, and check your policies with <code>--report</code>. With the
      <code>redact</code> feature of <code>er7</code>, use <code>er7</code> 0.7.
    </p>
  </div>
</section>

<section class="section">
  <h2 class="section-heading-eyebrow">2026-12-22 · er7 0.6.0 · er7-redact 0.8.0 · serde-er7 0.7.0</h2>
  <div class="prose">
    <p>
      <code>er7</code> is now a thin wrapper over the new <code>er7-core</code>, with
      <code>redact</code>, <code>serde</code>, <code>fake</code>, and <code>cli</code> feature flags.
      The <code>er7</code> command moved to <code>er7-cli</code>, and gains <code>er7 fake</code> for
      synthetic messages. It also installs with <code>brew install er7-rust/tap/er7</code>.
    </p>
  </div>
</section>

<section class="section">
  <h2 class="section-heading-eyebrow">2026-12-20 · er7 0.5.4 · er7-redact 0.7.4 · serde-er7 0.6.3</h2>
  <h2 class="section-heading">Maintenance, dependency, and site updates</h2>
  <div class="prose">
    <p>
      Synchronized patch releases with no API, wire-shape, CLI, or redaction-policy changes.
      Updated lockfiles and CI pins, refreshed the post-quantum cryptography inventory, folded
      <code>serde-er7</code> integration tests into <code>tests/main.rs</code>, added tiered local
      CI tooling, and upgraded the site to TypeScript 7.1 with Schema.org JSON-LD entity and FAQ
      markup.
    </p>
  </div>
</section>

<section class="section">
  <h2 class="section-heading-eyebrow">2026-12-15 · er7 0.5.3 · er7-redact 0.7.3 · serde-er7 0.6.2</h2>
  <h2 class="section-heading">Bounded CLI input, segment-name escapes, and batch-reader fixes</h2>
  <div class="prose">
    <p>
      Both command-line tools now accept <code>--max-bytes &lt;BYTES&gt;</code> to refuse oversized
      inputs before buffering them. <code>er7</code> retires closed separators when opening a bare
      <code>MSH</code> header and adds the <code>batch_readers</code> fuzz target, and
      <code>er7-redact</code> decodes escapes on non-standard segment names and uses safe
      placeholders for BOM-prefixed replacements.
    </p>
  </div>
</section>

<section class="section">
  <h2 class="section-heading-eyebrow">2026-12-15 · er7 0.5.2 · er7-redact 0.7.2</h2>
  <h2 class="section-heading">Batch boundaries and redaction fixes</h2>
  <div class="prose">
    <p>
      The batch reader keeps local segments that could be mistaken for trailers after a batch
      closed. The redactor preserves segment numbering when it replaces a label and leaves
      groups of empty and explicit-null values intact. Both commands now report failures
      when flushing buffered output.
    </p>
  </div>
</section>

<section class="section">
  <h2 class="section-heading-eyebrow">2026-12-05 · er7 0.5.1 · er7-redact 0.7.1 · serde-er7 0.6.1</h2>
  <h2 class="section-heading">Fixes from a second audit</h2>
  <div class="prose">
    <p>
      Patch releases that close ways for patient detail to survive redaction under custom rules, and
      ways for a batch reader to drop or split part of a message. <code>cargo update</code> picks them
      up. Four changes alter behaviour: <code>er7 -o</code> needs a writable directory,
      <code>validate()</code> rejects segments that would be dropped as blank,
      <code>uncovered</code> can list a new kind of path, and a redacted segment name can be written
      as <code>REDACTED</code>.
    </p>
  </div>
</section>

<section class="section">
  <h2 class="section-heading-eyebrow">2026-12-03 · er7 0.5.0 · er7-redact 0.7.0 · serde-er7 0.6.0</h2>
  <h2 class="section-heading">A security and privacy audit, acted on</h2>
  <div class="prose">
    <p>
      An audit found a way for a few bytes of crafted binary input to crash a
      <code>serde-er7</code> consumer, and ways for patient detail to survive redaction. Both are
      fixed. The default redaction policy now names 77 positions, so redacted output changes:
      compare it on synthetic messages before upgrading a pipeline. The siblings now require
      <code>er7</code> 0.5.
    </p>
  </div>
</section>

<section class="section">
  <h2 class="section-heading-eyebrow">2026-11-27 · er7 0.4.0 · er7-redact 0.6.0 · serde-er7 0.5.0</h2>
  <h2 class="section-heading">Fail-closed nulls, a faster known-value sweep, and positional Serde formats</h2>
  <div class="prose">
    <p>
      <code>er7</code> now writes the exact text <code>""</code> as an escape sequence, so ordinary
      text can never become the explicit null by accident. <code>er7-redact</code> fails closed
      when a null cannot be carried, never copies a non-standard segment ID into a report or an
      error, and sweeps known values in linear time: a 100,000-repetition message went from about
      nine minutes to 0.17 seconds. <code>serde-er7</code> also reads positional sequences, so
      bincode and postcard round-trip. The siblings now require <code>er7</code> 0.4.
    </p>
  </div>
</section>

<section class="section">
  <h2 class="section-heading-eyebrow">2026-11-20</h2>
  <h2 class="section-heading">Releases no longer depend on a long-lived registry token</h2>
  <div class="prose">
    <p>
      All three crates now require crates.io Trusted Publishing. A release is a manual, exact
      dispatch of a protected GitHub workflow for one crate, version, and signed commit; a
      maintainer must approve its release environment before crates.io issues a short-lived OIDC
      credential. No push, tag, schedule, or other workflow completion can publish.
    </p>
    <p>
      The three publisher mappings and non-publishing exchanges were verified first. The public
      crate records now report Trusted-Publishing-only enforcement active for <code>er7</code>,
      <code>er7-redact</code>, and <code>serde-er7</code>, and the legacy local token has been
      removed.
    </p>
  </div>
</section>

<section class="section">
  <h2 class="section-heading-eyebrow">2026-09-02 · serde-er7 0.3.0</h2>
  <h2 class="section-heading">A typo in a hand-written JSON fixture can now name itself</h2>
  <div class="prose">
    <p>
      <code>Strict&lt;T&gt;</code> (for <code>Message</code>, <code>Segment</code>, and
      <code>Separators</code>) is a new, opt-in wrapper that reports an unrecognized JSON key by
      name instead of ignoring it &mdash; the plain types keep their unconditional tolerance for
      an unknown field. Two cases improve: a typo on a required key now names the actual mistake
      instead of a generic &ldquo;missing field&rdquo; that never mentions it, and a typo on the
      one optional key this crate has (<code>Separators::truncation</code>) is caught at all,
      where the plain type silently defaults it to <code>None</code>. Strictness nests, so
      <code>Strict&lt;Message&gt;</code> catches a typo inside a segment or its separators, not
      only at the top level.
    </p>
  </div>
</section>

<section class="section">
  <h2 class="section-heading-eyebrow">2026-08-30 · er7-redact 0.4.0</h2>
  <h2 class="section-heading">A redaction rule can now run a caller&rsquo;s own code</h2>
  <div class="prose">
    <p>
      <code>Action</code> gained a ninth variant, <code>Custom</code>, reached through
      <code>Action::custom(f)</code> &mdash; a closure with the same signature as
      <code>Action::apply</code> itself, run at exactly the point a built-in action would run.
      <strong>This is a breaking change</strong>: <code>Action</code> is not marked
      non-exhaustive, so code matching it exhaustively needs a new arm. A worked example ships
      alongside it: shifting an HL7&reg; timestamp by a per-patient offset, declined as a built-in
      action but now expressible as a custom one.
    </p>
  </div>
</section>

<section class="section">
  <h2 class="section-heading-eyebrow">2026-08-29 · er7 0.2.0, 0.2.1 · serde-er7 0.2.0 · er7-redact 0.3.0</h2>
  <h2 class="section-heading">The floor moved to 1.96, and known values now get caught wherever they repeat</h2>
  <div class="prose">
    <p>
      All three crates raised the minimum supported Rust version from current stable minus three to
      minus two — 1.95 to 1.96 — which never lands in a patch, so all three took a minor release.
      <code>er7-redact</code> carried one more breaking change of its own:
      <code>Policy</code> gained a public <code>search_known_values</code> field, defaulting to
      <code>true</code>, so a value redacted at one named position is now also redacted wherever
      else it repeats in the same message, case-insensitively and only as a whole word — a policy
      file turns it off with <code>known-values off</code>.
    </p>
    <p>
      Additive alongside it: <code>Redactor::uncovered</code> and the CLI&rsquo;s
      <code>--uncovered</code> flag report every leaf a policy names no rule for;
      <code>er7::read_messages</code> streams a batch one message at a time instead of holding the
      whole input; and <code>Segment::first_value</code> reads one field&rsquo;s first repetition
      and subcomponent straight off a segment already in hand.
    </p>
  </div>
</section>

<section class="section">
  <h2 class="section-heading-eyebrow">2026-08-26</h2>
  <h2 class="section-heading">The HL7 marks, marked</h2>
  <div class="prose">
    <p>
      HL7 International lets anyone use its word marks descriptively, and asks three things in
      return: the ® on a mark&rsquo;s first use on each page, a disclaimer wherever the marks
      appear, and Fast Healthcare Interoperability Resources called the &ldquo;HL7® FHIR®
      standard&rdquo;. This project now does all three, everywhere.
    </p>
    <p>
      Two decisions are visible enough to state. Sample messages, error strings, citation blocks,
      and code identifiers are <strong>not</strong> marked: a ® inside
      <code>MSH|^~\&amp;|…</code> corrupts the sample, and <code>no HL7 segments</code> is a
      diagnostic that gets grepped and asserted, not prose that gets read. And none of it rests on
      good intentions — a check in the repository fails the build if a page drifts. See the
      <a href="/trademarks/">trademark notice</a>.
    </p>
  </div>
</section>

<section class="section">
  <h2 class="section-heading-eyebrow">2026-08-26</h2>
  <h2 class="section-heading">What this project claims, and how to check it</h2>
  <div class="prose">
    <p>
      A set of documents that answer what an evaluation actually asks, rather than what a README
      usually says.
    </p>
    <ul>
      <li>
        <strong><a href="/benchmarks/">Benchmarks with their method</a>.</strong> Measured figures
        with confidence intervals, on a named machine and toolchain, from benchmarks anyone can run.
      </li>
      <li>
        <strong><a href="/comparison/">A comparison that says when to choose something else</a>.</strong>
        Interface engines, HAPI, the other Rust crates, and hand-rolled pipe splitting, in their
        actual categories — including four cases where one of those is the better answer.
      </li>
      <li>
        <strong>A statement of who is behind this, and what happens if he is not.</strong>
        <code>MAINTAINERS.md</code> inventories every publishing identity, says the bus factor is
        one, and lists what is missing rather than omitting it.
      </li>
      <li>
        <strong>A disclosure of how the software is built.</strong>
        <code>AI_STATEMENT.md</code> states where AI tooling is used, at what level, under which
        controls, and with which limitations still standing.
      </li>
    </ul>
  </div>
</section>

<section class="section">
  <h2 class="section-heading-eyebrow">2026-08-23 · er7-redact 0.2.0</h2>
  <h2 class="section-heading">A policy states its posture</h2>
  <div class="prose">
    <p>
      A redaction policy now says explicitly whether it accepts or rejects by default.
      <code>Policy::all_but_the_header()</code> rejects every value no rule accepts, keeping
      <code>MSH</code> intact — the posture to choose when the message is unfamiliar, because the
      failure mode of a missed rule is a redacted value rather than a leaked one.
      <strong>This is a breaking change</strong>: existing policies must say which posture they
      mean.
    </p>
  </div>
</section>

<section class="section">
  <h2 class="section-heading-eyebrow">2026-08-20</h2>
  <h2 class="section-heading">Single-value queries stopped walking the whole message</h2>
  <div class="prose">
    <p>
      <code>query</code> now returns on first match. Against a 402-segment message that is 85% off a
      field lookup and 92% off a subcomponent lookup. Fuzz targets and Criterion benchmarks landed
      in the same release, and the minimum supported Rust version — current stable minus three — was
      pinned across the workspace.
    </p>
  </div>
</section>

<section class="section">
  <h2 class="section-heading-eyebrow">2026-08-19</h2>
  <h2 class="section-heading">Three repositories became one workspace</h2>
  <div class="prose">
    <p>
      <code>er7</code>, <code>er7-redact</code>, and <code>serde-er7</code> were assembled into one
      Cargo workspace with their histories preserved. They still version and publish independently;
      what they now share is one <code>Cargo.lock</code>, one set of build checks, and one
      workspace-level specification holding the policy common to all three.
    </p>
  </div>
</section>

<section class="section">
  <h2 class="section-heading">Where updates appear</h2>
  <div class="table-wrap">
    <table class="table">
      <thead>
        <tr><th>Channel</th><th>What arrives there</th></tr>
      </thead>
      <tbody>
        <tr><td>This page</td><td>Announcements, written for readers</td></tr>
        <tr><td><a href={links.crate}>crates.io</a></td><td>Every release, per crate; the authoritative version list</td></tr>
        <tr><td><a href={links.repository}>GitHub</a></td><td>Commits, issues, and releases. <em>Watch → Releases only</em> is the low-volume subscription.</td></tr>
        <tr><td><a href="{links.repository}/blob/main/CHANGELOG.md"><code>CHANGELOG.md</code></a></td><td>Change-by-change detail</td></tr>
      </tbody>
    </table>
  </div>
  <div class="prose">
    <p>
      There is no mailing list and no social account. If one is added, it will be announced here
      first.
    </p>
  </div>
</section>

<section class="section">
  <h2 class="section-heading">Press and media</h2>
  <div class="prose">
    <p>
      <strong>Contact:</strong> Joel Parker Henderson,
      <a href={links.email}>joel@joelparkerhenderson.com</a>. Sole maintainer, and the only person
      who can speak for the project. Please say what you are writing and by when; a same-day reply
      is likely but not promised.
    </p>
    <p>
      <strong>Available on request:</strong> background on HL7 v2 and why a pipe-delimited encoding
      designed in the 1980s is still the backbone of hospital integration; why de-identifying a
      message without changing its shape is harder than it looks, and why the shape matters;
      commentary on memory safety and dependency auditing in health IT; the reasoning behind any
      design decision in the project, all of which is written down.
    </p>
    <h3>Boilerplate, ready to quote</h3>
  </div>
  <pre><code>{boilerplate}</code></pre>
  <div class="prose">
    <h3>Facts a story might need, all checkable</h3>
    <ul>
      <li>
        <strong>Six crates</strong>, published on crates.io (the first three from 2026-08-15;
        <code>er7-core</code>, <code>er7-cli</code>, and <code>er7-fake</code> split out on
        2026-12-22).
      </li>
      <li>
        <strong>Zero runtime dependencies in <code>er7-core</code></strong>, enforced by a test
        that fails if one is added.
      </li>
      <li>
        <strong>A byte-for-byte round trip</strong> holds for unmodified canonical input
        with matching render options.
      </li>
      <li>
        <strong>Redaction preserves segment order and field numbering.</strong> A
        <code>null</code> rule can collapse a field&rsquo;s repetitions and components.
        <code>--report</code> lists paths and actions. Review policy text before sharing
        and use synthetic messages for tickets.
      </li>
      <li>
        <strong>Seven licenses at the user&rsquo;s option</strong>, chosen so that a proprietary
        vendor and a public-sector project can both adopt it without asking.
      </li>
      <li>
        <strong>A minimum supported Rust version of current stable minus two</strong>, chosen
        because hospital toolchains are approved on a cycle measured in quarters.
      </li>
      <li><strong>Benchmarks and their method are published</strong>, with the reasons not to over-read them.</li>
    </ul>
    <h3>What this project will not say</h3>
  </div>
  <div class="callout callout-warning">
    <ul>
      <li>
        <strong>It is not certified or accredited by anyone.</strong> HL7 International has not
        assessed it. No conformance testing body has assessed it.
      </li>
      <li><strong>It is not a medical device</strong>, and it makes no clinical claim.</li>
      <li>
        <strong>It does not validate messages</strong> against the standard&rsquo;s tables, and never
        has. A story describing it as a validator would be wrong.
      </li>
      <li>
        <strong>It has no production track record to cite.</strong> It was first published in 2026.
        Any story implying hospital deployments would be inventing them.
      </li>
      <li>
        <strong>No benchmark comparison against another library exists</strong>, so no
        &ldquo;faster than X&rdquo; claim can be sourced to this project.
      </li>
      <li>
        <strong>No adoption or download figure will be offered as a success metric.</strong> The
        numbers are public on crates.io and are small, as you would expect of a project this age.
      </li>
      <li>
        <strong>No example, sample, or screenshot anywhere contains real patient data</strong>, and
        none ever will. Every one is synthetic, by policy.
      </li>
    </ul>
  </div>
  <div class="prose">
    <h3>Trademark</h3>
    <p>
      HL7® and FHIR® are registered trademarks of Health Level Seven International. This project
      implements a published encoding and is
      <strong>independent of, not affiliated with, and not endorsed by</strong> HL7 International.
      Please carry that qualifier in any coverage; a story that implies otherwise would be wrong in
      a way that matters to a standards body. The full notice is on the
      <a href="/trademarks/">trademarks page</a>.
    </p>
  </div>
</section>

<section class="section">
  <h2 class="section-heading">Corrections</h2>
  <div class="prose">
    <p>
      If something on this page — or anywhere in this project — stops being true, that is a defect
      and worth reporting the same way any other defect is. Everything here is written so it can be
      checked rather than believed, which only works if people check.
    </p>
  </div>
</section>
