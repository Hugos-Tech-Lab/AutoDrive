<script lang="ts">
  import type { SeriesState } from "$lib/series.svelte";

  let { series }: { series: SeriesState } = $props();

  let open = $state(false);
  let root: HTMLDivElement;
  let toggle: HTMLButtonElement;

  // The series you could switch to. Only one series exists for now, so the
  // list only says more are coming.
  const others = $derived(series.all.filter((s) => s.id !== series.current.id));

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
<div class="series" bind:this={root} onkeydown={onKeydown}>
  <span class="engraved" id="series-label">SERIES</span>
  <div class="control">
    <button
      bind:this={toggle}
      type="button"
      class="window"
      class:open
      aria-haspopup="listbox"
      aria-expanded={open}
      aria-labelledby="series-label series-current"
      onclick={() => (open = !open)}
    >
      <span id="series-current">{series.current.name.toUpperCase()}</span>
    </button>

    {#if open}
      <ul class="list" role="listbox" aria-labelledby="series-label">
        {#each others as s (s.id)}
          <li role="option" aria-selected="false">
            <button type="button" onclick={() => choose(s.id)}>
              {s.name.toUpperCase()}
            </button>
          </li>
        {:else}
          <li class="note">More series to come</li>
        {/each}
      </ul>
    {/if}
  </div>
</div>

<style>
  .series {
    display: flex;
    align-items: center;
    gap: 0.75rem;
  }

  /* Engraved into the panel, like its other labels. */
  .engraved {
    color: #0b0c0f;
    font-size: 0.8rem;
    letter-spacing: 0.12em;
    text-shadow: 0 1px 0 #ffffff38;
    user-select: none;
  }

  /* The list hangs under the window, not the label. */
  .control {
    position: relative;
  }

  /* Flat inset display window set into the panel, like the SCRIPTS RAN
     counter, rather than a raised button. */
  .window {
    display: block;
    padding: 2px 8px;
    border: 1px solid #1c1f24;
    border-radius: 0;
    background: #0b0c0f;
    color: var(--text, #d8e1f0);
    font: inherit;
    font-size: 0.9rem;
    letter-spacing: 0.12em;
    white-space: nowrap;
    cursor: pointer;
  }

  .window:hover,
  .window.open {
    border-color: #000;
    color: #fff;
  }

  .window:focus-visible {
    outline: 2px dashed var(--text, #d8e1f0);
    outline-offset: 3px;
  }

  /* A dark recess dropping out of the window, with the series you could
     switch to. */
  .list {
    position: absolute;
    top: 100%;
    left: 0;
    right: 0;
    z-index: 10;
    margin: 0;
    padding: 2px 0;
    list-style: none;
    border: 1px solid #000;
    border-top: none;
    background: #0b0c0f;
    box-shadow: inset 0 2px 3px #00000099;
  }

  .list button {
    display: block;
    width: 100%;
    padding: 2px 8px;
    border: none;
    background: none;
    color: var(--dim, #5c6780);
    font: inherit;
    font-size: 0.9rem;
    letter-spacing: 0.12em;
    text-align: left;
    white-space: nowrap;
    cursor: pointer;
  }

  /* Shown while there's nothing else to pick. */
  .note {
    padding: 2px 8px;
    color: var(--dim, #5c6780);
    font-size: 0.75rem;
    letter-spacing: 0.08em;
    white-space: nowrap;
    user-select: none;
  }

  .list button:hover,
  .list button:focus-visible {
    color: var(--text, #d8e1f0);
    outline: none;
  }
</style>
