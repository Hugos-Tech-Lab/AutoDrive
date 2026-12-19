<script lang="ts">
  import Monitor from "./Monitor.svelte";
  import labPhoto from "../../../../assets/hugo-in-the-lab.jpg";
  import type { LabFeed } from "$lib/live/labFeed.svelte";

  let { feed, flash = false }: { feed: LabFeed; flash?: boolean } = $props();

  const run = $derived(feed.driving[0] ?? null);
</script>

<Monitor label="CAM 01 · HUGO'S TECH LAB" live {flash}>
  <div class="cam">
    <img
      src={labPhoto}
      alt="Overhead camera view of the lab, with the track marked out on the floor"
      width="1280"
      height="720"
      loading="eager"
      fetchpriority="high"
    />
    <div class="vignette" aria-hidden="true"></div>

    <div class="strip" aria-live="polite">
      {#if feed.connection === "offline" && !run}
        <span class="warn">SIGNAL LOST</span>
        <span class="dim">Live lab feed unavailable</span>
      {:else if run}
        <span class="hot">NOW DRIVING</span>
        <span>{run.owner}</span>
        {#if run.plate}<span class="plate">{run.plate}</span>{/if}
        {#if run.elapsedSeconds !== null}
          <span class="time">{run.elapsedSeconds.toFixed(0)}s</span>
        {/if}
      {:else if feed.connection === "connecting"}
        <span class="dim">Tuning in…</span>
      {:else}
        <span class="dim">LAB IDLE:</span>
        <span>be the next driver</span>
      {/if}
    </div>
  </div>
</Monitor>

<style>
  .cam {
    position: relative;
    aspect-ratio: 16 / 9;
    background: #000;
  }

  img {
    display: block;
    width: 100%;
    height: 100%;
    object-fit: cover;
    filter: saturate(0.85) contrast(1.05);
  }

  .vignette {
    position: absolute;
    inset: 0;
    background: radial-gradient(ellipse at center, transparent 55%, #000a 100%),
      linear-gradient(to top, #000c 0%, transparent 30%);
  }

  .strip {
    position: absolute;
    left: 0;
    right: 0;
    bottom: 0;
    z-index: 1;
    display: flex;
    flex-wrap: wrap;
    align-items: baseline;
    gap: 0.4rem 1rem;
    padding: 0.75rem 1.25rem;
    color: var(--text, #d8e1f0);
    font-size: clamp(0.8rem, 1.6vw, 1rem);
  }

  .hot {
    color: var(--neon, #ff3c3c);
  }

  .warn {
    color: #ffb347;
  }

  .dim {
    color: var(--dim, #5c6780);
  }

  .plate {
    padding: 0 0.4rem;
    border: 1px solid currentColor;
  }

  .time {
    margin-left: auto;
    font-variant-numeric: tabular-nums;
  }
</style>
