<script lang="ts">
  import "../app.css";
  import cousinFont from "../assets/fonts/Cousin-Bold.woff2";

  let { children } = $props();
</script>

<svelte:head>
  <link
    rel="preload"
    as="font"
    href={cousinFont}
    type="font/woff2"
    crossorigin="anonymous"
  />
</svelte:head>

{@render children()}

<style>
  :global(html) {
    font-family: "Cousin", system-ui, sans-serif;
    color: #08060d;
    background: rgb(251, 253, 255);
    font-weight: bold;
  }

  :global(body) {
    margin: 0;
  }
</style>
