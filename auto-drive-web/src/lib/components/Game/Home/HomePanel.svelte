<script lang="ts">
  import type { Snippet } from "svelte";

  let {
    title,
    aside,
    children,
  }: {
    /** Shown in the panel's title bar. */
    title: string;
    /** Optional extra on the right of the title bar, e.g. a count or a link. */
    aside?: Snippet;
    children: Snippet;
  } = $props();
</script>

<section class="panel" aria-label={title}>
  <header class="bar">
    <span>{title}</span>
    {#if aside}<span class="aside">{@render aside()}</span>{/if}
  </header>
  <div class="body">
    {@render children()}
  </div>
</section>

<style>
  /* A dark readout on the home pages, like the Monitor frame but for text. */
  .panel {
    display: flex;
    flex-direction: column;
    min-width: 0;
    border: 1px solid var(--line);
    background: #0e1119cc;
    box-shadow: 0 0 0 4px #000;
  }

  .bar {
    display: flex;
    justify-content: space-between;
    gap: 1rem;
    padding: 0.5rem 0.9rem;
    border-bottom: 1px solid var(--line);
    color: var(--dim);
    font-size: 0.8rem;
  }

  .aside {
    color: var(--neon);
  }

  .body {
    flex: 1;
    padding: 1rem 0.9rem;
  }
</style>
