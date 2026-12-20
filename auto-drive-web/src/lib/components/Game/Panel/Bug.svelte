<script lang="ts">
  // A beetle sitting still on the panel. Click it to squash it; a new one
  // settles in the same spot a while later.
  let { angle = 25 }: { /** Which way it faces, in degrees. */ angle?: number } =
    $props();

  const BACK_AFTER_MS = 90_000;
  const SPLAT_MS = 4000;

  let squashed = $state(false);
  let splat = $state(false);

  function squash(e: PointerEvent) {
    e.preventDefault();
    e.stopPropagation();
    squashed = true;
    splat = true;
    setTimeout(() => (splat = false), SPLAT_MS);
    setTimeout(() => (squashed = false), BACK_AFTER_MS);
  }
</script>

<div class="spot" aria-hidden="true">
  {#if splat}
    <svg class="splat" viewBox="0 0 20 20" width="20" height="20">
      <path
        d="M10 3 L12 7 L17 5 L14 9 L18 12 L13 12 L13 17 L10 13 L6 17 L7 12 L2 11 L6 8 L3 4 L8 6 Z"
        fill="#5a7a2a"
      />
    </svg>
  {/if}

  {#if !squashed}
    <button
      type="button"
      class="bug"
      tabindex="-1"
      style:transform={`rotate(${angle}deg)`}
      onpointerdown={squash}
    >
      <!-- A small beetle, drawn facing up. -->
      <svg viewBox="0 0 16 16" width="16" height="16">
        <g stroke="#15171b" stroke-width="1" stroke-linecap="round">
          <line x1="5" y1="6" x2="1.5" y2="4" />
          <line x1="5" y1="9" x2="1" y2="9" />
          <line x1="5" y1="12" x2="1.5" y2="14" />
          <line x1="11" y1="6" x2="14.5" y2="4" />
          <line x1="11" y1="9" x2="15" y2="9" />
          <line x1="11" y1="12" x2="14.5" y2="14" />
        </g>
        <circle cx="8" cy="3.5" r="2" fill="#15171b" />
        <ellipse cx="8" cy="9.5" rx="3.6" ry="4.6" fill="#22262c" />
        <line x1="8" y1="5.5" x2="8" y2="14" stroke="#15171b" stroke-width="0.6" />
      </svg>
    </button>
  {/if}
</div>

<style>
  .spot {
    position: relative;
    width: 20px;
    height: 20px;
  }

  .splat {
    position: absolute;
    inset: 0;
    animation: fade 4s ease-in forwards;
  }

  @keyframes fade {
    to {
      opacity: 0;
    }
  }

  /* Reset the global app.css button look. */
  .bug {
    all: unset;
    position: absolute;
    top: 2px;
    left: 2px;
    width: 16px;
    height: 16px;
    cursor: crosshair;
    /* A bigger, invisible hit area so it's easy to catch. */
    padding: 4px;
    margin: -4px;
  }

  .bug svg {
    display: block;
  }

  @media (prefers-reduced-motion: reduce) {
    .splat {
      animation: none;
    }
  }
</style>
