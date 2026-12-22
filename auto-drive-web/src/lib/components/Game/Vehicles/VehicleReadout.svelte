<script lang="ts">
  import { getLabFeed } from "$lib/live/labFeed.svelte";
  import { getVehicleHealth } from "$lib/live/vehicleHealth.svelte";
  import type { CarPose } from "$lib/components/Map.svelte";
  import { currentAccessToken, getAuth, hasRole } from "$lib/auth.svelte";
  import { getAutoDeploy } from "$lib/live/autoDeploy.svelte";
  import { sendHome, type GoHomeStep } from "./goHome";

  let {
    plate,
    poses,
    onclose,
  }: {
    /** The selected vehicle, or null when none is. */
    plate: string | null;
    /** Latest position of every vehicle on the map, by plate. */
    poses: Record<string, CarPose>;
    /** Clear the selection. */
    onclose: () => void;
  } = $props();

  const feed = getLabFeed();

  const pose = $derived(plate ? poses[plate] : undefined);

  const healthFeed = getVehicleHealth();
  const health = $derived(plate ? healthFeed.of(plate) : null);
  const healthInfo = $derived(health?.state === "connected" ? health.info : null);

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
    if (!plate || !auth.current.session || homeBusy) return;
    const target = plate;
    home = { plate: target, step: "enqueuing" };
    try {
      const token = await currentAccessToken();
      if (!token) throw new Error("Sign in first");
      await sendHome(target, token, (step) => {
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

  // AUTO DEPLOY, for lab workers.
  const auto = getAutoDeploy();
  const isLabWorker = $derived(hasRole(auth.current, "lab_worker"));
  const autoHere = $derived(plate !== null && auto.plate === plate);
  const autoError = $derived(auto.error?.plate === plate ? auto.error.message : null);
  const runNo = (n: number) => `#${String(n).padStart(3, "0")}`;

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
    String(Math.round(((((rad * 180) / Math.PI) % 360) + 360) % 360)).padStart(
      3,
      "0",
    );
  const clock = (s: number) =>
    `${String(Math.floor(s / 60)).padStart(2, "0")}:${String(Math.floor(s % 60)).padStart(2, "0")}`;
  /** Time since an MCU started: "3d 04:05:06", without the days on day one. */
  const uptime = (s: number | undefined) => {
    if (s === undefined) return "---";
    const days = Math.floor(s / 86400);
    const hours = String(Math.floor((s % 86400) / 3600)).padStart(2, "0");
    return `${days ? `${days}d ` : ""}${hours}:${clock(s % 3600)}`;
  };
</script>

<section class="readout" aria-label="Selected vehicle" aria-live="polite">
  {#if plate}
    <header class="head">
      <h2>{plate}</h2>
      <button type="button" class="close" aria-label="Close" onclick={onclose}>
        x
      </button>
    </header>

    <dl>
      <dt>STATUS</dt>
      <dd>
        {#if health?.state === "disconnected"}
          <span class="down">DISCONNECTED</span>
        {:else if run}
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

      <dt>CORE MCU UPTIME</dt>
      <dd class="num">{uptime(healthInfo?.core_mcu_uptime_seconds)}</dd>
      <dt>RUNNER MCU UPTIME</dt>
      <dd class="num">{uptime(healthInfo?.runner_mcu_uptime_seconds)}</dd>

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
          GO HOME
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

    {#if isLabWorker}
      <div class="home">
        <button
          type="button"
          class="go-home auto"
          class:on={autoHere}
          aria-pressed={autoHere}
          title={autoHere
            ? "Stop deploying queued scripts. A script that is already driving carries on."
            : `Deploy every queued script to ${plate}, one by one, sending it home after each`}
          onclick={() => (autoHere ? auto.stop() : auto.start(plate))}
        >
          {autoHere ? "STOP AUTO DEPLOY" : "AUTO DEPLOY"}
        </button>
        {#if autoHere}
          <p class="home-note ok">
            {#if feed.connection !== "live"}
              SIGNAL LOST
            {:else if auto.step.kind === "waiting"}
              {feed.driving.length ? "Waiting for the current run to end." : "Waiting for a script."}
            {:else if auto.step.kind === "homing"}
              Going home.
            {:else if auto.step.kind === "deploying"}
              Deploying run {runNo(auto.step.run)}.
            {:else}
              Driving run {runNo(auto.step.run)}.
            {/if}
          </p>
          <p class="home-note">Keep this tab open.</p>
        {:else if autoError}
          <p class="home-note down" role="alert">Auto deploy stopped: {autoError}</p>
        {:else if auto.plate}
          <p class="home-note">On for {auto.plate}. Turning it on here moves it.</p>
        {/if}
      </div>
    {/if}
  {:else}
    <h2 class="head muted">VEHICLE</h2>
    <p class="hint">
      Click a vehicle on the map or pick one in its corner, or pick a script to
      deploy it.
    </p>
  {/if}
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
    background: var(--paint-wear), var(--btn-fill);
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

  /* Lit green and pushed in while it is on. */
  .auto.on {
    background: var(--paint-wear), #3ddc6a;
    color: #000;
    transform: translate(4px, 4px);
    box-shadow: none;
  }

  .home-note {
    margin: 0;
    color: var(--dim);
    font-size: 0.68rem;
    overflow-wrap: anywhere;
  }
</style>
