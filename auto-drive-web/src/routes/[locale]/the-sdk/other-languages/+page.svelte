<script lang="ts">
  import WebDeploy from "$lib/components/Game/Sdk/WebDeploy.svelte";
</script>

<svelte:head>
  <title>Other languages · AutoDrive</title>
</svelte:head>

<article class="post">
  <h1>OTHER LANGUAGES</h1>
  <!-- The guide goes here, in plain HTML. -->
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
</style>
