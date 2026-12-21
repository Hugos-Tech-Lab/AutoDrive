<script lang="ts">
  import { formatFloorPoint, type FloorPoint, type ViewPoint } from "./floor";

  let {
    at,
    point,
    mark,
  }: {
    /** Where to draw it in the view. */
    at: ViewPoint;
    /** The floor position to show next to it. */
    point: FloorPoint;
    /** Draw the crosshair too: off where the real mouse cursor already is. */
    mark: boolean;
  } = $props();
</script>

<!-- The label moves to the other side near the right and bottom edges, so it
     isn't cut off. -->
<div
  class="at"
  class:left={at.u > 0.7}
  class:above={at.v > 0.85}
  style:left="{at.u * 100}%"
  style:top="{at.v * 100}%"
  aria-hidden="true"
>
  {#if mark}<span class="cross"></span>{/if}
  <span class="label">{formatFloorPoint(point)}</span>
</div>

<style>
  .at {
    position: absolute;
    z-index: 1;
    width: 0;
    height: 0;
    pointer-events: none;
  }

  /* White lines with a dark edge, to show on the map and the video alike. */
  .cross::before,
  .cross::after {
    content: "";
    position: absolute;
    background: #fff;
    box-shadow: 0 0 0 1px #000;
  }

  .cross::before {
    left: -12px;
    top: -1px;
    width: 24px;
    height: 2px;
  }

  .cross::after {
    left: -1px;
    top: -12px;
    width: 2px;
    height: 24px;
  }

  .label {
    position: absolute;
    left: 14px;
    top: 14px;
    padding: 1px 5px;
    border: 1px solid #000;
    background: #0b0c0fe6;
    color: var(--text);
    font-size: 0.75rem;
    font-variant-numeric: tabular-nums;
    letter-spacing: 0.04em;
    white-space: nowrap;
  }

  .left .label {
    left: auto;
    right: 14px;
  }

  .above .label {
    top: auto;
    bottom: 14px;
  }
</style>
