<script lang="ts">
  import { links, versions } from '#lib/site.js';
  import type { PageData } from './$types';

  let { data }: { data: PageData } = $props();
</script>

<svelte:head>
  <title>{data.title}</title>
  <meta
    name="description"
    content="Install the er7 command with cargo, Homebrew, or apt, and the er7 library: the command-line tools, the libraries, building from source, the requirements, and how to verify the install."
  />
</svelte:head>

<section class="hero">
  <p class="hero-eyebrow">Install</p>
  <h1>Install</h1>
  <p class="hero-tagline">
    Three ways in. If you only want to look at an HL7® v2 message and get on with your day, start
    with the command line — it needs no Rust knowledge at all.
  </p>
</section>

<section class="section">
  <h2 class="section-heading" id="cargo">The command line</h2>
  <div class="prose">
    <p>
      Two binaries. Each is a single self-contained executable with nothing to install alongside it
      — no JVM, no interpreter, no service, no configuration file. With Rust, on any platform,
      install them with cargo. Without Rust, get <code>er7</code> from
      <a href="#homebrew">Homebrew</a> on macOS or Linux, or <code>er7</code> and
      <code>er7-redact</code> from <a href="#apt">apt</a> on Debian or Ubuntu.
    </p>
  </div>
  <pre><code>{`cargo install er7-cli       # installs \`er7\`
cargo install er7-redact    # installs \`er7-redact\``}</code></pre>
  <div class="prose">
    <p>
      <code>cargo install</code> puts them in <code>~/.cargo/bin</code>, which Rust&rsquo;s installer
      adds to your <code>PATH</code>.
    </p>
  </div>
  <pre><code>{`er7 fake oru-r01 > message.er7         # a synthetic message
er7 message.er7                        # every value, with the path that names it
er7 --query PID-5.1 message.er7        # read one value
er7 --query OBX-5 message.er7          # every match, one per line
er7 --raw --query OBX-5 message.er7    # text as sent, escapes not decoded
er7 --normalize --terminator lf m.er7  # rewrite as canonical ER7
er7 --message 2 batch.er7              # the second message of a batch

er7-redact message.er7                 # redact with the built-in policy
er7-redact --report message.er7        # say what would change, change nothing
er7-redact --show-policy               # the built-in policy, as an editable file
er7-redact -p my.policy message.er7    # apply your own policy file
er7-redact -r "NTE-3 clear" m.er7      # or one rule, inline`}</code></pre>
  <div class="prose">
    <p>
      Every label in <code>er7</code>&rsquo;s default outline is itself a valid query, so you can
      read a path off the output and paste it straight back in. Reading is from a named file or
      standard input, writing to standard output or a named file with <code>-o</code>. The
      <a href="/cli/">command-line page</a> documents every flag.
    </p>
  </div>
  <div class="callout callout-warning">
    <p>
      <strong>Before piping patient data anywhere</strong>, note that
      <code>er7-redact --report</code> prints paths and actions and <em>no values</em>, which is the
      form that can safely go into a ticket. Nothing in this family writes a log, opens a socket, or
      reads a configuration file: the only bytes that leave are the ones you asked for.
    </p>
  </div>
</section>

<section class="section">
  <h2 class="section-heading" id="homebrew">Homebrew (macOS and Linux)</h2>
  <pre><code>brew install er7-rust/tap/er7</code></pre>
  <div class="prose">
    <p>
      This installs a prebuilt <code>er7</code> binary for arm64 or x86-64; no Rust needed. Use the
      full name: plain <code>brew install er7</code> does not work on a machine without this
      project&rsquo;s tap. Update with <code>brew upgrade er7</code>.
    </p>
  </div>
</section>

<section class="section">
  <h2 class="section-heading" id="winget">winget (Windows)</h2>
  <div class="prose">
    <p>
      <strong>Not available yet.</strong> The package is submitted and
      <a href="https://github.com/microsoft/winget-pkgs/pull/515470">awaiting Microsoft's review</a>. Until it is published, use <a href="#cargo">cargo</a>. After that:
    </p>
  </div>
  <pre><code>winget install er7</code></pre>
  <div class="prose">
    <p>
      This will install a prebuilt <code>er7.exe</code> for x64 or arm64, with no Rust and no
      administrator rights needed. See
      <a href="{links.repository}/blob/main/spec/winget/index.md">the winget specification</a>.
    </p>
  </div>
</section>

<section class="section">
  <h2 class="section-heading" id="chocolatey">Chocolatey (Windows)</h2>
  <div class="prose">
    <p>
      <strong>Not available yet.</strong> The package generator and Windows CI check are ready;
      submission to the Chocolatey Community Repository awaits a maintainer release push and
      moderator review. Until it is published, use <a href="#cargo">cargo</a>. After that:
    </p>
  </div>
  <pre><code>choco install er7</code></pre>
  <div class="prose">
    <p>
      This will install the prebuilt portable <code>er7.exe</code> for x64 or arm64, with no Rust
      and no Visual C++ redistributable needed. Update with <code>choco upgrade er7</code>. See
      <a href="{links.repository}/blob/main/spec/chocolatey/index.md">the Chocolatey specification</a
      >.
    </p>
  </div>
</section>

<section class="section">
  <h2 class="section-heading" id="scoop">Scoop (Windows)</h2>
  <div class="prose">
    <p>
      <strong>Not available yet.</strong> The Scoop manifest generator and Windows CI check are
      ready; publishing awaits creating <code>er7-rust/scoop-bucket</code> and committing
      <code>bucket/er7.json</code>. Until it is published, use <a href="#cargo">cargo</a>. After
      that:
    </p>
  </div>
  <pre><code>{`scoop bucket add er7-rust https://github.com/er7-rust/scoop-bucket
scoop install er7-rust/er7`}</code></pre>
  <div class="prose">
    <p>
      This will install the prebuilt <code>er7.exe</code> for x64 or arm64, with no Rust, no
      Visual C++ redistributable, and no administrator rights needed. Update with
      <code>scoop update er7</code>. See
      <a href="{links.repository}/blob/main/spec/scoop/index.md">the Scoop specification</a>.
    </p>
  </div>
</section>

<section class="section">
  <h2 class="section-heading" id="apt">apt (Debian and Ubuntu)</h2>
  <pre><code>{`sudo install -d -m 0755 /etc/apt/keyrings
curl -fsSL https://er7-rust.github.io/apt/er7.asc |
    sudo tee /etc/apt/keyrings/er7.asc >/dev/null
sudo chmod 644 /etc/apt/keyrings/er7.asc

cat <<SOURCES | sudo tee /etc/apt/sources.list.d/er7.sources >/dev/null
Types: deb
URIs: https://er7-rust.github.io/apt
Suites: ./
Signed-By: /etc/apt/keyrings/er7.asc
SOURCES

sudo apt update
sudo apt install er7
sudo apt install er7-redact   # optional`}</code></pre>
  <div class="prose">
    <p>
      This installs prebuilt <code>er7</code> and <code>er7-redact</code> packages for
      <code>amd64</code> or <code>arm64</code> from the flat DEB822 repository signed with OpenPGP
      Ed25519 key <code>82BF111F447042D14B08AF68D2724C1A0E3153FD</code> (no Rust toolchain needed).
      Confirm the downloaded signing key with
      <code>gpg --show-keys /etc/apt/keyrings/er7.asc</code>. Update with
      <code>sudo apt update &amp;&amp; sudo apt install --only-upgrade er7 er7-redact</code>. See
      <a href="{links.repository}/blob/main/spec/apt/index.md">the apt specification</a>.
    </p>
  </div>
</section>

<section class="section">
  <h2 class="section-heading" id="cargo-dist">cargo-dist (shell, PowerShell, and cargo-binstall)</h2>
  <div class="prose">
    <p>
      <code>dist-workspace.toml</code> configures <code>cargo-dist</code> (<code>0.33.1</code>)
      for both <code>er7-cli</code> (<code>er7</code>) and <code>er7-redact</code>
      (<code>er7-redact</code>) across eight targets: macOS, Linux gnu and musl, and static-CRT
      Windows (arm64 and x86-64). Because <code>er7-cli</code> <code>0.3.0</code> and
      <code>er7-redact</code> <code>0.10.2</code> were tagged before
      <code>dist-workspace.toml</code> landed, hosted shell and PowerShell installers and
      <code>dist-manifest.json</code> (<code>cargo-binstall</code>) assets ship starting with the
      next tagged release of each crate. From a checkout today, see
      <a href="{links.repository}/blob/main/spec/cargo-dist/index.md">the cargo-dist specification</a>:
    </p>
  </div>
  <pre><code>{`cargo dist plan --tag=er7-cli-v0.3.0
cargo dist build --tag=er7-cli-v0.3.0`}</code></pre>
</section>

<section class="section">
  <h2 class="section-heading" id="podman">Podman (OCI containers)</h2>
  <div class="prose">
    <p>
      No public container registry image is published yet. Rootless Podman
      <code>FROM scratch</code> static images for <code>er7</code> and <code>er7-redact</code>
      (non-root <code>65532:65532</code>, read-only rootfs, no shell, no network) can be built and
      tested from a checkout with <code>bin/container-build</code> and
      <code>bin/container-test</code>; see
      <a href="{links.repository}/blob/main/spec/containerization-with-podman/images/index.md"
        >the Podman container specification</a
      >.
    </p>
  </div>
</section>

<section class="section">
  <h2 class="section-heading">As a library</h2>
  <div class="prose">
    <p>Take the layer you want, and skip what you do not.</p>
  </div>
  <pre><code>{`cargo add er7                   # parse, query, edit, write. No third-party code.
cargo add er7 --features redact # also er7::redact
cargo add er7 --features serde  # also er7::serde
cargo add er7 --features full   # redact, serde, fake, and cli`}</code></pre>
  <div class="callout callout-warning">
    <p>
      <strong>For redaction, use <code>er7</code> 0.8 or later.</strong> The
      <code>redact</code> and <code>full</code> features of earlier versions use an older
      <code>er7-redact</code>, which can skip rules without an error: those after a lone carriage
      return in a policy file and, before 0.7, a mistyped line such as <code>pid-5 clear</code>.
    </p>
  </div>
  <div class="prose">
    <p>
      Current releases: <code>er7</code> {versions.er7}, <code>er7-redact</code>
      {versions['er7-redact']}, <code>serde-er7</code> {versions['serde-er7']}. <code>er7</code> is a
      thin wrapper over <code>er7-core</code>; the other crates build on <code>er7-core</code> too, so
      their types are the same ones.
    </p>
  </div>
  <pre><code>{`let message = er7::parse(text)?;

assert_eq!(message.query("PID-5.1")?.as_deref(), Some("EVERYWOMAN"));
assert_eq!(message.to_er7(), text);   // byte for byte`}</code></pre>
  <div class="prose">
    <p>
      With no features, <code>er7</code> pulls in only <code>er7-core</code>, which depends on nothing,
      which matters where dependency trees get audited. Each feature adds one module:
      <code>redact</code>, <code>serde</code>, <code>fake</code>, and <code>cli</code>.
    </p>
  </div>
</section>

<section class="section">
  <h2 class="section-heading">From source</h2>
  <pre><code>{`git clone https://github.com/er7-rust/er7-rust.git
cd er7-rust
cargo build --workspace
cargo test --workspace`}</code></pre>
  <div class="prose">
    <p>
      One <code>Cargo.lock</code> at the workspace root covers every member. Use
      <code>-p &lt;crate&gt;</code> to scope a command to one of them, and run the four checks that
      define &ldquo;done&rdquo; for any change:
    </p>
  </div>
  <pre><code>{`cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
cargo fmt --check
for c in er7 er7-core er7-redact serde-er7 er7-fake er7-cli; do
    cargo rustdoc -p "$c" --lib -- -D warnings -D missing-docs
done`}</code></pre>
  <div class="prose">
    <p>
      Mirrors of the repository are on <a href="https://gitlab.com/er7-rust">GitLab</a> and
      <a href="https://codefloe.com/er7-rust">Codefloe</a>; issues live on
      <a href={links.repository}>GitHub</a>.
    </p>
  </div>
</section>

<section class="section">
  <h2 class="section-heading">Requirements</h2>
  <div class="table-wrap">
    <table class="table">
      <tbody>
        <tr><th>Rust</th><td>Current stable minus two releases. Today that is <strong>1.99</strong>.</td></tr>
        <tr><th>Edition</th><td>2024, which needs 1.85 — no longer the binding constraint</td></tr>
        <tr><th>Platform</th><td>Anything Rust targets. No platform-specific code, no C dependency, no build script.</td></tr>
        <tr><th>Network</th><td>None, at build time or run time</td></tr>
      </tbody>
    </table>
  </div>
  <div class="prose">
    <p>
      The Rust floor is a rolling window. It is that wide because healthcare toolchains are approved
      on a cycle measured in quarters, so a library demanding the compiler released this month is a
      library that cannot be adopted. Check a build against the floor with
      <code>cargo +1.99 check --workspace --all-targets</code>. If you do not have Rust:
      <a href="https://rustup.rs">rustup.rs</a>.
    </p>
  </div>
</section>

<section class="section">
  <h2 class="section-heading">Verifying the install</h2>
  <pre><code>{`er7 --version
printf 'MSH|^~\\\\&|LAB|ACME|EHR|CLINIC|20260814080000||ADT^A08|MSG1|P|2.5\\r' | er7`}</code></pre>
  <div class="prose">
    <p>
      The second prints an outline whose first lines are <code>MSH-1</code>, <code>MSH-2</code>, and
      <code>MSH-3</code>. If it does, you are done.
    </p>
  </div>
</section>

<section class="section">
  <h2 class="section-heading">Uninstalling</h2>
  <pre><code>{`brew uninstall er7            # Homebrew
sudo apt remove er7 er7-redact  # apt
winget uninstall er7          # winget
choco uninstall er7           # Chocolatey
scoop uninstall er7           # Scoop
cargo uninstall er7-cli       # cargo: removes \`er7\`
cargo uninstall er7-redact`}</code></pre>
  <div class="prose">
    <p>
      Nothing is left behind: no configuration directory was created, no cache was written, no
      service was registered.
    </p>
  </div>
</section>
