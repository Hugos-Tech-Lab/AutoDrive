<script lang="ts" module>
  /**
   * ok:      lit green
   * down:    lit red
   * pending: blinking amber (connecting / waiting for data)
   * unknown: unlit (no data source yet)
   */
  export type LedState = "ok" | "down" | "pending" | "unknown";
  export type StatusLed = { label: string; state: LedState; detail: string };
</script>

<script lang="ts">
  let { leds }: { leds: StatusLed[] } = $props();
</script>

<ul class="leds">
  {#each leds as led (led.label)}
    <li class="cell" title={`${led.label}: ${led.detail}`}>
      <span
        class="led {led.state}"
        role="img"
        aria-label={`${led.label}: ${led.detail}`}
      ></span>
      <span class="label" aria-hidden="true">{led.label}</span>
    </li>
  {/each}
</ul>

<style>
  .leds {
    list-style: none;
    margin: 0;
    padding: 0;
    display: flex;
    gap: 1rem;
    align-items: flex-start;
  }

  .cell {
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 3px;
    cursor: help;
  }

  .led {
    position: relative;
    box-sizing: border-box;
    width: 10px;
    height: 10px;
    border: 1px solid #1c1f24;
    border-radius: 50%;
    background: #2a2e35;
  }

  /* Flat highlight dot, so the lens reads as a lens. */
  .led::after {
    content: "";
    position: absolute;
    top: 1px;
    left: 2px;
    width: 3px;
    height: 3px;
    border-radius: 50%;
    background: #ffffff40;
  }

  .ok {
    background: #3cff8e;
  }

  .down {
    background: #ff3c3c;
  }

  .pending {
    background: #ffb347;
    animation: blink 0.9s steps(2, start) infinite;
  }

  @keyframes blink {
    to {
      background: #4a3a22;
    }
  }

  /* Engraved label: dark text with a light edge underneath. */
  .label {
    color: #1c1f24;
    font-size: 0.5rem;
    letter-spacing: 0.1em;
    text-shadow: 0 1px 0 #ffffff1f;
    white-space: nowrap;
    user-select: none;
  }

  @media (prefers-reduced-motion: reduce) {
    .pending {
      animation: none;
    }
  }
</style>
