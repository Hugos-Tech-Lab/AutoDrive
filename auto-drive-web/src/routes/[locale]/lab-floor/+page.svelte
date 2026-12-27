<script lang="ts">
  import Map, { type MapSignal, type CarPose } from "$lib/components/Map.svelte";
  import StatusLeds, {
    type StatusLed,
  } from "$lib/components/Game/Panel/StatusLeds.svelte";
  import ScriptsReadout from "$lib/components/Game/Vehicles/ScriptsReadout.svelte";
  import VehicleReadout from "$lib/components/Game/Vehicles/VehicleReadout.svelte";
  import StreamSlot from "$lib/components/Game/Vehicles/StreamSlot.svelte";
  import VehiclePicker from "$lib/components/Game/Vehicles/VehiclePicker.svelte";
  import ScriptReadout from "$lib/components/Game/Vehicles/ScriptReadout.svelte";
  import type { FloorPoint } from "$lib/components/Game/Vehicles/floor";
  import { getVehicleList } from "$lib/live/vehicles.svelte";

  let signal = $state<MapSignal>("connecting");
  let carsOnMap = $state(0);
  let poses = $state<Record<string, CarPose>>({});
  // The floor under the pointer, on the map or on the stream: both show it.
  let cursor = $state<FloorPoint | null>(null);
  // The right column shows either a vehicle or a script, never both:
  // picking one clears the other.
  let selected = $state<string | null>(null);
  let selectedScript = $state<string | null>(null);

  function selectVehicle(plate: string | null) {
    selected = plate;
    selectedScript = null;
  }

  function selectScript(runUuid: string | null) {
    selectedScript = runUuid;
    selected = null;
  }

  // Every registered vehicle (the layout's shared list), so ones that aren't
  // on the map can be picked too.
  const vehicles = getVehicleList();

  const leds = $derived.by((): StatusLed[] => [
    vehicles.status === "error"
      ? { label: "FEED", state: "down", detail: "vehicle list unavailable" }
      : vehicles.status === "ready" && vehicles.plates.length === 0
        ? { label: "FEED", state: "pending", detail: "no vehicles registered" }
        : signal === "live"
          ? { label: "FEED", state: "ok", detail: "receiving positions" }
          : signal === "lost"
            ? { label: "FEED", state: "down", detail: "position feed lost" }
            : { label: "FEED", state: "pending", detail: "connecting" },
  ]);
</script>

<svelte:head>
  <title>Lab floor · AutoDrive</title>
</svelte:head>

<div class="wrap">
  <section class="monitor" aria-label="Lab floor">
    <header class="bezel-top">
      <span class="engraved">LAB FLOOR</span>
      <StatusLeds {leds} />
      <span class="count" title="Vehicles on the map">
        <span class="engraved">VEHICLES</span>
        <span class="digits">{String(carsOnMap).padStart(2, "0")}</span>
      </span>
    </header>

    <div class="bays">
      <div class="bay scripts">
        <ScriptsReadout selected={selectedScript} onselect={selectScript} />
      </div>

      <div class="bay center">
        <div class="glass">
          <Map
            plates={vehicles.plates}
            bind:signal
            bind:carsOnMap
            bind:poses
            bind:cursor
            bind:selected={() => selected, selectVehicle}
          />
          <VehiclePicker
            plate={selected}
            {poses}
            registered={vehicles.plates}
            listStatus={vehicles.status}
            onselect={selectVehicle}
          />
        </div>
        <div class="glass">
          <StreamSlot bind:cursor {poses} onselect={selectVehicle} />
        </div>
      </div>

      <div class="bay vehicle">
        {#if selectedScript}
          <ScriptReadout
            runUuid={selectedScript}
            registered={vehicles.plates}
            listStatus={vehicles.status}
            {poses}
            onclose={() => selectScript(null)}
            onselectvehicle={selectVehicle}
            onselectscript={selectScript}
          />
        {:else}
          <VehicleReadout plate={selected} {poses} onclose={() => selectVehicle(null)} />
        {/if}
      </div>
    </div>
  </section>
</div>

<style>
  /* Fill the whole stage, flush against the top bar and side menu: cancel
     the stage's 2rem padding. */
  .wrap {
    margin: -2rem;
    min-height: calc(100% + 4rem);
    display: flex;
    container-type: inline-size;
  }

  /* Grey metal panel, like the top bar and side menu it joins: bevelled
     edges, and their black borders are the seams. It scrolls, so instead of
     corner screws it runs on a slide rail: a groove down each side. */
  .monitor {
    position: relative;
    flex: 1;
    min-width: 0;
    display: flex;
    flex-direction: column;
    gap: 0.9rem;
    padding: 1.4rem 1.6rem;
    background: var(--metal);
    box-shadow:
      inset 1px 1px 0 #ffffff26,
      inset -1px -1px 0 #00000066;
  }

  .monitor::before,
  .monitor::after {
    content: "";
    position: absolute;
    top: 0.6rem;
    bottom: 0.6rem;
    width: 4px;
    pointer-events: none;
    border-radius: 2px;
    background: #1c1f24;
    /* Cut into the metal: shadow on the upper-left lip, light on the
       lower-right. */
    box-shadow:
      inset 1px 1px 0 #000000,
      1px 1px 0 #ffffff1f;
  }

  .monitor::before {
    left: 0.6rem;
  }

  .monitor::after {
    right: 0.6rem;
  }

  .bezel-top {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 1rem;
    padding: 0 0.5rem;
  }

  .engraved {
    color: #0b0c0f;
    font-size: 0.8rem;
    letter-spacing: 0.12em;
    text-shadow: 0 1px 0 #ffffff38;
    user-select: none;
  }

  .count {
    display: flex;
    align-items: center;
    gap: 0.6rem;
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

  /* Scripts | map | car, side by side. The middle column is just wide enough
     for the map (800 x 533) and the 4:3 stream under it to fit the window's
     height together; 12.5rem is everything above, between and below them. The
     readouts share the rest. */
  .bays {
    display: grid;
    grid-template-columns:
      minmax(18rem, 1fr)
      minmax(22rem, calc((100dvh - 12.5rem) / (533 / 800 + 3 / 4)))
      minmax(18rem, 1fr);
    grid-template-areas: "scripts map vehicle";
    gap: 1rem;
  }

  .scripts {
    grid-area: scripts;
  }

  .vehicle {
    grid-area: vehicle;
  }

  .bay {
    display: flex;
    flex-direction: column;
    min-width: 0;
  }

  /* Side readouts run the full height of the map and stream. */
  .scripts > :global(*),
  .vehicle > :global(*) {
    flex: 1;
  }

  /* Map on top, the live stream under it. */
  .center {
    grid-area: map;
    gap: 1.25rem;
  }

  /* The map and the stream each sit recessed in the same frame; the vehicle
     picker floats in the map's lower-right corner. */
  .glass {
    position: relative;
    border: 2px solid #000;
    box-shadow:
      inset 0 0 0 1px #1c1f24,
      -1px -1px 0 #00000066,
      1px 1px 0 #ffffff26;
  }

  /* Not enough room for three: map and stream side by side on top, the two
     readouts under them. */
  @container (max-width: 64rem) {
    .bays {
      grid-template-columns: 1fr 1fr;
      grid-template-areas:
        "map map"
        "scripts vehicle";
    }

    .center {
      flex-direction: row;
      align-items: flex-start;
    }

    .center > :global(*) {
      flex: 1;
      min-width: 0;
    }
  }

  /* Too narrow for that: stream back under the map. */
  @container (max-width: 44rem) {
    .center {
      flex-direction: column;
      align-items: stretch;
    }
  }

  @container (max-width: 32rem) {
    .monitor {
      padding: 1.2rem 0.9rem;
    }

    .monitor::before {
      left: 0.35rem;
    }

    .monitor::after {
      right: 0.35rem;
    }

    .bays {
      grid-template-columns: 1fr;
      grid-template-areas:
        "map"
        "vehicle"
        "scripts";
    }
  }
</style>
