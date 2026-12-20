<script lang="ts">
  import Monitor from "$lib/components/Game/Home/Monitor.svelte";

  let {
    label = "CAM 1",
  }: {
    /** Shown in the monitor's title bar. */
    label?: string;
  } = $props();

  // Placeholder for the lab's live video stream. When the stream exists,
  // render the player here and pass `live` to Monitor for the LIVE tag.
</script>

<Monitor {label}>
  <div class="slot" role="img" aria-label="{label}: live stream, no signal yet">
    <span class="noise" aria-hidden="true"></span>
    <span class="tag">NO SIGNAL</span>
    <span class="what">LIVE STREAM COMING SOON</span>
  </div>
</Monitor>

<style>
  .slot {
    position: relative;
    aspect-ratio: 16 / 9;
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    gap: 0.6rem;
    background: #050608;
    overflow: hidden;
    text-align: center;
  }

  /* Faint static so the screen reads as switched on but empty. */
  .noise {
    position: absolute;
    inset: 0;
    opacity: 0.06;
    background:
      repeating-radial-gradient(circle at 17% 32%, #fff 0 1px, transparent 1px 3px),
      repeating-radial-gradient(circle at 71% 64%, #fff 0 1px, transparent 1px 4px);
    animation: flicker 0.3s steps(3) infinite;
  }

  .tag {
    position: relative;
    padding: 2px 8px;
    border: 1px solid var(--neon);
    color: var(--neon);
    font-size: 0.85rem;
  }

  .what {
    position: relative;
    color: var(--dim);
    font-size: 0.7rem;
  }

  @keyframes flicker {
    33% {
      transform: translate(-2px, 1px);
    }
    66% {
      transform: translate(1px, -2px);
    }
  }

  @media (prefers-reduced-motion: reduce) {
    .noise {
      animation: none;
    }
  }
</style>
