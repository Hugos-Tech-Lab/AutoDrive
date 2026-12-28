<script module lang="ts">
  import hljs from "highlight.js/lib/core";
  import c from "highlight.js/lib/languages/c";
  import wasm from "highlight.js/lib/languages/wasm";

  hljs.registerLanguage("c", c);
  hljs.registerLanguage("wasm", wasm);
</script>

<script lang="ts">
  import { onDestroy } from "svelte";

  // A source file shown as is, with its name and a copy button. Long files
  // scroll inside the block.
  let {
    name,
    code,
    language,
  }: { name: string; code: string; language: "c" | "wasm" } = $props();

  // highlight.js escapes the code, so this is safe to use as HTML.
  const highlighted = $derived(hljs.highlight(code, { language }).value);

  let status = $state<"idle" | "copied" | "failed">("idle");
  let timer: ReturnType<typeof setTimeout> | undefined;
  onDestroy(() => clearTimeout(timer));

  async function copy() {
    try {
      await navigator.clipboard.writeText(code);
      status = "copied";
    } catch {
      status = "failed";
    }
    clearTimeout(timer);
    timer = setTimeout(() => (status = "idle"), 2000);
  }
</script>

<figure>
  <figcaption>
    <span class="name">{name}</span>
    <button type="button" onclick={copy} aria-live="polite">
      {#if status === "copied"}COPIED{:else if status === "failed"}COPY FAILED{:else}COPY{/if}
    </button>
  </figcaption>
  <!-- Focusable, so the keyboard can scroll it. -->
  <!-- svelte-ignore a11y_no_noninteractive_tabindex -->
  <pre tabindex="0" aria-label={name}><code>{@html highlighted}</code></pre>
</figure>

<style>
  figure {
    margin: 0 0 1rem;
    border: 1px solid #1c1f24;
    background: #0b0c0f;
    box-shadow: inset 2px 2px 0 #000a;
  }

  figcaption {
    display: flex;
    justify-content: space-between;
    align-items: center;
    gap: 1rem;
    padding: 0.4rem 1rem;
    border-bottom: 1px solid #1c1f24;
    color: var(--dim);
    font-size: 0.8rem;
  }

  .name {
    min-width: 0;
    overflow-wrap: anywhere;
  }

  button {
    flex: none;
    padding: 0.2rem 0;
    border: 0;
    background: none;
    color: var(--neon);
    font: inherit;
    letter-spacing: 0.08em;
    cursor: pointer;
  }

  button:hover,
  button:focus-visible {
    text-decoration: underline;
    outline: none;
  }

  pre {
    margin: 0;
    padding: 1rem;
    max-height: 32rem;
    overflow: auto;
    color: var(--text);
    font-size: 0.8rem;
    letter-spacing: 0;
    line-height: 1.5;
  }

  pre:focus-visible {
    outline: 1px solid var(--neon);
  }

  code {
    font: inherit;
  }

  /* Syntax colours, for the classes highlight.js puts on the code. */
  code :global(.hljs-comment) {
    color: #8b94a3;
  }

  code :global(:is(.hljs-keyword, .hljs-meta)) {
    color: #ff7a7a;
  }

  code :global(:is(.hljs-type, .hljs-built_in)) {
    color: #7cc7ff;
  }

  code :global(.hljs-string) {
    color: #ffd36b;
  }

  code :global(.hljs-title) {
    color: #8fe39a;
  }

  code :global(:is(.hljs-number, .hljs-variable, .hljs-literal)) {
    color: #d3a6ff;
  }
</style>
