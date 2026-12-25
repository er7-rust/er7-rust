<script lang="ts">
  import { crates, versions } from '#lib/site.js';
  import { crateJsonLd, jsonLdScript } from '#lib/schema.js';
  import type { PageData } from './$types';

  let { data }: { data: PageData } = $props();

  const crate = crates.find((c) => c.name === 'er7-redact')!;

  const actions = [
    { written: 'keep', becomes: 'PATID1234', use: 'accepting a position, so a rejecting posture leaves it alone' },
    { written: 'clear', becomes: '', use: 'an address, a phone number — anything a placeholder would not help' },
    { written: 'null', becomes: '""', use: 'telling a receiver to clear its stored value' },
    { written: 'replace REDACTED', becomes: 'REDACTED', use: 'a name, where a placeholder reads better than a blank' },
    { written: 'mask *', becomes: '*********', use: 'a value whose length is wanted and whose content is not' },
    { written: 'first 4', becomes: 'PATI', use: 'a birth date reduced to its year' },
    { written: 'last 4', becomes: '1234', use: 'an account number reduced to the digits a human matches on' },
    { written: 'pseudonym', becomes: '73f419a72093eda0', use: 'an identifier that must stay linkable across messages' },
    { written: '(Rust only)', becomes: 'whatever your function returns', use: 'a real MAC, a lookup table, or a date shift — Action::custom, with no policy-file spelling' }
  ];

  const options = [
    { flag: '-p, --policy <FILE>', effect: 'Read rules from a policy file; may be repeated' },
    { flag: '-r, --rule <RULE>', effect: 'Add one rule, e.g. "PID-5 replace REDACTED"; may be repeated' },
    { flag: '--accept-all', effect: 'Accept every value no rule names; applied last, this switches off a policy file’s reject' },
    { flag: '--reject-all', effect: 'Reject every value no rule names, the MSH header included' },
    { flag: '--all-but-the-header', effect: 'Reject every value no rule names, but keep the MSH header so the message stays routable' },
    { flag: '-k, --key <KEY>', effect: 'Pseudonym key, a number; default 0' },
    { flag: '--key-file <FILE>', effect: 'Read the pseudonym key from FILE, which keeps it out of the process list and shell history' },
    { flag: '-m, --message <N>', effect: 'Use only the Nth message of the input' },
    { flag: '-t, --terminator <KIND>', effect: 'Segment terminator to write: cr (default), lf, crlf' },
    { flag: '--max-bytes <BYTES>', effect: 'Refuse input larger than BYTES bytes (a positive integer)' },
    { flag: '-o, --output <FILE>', effect: 'Write to FILE instead of standard output' },
    { flag: '--report', effect: 'Write what would change, and not the message' },
    { flag: '--uncovered', effect: 'Write the positions no rule names, instead of the redacted message' },
    { flag: '--show-policy', effect: 'Write the policy that would be applied, and exit' }
  ];

  const examples = [
    { name: 'redact_a_message', shows: 'The built-in policy end to end: what goes, what stays, and why the message still works.' },
    { name: 'write_a_policy', shows: 'Three ways to say what to redact — in Rust, from a file, or by extending a built-in.' },
    { name: 'reject_by_default', shows: 'The other posture: reject every value, with keep rules accepting what a test needs.' },
    { name: 'pseudonyms_and_linkage', shows: 'Why an identifier becomes a pseudonym rather than a blank, and what that costs.' },
    { name: 'read_the_report', shows: 'The audit trail: one row per position changed, and no values in it.' },
    { name: 'redact_absent_empty_null', shows: 'The three states HL7® keeps apart, and why redaction leaves two of them alone.' },
    { name: 'date_shift_with_a_custom_action', shows: 'A per-patient date shift built entirely on Action::custom — why there is no built-in ninth action for it.' }
  ];
</script>

<svelte:head>
  <title>{data.title}</title>
  <meta
    name="description"
    content="Tutorial, help, and examples for er7-redact: redact HL7 v2 messages in the ER7 encoding with a policy of paths and actions, stable pseudonyms, and a report of every position changed."
  />
  {@html jsonLdScript(crateJsonLd('er7-redact'))}
</svelte:head>

<section class="hero">
  <p class="hero-eyebrow">Subproject &middot; Tool</p>
  <h1>er7-redact</h1>
  <p class="hero-tagline">
    Remove patient detail from a message — without moving its shape, so everything downstream still
    behaves the way it did on the original.
  </p>
  <div class="button-row">
    <a class="button button-primary" href="#tutorial">Tutorial</a>
    <a class="button button-secondary" href={crate.docs}>API documentation</a>
    <a class="button button-secondary" href={crate.repository}>Source</a>
  </div>
</section>

<nav class="toc" aria-label="On this page">
  <a href="#what-it-is">What it is</a>
  <a href="#install">Install</a>
  <a href="#tutorial">Tutorial</a>
  <a href="#help">Help</a>
  <a href="#examples">Examples</a>
  <a href="#not">What it does not do</a>
</nav>

<section class="section" id="what-it-is">
  <h2 class="section-heading">What it is</h2>
  <div class="prose">
    <p>
      An integration team needs to strip patient detail from HL7&reg; v2 messages inside its own
      trust boundary &mdash; for staging feeds, internal troubleshooting, or structural inspection.
      <code>er7-redact</code> does that: a <strong>policy</strong> of HL7 paths and actions, applied
      to a message, plus a report of every position it changed. Public bug reports, repositories,
      and shared test suites still require synthetic fixtures rather than redacted real records.
    </p>
    <p>
      Redaction preserves <strong>segment order and field numbering</strong>.
      It edits leaf text and can also replace non-standard segment labels that contain
      sender text. The <code>null</code> action can collapse the contents of a field,
      repetition, or component into one explicit null.
    </p>
  </div>

  <div class="pair-grid">
    <figure>
      <figcaption>In</figcaption>
      <pre><code>{`PID|1||444333222^^^ACME&1.2.840.114398.1.100&ISO^MR||EVERYWOMAN^EVE^E||19620320|F`}</code></pre>
    </figure>
    <figure>
      <figcaption>Out</figcaption>
      <pre><code>{`PID|1||73f419a72093eda0^^^ACME&1.2.840.114398.1.100&ISO^MR||REDACTED^REDACTED^REDACTED||1962|F`}</code></pre>
    </figure>
  </div>
  <p class="er7-caption">
    The record number is a stable pseudonym, the name is a placeholder, the birth date is a year —
    and the built-in policy leaves the assigning authority, identifier type, and sex
    unchanged in this example.
  </p>
</section>

<section class="section" id="install">
  <h2 class="section-heading">Install</h2>
  <div class="pair-grid">
    <figure>
      <figcaption>Library</figcaption>
      <pre><code>{`cargo add er7-redact`}</code></pre>
    </figure>
    <figure>
      <figcaption>Command line</figcaption>
      <pre><code>{`cargo install er7-redact`}</code></pre>
    </figure>
  </div>
  <div class="prose">
    <p>
      This page documents <code>er7-redact</code> {versions['er7-redact']}. The Rust example below
      also calls <code>er7::parse</code>, so add <code>er7</code> {versions.er7} as a direct
      dependency too: <code>cargo add er7 er7-redact</code>.
    </p>
  </div>
</section>

<section class="section" id="tutorial">
  <h2 class="section-heading">
    <span class="section-heading-eyebrow">Tutorial</span>
    Redact a synthetic fixture, step by step
  </h2>

  <h3>1. Redact with the built-in policy</h3>
  <pre><code>{`er7-redact samples/adt_a08.er7 > redacted.er7`}</code></pre>
  <div class="prose">
    <p>
      <strong>Start from synthetic data.</strong> Run examples on an invented fixture such as
      <code>samples/adt_a08.er7</code>. For a bug first observed in real input, recreate the
      relevant structure with invented values before posting or committing it; never share or commit
      a redacted real message.
    </p>
    <p>Or, in Rust:</p>
  </div>
  <pre><code>{`use er7_redact::{Policy, Redactor};

let mut message = er7::parse(text)?;
let report = Redactor::new(Policy::patient_identifiers()).redact(&mut message)?;

println!("{}", message.to_er7());`}</code></pre>
  <div class="prose">
    <p>
      The built-in policy names 77 positions across <code>PID</code>, <code>NK1</code>,
      <code>PV1</code>, <code>GT1</code>, <code>IN1</code>, <code>IN2</code>, and
      <code>MRG</code> &mdash; the fields that carry a patient identifier across HL7 v2 releases
      (see the
      <a href={`${crate.repository}/spec/05-built-in-policies/index.md`}>normative policy table</a>).
    </p>
    <p>
      <strong>What this covers.</strong> Redaction is positional. It changes the positions a rule
      names, plus repeats of their values elsewhere while the known-value sweep is on. Everything
      else passes through unchanged: free text in <code>NTE-3</code> or <code>OBX-5</code>, a site's
      own <code>Z</code> segments, an identifier in a field no rule names. That holds unless the
      policy rejects by default. Before relying on a redaction inside your trust boundary, read what
      is left with <code>er7-redact --uncovered samples/adt_a08.er7</code>.
    </p>
  </div>

  <h3>2. Check what it did</h3>
  <pre><code>{`er7-redact --report samples/adt_a08.er7`}</code></pre>
  <pre><code>{`PID[1]-3[1].1.1  pseudonym
PID[1]-5[1].1.1  replace REDACTED
PID[1]-5[1].2.1  replace REDACTED
PID[1]-5[1].3.1  replace REDACTED
PID[1]-7[1].1.1  first 4`}</code></pre>
  <div class="prose">
    <p>
      Each row records one edit. Two edits to the same position can cancel each other out.
      In a batch, check the expected paths under <strong>each</strong>
      <code># message N</code> heading. Even a message with no edits gets a heading.
      Review comments about unrecognised payloads separately.
    </p>
    <p>
      Use <code>er7 --query</code> with a path such as <code>PID[1]-5[1].1.1</code>
      to check the result. The CLI replaces non-standard segment IDs with numbered
      labels because they can contain sender text. Those labels cannot be queried.
    </p>
    <p>
      In Rust, <code>Redactor::redact_with_shareable_report</code> and
      <code>Redactor::shareable_uncovered</code> use the same short labels as the command.
      They avoid copying a long segment name into every row.
    </p>
  </div>

  <h3>3. Say what you want redacted</h3>
  <pre><code>{`er7-redact -r "PID-5 replace REDACTED" -r "PID-7 first 4" message.er7`}</code></pre>
  <div class="prose">
    <p>
      Naming your own rules replaces the built-in policy rather than adding to it, so what runs can
      be predicted from the arguments. In Rust the same policy reads:
    </p>
  </div>
  <pre><code>{`use er7_redact::{Action, Policy};

let policy = Policy::accept_all()
    .with("PID-5", Action::redacted())?
    .with("PID-7", Action::First(4))?;`}</code></pre>
  <div class="prose">
    <p>
      <code>accept_all</code> is the starting point that redacts nothing until a rule says so. Every
      policy states one of two <strong>postures</strong> — accept by default, or reject by default —
      and there is no way to leave it unstated.
    </p>
  </div>
  <div class="prose">
    <p>
      Paths are <a href="/paths/"><code>er7</code> paths</a>, so everything that notation does works
      here: <code>OBX-5</code> covers every <code>OBX</code> in the message,
      <code>PID-13[2]</code> names one repetition, <code>PID-5.1</code> reaches one component.
    </p>
  </div>

  <h3>4. Keep the built-in list, and pin it</h3>
  <pre><code>{`er7-redact --show-policy > de-identify.policy   # the built-in list, as a file
$EDITOR de-identify.policy
er7-redact --policy de-identify.policy message.er7`}</code></pre>
  <div class="prose">
    <p>
      The built-in list may <em>grow</em> in a minor release — if a position turns out to carry
      patient detail, waiting for a major version to start redacting it would be the wrong trade —
      so a repository that needs the same redaction next year should check the file in.
    </p>
  </div>

  <h3>5. When you do not trust the list</h3>
  <pre><code>{`er7-redact --all-but-the-header message.er7`}</code></pre>
  <div class="prose">
    <p>
      Invert the posture: <strong>reject by default</strong>, keep the <code>MSH</code> header so the
      message stays routable, and name what to accept. This is the only thing that covers a local
      <code>Z</code> segment nobody has documented, and the only honest answer to &ldquo;is there
      anything else in there?&rdquo;.
    </p>
  </div>
  <pre><code>{`let policy = Policy::all_but_the_header()
    .with("OBX-2", Action::Keep)?
    .with("OBX-3", Action::Keep)?
    .with("OBX-5", Action::Keep)?;`}</code></pre>
  <div class="prose">
    <p>
      A <code>keep</code> rule <strong>accepts</strong> the position it names; any other action
      <strong>rejects</strong> it. Where a position is named by both, the reject wins — whichever
      order the two rules are in, and at whatever depth. A field in both lists is a policy somebody
      got wrong, and redacting it is the direction that fails safely.
    </p>
    <p>
      <code>--reject-all</code> goes one step further and takes the header too, which leaves the
      message unroutable. Reach for it when nothing about the input is trusted.
    </p>
  </div>
</section>

<section class="section" id="help">
  <h2 class="section-heading">
    <span class="section-heading-eyebrow">Help</span>
    Reference
  </h2>

  <h3>The nine actions</h3>
  <div class="table-wrap">
    <table class="table">
      <thead>
        <tr>
          <th>Written</th>
          <th><code>PATID1234</code> becomes</th>
          <th>Use for</th>
        </tr>
      </thead>
      <tbody>
        {#each actions as action (action.written)}
          <tr>
            <td><code>{action.written}</code></td>
            <td><code>{action.becomes}</code></td>
            <td>{action.use}</td>
          </tr>
        {/each}
      </tbody>
    </table>
  </div>
  <div class="prose">
    <p>
      <code>clear</code> and <code>null</code> are not interchangeable. An empty field says
      &ldquo;the sender said nothing about this&rdquo;; <code>""</code> says &ldquo;delete your
      stored value&rdquo;. A redacted copy for testing should not be telling anything to delete a
      record.
    </p>
  </div>

  <h3>The policy file</h3>
  <pre><code>{`# de-identify.policy

PID-3.1  pseudonym          # keep linkage, lose the record number
PID-5    replace REDACTED
PID-7    first 4            # a birth date reduced to its year
PID-11   clear
NTE-3    clear              # free text, where identifiers hide

accept                      # ...or "reject ACTION" for the other posture
unrecognised  refuse        # a payload that is not ER7 fails the run
known-values on             # sweep every repeat of a value already redacted`}</code></pre>
  <div class="prose">
    <p>
      One rule per line: a path, whitespace, an action. Blank lines are ignored, <code>#</code>
      starts a comment, and rules apply <strong>in order</strong>. Four reserved first words —
      <code>accept</code>, <code>reject</code>, <code>unrecognised</code>, and
      <code>known-values</code> — set what the policy does by default rather than naming a
      position, and a policy written back out states all of them, so a reader never has to infer
      which default was the quiet one.
    </p>
    <p>
      <code>known-values on</code> (the default) looks for a named value in other eligible
      leaves of the same message. After lowercasing, the value must have at least three
      Unicode scalar values and match a whole word. For example, <code>示例甲</code>
      matches inside <code>«示例甲»</code>. A repeat in <code>示例甲後</code> survives
      because a letter touches its end. Use <code>known-values off</code> to disable the sweep.
    </p>
    <p>
      <code>reject ACTION</code> turns the policy from &ldquo;redact these&rdquo; into &ldquo;redact
      everything except these&rdquo;, and <code>keep</code> is how a position is accepted back out
      of it. <code>unrecognised</code> covers input that is not ER7 at all: it has no positions in
      it, so no rule can speak to it, and the policy says outright whether it is refused, passed
      through, or masked whole.
    </p>
    <p>
      A malformed line is refused at load time, with the line number, and so is a line naming a
      segment that is not three characters such as <code>PID</code>, or a file whose lines end in
      anything but LF or CRLF. That strictness is deliberate:
      a typo in a policy means a value that silently was not redacted. A wrong name of the right
      shape, such as <code>PDI-5</code>, still loads. The command warns when no message has that
      segment, and when the whole policy redacts nothing. Check a new policy with
      <code>--report</code>.
    </p>
  </div>

  <h3>Command-line options</h3>
  <div class="table-wrap">
    <table class="table">
      <thead>
        <tr>
          <th>Option</th>
          <th>Effect</th>
        </tr>
      </thead>
      <tbody>
        {#each options as option (option.flag)}
          <tr>
            <td><code>{option.flag}</code></td>
            <td>{option.effect}</td>
          </tr>
        {/each}
      </tbody>
    </table>
  </div>

  <h3>Pseudonyms</h3>
  <div class="prose">
    <p>
      Clearing an identifier destroys the message as test data: nothing ties the patient here to the
      same patient in the next message. <code>pseudonym</code> replaces it with a stable stand-in
      instead, so every message redacted with the same key maps
      <code>PATID1234</code> the same way. A different key changes every pseudonym, but that is no
      assurance two data sets cannot be linked: the fields left in place, such as dates, codes, and
      free text, can still join them.
    </p>
  </div>
  <div class="callout">
    <p>
      <strong>A pseudonym is not a cryptographic guarantee.</strong> It is a keyed hash that
      preserves equality on purpose — that is what makes messages joinable, and it is also what
      leaks. Anyone holding the key can invert the mapping by trying every candidate identifier, and
      record numbers come from small spaces.
    </p>
    <p>
      Use it inside your own trust boundary — test environments, reproductions, CI fixtures. For
      data leaving it, use <code>clear</code> or <code>replace</code>, which leak nothing but the
      fact that a value was there.
    </p>
  </div>
</section>

<section class="section" id="examples">
  <h2 class="section-heading">Examples</h2>
  <div class="prose">
    <p>
      Seven runnable programs in the crate's <a href={`${crate.repository}/examples`}
        ><code>examples/</code></a
      > directory. Each asserts its own results, so a clean exit means it passed.
    </p>
  </div>
  <div class="table-wrap">
    <table class="table">
      <thead>
        <tr>
          <th>Example</th>
          <th>Shows</th>
        </tr>
      </thead>
      <tbody>
        {#each examples as example (example.name)}
          <tr>
            <td><code>{example.name}</code></td>
            <td>{example.shows}</td>
          </tr>
        {/each}
      </tbody>
    </table>
  </div>
  <pre><code>{`cargo run -p er7-redact --example redact_a_message`}</code></pre>
</section>

<section class="section" id="not">
  <h2 class="section-heading">What it does not do</h2>
  <div class="prose">
    <p>
      <strong>This is a positional editor, not a compliance tool.</strong>
    </p>
    <ul>
      <li>
        It cannot tell you whether the result is de-identified. That is a judgement about a whole
        data set, its recipients, and what else they hold — made by a person who is accountable for
        it.
      </li>
      <li>
        It does not know which positions <em>your</em> senders use. Run
        <code>er7 message.er7</code> and read what is actually in there before trusting any policy,
        including the built-in one.
      </li>
      <li>
        Free text can retain a first mention or a differently spelled repeat. Even a visually
        identical accent can have a different Unicode representation. If <code>NTE-3</code>
        must always be cleared, name that field explicitly in the policy.
      </li>
      <li>There is no way back: no mapping table, no key escrow, no undo.</li>
    </ul>
    <p>
      A message this crate has redacted is a message with less in it, which is progress, and is not
      the same thing as a safe one.
    </p>
  </div>
</section>

<section class="section">
  <h2 class="section-heading">Where to go next</h2>
  <div class="tag-list">
    <a class="tag" href={crate.repository}>Source</a>
    <a class="tag" href={crate.crate}>Crate</a>
    <a class="tag" href={crate.docs}>API documentation</a>
    <a class="tag" href={`${crate.repository}/spec`}>Specification</a>
    <a class="tag" href="/paths/">Path notation</a>
    <a class="tag" href="/ecosystem/">Ecosystem</a>
  </div>
</section>
