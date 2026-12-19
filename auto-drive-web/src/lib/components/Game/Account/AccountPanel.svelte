<script lang="ts">
  import type { Snippet } from "svelte";

  let { title, children }: { title: string; children: Snippet } = $props();
</script>

<div class="wrap">
  <div class="account-panel">
    <h1>{title}</h1>
    {@render children()}
  </div>
</div>

<style>
  .wrap {
    min-height: 100%;
    display: flex;
    align-items: center;
    justify-content: center;
    padding: 1rem 0;
  }

  .account-panel {
    width: min(100%, 26rem);
    padding: 2rem;
    border: 1px solid var(--line);
    background: var(--panel);
    box-shadow: 0 0 0 4px #000, 0 12px 32px #0008;
  }

  h1 {
    margin: 0 0 1.5rem;
    color: var(--neon);
    font-size: 1.4rem;
  }

  /* Shared form styling for the pages rendered inside the panel. */
  .account-panel :global(form) {
    display: flex;
    flex-direction: column;
    gap: 1rem;
    border: none;
  }

  .account-panel :global(label) {
    display: flex;
    flex-direction: column;
    gap: 0.35rem;
    color: var(--dim);
    font-size: 0.8rem;
  }

  .account-panel :global(input) {
    padding: 0.65rem 0.75rem;
    border: 1px solid var(--line);
    background: #07080d;
    color: var(--text);
    font: inherit;
    font-size: 1rem;
    letter-spacing: 0.04em;
  }

  .account-panel :global(input:focus-visible) {
    border-color: var(--neon);
    outline: none;
  }

  .account-panel :global(.hint) {
    color: var(--dim);
    font-size: 0.7rem;
    letter-spacing: 0.02em;
  }

  /* Raised block that presses in, like the original app.css buttons.
     Colours come from the shell layout. */
  .account-panel :global(.submit) {
    width: calc(100% - 4px);
    margin-top: 0.5rem;
    padding: 10px;
    border: 2px solid var(--btn-edge);
    border-radius: 2px;
    background: var(--neon);
    box-shadow: 4px 4px 0 var(--btn-shadow);
    color: var(--btn-ink);
    font: inherit;
    font-size: 16px;
    letter-spacing: inherit;
    cursor: pointer;
  }

  .account-panel :global(.submit:focus-visible) {
    outline: 2px dashed var(--text);
    outline-offset: 4px;
  }

  .account-panel :global(.submit:active:not(:disabled)),
  .account-panel :global(.submit:disabled) {
    transform: translate(4px, 4px);
    box-shadow: 0 0 0 var(--btn-shadow);
  }

  .account-panel :global(.submit:disabled) {
    opacity: 0.6;
    cursor: wait;
  }

  .account-panel :global(.message) {
    margin: 0;
    padding: 0.65rem 0.75rem;
    border-left: 2px solid currentColor;
    font-size: 0.85rem;
    letter-spacing: 0.02em;
    line-height: 1.5;
  }

  .account-panel :global(.message.error) {
    color: #ff7a7a;
    background: #ff3c3c14;
  }

  .account-panel :global(.message.ok) {
    color: #7dffb0;
    background: #3cff8e12;
  }

  .account-panel :global(.switch) {
    margin: 1.5rem 0 0;
    color: var(--dim);
    font-size: 0.85rem;
    text-align: center;
  }

  .account-panel :global(.switch a) {
    color: var(--text);
  }
</style>
