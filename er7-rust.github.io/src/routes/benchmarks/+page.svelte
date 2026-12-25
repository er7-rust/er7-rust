<script lang="ts">
  import { links } from '#lib/site.js';
  import type { PageData } from './$types';

  let { data }: { data: PageData } = $props();

  // Measured 2026-12-25 on an Apple M4 Max, macOS 27.2.1, rustc 1.100.1,
  // aarch64-apple-darwin, release profile. Criterion, 100 samples each; the
  // figure is Criterion's estimate and the bracket is its confidence interval.
  const parsing = [
    { name: 'parse/small', time: '2.32 µs', range: '2.29 – 2.36', extra: '72.6 MiB/s · ≈ 430,000 messages/second' },
    { name: 'parse/large', time: '237.0 µs', range: '234.1 – 239.8', extra: '86.6 MiB/s · ≈ 4,200 messages/second · ≈ 590 ns/segment' }
  ];

  const writing = [
    { name: 'render/small', time: '384 ns', range: '378 – 390', extra: '≈ 2.6 million messages/second' },
    { name: 'render/large', time: '22.4 µs', range: '22.1 – 22.7', extra: '≈ 44,600 messages/second' },
    { name: 'render/large_crlf_trailing', time: '22.3 µs', range: '22.0 – 22.6', extra: 'A non-default terminator costs nothing measurable' }
  ];

  const escapes = [
    { name: 'escape/escape_plain', time: '9.1 ns', range: '9.0 – 9.2', extra: 'A value with nothing to escape — the common case' },
    { name: 'escape/escape_delimited', time: '108.9 ns', range: '107.9 – 110.1', extra: 'A value full of delimiters' },
    { name: 'escape/unescape_sequenced', time: '153.1 ns', range: '151.1 – 155.2', extra: 'A value full of escape sequences to decode' },
    { name: 'escape/tokenize_sequenced', time: '103.5 ns', range: '101.9 – 105.2', extra: 'Iterating the sequences without decoding' }
  ];

  const queries = [
    { name: 'query/subcomponent', time: '77.1 ns', range: '76.6 – 77.7', extra: 'PID-3.4.2' },
    { name: 'query/last_segment', time: '128.5 ns', range: '127.4 – 129.6', extra: 'NTE-3' },
    { name: 'query/field', time: '197.3 ns', range: '195.5 – 199.4', extra: 'PID-3' },
    { name: 'query/all_segments', time: '8.36 µs', range: '8.29 – 8.42', extra: 'query_all("OBX-5") — 200 matches, ≈ 42 ns each' }
  ];

  const groups = [
    { heading: 'Parsing', rows: parsing },
    { heading: 'Writing', rows: writing },
    { heading: 'Escape sequences', rows: escapes },
    { heading: 'Queries', rows: queries }
  ];
</script>

<svelte:head>
  <title>{data.title}</title>
  <meta
    name="description"
    content="Measured figures for parsing, writing, escaping, and querying HL7® v2 messages in ER7 — with the machine, the toolchain, the confidence intervals, and how not to read them."
  />
</svelte:head>

<section class="hero">
  <p class="hero-eyebrow">Benchmarks</p>
  <h1>Benchmarks</h1>
  <p class="hero-tagline">
    Measured numbers for the operations that dominate any ER7 workload, plus the machine they came
    from and the caveats that make them meaningful.
  </p>
</section>

<section class="section">
  <div class="stat-row">
    <div class="stat">
      <span class="stat-value">237 µs</span>
      <span class="stat-label">to parse a 402-segment lab result</span>
    </div>
    <div class="stat">
      <span class="stat-value">10×</span>
      <span class="stat-label">cheaper to write a message than to parse it</span>
    </div>
    <div class="stat">
      <span class="stat-value">77 ns</span>
      <span class="stat-label">for one query, whatever the message length</span>
    </div>
    <div class="stat">
      <span class="stat-value">0</span>
      <span class="stat-label">dependencies linked into any of it</span>
    </div>
  </div>
</section>

<section class="section">
  <h2 class="section-heading">The inputs</h2>
  <div class="prose">
    <p>
      Two synthetic messages — never real patient data — chosen to bracket what production traffic
      looks like.
    </p>
  </div>
  <div class="table-wrap">
    <table class="table">
      <thead>
        <tr><th>Input</th><th>Shape</th><th>Size</th><th>Segments</th></tr>
      </thead>
      <tbody>
        <tr>
          <td><strong>small</strong></td>
          <td>An <code>ADT^A08</code>: <code>MSH</code>, <code>EVN</code>, <code>PID</code>, <code>PV1</code></td>
          <td>177 bytes</td>
          <td>4</td>
        </tr>
        <tr>
          <td><strong>large</strong></td>
          <td>An <code>ORU^R01</code> with 200 <code>OBX</code> segments, each followed by an <code>NTE</code> carrying an escape sequence</td>
          <td>21,520 bytes</td>
          <td>402</td>
        </tr>
      </tbody>
    </table>
  </div>
  <div class="prose">
    <p>
      The small message is the shape most interfaces move in bulk. The large one is the shape that
      decides whether a parser is fast enough for a day&rsquo;s traffic.
    </p>
  </div>
</section>

<section class="section">
  <h2 class="section-heading">Results</h2>
  <div class="prose">
    <p>
      Measured <strong>2026-12-25</strong>. Apple M4 Max, macOS 27.2.1, <code>rustc 1.100.1</code>,
      <code>aarch64-apple-darwin</code>, release profile. Criterion, 100 samples per benchmark; the
      figure is Criterion&rsquo;s estimate and the bracket is its confidence interval.
    </p>
  </div>
  {#each groups as group (group.heading)}
    <h3>{group.heading}</h3>
    <div class="table-wrap">
      <table class="table">
        <thead>
          <tr><th>Benchmark</th><th>Time</th><th>Interval</th><th>Notes</th></tr>
        </thead>
        <tbody>
          {#each group.rows as row (row.name)}
            <tr>
              <td><code>{row.name}</code></td>
              <td>{row.time}</td>
              <td>{row.range}</td>
              <td>{row.extra}</td>
            </tr>
          {/each}
        </tbody>
      </table>
    </div>
  {/each}
  <div class="prose">
    <p>
      Three things are worth carrying away. Parsing gets <em>more</em> efficient per byte as
      messages grow, because per-message fixed costs amortise away. Writing is roughly ten times
      cheaper than parsing, which matters for the common integration shape: parse once, edit, write
      many. And a single <code>query</code> returns on first match rather than walking the whole
      message, so looking up <code>PID-3.4.2</code> in a 402-segment message costs about what it
      costs in a four-segment one.
    </p>
    <p>
      The plain escape case is the one to watch: escaping a value that needs no escaping costs about
      ten nanoseconds and does not allocate, which is what keeps whole-message writing cheap.
    </p>
  </div>
</section>

<section class="section">
  <h2 class="section-heading">Running them yourself</h2>
  <div class="prose">
    <p>
      The benchmarks live in <code>er7-bench/</code>, a workspace member that is
      <strong>not published</strong>. It exists so that <code>er7</code> itself can keep both
      <code>[dependencies]</code> and <code>[dev-dependencies]</code> empty — a rule its own test
      enforces — while Criterion lives one directory over, where it cannot reach the audit surface
      of the crate being measured.
    </p>
  </div>
  <pre><code>{`cargo bench -p er7-bench

# Record a baseline, change something, then compare against it.
cargo bench -p er7-bench -- --save-baseline before
cargo bench -p er7-bench -- --baseline before

# One group only.
cargo bench -p er7-bench -- parse`}</code></pre>
  <div class="prose">
    <p>Criterion writes an HTML report to <code>target/criterion/report/index.html</code>.</p>
  </div>
</section>

<section class="section">
  <h2 class="section-heading">Optimisation history</h2>
  <div class="prose">
    <p>Changes made because a benchmark said so, rather than because the code looked slow.</p>
  </div>
  <div class="table-wrap">
    <table class="table">
      <thead>
        <tr><th>Change</th><th>Effect</th></tr>
      </thead>
      <tbody>
        <tr>
          <td>
            <a href="{links.repository}/commit/821a7dc"><code>821a7dc</code></a>
            — stop <code>query</code> walking the whole message to return one value
          </td>
          <td>
            <code>query/field</code> &minus;85%, <code>query/subcomponent</code> &minus;92%. Single-value
            lookup went from proportional to message length to effectively constant.
          </td>
        </tr>
      </tbody>
    </table>
  </div>
</section>

<section class="section">
  <h2 class="section-heading">How to read these numbers, and how not to</h2>
  <div class="callout callout-warning">
    <ol>
      <li>
        <strong>These are single-machine numbers on fast hardware.</strong> An M4 Max is not an
        interface engine in a hospital data centre. Treat the ratios as the durable finding, and the
        absolute figures as an upper bound.
      </li>
      <li>
        <strong>No comparison to another library is claimed.</strong> Benchmarking someone
        else&rsquo;s library fairly is hard, and benchmarking it unfairly is worse than not doing
        it. The <a href="/comparison/">comparison page</a> compares design and scope instead,
        without inventing numbers.
      </li>
      <li>
        <strong>Criterion&rsquo;s outlier counts are not noise to ignore.</strong> Runs on a laptop
        routinely report 5&ndash;9% high-severe outliers from scheduling. Compare against a saved
        baseline on the same machine rather than against a number on this page.
      </li>
      <li>
        <strong>Nothing here is a latency guarantee.</strong> These are library operations, not an
        end-to-end interface benchmark; a real feed spends most of its time in I/O, TLS, and the
        receiving system.
      </li>
    </ol>
  </div>
</section>

<section class="section">
  <h2 class="section-heading"><code>er7-redact</code> benchmarks</h2>
  <div class="prose">
    <p>
      The companion <code>er7-redact-bench</code> crate benchmarks <code>Redactor::redact</code> on
      a synthetic <code>ADT^A08</code> message, a 50-message batch, a long-note known-value sweep
      including punctuation-prefixed phone numbers, and accept-by-default versus reject-by-default
      postures.
    </p>
  </div>
  <pre><code>{`cargo bench -p er7-redact-bench`}</code></pre>
  <div class="prose">
    <p>
      See <a href="{links.repository}/blob/main/BENCHMARKS.md"><code>BENCHMARKS.md</code></a> for
      measured baselines and methodology. Redacting that message takes about 34 µs with the
      built-in policy. About 13 µs of that is the search for removed values in the rest of the
      message, which is on by default because it stops leaks.
    </p>
  </div>
</section>

<section class="section">
  <h2 class="section-heading">Fuzzing</h2>
  <div class="prose">
    <p>
      Performance work is only safe next to correctness work. The crate carries
      <code>cargo-fuzz</code> targets alongside these benchmarks — <code>parse_roundtrip</code>,
      <code>parse_with_total</code>, <code>escape_roundtrip</code>, <code>query_paths</code>,
      <code>malformed_header</code>, <code>escape_custom_delimiters</code>, and
      <code>repeating_fields</code> —
      and each asserts a property the specification states rather than merely checking for panics.
    </p>
  </div>
  <pre><code>{`cd er7-core && cargo +nightly fuzz run parse_roundtrip -- -max_total_time=60`}</code></pre>
  <div class="prose">
    <p>
      The full write-up, with the method and the raw Criterion output, is
      <a href="{links.repository}/blob/main/BENCHMARKS.md"><code>BENCHMARKS.md</code></a> in the
      repository.
    </p>
  </div>
</section>
