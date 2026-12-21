<script lang="ts">
  import { page } from "$app/state";
  import { getAuth } from "$lib/auth.svelte";
  import {
    fetchStreamLive,
    fetchStreamToken,
    streamUrl,
    type StreamToken,
  } from "$lib/live/streamToken";
  import FloorCursor from "./FloorCursor.svelte";
  import {
    cameraToFloor,
    carAt,
    floorToCamera,
    pointerWithin,
    type FloorPoint,
  } from "./floor";

  let {
    cursor = $bindable<FloorPoint | null>(null),
    poses,
    onselect,
  }: {
    /** The floor under the pointer, shared with the map; null when none. */
    cursor?: FloorPoint | null;
    /** Where the cars are, by plate, as the map has them. */
    poses: Record<string, FloorPoint>;
    /** A car in the picture was clicked, or null for anything else. */
    onselect: (plate: string | null) => void;
  } = $props();

  // The slot is a passive monitor: no controls, and muted so autoplay is
  // permitted.
  const params = new URLSearchParams({
    autoplay: "true",
    muted: "true",
    controls: "false",
  });

  // Only signed-in users may watch: the cloud gives them a token, which the
  // player takes in place of the stream's id.
  const auth = getAuth();
  const base = $derived(`/${page.params.locale}`);
  const signedIn = $derived(auth.current.status === "AUTHENTICATED");
  const guest = $derived(auth.current.status === "GUEST");
  let access = $state<StreamToken | null>(null);
  // Goes up to ask for a new token.
  let attempt = $state(0);

  // How long the player may take to start once its page has loaded.
  const START_TIMEOUT_MS = 15_000;
  // How often to look for the stream while disconnected.
  const RECONNECT_POLL_MS = 5_000;

  // "unknown": the player loaded but never reported anything, so it is shown
  // as it is rather than risk covering a working picture.
  // "off": the camera isn't streaming, so there is no player.
  let status = $state<"connecting" | "live" | "lost" | "unknown" | "off">(
    "connecting",
  );
  const src = $derived(
    access && status !== "off" && `${streamUrl(access.token)}/iframe?${params}`,
  );
  let frame = $state<HTMLIFrameElement>();
  let heard = false;
  let timer: ReturnType<typeof setTimeout> | undefined;

  // Starts over on signing in or out, and for every new token.
  $effect(() => {
    void attempt;
    access = null;
    status = "connecting";
    heard = false;
    if (!signedIn) return;

    const ctrl = new AbortController();
    fetchStreamToken(ctrl.signal)
      .then(async (token) => {
        // Before the player: without a broadcast it only logs errors.
        const live = await fetchStreamLive(token.token, ctrl.signal);
        if (ctrl.signal.aborted) return;
        if (live === false) status = "off";
        access = token;
      })
      .catch((err) => {
        if (ctrl.signal.aborted) return;
        console.error("Could not open the live stream", err);
        status = "lost";
      });
    return () => {
      ctrl.abort();
      clearTimeout(timer);
    };
  });

  const disconnected = $derived(status === "off" || status === "lost");

  // Only while disconnected: looks for the stream, and starts over once it is
  // back. That takes a new token too, as the old one may have run out.
  $effect(() => {
    if (!disconnected) return;
    const ctrl = new AbortController();
    let wait: ReturnType<typeof setTimeout>;
    async function poll() {
      const expired = access && Date.now() / 1000 >= access.expires_at;
      const retry =
        !access || expired || (await fetchStreamLive(access.token, ctrl.signal));
      if (ctrl.signal.aborted) return;
      if (retry) attempt += 1;
      else wait = setTimeout(poll, RECONNECT_POLL_MS);
    }
    wait = setTimeout(poll, RECONNECT_POLL_MS);
    return () => {
      ctrl.abort();
      clearTimeout(wait);
    };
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
    else if (name === "error") {
      // A page left open outlives its token: get a new one and carry on.
      if (access && Date.now() / 1000 >= access.expires_at) attempt += 1;
      else status = "lost";
    }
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

  // As on the map: clicking a car selects it, clicking elsewhere clears.
  function onclick(event: MouseEvent & { currentTarget: Element }) {
    if (status !== "live") return;
    const point = cameraToFloor(pointerWithin(event));
    onselect(point && carAt(point, poses));
  }

  let hovered = $state(false);
  const overCar = $derived(
    hovered && cursor !== null && carAt(cursor, poses) !== null,
  );
  const cursorAt = $derived(cursor && floorToCamera(cursor));
</script>

<svelte:window {onmessage} />

<div
  class="slot"
  class:live={status === "live"}
  class:over-car={status === "live" && overCar}
  role="presentation"
  {onpointermove}
  {onpointerleave}
  {onclick}
>
  {#if src}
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
  {/if}
  {#if status === "live" && cursor && cursorAt}
    <FloorCursor at={cursorAt} point={cursor} mark={!hovered} />
  {/if}
  {#if guest}
    <div class="cover">
      <a href={`${base}/sign-in`}>Sign in to watch the live stream</a>
    </div>
  {:else if status === "connecting" || disconnected}
    <div class="cover" role="status">
      {#if status === "connecting"}
        <span class="spinner" aria-hidden="true"></span>
        <span>CONNECTING…</span>
      {:else if status === "off"}
        <span>CAMERA IS OFF AT THE LAB</span>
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

  .slot.over-car {
    cursor: pointer;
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

  .cover a {
    color: var(--neon);
    text-decoration: underline dotted;
  }

  .cover a:focus-visible {
    outline: 1px dashed var(--text);
    outline-offset: 2px;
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
