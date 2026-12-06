<script lang="ts">
  import { onMount } from "svelte";
  import { mountEditor } from "auto-drive-editor";

  let container: HTMLDivElement;

  onMount(() => {
    let cleanup: (() => void) | undefined;

    mountEditor(container).then((destroy) => {
      cleanup = destroy;
    });

    return () => {
      cleanup?.();
    };
  });
</script>

<svelte:head>
  <link rel="preconnect" href="https://fonts.googleapis.com" />
  <link
    rel="preconnect"
    href="https://fonts.gstatic.com"
    crossorigin="anonymous"
  />
  <link
    rel="stylesheet"
    href="https://fonts.googleapis.com/css2?family=Open+Sans:ital,wght@0,300..800;1,300..800&display=swap"
  />
</svelte:head>

<div bind:this={container} class="playground-container"></div>

<style>
  .playground-container {
    display: flex;
    flex-direction: column;
    width: 100%;
    height: 100%;
    min-height: 500px;
    background: black;
    font-family: "Open Sans", sans-serif;
  }
</style>
