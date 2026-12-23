<!-- Remove this component, and its uses, when er7 0.6.0 and er7-redact 0.9.0
     are on crates.io. tasks.md, "Audit, 2026-12-22", tracks it. -->
<div class="callout callout-warning">
  <p>
    <strong>Not on crates.io yet: <code>er7-redact</code> 0.9.0 and <code>er7</code> 0.6.0.</strong>
    Until they are, <code>cargo install er7-redact</code> installs 0.8.0, which accepts a mistyped
    policy line such as <code>pid-5 clear</code>, gives no error, and redacts nothing for it. <code>cargo add er7</code> adds 0.5.4, which has no <code>redact</code>,
    <code>serde</code>, <code>fake</code>, or <code>cli</code> feature.
  </p>
  <p>To use the new versions now, install from the release tag:</p>
  <pre><code>{`cargo install --locked --git https://github.com/er7-rust/er7-rust --tag er7-redact-v0.9.0 er7-redact
cargo add --git https://github.com/er7-rust/er7-rust --tag er7-redact-v0.9.0 er7 er7-redact`}</code></pre>
</div>
