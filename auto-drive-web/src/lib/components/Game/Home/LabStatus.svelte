<script lang="ts">
  import Monitor from "./Monitor.svelte";
  import type { LabFeed } from "$lib/live/labFeed.svelte";

  let { feed, flash = false }: { feed: LabFeed; flash?: boolean } = $props();

  const show = (n: number | null) => (n === null ? "--" : String(n));
</script>

<Monitor label="LAB STATUS" live={feed.connection === "live"} {flash}>
  <dl class="stats">
    <div>
      <dt>CARS ONLINE</dt>
      <dd>{show(feed.carsOnline)}</dd>
    </div>
    <div>
      <dt>DRIVING</dt>
      <dd>{feed.connection === "live" ? feed.driving.length : "--"}</dd>
    </div>
    <div>
      <dt>IN THE QUEUE</dt>
      <dd>{show(feed.queued)}</dd>
    </div>
    <div>
      <dt>BEST RECENT</dt>
      <dd class="best">
        {#if feed.bestRecent}
          {feed.bestRecent.seconds.toFixed(2)}s
          <small>{feed.bestRecent.owner}</small>
        {:else}
          --
        {/if}
      </dd>
    </div>
  </dl>
  {#if feed.connection === "offline"}
    <p class="lost">SIGNAL LOST</p>
  {/if}
</Monitor>

<style>
  .stats {
    margin: 0;
    padding: 0.75rem 1rem;
    display: grid;
    gap: 0.6rem;
  }

  .stats div {
    display: flex;
    justify-content: space-between;
    align-items: baseline;
    gap: 1rem;
  }

  dt {
    color: var(--dim, #5c6780);
    font-size: 0.8rem;
  }

  dd {
    margin: 0;
    color: var(--text, #d8e1f0);
    font-size: 1.25rem;
    font-variant-numeric: tabular-nums;
    text-align: right;
  }

  .best {
    color: var(--neon, #ff3c3c);
  }

  small {
    display: block;
    color: var(--dim, #5c6780);
    font-size: 0.7rem;
  }

  .lost {
    margin: 0;
    padding: 0 1rem 0.75rem;
    color: #ffb347;
    font-size: 0.8rem;
  }
</style>
