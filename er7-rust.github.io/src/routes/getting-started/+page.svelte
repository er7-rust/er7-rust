<script lang="ts">
  import type { PageData } from './$types';

  let { data }: { data: PageData } = $props();

  const fixtureMessage = `MSH|^~\\&|LAB|ACME|EHR|CLINIC|20261126091500||ORU^R01|MSG00042|P|2.5
PID|1||444333222^^^ACME^MR||EVERYWOMAN^EVE||19620320|F|||||555-0100~555-0199
OBX|1|NM|2093-3^Cholesterol^LN||187|mg/dL|||||F
OBX|2|NM|2571-8^Triglycerides^LN||""|mg/dL|||||F`;

  const fiveMinuteProgram = `use std::error::Error;

fn main() -> Result<(), Box<dyn Error>> {
    // 1. Parse. The header's own delimiters are used, never assumed.
    let text = std::fs::read_to_string("message.er7")?;
    let message = er7::parse(&text)?;
    println!("{} segments, a {:?}", message.segments.len(), message.message_code());

    // 2. Read by HL7® path. A missing position is None, not an error.
    println!("family name: {:?}", message.query("PID-5.1")?);
    println!("PID-99:      {:?}", message.query("PID-99")?);

    // 3. Repeating fields and repeated segments.
    println!("phones:      {:?}", message.query_all("PID-13.1")?);
    for obx in message.segments_named("OBX") {
        let test = obx.first_value(3, 2, &message.separators);
        let null = obx.field(5).is_some_and(er7::Field::is_null);
        println!("OBX:         {test:?}, value is the explicit null: {null}");
    }

    // 4. Edit a leaf. \`set\` escapes delimiters, so the message cannot break.
    let mut message = message;
    let separators = message.separators;
    let family = message
        .segment_at_mut("PID", 1)
        .and_then(|pid| pid.field_mut(5))
        .and_then(|field| field.repetition_mut(1))
        .and_then(|repetition| repetition.component_mut(1))
        .and_then(|component| component.subcomponent_mut(1))
        .ok_or("PID-5.1 is not in the message")?;
    family.set("SMITH & JONES", &separators);

    // 5. Write it back. Untouched text is reproduced byte for byte.
    println!("{}", message.to_er7().replace('\\r', "\\n"));
    Ok(())
}`;

  const fiveMinuteOutput = `4 segments, a Some("ORU")
family name: Some("EVERYWOMAN")
PID-99:      None
phones:      ["555-0100", "555-0199"]
OBX:         Some("Cholesterol"), value is the explicit null: false
OBX:         Some("Triglycerides"), value is the explicit null: true
MSH|^~\\&|LAB|ACME|EHR|CLINIC|20261126091500||ORU^R01|MSG00042|P|2.5
PID|1||444333222^^^ACME^MR||SMITH \\T\\ JONES^EVE||19620320|F|||||555-0100~555-0199
OBX|1|NM|2093-3^Cholesterol^LN||187|mg/dL|||||F
OBX|2|NM|2571-8^Triglycerides^LN||""|mg/dL|||||F`;

  const typedViewProgram = `use std::error::Error;

/// Your own typed view: er7 has no dictionary, so the meaning of each
/// position lives in your code, in one place.
#[derive(Debug)]
struct Patient {
    id: Option<String>,
    family: Option<String>,
    given: Option<String>,
    birth_date: Option<String>,
}

impl Patient {
    fn from_message(message: &er7::Message) -> Option<Patient> {
        let pid = message.segment("PID")?;
        let separators = &message.separators;
        Some(Patient {
            id: pid.first_value(3, 1, separators),
            family: pid.first_value(5, 1, separators),
            given: pid.first_value(5, 2, separators),
            birth_date: pid.first_value(7, 1, separators),
        })
    }
}

fn main() -> Result<(), Box<dyn Error>> {
    let text = std::fs::read_to_string("message.er7")?;
    let mut message = er7::parse(&text)?;
    println!("{:?}", Patient::from_message(&message));

    // Add a third phone number: a repetition is a Vec element like any other.
    let pid = message.segment_at_mut("PID", 1).ok_or("no PID")?;
    let phones = pid.field_mut(13).ok_or("no PID-13")?;
    let mut extra = er7::Repetition::default();
    extra.components.push(er7::Component::default());
    extra.components[0].subcomponents.push(er7::Subcomponent::new("555-0142"));
    phones.repetitions.push(extra);
    println!("{:?}", message.query_all("PID-13.1")?);
    Ok(())
}`;

  const decisionTree = `What do you want to do with HL7® v2 messages?
├── Inspect a file from a terminal  → er7-cli
├── Generate synthetic test data    → er7-fake (or er7 fake in a terminal)
├── Parse, query, edit, or stream   → er7 (or er7-core for zero dependencies)
├── Remove patient details         → er7-redact
└── Serialize a tree as JSON        → serde-er7`;

  const treeShape = `Message      { separators: Separators, segments: Vec<Segment> }
Segment      { name: String,           fields: Vec<Field> }
Field        { repetitions: Vec<Repetition> }       // split on ~
Repetition   { components: Vec<Component> }         // split on ^
Component    { subcomponents: Vec<Subcomponent> }   // split on &
Subcomponent { raw: String }                        // the text, escapes and all`;

  const glossaryRows = [
    { term: 'ER7', meaning: 'The pipe-hat text encoding of HL7 v2 (|^~\\&), as opposed to its XML encoding', code: 'what er7::parse reads and Message::to_er7 writes' },
    { term: 'Message', meaning: 'One header segment and the segments after it', code: 'er7::Message' },
    { term: 'Segment', meaning: 'One line, named by its first three characters (PID, OBX)', code: 'er7::Segment; message.segment("PID"), segments_named("OBX")' },
    { term: 'Header', meaning: 'The first segment, which declares the delimiters: MSH, or FHS/BHS in a batch', code: 'message.header(), Segment::is_header()' },
    { term: 'Field', meaning: 'A position in a segment, separated by |', code: 'er7::Field; segment.field(n)' },
    { term: 'Repetition', meaning: 'One occurrence of a repeating field, separated by ~', code: 'er7::Repetition; field.repetition(n), field.repetitions' },
    { term: 'Component', meaning: 'A part of a repetition, separated by ^', code: 'er7::Component; repetition.component(n)' },
    { term: 'Subcomponent', meaning: 'A part of a component, separated by &; the leaf that holds text', code: 'er7::Subcomponent; raw, value(), set()' },
    { term: 'Delimiters, encoding characters', meaning: 'The field separator (MSH-1) and the characters in MSH-2', code: 'er7::Separators; message.separators' },
    { term: 'Truncation character', meaning: 'The optional fifth MSH-2 character (v2.7 and later)', code: 'Separators::truncation: Option<char>' },
    { term: 'Escape sequence', meaning: '\\F\\, \\S\\, \\T\\, \\R\\, \\E\\, \\Xhh\\, and others, standing for a delimiter or other text', code: 'er7::escape::{escape, unescape, escapes}' },
    { term: 'Raw', meaning: 'Text as sent, escapes included', code: 'Subcomponent::raw; the er7 --raw flag' },
    { term: 'Absent', meaning: 'A position the message does not carry', code: 'None from an accessor or query' },
    { term: 'Empty', meaning: 'A position present with no text: ||', code: 'is_empty()' },
    { term: 'Explicit null', meaning: '"": the sender is clearing the value', code: 'is_null(); the constant er7::message::NULL' },
    { term: 'Path', meaning: 'A position written as text: PID-5.1, OBX[2]-5, PID-13[2]', code: 'er7::Path; message.query(path), query_all(path)' },
    { term: 'Occurrence', meaning: 'Which segment of a repeated name, 1-based: the [2] in OBX[2]-5', code: 'Path::segment_occurrence; message.segment_at(name, n)' },
    { term: 'Batch', meaning: 'Several messages in one file, optionally inside FHS/BHS envelopes', code: 'er7::split_messages, er7::read_messages' },
    { term: 'Terminator', meaning: 'What ends a segment: \\r on the wire, often \\n in files', code: 'er7::Terminator; RenderOptions' },
    { term: 'MSH-9, MSH-10, MSH-12', meaning: 'Message type, control ID, and version: the routing fields', code: 'message_code(), trigger_event(), control_id(), version()' },
    { term: 'Policy', meaning: 'What to redact, rule by rule, plus a default for everything else', code: 'er7_redact::Policy' },
    { term: 'Rule', meaning: 'One path and one action, such as PID-5 replace REDACTED', code: 'er7_redact::Rule' },
    { term: 'Action', meaning: 'What a rule does: keep, clear, null, replace, mask, first, last, pseudonym', code: 'er7_redact::Action' },
    { term: 'Posture', meaning: 'Whether a policy accepts or rejects a value no rule names', code: 'er7_redact::Posture' },
    { term: 'Known-value sweep', meaning: 'Redacting a value found at a named position wherever else it appears', code: 'Policy::search_known_values' },
    { term: 'Pseudonym', meaning: 'A stable stand-in for an identifier, keyed by a number', code: 'er7_redact::pseudonym; Redactor::with_key' },
    { term: 'Report', meaning: 'What a redaction changed: paths and actions, never values', code: 'er7_redact::Report, Change' },
    { term: 'Wire shape', meaning: 'How a tree serializes: a message is an object, a field an array of repetitions, a leaf a string', code: 'serde_er7::Message and the other wrappers' },
    { term: 'Strict', meaning: 'Deserialization that rejects an unknown key instead of ignoring it', code: 'serde_er7::Strict<T>' }
  ];
</script>

<svelte:head>
  <title>{data.title}</title>
  <meta
    name="description"
    content="Onboarding guide for the er7 workspace: parse your first HL7® v2 message in 5 minutes, choose between er7, er7-redact, and serde-er7, map HL7 v2 onto Rust types, and read the glossary."
  />
</svelte:head>

<section class="hero">
  <p class="hero-eyebrow">Onboarding</p>
  <h1>Getting started</h1>
  <p class="hero-tagline">
    Where to start if you are new to these crates, to HL7&reg; v2, or to both: parse your first
    message in five minutes, pick the crate you need, map HL7 v2 onto Rust types, and look up any
    term in the glossary.
  </p>
</section>

<nav class="toc" aria-label="On this page">
  <a href="#first-message">Your first message in 5 minutes</a>
  <a href="#which-crate">Which crate do I need?</a>
  <a href="#for-rust-developers">HL7 v2 for Rust developers</a>
  <a href="#glossary">Glossary</a>
</nav>

<section class="section" id="first-message">
  <h2 class="section-heading">
    <span class="section-heading-eyebrow">Tutorial</span>
    Your first message in 5 minutes
  </h2>
  <div class="prose">
    <p>
      From an empty directory to a parsed, queried, edited, and rewritten HL7 v2 message. Every
      output below was captured from a real run of the code shown, using a synthetic message.
    </p>
  </div>

  <h3>1. Make a project (30 seconds)</h3>
  <pre><code>{`cargo new hello-er7
cd hello-er7
cargo add er7`}</code></pre>
  <div class="prose">
    <p>
      <code>er7</code> has no third-party dependencies, so this builds in seconds. It needs Rust
      1.98 or later.
    </p>
  </div>

  <h3>2. Save a synthetic message (30 seconds)</h3>
  <div class="prose">
    <p>
      Save this as <code>message.er7</code>. Each segment goes on its own line; <code>er7</code>
      accepts <code>\r</code>, <code>\n</code>, or <code>\r\n</code> between segments.
    </p>
  </div>
  <pre><code>{fixtureMessage}</code></pre>
  <div class="prose">
    <p>
      <code>MSH</code> is the header, <code>PID</code> the patient, and each <code>OBX</code> one
      result. <code>|</code> separates fields, <code>^</code> components, and <code>~</code>
      repetitions. The two quote characters in the second <code>OBX</code> are the explicit null:
      &ldquo;clear this value&rdquo;.
    </p>
  </div>

  <h3>3. Read, edit, and write it (3 minutes)</h3>
  <div class="prose">
    <p>Replace <code>src/main.rs</code> with:</p>
  </div>
  <pre><code>{fiveMinuteProgram}</code></pre>
  <div class="prose">
    <p><code>cargo run</code> prints:</p>
  </div>
  <pre><code>{fiveMinuteOutput}</code></pre>
  <div class="prose">
    <ul>
      <li>
        <strong>Paths are 1-based</strong>, as in every HL7 document. <code>PID-5.1</code> is the
        first component of the fifth field.
      </li>
      <li>
        <strong>A missing position is <code>None</code></strong>, never a panic or an error. Only a
        message without a usable header fails to parse.
      </li>
      <li>
        <strong>The explicit null is not empty.</strong> <code>is_null</code> tells &ldquo;clear
        this value&rdquo; apart from &ldquo;nothing sent&rdquo;, and a database write needs to know
        which.
      </li>
      <li>
        <strong><code>set</code> takes text, not ER7.</strong> The <code>&amp;</code> became
        <code>\T\</code> on the wire, so it cannot split the component.
      </li>
    </ul>
  </div>

  <h3>4. The same from the command line (1 minute)</h3>
  <pre><code>{`cargo install er7-cli    # or: brew install er7-rust/tap/er7
er7 message.er7
er7 -q PID-5.1 -q PID-13 message.er7`}</code></pre>
  <div class="prose">
    <p>
      <code>er7 message.er7</code> prints every value with the path that names it, and
      <code>-q</code> extracts just the values at those paths.
    </p>
  </div>

  <h3>5. Redact patient identifiers (bonus)</h3>
  <pre><code>{`cargo install er7-redact
er7-redact message.er7
er7-redact --report message.er7`}</code></pre>
  <div class="prose">
    <p>
      The built-in policy can change an entire note if it repeats a name replaced elsewhere.
      A name found only in the note can survive. See the
      <a href="/er7-redact/"><code>er7-redact</code> guide</a> to compare edits with the
      positions no rule names. Use synthetic fixtures for public issues and committed tests.
    </p>
  </div>
</section>

<section class="section" id="which-crate">
  <h2 class="section-heading">Which crate do I need?</h2>
  <div class="prose">
    <p>Pick the tasks you need. You can combine them in one program.</p>
  </div>
  <pre><code>{decisionTree}</code></pre>
  <div class="table-wrap">
    <table class="table">
      <thead>
        <tr>
          <th>Crate</th>
          <th>Command</th>
          <th>Depends on</th>
          <th>Gives you</th>
        </tr>
      </thead>
      <tbody>
        <tr>
          <td><a href="/api/"><code>er7</code></a></td>
          <td><code>cargo add er7</code></td>
          <td><code>er7-core</code></td>
          <td><code>parse</code>, <code>Message</code>, paths and <code>query</code>, escapes, <code>to_er7</code>, batch reading; features add the rest</td>
        </tr>
        <tr>
          <td><a href="/er7-redact/"><code>er7-redact</code></a></td>
          <td><code>cargo add er7 er7-redact</code></td>
          <td><code>er7-core</code></td>
          <td><code>Policy</code>, <code>Redactor</code>, <code>Report</code>, and pseudonyms. Install the CLI with <code>cargo install er7-redact</code></td>
        </tr>
        <tr>
          <td><a href="/serde-er7/"><code>serde-er7</code></a></td>
          <td><code>cargo add er7 serde-er7</code></td>
          <td><code>er7-core</code>, <code>serde</code></td>
          <td><code>Serialize</code> and <code>Deserialize</code> wrappers for every <code>er7</code> type, plus <code>Strict&lt;T&gt;</code></td>
        </tr>
        <tr>
          <td><a href="/api/#streaming"><code>er7-core</code></a></td>
          <td><code>cargo add er7-core</code></td>
          <td>Nothing</td>
          <td>The same encoding API under <code>er7_core</code>, including <code>read_messages</code> for large batches</td>
        </tr>
        <tr>
          <td><a href="/api/#combine"><code>er7-fake</code></a></td>
          <td><code>cargo add --dev er7-fake</code></td>
          <td><code>er7-core</code>, <code>fastrand</code></td>
          <td>Synthetic messages in tests and examples</td>
        </tr>
        <tr>
          <td><a href="/cli/"><code>er7-cli</code></a></td>
          <td><code>cargo install er7-cli</code></td>
          <td><code>er7-core</code>, <code>er7-fake</code>, <code>clap</code></td>
          <td>The <code>er7</code> command, including <code>er7 fake</code></td>
        </tr>
      </tbody>
    </table>
  </div>
  <div class="prose">
    <p>
      To use one crate name in your code, run <code>cargo add er7 --features redact,serde</code>
      and refer to <code>er7::redact::Redactor</code> and <code>er7::serde::Message</code>.
      Apply the policy before serializing. Check which positions the policy covers for your
      senders. See the <a href="/api/#combine">worked example with a synthetic message</a>.
    </p>
    <p>
      <strong>Not here:</strong> no dictionary, no conformance validation, no MLLP transport, and no
      conversion to the <a href="https://www.hl7.org/fhir/">HL7® FHIR® standard</a>. See <a href="/comparison/">comparisons</a> when
      an interface engine, HAPI, or another Rust crate fits better.
    </p>
  </div>
</section>

<section class="section" id="for-rust-developers">
  <h2 class="section-heading">HL7 v2 for Rust developers</h2>
  <div class="prose">
    <p>
      How an HL7 v2 message maps onto Rust types in <code>er7</code>, and the handful of places
      where HL7 conventions surprise a Rust developer. For the wire encoding itself, see the
      <a href="/format/">ER7 format guide</a>.
    </p>
  </div>
  <h3>The tree is nested <code>Vec</code>s</h3>
  <pre><code>{treeShape}</code></pre>
  <div class="prose">
    <p>
      Nothing is cached, so mutating any <code>Vec</code> directly is safe. Every node is
      <code>Clone</code>. HL7 numbers from 1 (and the accessors return <code>Option</code>, with
      index <code>0</code> returning <code>None</code>), while the underlying <code>Vec</code>s
      number from 0: <code>segment.fields[4]</code> is <code>PID-5</code>, and in <code>MSH</code>
      field 1 is the field separator itself (<code>fields[0]</code> holds <code>|</code>).
    </p>
    <p>
      <strong>No dictionary:</strong> define your own typed view that names each position once, and
      push directly onto <code>repetitions</code> or <code>fields</code> to add elements:
    </p>
  </div>
  <pre><code>{typedViewProgram}</code></pre>
  <div class="prose">
    <p>
      <strong>Batches and streams:</strong> <code>er7::split_messages(&amp;text)</code> splits a
      string you already hold. <code>er7::read_messages(reader)</code> reads one message at a time
      from any <code>BufRead</code>; on untrusted streams, call
      <code>.with_max_message_bytes(limit)</code> on the returned <code>MessageReader</code> to
      bound line and message memory (the default is unlimited).
    </p>
  </div>
</section>

<section class="section" id="glossary">
  <h2 class="section-heading">Glossary</h2>
  <div class="prose">
    <p>
      HL7 v2 terms as they appear in these crates, paired with the Rust type or call that carries
      each one.
    </p>
  </div>
  <div class="table-wrap">
    <table class="table">
      <thead>
        <tr>
          <th>Term</th>
          <th>Meaning</th>
          <th>In Rust</th>
        </tr>
      </thead>
      <tbody>
        {#each glossaryRows as row (row.term)}
          <tr>
            <td><strong>{row.term}</strong></td>
            <td>{row.meaning}</td>
            <td><code>{row.code}</code></td>
          </tr>
        {/each}
      </tbody>
    </table>
  </div>
</section>
