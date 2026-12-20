<script lang="ts">
  import type { Snippet } from "svelte";

  let {
    label,
    live = false,
    flash = false,
    children,
  }: {
    /** Shown in the monitor's title bar, e.g. "CAM 01". No bar without it (or live). */
    label?: string;
    /** Adds a blinking "● LIVE" tag to the title bar. */
    live?: boolean;
    /** Briefly highlights the monitor (used by WATCH LIVE). */
    flash?: boolean;
    children: Snippet;
  } = $props();
</script>

<figure class="monitor" class:flash>
  {#if label || live}
    <figcaption class="bar">
      <span>{label ?? ""}</span>
      {#if live}
        <span class="live"><span class="dot">●</span> LIVE</span>
      {/if}
    </figcaption>
  {/if}
  <div class="screen">
    {@render children()}
    <span class="scanlines" aria-hidden="true"></span>
    <span class="corner tl" aria-hidden="true"></span>
    <span class="corner tr" aria-hidden="true"></span>
    <span class="corner bl" aria-hidden="true"></span>
    <span class="corner br" aria-hidden="true"></span>
  </div>
</figure>

<style>
  .monitor {
    margin: 0;
    display: flex;
    flex-direction: column;
    border: 1px solid var(--line, #1f2636);
    background: var(--panel, #0e1119);
    box-shadow: 0 0 0 4px #000, 0 12px 32px #0008;
    min-width: 0;
    transition: box-shadow 0.3s;
  }

  .monitor.flash {
    box-shadow: 0 0 0 4px #000, 0 0 0 6px var(--neon, #ff3c3c),
      0 0 32px #ff3c3c66;
  }

  .bar {
    display: flex;
    justify-content: space-between;
    padding: 0.4rem 0.75rem;
    border-bottom: 1px solid var(--line, #1f2636);
    color: var(--dim, #5c6780);
    font-size: 0.8rem;
  }

  .live {
    color: var(--neon, #ff3c3c);
  }

  .dot {
    animation: blink 1.2s steps(2, start) infinite;
  }

  .screen {
    position: relative;
    flex: 1;
    overflow: hidden;
  }

  .scanlines {
    position: absolute;
    inset: 0;
    pointer-events: none;
    background: repeating-linear-gradient(
      0deg,
      transparent 0 2px,
      #00000033 2px 3px
    );
  }

  .corner {
    position: absolute;
    width: 0.75rem;
    height: 0.75rem;
    border-color: #ffffff55;
    border-style: solid;
    pointer-events: none;
  }
  .tl { top: 0.5rem; left: 0.5rem; border-width: 1px 0 0 1px; }
  .tr { top: 0.5rem; right: 0.5rem; border-width: 1px 1px 0 0; }
  .bl { bottom: 0.5rem; left: 0.5rem; border-width: 0 0 1px 1px; }
  .br { bottom: 0.5rem; right: 0.5rem; border-width: 0 1px 1px 0; }

  @keyframes blink {
    to {
      visibility: hidden;
    }
  }

  @media (prefers-reduced-motion: reduce) {
    .dot {
      animation: none;
    }
    .monitor {
      transition: none;
    }
  }
</style>
