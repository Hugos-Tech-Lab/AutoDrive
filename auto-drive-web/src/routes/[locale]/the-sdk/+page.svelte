<script lang="ts">
  import { page } from "$app/state";
  import ApiKey from "$lib/components/Game/Sdk/ApiKey.svelte";

  const base = $derived(`/${page.params.locale}`);
</script>

<svelte:head>
  <title>The SDK · AutoDrive</title>
</svelte:head>

<!-- WRITE AND CONTROL A VEHICLE: a short guide. Write it in plain HTML below; links to
     other pages use {base}, e.g. <a href={`${base}/the-sdk/editor`}>. -->
<article class="post">
  <h1>WRITE AND CONTROL A VEHICLE</h1>
  <p class="lead">A short guide to writing your first driving script.</p>

  <h2>Write in the editor</h2>
  <p>
    Open the <a href={`${base}/the-sdk/editor`}>editor</a> to write and run a script
    in your browser.
  </p>

  <h2>Upload from your own tools</h2>
  <p>
    Generate an <a href="#api-key">API key</a> to upload scripts
    without the editor.
  </p>
</article>

<section id="api-key">
  <ApiKey />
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

  p {
    margin: 0 0 1rem;
    color: var(--text);
  }

  a {
    color: var(--neon);
  }

  a:hover,
  a:focus-visible {
    color: var(--neon);
    outline: none;
  }

  /* Code in the post: inline, and blocks in <pre>. */
  .post :global(code) {
    padding: 0.1rem 0.35rem;
    border: 1px solid #1c1f24;
    background: #0b0c0f;
    color: var(--neon);
    font: inherit;
    font-size: 0.9em;
  }

  .post :global(pre) {
    margin: 0 0 1rem;
    padding: 1rem;
    overflow-x: auto;
    border: 1px solid #1c1f24;
    background: #0b0c0f;
    box-shadow: inset 2px 2px 0 #000a;
    line-height: 1.5;
  }

  .post :global(pre code) {
    padding: 0;
    border: 0;
    background: none;
  }
</style>
