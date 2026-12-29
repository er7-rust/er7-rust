<script lang="ts">
  import { onMount } from 'svelte';
  import sample from '../../demo/sample.er7?raw';
  import { maxPathBytes, query } from '#lib/query.js';

  const examples = ['OBX-5', 'OBX[2]-5', 'PID-5.1', 'PID-13.1', 'MSH-2', 'PID-99'];
  let path = $state(examples[0]);
  let engine = $state.raw<WebAssembly.Module>();
  let status = $state('Enable JavaScript to run the example.');

  onMount(() => {
    const controller = new AbortController();
    async function load() {
      status = 'Loading the Rust parser…';
      try {
        const response = await fetch('/assets/er7-paths-v1.wasm', { signal: controller.signal });
        if (!response.ok) throw new Error();
        const module = await WebAssembly.compile(await response.arrayBuffer());
        // Check the interface before enabling the controls.
        if (!query(module, examples[0])) throw new Error();
        engine = module;
      } catch {
        status = 'The interactive example is unavailable. You can still use the reference below.';
      }
    }
    void load();
    return () => controller.abort();
  });

  let result = $derived(engine ? query(engine, path) : null);
</script>

<section class="section">
  <h2 id="try" class="anchor-heading section-heading">Try a path</h2>
  <p class="prose" id="path-help">
    Choose a path or type your own to query this synthetic message. The Rust parser runs
    in your browser. Your path stays on this page.
  </p>
  <div class="path-demo">
    <pre aria-label="Synthetic message"><code>{sample.trimEnd()}</code></pre>
    <div class="path-demo-body">
      {#if engine}
        <div class="path-demo-controls">
          <label for="path-query">Path</label>
          <input
            id="path-query"
            bind:value={path}
            maxlength={maxPathBytes}
            autocomplete="off"
            autocapitalize="off"
            spellcheck="false"
            aria-describedby="path-help path-summary"
            aria-invalid={!result}
          />
          <div class="path-presets" role="group" aria-label="Example paths">
            {#each examples as example (example)}
              <button
                type="button"
                aria-pressed={path === example}
                onclick={() => (path = example)}>{example}</button
              >
            {/each}
          </div>
        </div>
      {/if}
      <div id="path-summary" role="status">
        {#if !engine}
          {status}
        {:else if !result}
          Enter a path such as <code>PID-5.1</code>. Indices start at 1.
        {:else if result.matches.length === 0}
          <strong>{result.path}</strong> is absent. No matches.
        {:else}
          <strong>{result.path}</strong> · {result.matches.length}
          {result.matches.length === 1 ? 'match' : 'matches'}
        {/if}
      </div>
      {#if result && result.matches.length}
        <table class="table" aria-label="Path results">
          <thead>
            <tr><th scope="col">Match</th><th scope="col">Raw</th><th scope="col">Decoded</th></tr>
          </thead>
          <tbody>
            {#each result.matches as match, index (index)}
              <tr>
                <td>{index + 1}</td>
                <td>
                  {#if match.raw === ''}<em>Empty</em>{:else}<code>{match.raw}</code>{/if}
                  {#if match.raw === '""'} <em>Explicit null</em>{/if}
                </td>
                <td>
                  {#if match.decoded === ''}<em>Empty</em>{:else}<code>{match.decoded}</code>{/if}
                </td>
              </tr>
            {/each}
          </tbody>
        </table>
      {/if}
    </div>
  </div>
  <p class="prose">
    Try <code>OBX-5</code> to see why the raw value matters. An empty field and an
    <a href="/format/#null">explicit null</a> both decode to an empty string.
  </p>
</section>
