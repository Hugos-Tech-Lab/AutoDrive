<script lang="ts">
  import { page } from "$app/state";
  import { getAuth } from "$lib/auth.svelte";
  import { getLabFeed } from "$lib/live/labFeed.svelte";
  import { getVehicleList } from "$lib/live/vehicles.svelte";
  import {
    runStatus,
    formatSeconds,
    type RunStatus,
  } from "$lib/live/runStatus";
  import StatusLeds, { type StatusLed } from "../Panel/StatusLeds.svelte";
  import HomeButton from "./HomeButton.svelte";
  import HomePanel from "./HomePanel.svelte";

  // HOME for lab workers: the state of every car at a glance, so they know
  // which ones to go and check.

  const auth = getAuth();
  const feed = getLabFeed();
  const vehicles = getVehicleList();

  const base = $derived(`/${page.params.locale}`);
  const vehicleHref = (plate: string) =>
    `${base}/vehicles/${encodeURIComponent(plate)}`;

  const username = $derived(
    auth.current.status === "AUTHENTICATED" ? auth.current.username : null,
  );

  type CarCard = {
    plate: string;
    /** The run driving it now, if any. */
    driving: { owner: string; elapsedSeconds: number | null } | null;
    /** How the last finished run on it ended, if the stream still holds one. */
    lastStop: RunStatus | null;
    /** Its last run ended badly (safety stop, disconnect): worth a look. */
    attention: boolean;
  };

  // One card per car in the chosen series. Cars needing attention first.
  const cars = $derived.by((): CarCard[] => {
    const cards = vehicles.plates.map((plate): CarCard => {
      const run = feed.driving.find((d) => d.plate === plate);
      const last = (feed.scripts ?? [])
        .filter(
          (s) =>
            s.vehicle_number_plate === plate &&
            typeof s.lifecycle === "object" &&
            "Stopped" in s.lifecycle,
        )
        .sort((a, b) => (b.run_number ?? 0) - (a.run_number ?? 0))[0];
      const lastStop = last ? runStatus(last) : null;
      const reason =
        last &&
        typeof last.lifecycle === "object" &&
        "Stopped" in last.lifecycle
          ? last.lifecycle.Stopped
          : null;
      return {
        plate,
        driving: run
          ? { owner: run.owner, elapsedSeconds: run.elapsedSeconds }
          : null,
        lastStop,
        attention: reason === "SafetyWatcher" || reason === "Disconnect",
      };
    });
    return cards.sort((a, b) => Number(b.attention) - Number(a.attention));
  });

  const needAttention = $derived(cars.filter((c) => c.attention).length);

  // The lab's own systems, as the top bar shows them.
  const systems = $derived.by((): StatusLed[] => [
    feed.connection === "live"
      ? { label: "CLOUD", state: "ok", detail: "connected" }
      : feed.connection === "offline"
        ? { label: "CLOUD", state: "down", detail: "unreachable" }
        : { label: "CLOUD", state: "pending", detail: "connecting" },
    feed.connection === "offline"
      ? {
          label: "EDGE",
          state: "unknown",
          detail: "unknown, cloud unreachable",
        }
      : feed.edgeReporting
        ? { label: "EDGE", state: "ok", detail: "reporting" }
        : { label: "EDGE", state: "pending", detail: "waiting for data" },
    vehicles.status === "error"
      ? { label: "LIST", state: "down", detail: "vehicle list unavailable" }
      : vehicles.status === "ready"
        ? { label: "LIST", state: "ok", detail: "vehicle list loaded" }
        : { label: "LIST", state: "pending", detail: "loading vehicle list" },
  ]);
</script>

<div class="home">
  <header class="hero">
    <p class="kicker">LAB WORKER · {(username || "LAB").toUpperCase()}</p>
    <h1>
      {#if needAttention > 0}
        <em>{needAttention}</em>
        {needAttention === 1 ? "CAR NEEDS" : "CARS NEED"} A LOOK.
      {:else}
        HELLO FROM THE <em>LAB.</em>
      {/if}
    </h1>
    <p class="lead">Check the vehicles, and how the last run ended.</p>
    <div class="buttons">
      <HomeButton primary big href={`${base}/lab-floor`}>
        CHECK VEHICLES
      </HomeButton>
      <HomeButton href={`${base}/the-sdk/editor`}>START SCRIPTING</HomeButton>
    </div>
  </header>

  <div class="systems">
    <span class="engraved">SYSTEMS</span>
    <StatusLeds leds={systems} />
  </div>

  {#if vehicles.status === "error"}
    <p class="note">The vehicle list can't be loaded right now.</p>
  {:else if vehicles.status !== "ready"}
    <p class="note">Scanning for cars…</p>
  {:else if cars.length === 0}
    <p class="note">No cars are registered in this series.</p>
  {:else}
    <ul class="cars">
      {#each cars as car (car.plate)}
        <li>
          <a
            class="car"
            class:attention={car.attention}
            href={vehicleHref(car.plate)}
          >
            <HomePanel title={car.plate}>
              {#snippet aside()}
                {#if car.attention}CHECK{:else if car.driving}DRIVING{/if}
              {/snippet}

              <dl>
                <div>
                  <dt>NOW</dt>
                  <dd>
                    {#if car.driving}
                      <span class="driving">{car.driving.owner}</span>
                      {#if car.driving.elapsedSeconds !== null}
                        · {formatSeconds(car.driving.elapsedSeconds, 0)}
                      {/if}
                    {:else}
                      Idle
                    {/if}
                  </dd>
                </div>
                <div>
                  <dt>LAST RUN</dt>
                  <dd class="tone {car.lastStop?.tone ?? ''}">
                    {car.lastStop?.label ?? "—"}
                  </dd>
                </div>
              </dl>
            </HomePanel>
          </a>
        </li>
      {/each}
    </ul>
  {/if}

  <p class="queue">
    <span class="engraved">IN QUEUE</span>
    <span class="digits">
      {feed.queued === null ? "--" : String(feed.queued).padStart(2, "0")}
    </span>
  </p>
</div>

<style>
  .home {
    max-width: 72rem;
    margin: 0 auto;
    padding-bottom: 3rem;
  }

  .hero {
    padding: 1rem 0 2rem;
    text-align: center;
  }

  .kicker {
    margin: 0 0 0.75rem;
    color: var(--neon);
    font-size: 0.9rem;
  }

  .hero h1 {
    margin: 0;
    font-size: clamp(1.8rem, 5vw, 3.25rem);
    line-height: 1.15;
    color: var(--text);
  }

  .hero em {
    font-style: normal;
    color: var(--neon);
  }

  .lead {
    margin: 1rem 0 2.25rem;
    color: var(--dim);
    font-size: 1.1rem;
    letter-spacing: 0.04em;
  }

  .buttons {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    justify-content: center;
    gap: 1.5rem;
  }

  /* A strip of grey metal, like the top bar, holding the system lights. */
  .systems,
  .queue {
    display: flex;
    width: fit-content;
    box-sizing: border-box;
    max-width: 100%;
    align-items: center;
    gap: 1.25rem;
    padding: 0.6rem 1rem;
    background: var(--metal);
    border: 2px solid #000;
    box-shadow:
      inset 1px 1px 0 #ffffff26,
      inset -1px -1px 0 #00000066;
  }

  .systems {
    margin: 0 auto 2rem;
  }

  .queue {
    margin: 2rem auto 0;
  }

  .engraved {
    color: #0b0c0f;
    font-size: 0.75rem;
    letter-spacing: 0.12em;
    text-shadow: 0 1px 0 #ffffff38;
    user-select: none;
  }

  .digits {
    padding: 2px 6px;
    border: 1px solid #1c1f24;
    background: #0b0c0f;
    color: var(--neon);
    font-size: 0.9rem;
    font-variant-numeric: tabular-nums;
    letter-spacing: 0.15em;
  }

  .note {
    color: var(--dim);
    text-align: center;
    letter-spacing: 0.04em;
  }

  .cars {
    list-style: none;
    margin: 0;
    padding: 0;
    display: grid;
    grid-template-columns: repeat(auto-fit, min(100%, 16rem));
    justify-content: center;
    gap: 1.75rem;
  }

  .car {
    display: block;
    height: 100%;
    color: inherit;
    text-decoration: none;
  }

  .car > :global(.panel) {
    height: 100%;
  }

  .car:hover > :global(.panel),
  .car:focus-visible > :global(.panel) {
    border-color: var(--text);
  }

  .car:focus-visible {
    outline: 2px dashed var(--text);
    outline-offset: 6px;
  }

  /* Needs a look: a red frame around the readout. */
  .car.attention > :global(.panel) {
    box-shadow:
      0 0 0 4px #000,
      0 0 0 6px var(--neon);
  }

  dl {
    margin: 0;
    display: flex;
    flex-direction: column;
    gap: 0.75rem;
  }

  dt {
    color: var(--dim);
    font-size: 0.75rem;
  }

  dd {
    margin: 0.2rem 0 0;
    color: var(--text);
    font-variant-numeric: tabular-nums;
  }

  .driving,
  .tone.driving,
  .tone.bad {
    color: var(--neon);
  }

  .tone.good {
    color: #3cff8e;
  }

  .tone.queued {
    color: #ffb347;
  }
</style>
