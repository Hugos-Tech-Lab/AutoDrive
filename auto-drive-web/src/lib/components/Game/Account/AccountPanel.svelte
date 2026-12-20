<script lang="ts">
  import type { Snippet } from "svelte";

  let {
    title,
    wide = false,
    children,
  }: { title: string; wide?: boolean; children: Snippet } = $props();
</script>

<div class="wrap">
  <div class="account-panel" class:wide>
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

  /* The same grey metal control panel as the top bar and side menu: brushed
     grey, bevelled edges, a screw in each corner, and a hard black shadow
     like the buttons. */
  .account-panel {
    position: relative;
    width: min(100%, 26rem);
    padding: 2.25rem 2rem 2rem;
    border: 2px solid #000;
    background: var(--metal);
    box-shadow:
      inset 1px 1px 0 #ffffff26,
      inset -1px -1px 0 #00000066,
      6px 6px 0 #000;
  }

  /* For pages that show more, like the WEB DEPLOY log. */
  .account-panel.wide {
    width: min(100%, 44rem);
  }

  .account-panel::before,
  .account-panel::after {
    content: "";
    position: absolute;
    left: 0.6rem;
    right: 0.6rem;
    height: 8px;
    pointer-events: none;
    background:
      radial-gradient(circle at 4px 4px, #9aa1ab 0 2px, #1c1f24 2.5px 3.5px, transparent 4px) left / 8px 8px no-repeat,
      radial-gradient(circle at 4px 4px, #9aa1ab 0 2px, #1c1f24 2.5px 3.5px, transparent 4px) right / 8px 8px no-repeat;
  }

  .account-panel::before {
    top: 0.6rem;
  }

  .account-panel::after {
    bottom: 0.6rem;
  }

  /* Red lettering with a hard black outline, like the AutoDrive title. */
  h1 {
    margin: 0 0 1.5rem;
    color: var(--neon);
    font-size: 1.6rem;
    font-weight: normal;
    text-shadow:
      -2px -2px 0 #000,
      0 -2px 0 #000,
      2px -2px 0 #000,
      2px 0 0 #000,
      2px 2px 0 #000,
      0 2px 0 #000,
      -2px 2px 0 #000,
      -2px 0 0 #000;
  }

  /* Shared form styling for the pages rendered inside the panel. */
  .account-panel :global(form) {
    display: flex;
    flex-direction: column;
    gap: 1.1rem;
    border: none;
  }

  /* Labels stamped onto the panel: light paint with a dark edge below. */
  .account-panel :global(label) {
    display: flex;
    flex-direction: column;
    gap: 0.4rem;
    color: #c9d0db;
    font-size: 0.8rem;
    letter-spacing: 0.12em;
    text-shadow: 0 1px 0 #000a;
  }

  /* Inputs are inset display windows, like the SCRIPTS RAN counter. */
  .account-panel :global(input) {
    padding: 0.65rem 0.75rem;
    border: 1px solid #1c1f24;
    border-radius: 0;
    background: #0b0c0f;
    box-shadow: inset 2px 2px 0 #000a;
    color: var(--text);
    font: inherit;
    font-size: 1rem;
    letter-spacing: 0.06em;
    text-shadow: none;
  }

  .account-panel :global(input:focus-visible) {
    border-color: var(--neon);
    outline: none;
  }

  .account-panel :global(.hint) {
    color: #9aa1ab;
    font-size: 0.7rem;
    letter-spacing: 0.04em;
  }

  /* Small link under a field, e.g. "Forgot password?" on sign in. */
  .account-panel :global(.forgot) {
    align-self: flex-end;
    margin-top: -0.6rem;
    color: #c9d0db;
    font-size: 0.75rem;
    letter-spacing: 0.04em;
    text-shadow: 0 1px 0 #000a;
  }

  .account-panel :global(.forgot:hover),
  .account-panel :global(.forgot:focus-visible) {
    color: var(--neon);
    outline: none;
  }

  /* Raised block that presses in, like the menu and home buttons. */
  .account-panel :global(.submit) {
    width: calc(100% - 4px);
    margin-top: 0.5rem;
    padding: 10px;
    border: 2px solid var(--btn-edge);
    border-radius: 2px;
    background: var(--paint-wear), var(--neon);
    box-shadow: 4px 4px 0 var(--btn-shadow);
    color: var(--btn-ink);
    font: inherit;
    font-size: 16px;
    letter-spacing: inherit;
    cursor: pointer;
    user-select: none;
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

  /* Messages show in a small display window too. */
  .account-panel :global(.message) {
    margin: 0;
    padding: 0.65rem 0.75rem;
    border: 1px solid #1c1f24;
    border-left: 3px solid currentColor;
    background: #0b0c0f;
    box-shadow: inset 2px 2px 0 #000a;
    font-size: 0.85rem;
    letter-spacing: 0.02em;
    line-height: 1.5;
  }

  .account-panel :global(.message.error) {
    color: #ff7a7a;
  }

  .account-panel :global(.message.ok) {
    color: #7dffb0;
  }

  .account-panel :global(.switch) {
    margin: 1.75rem 0 0;
    color: #c9d0db;
    font-size: 0.85rem;
    text-align: center;
    text-shadow: 0 1px 0 #000a;
  }

  .account-panel :global(.switch a) {
    color: #fff;
  }

  .account-panel :global(.switch a:hover),
  .account-panel :global(.switch a:focus-visible) {
    color: var(--neon);
    outline: none;
  }
</style>
