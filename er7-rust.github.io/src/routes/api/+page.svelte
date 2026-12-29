<script lang="ts">
  import { crates } from '#lib/site.js';
  import type { PageData } from './$types';

  let { data }: { data: PageData } = $props();

  const featureProgram = `use er7::fake::{Faker, Kind};
use er7::redact::{Policy, Redactor};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut message = Faker::with_seed(7).message(Kind::AdtA01)?;
    Redactor::new(Policy::patient_identifiers()).redact(&mut message)?;
    assert_eq!(message.query("PID-5.1")?.as_deref(), Some("REDACTED"));

    let wrapped = er7::serde::Message::from(message);
    let json = serde_json::to_string(&wrapped)?;
    let restored: er7::serde::Message = serde_json::from_str(&json)?;
    restored.validate()?;
    assert_eq!(restored.to_er7(), wrapped.to_er7());
    Ok(())
}`;

  const entries = [
    { item: 'er7::parse', sig: 'fn(&str) -> Result<Message, Error>', note: 'needs an MSH/FHS/BHS header' },
    { item: 'er7::parse_with', sig: 'fn(&str, Separators) -> Message', note: 'headerless fragment; cannot fail' },
    { item: 'er7::split_messages', sig: 'fn(&str) -> Vec<&str>', note: 'batch input; slices borrow' },
    { item: 'er7::read_messages', sig: 'fn<R: BufRead>(R) -> MessageReader<R>', note: 'streamed one message at a time; call with_max_message_bytes on untrusted streams' }
  ];

  const messageMethods = [
    { m: 'segment(&str)', r: 'Option<&Segment>', p: 'the first segment with that name' },
    { m: 'segment_at(&str, usize)', r: 'Option<&Segment>', p: 'the 1-based Nth of that name' },
    { m: 'segment_at_mut(&str, usize)', r: 'Option<&mut Segment>', p: 'the same, mutable' },
    { m: 'segments_named(&str)', r: 'impl Iterator', p: 'every segment with that name' },
    { m: 'header()', r: 'Option<&Segment>', p: 'the segment that declared the delimiters' },
    { m: 'query(&str)', r: 'Result<Option<String>, Error>', p: 'first match at a path, decoded' },
    { m: 'query_all(&str)', r: 'Result<Vec<String>, Error>', p: 'every match, decoded' },
    { m: 'query_path(&Path)', r: 'Vec<String>', p: 'every match, path pre-parsed' },
    { m: 'query_path_raw(&Path)', r: 'Vec<String>', p: 'every match, exactly as sent' },
    { m: 'message_code()', r: 'Option<String>', p: 'MSH-9.1' },
    { m: 'trigger_event()', r: 'Option<String>', p: 'MSH-9.2' },
    { m: 'message_structure()', r: 'Option<String>', p: 'MSH-9.3' },
    { m: 'control_id()', r: 'Option<String>', p: 'MSH-10' },
    { m: 'version()', r: 'Option<String>', p: 'MSH-12.1' },
    { m: 'validate()', r: 'Result<(), ValidationError>', p: 'check tree structure' },
    { m: 'to_er7()', r: 'String', p: 'write with default options' },
    { m: 'to_er7_with(RenderOptions)', r: 'String', p: 'write, choosing the terminator' }
  ];

  const tree = `Message { separators: Separators, segments: Vec<Segment> }
Segment { name: String, fields: Vec<Field> }
Field { repetitions: Vec<Repetition> }
Repetition { components: Vec<Component> }
Component { subcomponents: Vec<Subcomponent> }
Subcomponent { raw: String }`;
</script>

<svelte:head>
  <title>{data.title}</title>
  <meta
    name="description"
    content="Choose an er7 crate and Cargo feature, stream large batches, validate message structure, and look up accessors, escapes, and errors."
  />
</svelte:head>

<section class="hero">
  <p class="hero-eyebrow">Reference</p>
  <h1>Rust API guide</h1>
  <p class="hero-tagline">
    Start with <code>er7::parse</code> for one message. For a batch that may be larger than
    memory, use <a href="#streaming"><code>er7::read_messages</code></a>.
  </p>
</section>

<nav class="toc" aria-label="On this page">
  <h2>On this page</h2>
  <ul>
    <li><a href="#crates">Crates and features</a></li>
    <li><a href="#combine">Combine features</a></li>
    <li><a href="#entry-points">Entry points</a></li>
    <li><a href="#streaming">Stream a batch</a></li>
    <li><a href="#tree">The value tree</a></li>
    <li><a href="#message">Message methods</a></li>
    <li><a href="#levels">Levels below Message</a></li>
    <li><a href="#configuration">Configuration</a></li>
    <li><a href="#escapes">Escape sequences</a></li>
    <li><a href="#validation">Structural validation</a></li>
    <li><a href="#errors">Errors</a></li>
  </ul>
</nav>

<section class="section">
  <h2 id="crates" class="anchor-heading section-heading">Crates and features</h2>
  <div class="prose">
    <p>
      By default, <code>er7</code> re-exports all of <code>er7-core</code>, which has zero
      dependencies. Enable individual features as needed, or use <code>full</code> for all four.
      Each crate name links to its full reference on docs.rs.
    </p>
  </div>
  <div class="table-wrap">
    <table class="table">
      <thead>
        <tr>
          <th>Task</th>
          <th>Crate</th>
          <th>Feature on <code>er7</code></th>
          <th>Path through <code>er7</code></th>
        </tr>
      </thead>
      <tbody>
        {#each crates as crate (crate.name)}
          {#if crate.api}
            <tr>
              <th scope="row"><a href={crate.api.guide}>{crate.api.task}</a></th>
              <td><a href={crate.docs}><code>{crate.name}</code></a></td>
              <td>{#if crate.api.feature}<code>{crate.api.feature}</code>{:else}Default{/if}</td>
              <td><code>er7::{crate.api.feature ? crate.api.feature + '::' : ''}{crate.api.item}</code></td>
            </tr>
          {/if}
        {/each}
      </tbody>
    </table>
  </div>
  <div class="prose">
    <p>
      For example, <code>cargo add er7 --features redact</code> makes
      <code>er7::redact::Redactor</code> available. If you depend directly on
      <code>er7-redact</code>, use <code>er7_redact::Redactor</code>.
    </p>
    <p>
      The <code>cli</code> feature exposes a library function. To install the
      <a href="/cli/"><code>er7</code> command</a>, run <code>cargo install er7-cli</code>.
    </p>
  </div>
</section>

<section class="section">
  <h2 id="combine" class="anchor-heading section-heading">Combine features</h2>
  <div class="prose">
    <p>
      Generate a synthetic admission, replace the patient name using the built-in policy,
      then check that a JSON round trip preserves the redacted message. The same seed
      repeats the input within one release of <code>er7-fake</code>.
    </p>
  </div>
  <pre><code>{`cargo add er7 --features fake,redact,serde
cargo add serde_json`}</code></pre>
  <pre><code>{featureProgram}</code></pre>
  <div class="prose">
    <p>
      The assertion checks one position in a synthetic fixture. Review
      <a href="/er7-redact/">what the policy leaves in place</a> before using it
      with messages from your own senders.
    </p>
  </div>
</section>

<section class="section">
  <h2 id="entry-points" class="anchor-heading section-heading">Entry points</h2>
  <div class="table-wrap">
    <table class="table">
      <thead>
        <tr>
          <th>Item</th>
          <th>Signature</th>
          <th>Notes</th>
        </tr>
      </thead>
      <tbody>
        {#each entries as row (row.item)}
          <tr>
            <td><code>{row.item}</code></td>
            <td><code>{row.sig}</code></td>
            <td>{row.note}</td>
          </tr>
        {/each}
      </tbody>
    </table>
  </div>
  <div class="callout">
    <p>
      <code>er7::parse</code> names both a module and a function. That is legal — they live in
      different namespaces — so <code>er7::parse(text)</code> calls the function and
      <code>er7::parse::split_messages</code> resolves the module path.
    </p>
  </div>
</section>

<section class="section">
  <h2 id="streaming" class="anchor-heading section-heading">Stream a batch</h2>
  <div class="prose">
    <p>
      Use <code>split_messages</code> when the whole batch is already in a string.
      For a file, pass a <code>BufReader&lt;File&gt;</code> to <code>read_messages</code>.
      The reader skips <a href="/format/#batch">envelope segments</a> and joins each
      message&rsquo;s segments with carriage returns. Parse the text inside the loop so that
      each tree is dropped before the next iteration.
    </p>
  </div>
  <pre><code>{`use std::io::BufRead;

fn count_messages(input: impl BufRead) -> Result<usize, Box<dyn std::error::Error>> {
    let mut count = 0;
    for item in er7::read_messages(input).with_max_message_bytes(1_048_576) {
        let text = item?;
        let message = er7::parse(&text)?;
        message.validate()?;
        count += 1;
    }
    Ok(count)
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let batch = b"BHS|^~\\\\&\\rMSH|^~\\\\&|TEST1\\rMSH|^~\\\\&|TEST2\\rBTS|2";
    assert_eq!(count_messages(&batch[..])?, 2);
    Ok(())
}`}</code></pre>
  <div class="prose">
    <p>
      The default is unlimited. This example caps each line and each assembled message at
      1 MiB. If either exceeds the limit, the reader discards the partial message, yields
      one <code>std::io::Error</code> of kind <code>InvalidData</code>, and stops.
    </p>
  </div>
</section>

<section class="section">
  <h2 id="tree" class="anchor-heading section-heading">The value tree</h2>
  <div class="prose">
    <p>
      Six types, one per level of the ER7 hierarchy. All fields are <code>pub</code>, so a message
      can be built from literals as well as parsed. All derive <code>Debug</code>,
      <code>Clone</code>, <code>PartialEq</code>, <code>Eq</code>; the four below
      <code>Segment</code> also derive <code>Default</code>.
    </p>
  </div>
  <pre><code>{tree}</code></pre>
  <div class="prose">
    <p>
      Only <code>Subcomponent</code> holds text, in <code>raw</code>, exactly as sent. Decoding
      happens on demand. Rendering preserves escape sequences and empty positions. By default
      it writes CR between segments and omits the final terminator. Parsing drops blank lines.
    </p>
  </div>
</section>

<section class="section">
  <h2 id="message" class="anchor-heading section-heading"><code>Message</code> methods</h2>
  <div class="table-wrap">
    <table class="table">
      <thead>
        <tr>
          <th>Method</th>
          <th>Returns</th>
          <th>Purpose</th>
        </tr>
      </thead>
      <tbody>
        {#each messageMethods as row (row.m)}
          <tr>
            <td><code>{row.m}</code></td>
            <td><code>{row.r}</code></td>
            <td>{row.p}</td>
          </tr>
        {/each}
      </tbody>
    </table>
  </div>
  <div class="prose">
    <p>
      Also <code>impl Display for Message</code>, equivalent to <code>to_er7()</code>.
    </p>
  </div>
</section>

<section class="section">
  <h2 id="levels" class="anchor-heading section-heading">Levels below <code>Message</code></h2>
  <div class="prose">
    <p>
      Every level exposes 1-based accessors matching HL7®&rsquo;s own numbering, each returning
      <code>Option</code>, plus a <code>_mut</code> variant. Index <code>0</code> returns
      <code>None</code> rather than element 1.
    </p>
  </div>
  <dl class="defs">
    <dt>Segment</dt>
    <dd>
      <code>field(n)</code>, <code>field_mut(n)</code>, <code>component(field, component)</code>,
      <code>first_value(field, component, &amp;seps)</code>, <code>is_header()</code>,
      <code>to_er7(&amp;seps)</code>, <code>to_text(&amp;seps)</code>
    </dd>
    <dt>Field</dt>
    <dd>
      <code>repetition(n)</code>, <code>repetition_mut(n)</code>, <code>component(n)</code>,
      <code>is_empty()</code>, <code>is_null()</code>, <code>to_er7</code>, <code>to_text</code>
    </dd>
    <dt>Repetition</dt>
    <dd>
      <code>component(n)</code>, <code>component_mut(n)</code>, <code>is_empty()</code>,
      <code>is_null()</code>, <code>to_er7</code>, <code>to_text</code>
    </dd>
    <dt>Component</dt>
    <dd>
      <code>subcomponent(n)</code>, <code>subcomponent_mut(n)</code>, <code>is_empty()</code>,
      <code>is_null()</code>, <code>to_er7</code>, <code>to_text</code>
    </dd>
    <dt>Subcomponent</dt>
    <dd>
      <code>new(raw)</code>, <code>value(&amp;seps)</code>, <code>set(value, &amp;seps)</code>,
      <code>is_empty()</code>, <code>is_null()</code>, <code>to_er7</code>, <code>to_text</code>
    </dd>
  </dl>
  <div class="callout callout-warning">
    <p>
      <code>to_text</code> decodes leaf text but keeps the structural delimiters, so its output is
      <strong>not re-parseable</strong>: a decoded <code>\F\</code> becomes a literal <code>|</code>.
      Use <code>to_er7</code> for anything that will be sent, stored, or parsed again.
    </p>
  </div>
</section>

<section class="section">
  <h2 id="configuration" class="anchor-heading section-heading">Configuration</h2>
  <dl class="defs">
    <dt>Separators</dt>
    <dd>
      Fields <code>field</code>, <code>component</code>, <code>repetition</code>,
      <code>escape</code>, <code>subcomponent</code>: <code>char</code>; <code>truncation</code>:
      <code>Option&lt;char&gt;</code>. Methods <code>default()</code>,
      <code>from_header(&amp;str)</code>, <code>validate()</code>, <code>is_delimiter(char)</code>,
      <code>encoding_characters()</code>. Derives <code>Copy</code>.
    </dd>
    <dt>Terminator</dt>
    <dd>
      <code>Cr</code> (default), <code>Lf</code>, <code>CrLf</code>. Method
      <code>as_str()</code>.
    </dd>
    <dt>RenderOptions</dt>
    <dd>
      <code>terminator: Terminator</code>, <code>trailing_terminator: bool</code>. Derives
      <code>Default</code> (<code>Cr</code>, <code>false</code>).
    </dd>
    <dt>Path</dt>
    <dd>
      <code>segment: String</code>; <code>segment_occurrence</code>, <code>field</code>,
      <code>repetition</code>, <code>component</code>, <code>subcomponent</code>:
      <code>Option&lt;usize&gt;</code>. Implements <code>FromStr</code>, <code>Display</code>,
      <code>Hash</code>.
    </dd>
    <dt>MessageReader&lt;R&gt;</dt>
    <dd>
      Returned by <code>er7::read_messages</code>. Method
      <code>with_max_message_bytes(usize)</code> bounds line and message size on untrusted streams
      (the default is unlimited).
    </dd>
  </dl>
</section>

<section class="section">
  <h2 id="escapes" class="anchor-heading section-heading">Escape sequences</h2>
  <div class="prose">
    <p>Module <code>er7::escape</code>.</p>
  </div>
  <div class="table-wrap">
    <table class="table">
      <thead>
        <tr>
          <th>Item</th>
          <th>Signature</th>
        </tr>
      </thead>
      <tbody>
        <tr>
          <td><code>escapes</code></td>
          <td><code>fn(&amp;str, &amp;Separators) -&gt; Escapes</code></td>
        </tr>
        <tr>
          <td><code>unescape</code></td>
          <td><code>fn(&amp;str, &amp;Separators) -&gt; Cow&lt;str&gt;</code></td>
        </tr>
        <tr>
          <td><code>escape</code></td>
          <td><code>fn(&amp;str, &amp;Separators) -&gt; Cow&lt;str&gt;</code></td>
        </tr>
        <tr>
          <td><code>decode_hex</code></td>
          <td><code>fn(&amp;str) -&gt; Option&lt;String&gt;</code></td>
        </tr>
      </tbody>
    </table>
  </div>
  <div class="prose">
    <p>
      <code>Escape</code> variants: <code>Text</code>, <code>Field</code>, <code>Component</code>,
      <code>Subcomponent</code>, <code>Repetition</code>, <code>EscapeCharacter</code>,
      <code>Hex</code>, <code>Highlight</code>, <code>Normal</code>, <code>Formatting</code>,
      <code>Local</code>, <code>SingleByteCharacterSet</code>, <code>MultiByteCharacterSet</code>,
      <code>Unknown</code>, <code>Unterminated</code>.
    </p>
  </div>
  <p><a href="/escapes/">The escape-sequence reference &rarr;</a></p>
</section>

<section class="section">
  <h2 id="validation" class="anchor-heading section-heading">Structural validation</h2>
  <div class="prose">
    <p>
      Call <code>Message::validate</code> after building, editing, or
      <a href="/serde-er7/">deserializing</a> a tree to check header delimiters, segment
      names, and unescaped separators in raw values. A failure returns
      <code>ValidationError</code>. For example, parsing preserves an unnamed segment,
      while validation rejects it.
    </p>
  </div>
  <pre><code>{`let text = "MSH|^~\\\\&|TEST\\r|X";
let message = er7::parse(text)?;
assert_eq!(message.to_er7(), text);
assert!(message.validate().is_err());`}</code></pre>
  <div class="prose">
    <p>
      This check has no knowledge of clinical meaning, message profiles, or required fields
      for a specific HL7 version. See the <a href="/ecosystem/">ecosystem guide</a> for
      dictionary-based conversion.
    </p>
  </div>
</section>

<section class="section">
  <h2 id="errors" class="anchor-heading section-heading">Errors</h2>
  <div class="prose">
    <p>
      <code>er7::Error</code> covers header, delimiter, and path errors. Streaming I/O
      and structural validation have separate error types.
    </p>
  </div>
  <div class="table-wrap">
    <table class="table">
      <thead>
        <tr>
          <th>Variant</th>
          <th>When</th>
        </tr>
      </thead>
      <tbody>
        <tr>
          <td><code>Empty</code></td>
          <td>the input held no non-blank lines</td>
        </tr>
        <tr>
          <td><code>MissingHeader(String)</code></td>
          <td>the first segment is not MSH, FHS, or BHS. Includes up to eight input characters</td>
        </tr>
        <tr>
          <td><code>BadHeader(String)</code></td>
          <td>the declared delimiters are unusable</td>
        </tr>
        <tr>
          <td><code>BadPath(String)</code></td>
          <td>a path could not be read</td>
        </tr>
      </tbody>
    </table>
  </div>
  <div class="prose">
    <p>
      For counters or shared logs, match the variant and use a fixed label.
      Formatting the error can include sender text, a delimiter, or the supplied path.
      An exhaustive match also lets the compiler flag a new variant on upgrade.
    </p>
    <pre><code>{`fn label(error: &er7::Error) -> &'static str {
    match error {
        er7::Error::Empty => "empty",
        er7::Error::MissingHeader(_) => "missing_header",
        er7::Error::BadHeader(_) => "bad_header",
        er7::Error::BadPath(_) => "bad_path",
    }
}

assert_eq!(label(&er7::parse("").unwrap_err()), "empty");
assert_eq!(label(&er7::parse("PID|1").unwrap_err()), "missing_header");
assert_eq!(label(&er7::parse("MSH").unwrap_err()), "bad_header");
let error = "PID-0".parse::<er7::Path>().unwrap_err();
assert_eq!(label(&error), "bad_path");`}</code></pre>
  </div>
</section>
