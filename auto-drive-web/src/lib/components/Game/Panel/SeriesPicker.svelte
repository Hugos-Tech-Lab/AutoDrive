<script lang="ts">
  import type { SeriesState } from "$lib/series.svelte";

  let { series }: { series: SeriesState } = $props();

  let open = $state(false);
  let root: HTMLDivElement;
  let toggle: HTMLButtonElement;

  function choose(id: string) {
    series.select(id);
    open = false;
    toggle.focus();
  }

  // Close on a click anywhere else, or on Escape.
  function onWindowPointerDown(e: PointerEvent) {
    if (open && !root.contains(e.target as Node)) open = false;
  }

  function onKeydown(e: KeyboardEvent) {
    // @wc-ignore
    if (e.key === "Escape" && open) {
      open = false;
      toggle.focus();
    }
  }
</script>

<svelte:window onpointerdown={onWindowPointerDown} />

<!-- svelte-ignore a11y_no_static_element_interactions -->
<div class="picker" bind:this={root} onkeydown={onKeydown}>
  <span class="engraved" id="series-label">SERIES</span>
  <div class="control">
    <button
      bind:this={toggle}
      type="button"
      class="toggle"
      aria-haspopup="listbox"
      aria-expanded={open}
      aria-labelledby="series-label series-current"
      onclick={() => (open = !open)}
    >
      <span id="series-current">{series.current.name.toUpperCase()}</span>
    </button>

    {#if open}
      <ul class="options" role="listbox" aria-labelledby="series-label">
        {#each series.all as s (s.id)}
          <li role="option" aria-selected={s.id === series.current.id}>
            <button
              type="button"
              class:active={s.id === series.current.id}
              onclick={() => choose(s.id)}
            >
              {s.name.toUpperCase()}
            </button>
          </li>
        {/each}
      </ul>
    {/if}
  </div>
</div>

<style>
  .picker {
    display: flex;
    align-items: center;
    gap: 0.75rem;
  }

  /* The choices hang under the button, not the label. */
  .control {
    position: relative;
  }

  /* Engraved into the panel, like its other labels. */
  .engraved {
    color: #0b0c0f;
    font-size: 0.8rem;
    letter-spacing: 0.12em;
    text-shadow: 0 1px 0 #ffffff38;
    user-select: none;
  }

  /* Raised block like the menu buttons: pressing pushes it right and down
     onto its shadow. */
  button {
    display: flex;
    align-items: center;
    gap: 0.6rem;
    width: 100%;
    padding: 6px 0.75rem;
    border: 2px solid var(--btn-edge, #000);
    border-radius: 2px;
    background: var(--fill, var(--btn-fill, #e6edf7));
    box-shadow: 4px 4px 0 var(--btn-shadow, #000);
    color: var(--btn-ink, #08060d);
    font: inherit;
    font-size: 0.9rem;
    letter-spacing: 0.08em;
    text-align: left;
    white-space: nowrap;
    cursor: pointer;
    user-select: none;
  }

  /* A series is always chosen, so its button always sits pushed in, like
     the current page in the menu. */
  button:active,
  .toggle {
    transform: translate(4px, 4px);
    box-shadow: 0 0 0 var(--btn-shadow, #000);
  }

  button:focus-visible {
    outline: 2px dashed var(--text, #d8e1f0);
    outline-offset: 4px;
  }

  /* The choices drop below as a stack of touching blocks, the current one
     lit like the current page in the menu. */
  .options {
    position: absolute;
    top: calc(100% + 8px);
    left: 0;
    z-index: 10;
    min-width: 100%;
    list-style: none;
    margin: 0;
    padding: 0;
  }

  .options li + li {
    margin-top: -2px;
  }

  .options button.active {
    --fill: var(--neon, #ff3c3c);
  }
</style>
