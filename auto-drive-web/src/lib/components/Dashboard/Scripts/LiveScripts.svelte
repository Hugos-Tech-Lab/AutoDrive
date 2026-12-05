<script lang="ts">
  import { onMount } from "svelte";
  import { endpointRoot } from "../../../../endpoint";
  import { type AutoScriptMetadata } from "../../../../../../auto-drive-edge/api/auto-drive-edge-protocol/ts/AutoScriptMetadata";
  import DrivingScripts from "./LiveScripts/DrivingScripts.svelte";
  import QueuedScripts from "./LiveScripts/QueuedScripts.svelte";
  import StoppedRuns from "./LiveScripts/StoppedRuns.svelte";

  type VehicleStatus = "loading" | "connected" | "error";

  let availableCars = $state<string[]>([]);
  let vehicleStatus = $state<VehicleStatus>("loading");
  let isRetryingVehicles = $state(false);

  type AutoScriptOverviewStreamedResponse = {
    auto_scripts: Array<AutoScriptMetadata>;
  };

  type AutoScripts = {
    driving: Array<AutoScriptMetadata>;
    queued: Array<AutoScriptMetadata>;
    stopped: Array<AutoScriptMetadata>;
  };

  let timeTrialsData = $state<AutoScripts | null>(null);
  let connectionStatus = $state("Connecting...");
  let telemetryError = $state("");

  // Variables for the client-side time offset ticker
  let lastUpdateMs = $state(Date.now());
  let localTickOffset = $state(0);

  // Derive a nicely formatted string for the last refresh time
  let lastRefreshTime = $derived(
    timeTrialsData ? new Date(lastUpdateMs).toLocaleTimeString() : "Never",
  );

  // Track which number plates are currently driving so we can disable their buttons
  let busyPlates = $derived(
    new Set(
      (timeTrialsData?.driving ?? [])
        .map((s) => s.vehicle_number_plate)
        .filter((p): p is string => Boolean(p)),
    ),
  );

  async function loadVehicles(retry = false) {
    if (retry) {
      isRetryingVehicles = true;
    }

    try {
      const res = await fetch(`${endpointRoot()}/vehicle/overview`);
      if (!res.ok) throw new Error(`HTTP ${res.status}`);

      const data: { number_plates: string[] } = await res.json();
      availableCars = data.number_plates ?? [];
      vehicleStatus = "connected";
    } catch (err) {
      console.error("Failed to fetch vehicle overview", err);
      vehicleStatus = "error";
    } finally {
      isRetryingVehicles = false;
    }
  }

  onMount(() => {
    loadVehicles(false);

    const ticker = setInterval(() => {
      if (timeTrialsData) {
        localTickOffset = Math.floor((Date.now() - lastUpdateMs) / 1000);
      }
    }, 1000);

    // 2. Setup the SSE connection
    const source = new EventSource(`${endpointRoot()}/autoscript/overview`);

    source.onopen = () => {
      connectionStatus = "Connected";
      telemetryError = "";
    };

    source.addEventListener("overview", (event: MessageEvent<string>) => {
      try {
        const parsed = JSON.parse(
          event.data,
        ) as AutoScriptOverviewStreamedResponse;

        if (!parsed || !Array.isArray(parsed.auto_scripts)) {
          throw new Error("Invalid telemetry payload");
        }

        console.log(parsed.auto_scripts);

        const grouped: AutoScripts = {
          driving: [],
          queued: [],
          stopped: [],
        };

        for (const script of parsed.auto_scripts) {
          if (script.lifecycle === "NeverStarted") {
            grouped.queued.push(script);
          } else if (
            typeof script.lifecycle === "object" &&
            "Active" in script.lifecycle
          ) {
            grouped.driving.push(script);
          } else if (
            typeof script.lifecycle === "object" &&
            "Stopped" in script.lifecycle
          ) {
            grouped.stopped.push(script);
          }
        }

        // Sort all arrays by run_number descending (biggest first)
        const sortDesc = (a: AutoScriptMetadata, b: AutoScriptMetadata) =>
          (b.run_number ?? 0) - (a.run_number ?? 0);
        grouped.driving.sort(sortDesc);
        grouped.queued.sort(sortDesc);
        grouped.stopped.sort(sortDesc);

        // Store data and reset the local ticker
        timeTrialsData = grouped;
        lastUpdateMs = Date.now();
        localTickOffset = 0;
        telemetryError = "";
      } catch (error) {
        telemetryError = "Failed to parse telemetry data";
        console.error("[Telemetry] Invalid event:", error);
      }
    });

    source.onerror = () => {
      connectionStatus =
        source.readyState === EventSource.CLOSED
          ? "Disconnected"
          : "Reconnecting...";
    };

    return () => {
      clearInterval(ticker);
      source.close();
    };
  });
</script>

<svelte:head>
  <title>Hardware Telemetry</title>
</svelte:head>

<div class="flex items-center justify-between mb-4">
  <h2 class="text-2xl">Live Time Trials - On Now</h2>
</div>

<div class="w-full flex flex-col gap-8">
  <DrivingScripts driving={timeTrialsData?.driving ?? []} />

  <QueuedScripts
    queued={timeTrialsData?.queued ?? []}
    {availableCars}
    {vehicleStatus}
    {isRetryingVehicles}
    {busyPlates}
    {localTickOffset}
    onRetryVehicles={() => loadVehicles(true)}
    onRunError={(msg) => (telemetryError = msg)}
  />

  <StoppedRuns stopped={timeTrialsData?.stopped ?? []} />
</div>

<!-- BOTTOM STATUS BAR -->
<div class="mt-6 text-sm flex items-center justify-end gap-4 w-full">
  <span class="text-gray-500">
    Last Refresh: {lastRefreshTime}
  </span>
  <div>
    <span
      class="font-medium {connectionStatus === 'Connected'
        ? 'text-green-600'
        : 'text-amber-600'}"
    >
      {connectionStatus}
    </span>
    {#if telemetryError}
      <span class="text-red-500 ml-1">({telemetryError})</span>
    {/if}
  </div>
</div>
