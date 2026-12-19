<script lang="ts">
  import { onMount } from "svelte";
  import Monitor from "./Monitor.svelte";

  /** Drop the demo clip at static/concept.mp4; until then a placeholder shows. */
  const SRC = "/concept.mp4";

  let missing = $state(false);
  let reducedMotion = $state(false);

  onMount(() => {
    reducedMotion = matchMedia("(prefers-reduced-motion: reduce)").matches;
  });
</script>

<Monitor label="DEMO · SCRIPT → CAR">
  <div class="frame">
    {#if missing}
      <div class="static">
        <span>DEMO</span>
        <span class="soon">COMING SOON</span>
      </div>
    {:else}
      <video
        src={SRC}
        autoplay={!reducedMotion}
        controls={reducedMotion}
        muted
        loop
        playsinline
        preload="metadata"
        onerror={() => (missing = true)}
      ></video>
    {/if}
  </div>
</Monitor>

<style>
  .frame {
    aspect-ratio: 16 / 9;
    background: #000;
  }

  video {
    display: block;
    width: 100%;
    height: 100%;
    object-fit: cover;
  }

  .static {
    height: 100%;
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    gap: 0.4rem;
    color: var(--dim, #5c6780);
    background: repeating-radial-gradient(
        circle at 30% 40%,
        #ffffff08 0 1px,
        transparent 1px 3px
      ),
      repeating-linear-gradient(45deg, #0b0e16 0 10px, #0e1119 10px 20px);
  }

  .soon {
    color: var(--neon, #ff3c3c);
    font-size: 0.8rem;
  }
</style>
