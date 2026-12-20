<script lang="ts">
  import { getLabFeed } from "$lib/live/labFeed.svelte";
  import type { CarPose } from "$lib/components/Map.svelte";
  import type { VehicleListStatus } from "$lib/live/vehicles.svelte";
  import { getAuth } from "$lib/auth.svelte";
  import { sendHome, type GoHomeStep } from "./goHome";

  let {
    plate,
    poses,
    registered,
    listStatus,
    onselect,
  }: {
    /** The selected vehicle, or null when none is. */
    plate: string | null;
    /** Latest position of every vehicle on the map, by plate. */
    poses: Record<string, CarPose>;
    /** Every vehicle registered with the lab, as the cloud lists them. */
    registered: string[];
    listStatus: VehicleListStatus;
    /** Select a vehicle, or null to clear the selection. */
    onselect: (plate: string | null) => void;
  } = $props();

  const feed = getLabFeed();

  const pose = $derived(plate ? poses[plate] : undefined);

  const auth = getAuth();

  // GO HOME progress, per vehicle: only shown while that vehicle is selected.
  type HomeState =
    | { plate: string; step: GoHomeStep | "sent" }
    | { plate: string; step: "error"; message: string };
  let home = $state<HomeState | null>(null);
  const homeHere = $derived(home && home.plate === plate ? home : null);
  const homeBusy = $derived(
    home?.step === "enqueuing" || home?.step === "deploying",
  );

  async function goHome() {
    const session = auth.current.session;
    if (!plate || !session || homeBusy) return;
    const target = plate;
    home = { plate: target, step: "enqueuing" };
    try {
      await sendHome(target, session.access_token, (step) => {
        home = { plate: target, step };
      });
      home = { plate: target, step: "sent" };
    } catch (err) {
      home = {
        plate: target,
        step: "error",
        message: err instanceof Error ? err.message : "Failed",
      };
    }
  }

  // The run driving this vehicle right now, if any.
  const run = $derived.by(() => {
    if (!plate) return null;
    const meta = (feed.scripts ?? []).find(
      (s) =>
        s.vehicle_number_plate === plate &&
        typeof s.lifecycle === "object" &&
        "Active" in s.lifecycle,
    );
    if (!meta) return null;
    const live = feed.driving.find((d) => d.runUuid === meta.run_uuid);
    return {
      number: meta.run_number,
      author: meta.owner_name || "?",
      elapsed: live?.elapsedSeconds ?? null,
    };
  });

  const meters = (cm: number) => (cm / 100).toFixed(2);
  const degrees = (rad: number) =>
    String(Math.round((((rad * 180) / Math.PI) % 360 + 360) % 360)).padStart(3, "0");
  const clock = (s: number) =>
    `${String(Math.floor(s / 60)).padStart(2, "0")}:${String(Math.floor(s % 60)).padStart(2, "0")}`;
</script>

<section class="readout" aria-label="Selected vehicle" aria-live="polite">
  {#if plate}
    <header class="head">
      <h2>{plate}</h2>
      <button type="button" class="close" aria-label="Close" onclick={() => onselect(null)}>×</button>
    </header>

    <dl>
      <dt>STATUS</dt>
      <dd>
        {#if run}
          <span class="ok">DRIVING</span>
        {:else}
          <span class="idle">IDLE</span>
        {/if}
      </dd>

      <dt>POSITION</dt>
      {#if pose}
        <dd class="num">{meters(pose.x)} , {meters(pose.y)} m</dd>
        <dt>HEADING</dt>
        <dd class="num">{degrees(pose.rotation)}°</dd>
      {:else}
        <dd class="down">OFF MAP</dd>
      {/if}

      {#if run}
        <dt>RUN</dt>
        <dd class="num red">#{String(run.number).padStart(3, "0")}</dd>
        <dt>AUTHOR</dt>
        <dd class="author" title={run.author}>{run.author}</dd>
        {#if run.elapsed !== null}
          <dt>TIME</dt>
          <dd class="num">{clock(run.elapsed)}</dd>
        {/if}
      {/if}
    </dl>

    <div class="home">
      <button
        type="button"
        class="go-home"
        disabled={!!run || !auth.current.session || homeBusy}
        title={run
          ? `${plate} is driving a script`
          : !auth.current.session
            ? "Sign in to send a vehicle home"
            : `Queue the go-home script and deploy it to ${plate}`}
        onclick={goHome}
      >
        {#if homeHere?.step === "enqueuing"}
          QUEUING…
        {:else if homeHere?.step === "deploying"}
          DEPLOYING…
        {:else}
          ⌂ GO HOME
        {/if}
      </button>
      {#if homeHere?.step === "sent"}
        <p class="home-note ok">Sent home.</p>
      {:else if homeHere?.step === "error"}
        <p class="home-note down" role="alert">{homeHere.message}</p>
      {:else if !auth.current.session && auth.current.status !== "LOADING"}
        <p class="home-note">Sign in to send it home.</p>
      {/if}
    </div>
  {:else}
    <h2 class="head muted">VEHICLE</h2>
    <p class="hint">Click a vehicle on the map, or pick one below.</p>
  {/if}

  <!-- Also reaches vehicles that aren't on the map. -->
  <div class="picker">
    <h3>ALL VEHICLES</h3>
    {#if registered.length}
      <ul>
        {#each registered as p (p)}
          <li>
            <button
              type="button"
              class:active={p === plate}
              aria-pressed={p === plate}
              title={p in poses ? `${p}: on the map` : `${p}: not on the map`}
              onclick={() => onselect(p === plate ? null : p)}
            >
              <span class="dot" class:on={p in poses} aria-hidden="true"></span>
              {p}
            </button>
          </li>
        {/each}
      </ul>
    {:else}
      <p class="hint">
        {listStatus === "error"
          ? "SIGNAL LOST"
          : listStatus === "ready"
            ? "NO VEHICLES REGISTERED"
            : "SCANNING…"}
      </p>
    {/if}
  </div>
</section>

<style>
  .readout {
    display: flex;
    flex-direction: column;
    gap: 1rem;
    min-width: 0;
    padding: 0.8rem 0.9rem;
    border: 2px solid #000;
    background: #0b0c0f;
    box-shadow:
      -1px -1px 0 #00000066,
      1px 1px 0 #ffffff26;
    color: var(--text);
    font-size: 0.75rem;
  }

  .head {
    display: flex;
    align-items: center;
    justify-content: space-between;
    margin: 0;
  }

  h2 {
    margin: 0;
    font-size: 1rem;
    font-weight: normal;
    color: var(--neon);
  }

  .muted {
    font-size: 0.8rem;
    color: var(--dim);
  }

  .close {
    padding: 0 0.35rem;
    border: 1px solid #1c1f24;
    background: none;
    color: var(--dim);
    font: inherit;
    font-size: 0.9rem;
    line-height: 1.2;
    cursor: pointer;
  }

  .close:hover,
  .close:focus-visible {
    color: var(--text);
    border-color: var(--dim);
    outline: none;
  }

  dl {
    display: grid;
    grid-template-columns: auto minmax(0, 1fr);
    gap: 0.45rem 0.75rem;
    margin: 0;
  }

  dt {
    color: var(--dim);
  }

  dd {
    margin: 0;
    text-align: right;
  }

  .num {
    font-variant-numeric: tabular-nums;
  }

  .author {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .ok {
    color: #3ddc6a;
  }

  .idle {
    color: #ffbf00;
  }

  .down,
  .red {
    color: var(--neon);
  }

  .hint {
    margin: 0;
    color: var(--dim);
  }

  .home {
    display: flex;
    flex-direction: column;
    gap: 0.4rem;
  }

  /* A full-width raised block, like the menu buttons. */
  .go-home {
    padding: 8px 0.75rem;
    border: 2px solid #000;
    border-radius: 2px;
    background: var(--btn-fill);
    box-shadow: 4px 4px 0 #000;
    color: var(--btn-ink);
    font: inherit;
    font-size: 0.85rem;
    letter-spacing: 0.08em;
    text-align: left;
    cursor: pointer;
  }

  .go-home:active:not(:disabled) {
    transform: translate(4px, 4px);
    box-shadow: none;
  }

  .go-home:focus-visible {
    outline: 1px dashed var(--text);
    outline-offset: 3px;
  }

  .go-home:disabled {
    background: #2a2e36;
    color: var(--dim);
    cursor: not-allowed;
  }

  .home-note {
    margin: 0;
    color: var(--dim);
    font-size: 0.68rem;
    overflow-wrap: anywhere;
  }

  .picker {
    display: flex;
    flex-direction: column;
    gap: 0.5rem;
    margin-top: auto;
    padding-top: 0.8rem;
    border-top: 1px solid #1c1f24;
  }

  h3 {
    margin: 0;
    font-size: 0.7rem;
    font-weight: normal;
    color: var(--dim);
  }

  .picker ul {
    list-style: none;
    margin: 0;
    padding: 0;
    display: flex;
    flex-wrap: wrap;
    gap: 0.4rem;
  }

  /* Small raised blocks, like the menu: the selected one is pushed in, red. */
  .picker button {
    display: flex;
    align-items: center;
    gap: 0.35rem;
    padding: 3px 6px;
    border: 1px solid #000;
    border-radius: 2px;
    background: var(--btn-fill);
    box-shadow: 2px 2px 0 #000;
    color: var(--btn-ink);
    font: inherit;
    font-size: 0.68rem;
    cursor: pointer;
  }

  .picker button:active,
  .picker button.active {
    transform: translate(2px, 2px);
    box-shadow: none;
  }

  .picker button.active {
    background: var(--neon);
  }

  .picker button:focus-visible {
    outline: 1px dashed var(--text);
    outline-offset: 2px;
  }

  /* Lit green when the vehicle is on the map. */
  .dot {
    width: 6px;
    height: 6px;
    border-radius: 50%;
    background: #555b66;
  }

  .dot.on {
    background: #1f9e45;
  }
</style>
