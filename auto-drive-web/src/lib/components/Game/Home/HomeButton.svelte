<script lang="ts">
  import type { Snippet } from "svelte";

  let {
    href,
    primary = false,
    big = false,
    children,
  }: {
    href: string;
    /** Neon fill: the one thing this page wants you to do. */
    primary?: boolean;
    /** Larger, for the main call to action. */
    big?: boolean;
    children: Snippet;
  } = $props();
</script>

<a class="button" class:primary class:big {href} draggable="false">
  {@render children()}
</a>

<style>
  /* Same raised block as the menu buttons: no hover change, pressing
     pushes it right and down onto its shadow. Colours from the layout. */
  .button {
    --fill: var(--btn-fill);
    display: inline-block;
    padding: 10px 1.25rem;
    border: 2px solid var(--btn-edge);
    border-radius: 2px;
    background: var(--paint-wear), var(--fill);
    box-shadow: 4px 4px 0 var(--btn-shadow);
    color: var(--btn-ink);
    font-size: 16px;
    text-decoration: none;
    user-select: none;
    -webkit-user-select: none;
    -webkit-user-drag: none;
  }

  .button.primary {
    --fill: var(--neon);
  }

  .button.big {
    padding: 16px 2rem;
    font-size: clamp(1.1rem, 2.5vw, 1.5rem);
    box-shadow: 6px 6px 0 var(--btn-shadow);
  }

  .button:focus-visible {
    outline: 2px dashed var(--text);
    outline-offset: 4px;
  }

  .button:active {
    transform: translate(4px, 4px);
    box-shadow: 0 0 0 var(--btn-shadow);
  }

  .button.big:active {
    transform: translate(6px, 6px);
  }
</style>
