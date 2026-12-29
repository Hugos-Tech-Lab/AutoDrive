<script lang="ts">
  import { MAX_SCRIPT_BYTES } from "$lib/autoscript/enqueue";
  import helloWorld from "$lib/assets/scripts/hello-world.wat?raw";
  import CodeBlock from "$lib/components/Game/Sdk/CodeBlock.svelte";
  import WebDeploy from "$lib/components/Game/Sdk/WebDeploy.svelte";
  // Generated from the firmware's API (the-beginner-car-wasm-protocol), so
  // the page always shows the current imports.
  import header from "$sdk-c/the_beginner_car_wasm_protocol.h?raw";
</script>

<svelte:head>
  <title>Other languages · AutoDrive</title>
</svelte:head>

<article class="post">
  <h1>OTHER LANGUAGES</h1>
  <p class="lead">
    Seems like your favourite language isn't supported yet? If it compiles to
    WebAssembly (Wasm), it can still drive the car. Here's a small technical
    guide to get it on board.
  </p>

  <i>
    Note: we already provide SDKs in various languages that abstracts the
    following details.., meaning, if you're consuming an SDK properly, then more
    than likely you can drive the car without understanding the following lower
    level fundamentals. This page is for advanced users wishing to learn more,
    and perhaps integrate their own built, or an unsupported language.
  </i>

  <h2>What the car runs</h2>
  <ul>
    <li>The script, which is a 32-bit WebAssembly module (wasm32).</li>
    <li>
      The script exports a function named <code>main</code> that takes no parameters.
      The car calls it once, and the run ends when it returns.
    </li>
    <li>
      The script imports only the functions listed below, from the module named
      <code>host</code>, therefore build without a JavaScript runtime or without
      without WASI.
    </li>
  </ul>

  <h2>Example script in .wat</h2>
  <p>
    This is the shape your compiler's output needs to have, in WebAssembly's
    text format:
  </p>
  <CodeBlock name="hello-world.wat" code={helloWorld} language="wasm" />

  <h2>The API imports</h2>
  <p>
    This C header is generated from the car's firmware. Declare the functions
    you need as imports in your language, using the same names.
  </p>
  <CodeBlock
    name="the_beginner_car_wasm_protocol.h"
    code={header}
    language="c"
  />

  <h2>Run it</h2>
  <p>
    Upload your <code>.wasm</code> file below. Whatever you print appears in the
    log.
  </p>
</article>

<section id="web-deploy">
  <WebDeploy />
</section>

<style>
  .post {
    max-width: 46rem;
    padding: 1rem 0 3rem;
    line-height: 1.7;
    letter-spacing: 0.04em;
  }

  h1 {
    margin: 0;
    color: var(--text);
    font-size: clamp(1.8rem, 5vw, 3rem);
    line-height: 1.15;
  }

  .lead {
    margin: 1rem 0 2.5rem;
    color: var(--dim);
    font-size: 1.1rem;
  }

  h2 {
    margin: 2.5rem 0 0.75rem;
    color: var(--text);
    font-size: clamp(1.2rem, 2.5vw, 1.6rem);
  }

  p,
  li {
    color: var(--text);
  }

  p {
    margin: 0 0 1rem;
  }

  ul {
    margin: 0 0 1rem;
    padding-left: 1.5rem;
    list-style: square;
  }

  li {
    margin-bottom: 0.5rem;
  }

  p code,
  li code {
    padding: 0.1rem 0.35rem;
    border: 1px solid #1c1f24;
    background: #0b0c0f;
    color: var(--neon);
    font: inherit;
    font-size: 0.9em;
  }
</style>
