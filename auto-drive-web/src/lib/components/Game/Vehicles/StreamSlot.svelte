<script lang="ts">
  import FloorCursor from "./FloorCursor.svelte";
  import {
    cameraToFloor,
    floorToCamera,
    pointerWithin,
    type FloorPoint,
  } from "./floor";

  let {
    videoId = "b4c25c50c2a74e30d9c0da7a2b2d2571",
    cursor = $bindable<FloorPoint | null>(null),
  }: {
    /** Cloudflare Stream id of the live stream. */
    videoId?: string;
    /** The floor under the pointer, shared with the map; null when none. */
    cursor?: FloorPoint | null;
  } = $props();

  // The slot is a passive monitor: no controls, and muted so autoplay is
  // permitted.
  const params = new URLSearchParams({
    autoplay: "true",
    muted: "true",
    controls: "false",
  });
  const src = $derived(
    `https://customer-gjcik9tdue37fy30.cloudflarestream.com/${videoId}/iframe?${params}`,
  );

  // How long the player may take to start once its page has loaded.
  const START_TIMEOUT_MS = 15_000;

  // "unknown": the player loaded but never reported anything, so it is shown
  // as it is rather than risk covering a working picture.
  let status = $state<"connecting" | "live" | "lost" | "unknown">("connecting");
  let frame: HTMLIFrameElement;
  let heard = false;
  let timer: ReturnType<typeof setTimeout> | undefined;

  // A different stream starts over.
  $effect(() => {
    void src;
    status = "connecting";
    heard = false;
    return () => clearTimeout(timer);
  });

  function onload() {
    clearTimeout(timer);
    timer = setTimeout(() => {
      if (status === "connecting") status = heard ? "lost" : "unknown";
    }, START_TIMEOUT_MS);
  }

  // The player posts its video events to the page. These are the messages
  // Cloudflare's own Stream SDK listens to; read here directly to avoid
  // loading that script for two events.
  function onmessage(event: MessageEvent) {
    if (!frame || event.source !== frame.contentWindow) return;
    if (!event.data?.__privateUnstableMessageType) return;
    heard = true;
    const name = event.data.eventName;
    // timeupdate too: it repeats, so a picture that comes back is noticed.
    if (name === "playing" || name === "timeupdate") status = "live";
    else if (name === "error") status = "lost";
  }

  // The player ignores the pointer, so the slot around it gets the moves.
  function onpointermove(event: PointerEvent & { currentTarget: Element }) {
    if (status !== "live") return;
    hovered = true;
    cursor = cameraToFloor(pointerWithin(event));
  }

  function onpointerleave() {
    hovered = false;
    cursor = null;
  }

  let hovered = $state(false);
  const cursorAt = $derived(cursor && floorToCamera(cursor));
</script>

<svelte:window {onmessage} />

<div
  class="slot"
  class:live={status === "live"}
  role="presentation"
  {onpointermove}
  {onpointerleave}
>
  <iframe
    bind:this={frame}
    {onload}
    {src}
    title="Live stream"
    allow="accelerometer; gyroscope; autoplay; encrypted-media; picture-in-picture"
    referrerpolicy="strict-origin-when-cross-origin"
    loading="lazy"
    tabindex="-1"
  ></iframe>
  {#if status === "live" && cursor && cursorAt}
    <FloorCursor at={cursorAt} point={cursor} mark={!hovered} />
  {/if}
  {#if status === "connecting" || status === "lost"}
    <div class="cover" role="status">
      {#if status === "connecting"}
        <span class="spinner" aria-hidden="true"></span>
        <span>CONNECTING…</span>
      {:else}
        <span class="lost">SIGNAL LOST</span>
      {/if}
    </div>
  {/if}
</div>

<style>
  /* Matches the 4:3 stream, so the player adds no bars. */
  .slot {
    position: relative;
    aspect-ratio: 4 / 3;
    background: #050608;
    overflow: hidden;
  }

  .slot.live {
    cursor: crosshair;
  }

  iframe {
    position: absolute;
    inset: 0;
    width: 100%;
    height: 100%;
    border: 0;
    pointer-events: none;
  }

  /* Over the player until it has a picture to show. */
  .cover {
    position: absolute;
    inset: 0;
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    gap: 1rem;
    background: #0b0c0f;
    color: var(--text);
    font-size: 0.85rem;
  }

  .lost {
    color: var(--neon);
  }

  .spinner {
    width: 2.25rem;
    height: 2.25rem;
    border: 3px solid #2a2e36;
    border-top-color: var(--neon);
    border-radius: 50%;
    animation: spin 0.9s linear infinite;
  }

  @keyframes spin {
    to {
      transform: rotate(360deg);
    }
  }

  @media (prefers-reduced-motion: reduce) {
    .spinner {
      animation: none;
    }
  }
</style>
