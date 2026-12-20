<script lang="ts">
  import type { CarPose } from "$lib/components/Map.svelte";
  import type { VehicleListStatus } from "$lib/live/vehicles.svelte";

  let {
    plate,
    poses,
    registered,
    listStatus,
    onselect,
  }: {
    /** The selected vehicle, or null when none is. */
    plate: string | null;
    /** Latest position of every vehicle on the map, by plate. */
    poses: Record<string, CarPose>;
    /** Every vehicle registered with the lab, as the cloud lists them. */
    registered: string[];
    listStatus: VehicleListStatus;
    /** Select a vehicle, or null to clear the selection. */
    onselect: (plate: string | null) => void;
  } = $props();
</script>

<!-- Floats in the map's corner; also reaches vehicles that aren't on the map. -->
<nav class="picker" aria-label="All vehicles">
  {#if registered.length}
    <ul>
      {#each registered as p (p)}
        <li>
          <button
            type="button"
            class:active={p === plate}
            aria-pressed={p === plate}
            title={p in poses ? `${p}: on the map` : `${p}: not on the map`}
            onclick={() => onselect(p === plate ? null : p)}
          >
            <span class="dot" class:on={p in poses} aria-hidden="true"></span>
            {p}
          </button>
        </li>
      {/each}
    </ul>
  {:else}
    <p class="hint">
      {listStatus === "error"
        ? "SIGNAL LOST"
        : listStatus === "ready"
          ? "NO VEHICLES REGISTERED"
          : "SCANNING…"}
    </p>
  {/if}
</nav>

<style>
  /* A small dark plate screwed onto the map's lower-right corner. */
  .picker {
    position: absolute;
    right: 0.5rem;
    bottom: 0.5rem;
    max-width: calc(100% - 7rem);
    padding: 0.4rem;
    border: 2px solid #000;
    background: #0b0c0fe6;
    box-shadow: 2px 2px 0 #00000066;
    color: var(--text);
    font-size: 0.68rem;
  }

  ul {
    list-style: none;
    margin: 0;
    padding: 0;
    display: flex;
    flex-wrap: wrap;
    justify-content: flex-end;
    gap: 0.4rem;
  }

  /* Small raised blocks, like the menu: the selected one is pushed in, red. */
  button {
    display: flex;
    align-items: center;
    gap: 0.35rem;
    padding: 3px 6px;
    border: 1px solid #000;
    border-radius: 2px;
    background: var(--paint-wear), var(--btn-fill);
    box-shadow: 2px 2px 0 #000;
    color: var(--btn-ink);
    font: inherit;
    cursor: pointer;
  }

  button:active,
  button.active {
    transform: translate(2px, 2px);
    box-shadow: none;
  }

  button.active {
    background: var(--paint-wear), var(--neon);
  }

  button:focus-visible {
    outline: 1px dashed var(--text);
    outline-offset: 2px;
  }

  /* Lit green when the vehicle is on the map. */
  .dot {
    width: 6px;
    height: 6px;
    border-radius: 50%;
    background: #555b66;
  }

  .dot.on {
    background: #1f9e45;
  }

  .hint {
    margin: 0;
    color: var(--dim);
  }
</style>
