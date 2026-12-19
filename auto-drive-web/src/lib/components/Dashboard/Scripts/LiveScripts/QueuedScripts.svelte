<script lang="ts">
  import { endpointRoot } from "../../../../../endpoint";
  import { inspectScript } from "./inspectScript";
  import type { AutoScriptMetadata } from "../../../../../../../auto-drive-edge/api/auto-drive-edge-protocol/ts/AutoScriptMetadata";

  type VehicleStatus = "loading" | "connected" | "error";

  interface Props {
    queued: Array<AutoScriptMetadata>;
    availableCars: string[];
    vehicleStatus: VehicleStatus;
    isRetryingVehicles: boolean;
    busyPlates: Set<string>;
    localTickOffset: number;
    onRetryVehicles: () => void;
    onRunError?: (message: string) => void;
    onCancelError?: (message: string) => void;
  }

  let {
    queued = [],
    availableCars = [],
    vehicleStatus,
    isRetryingVehicles,
    busyPlates,
    localTickOffset,
    onRetryVehicles,
    onRunError,
    onCancelError,
  }: Props = $props();

  let pendingRuns = $state<Record<string, boolean>>({});
  let cancelingRuns = $state<Record<string, boolean>>({});
  let inspectingRuns = $state<Record<string, boolean>>({});

  function displayTime(
    serverTimeStr: string | undefined | null,
    offset: number,
  ): string {
    if (!serverTimeStr) return `${offset}s`;
    const baseTime = parseInt(serverTimeStr.replace(/\D/g, ""), 10) || 0;
    return `${baseTime + offset}s`;
  }

  async function runScript(run_uuid: string | undefined, number_plate: string) {
    if (!run_uuid) return;
    const key = `${run_uuid}-${number_plate}`;
    pendingRuns[key] = true;

    try {
      const response = await fetch(`${endpointRoot()}/autoscript/run`, {
        method: "POST",
        headers: {
          "Content-Type": "application/json",
        },
        body: JSON.stringify({ run_uuid, number_plate }),
      });

      const data = await response.json();
      if (!response.ok || !data.success) {
        const msg = data.message || "Failed to start script on car";
        console.error(
          "Failed to run auto script:",
          data.message || response.statusText,
        );
        onRunError?.(msg);
      }
    } catch (error) {
      console.error("Error executing run request:", error);
      onRunError?.("Network error starting script");
    } finally {
      delete pendingRuns[key];
    }
  }

  async function cancel(run_uuid: string | undefined) {
    if (!run_uuid) return;
    console.log("Canceling", run_uuid);
    cancelingRuns[run_uuid] = true;

    try {
      const response = await fetch(`${endpointRoot()}/autoscript/cancel`, {
        method: "POST",
        headers: {
          "Content-Type": "application/json",
        },
        body: JSON.stringify({ run_uuid }),
      });

      if (!response.ok) {
        const msg = response.statusText || "Failed to cancel queued run";
        console.error("Failed to cancel run:", msg);
        onCancelError?.(msg);
      }
    } catch (error) {
      console.error("Error executing cancel request:", error);
      onCancelError?.("Network error canceling script");
    } finally {
      delete cancelingRuns[run_uuid];
    }
  }

  async function handleInspect(run_uuid: string | undefined) {
    if (!run_uuid) return;
    inspectingRuns[run_uuid] = true;
    try {
      await inspectScript(run_uuid);
    } finally {
      delete inspectingRuns[run_uuid];
    }
  }
</script>

<div class="w-full flex flex-col gap-3">
  <h2 class="text-xl font-bold text-gray-800 flex items-center gap-2">
    <span class="w-2.5 h-2.5 rounded-full bg-amber-400"></span>
    In The Queue
  </h2>

  <div class="w-full overflow-x-auto border-2 border-black shadow-sm bg-white">
    <table
      class="w-full text-left text-sm text-gray-700 border-collapse min-w-[700px]"
    >
      <thead
        class="bg-gray-100 text-gray-700 uppercase text-xs font-semibold tracking-wider border-b-2 border-black"
      >
        <tr>
          <th class="py-3 px-4">Owner</th>
          <th class="py-3 px-4">Queued Time</th>
          <th class="py-3 px-4">Upload Hash</th>
          <th class="py-3 px-4">Run #</th>
          <th class="py-3 px-4">Run UUID</th>
          <th class="py-3 px-4 text-center">Run on Car</th>
          <th class="py-3 px-4 text-center">Actions</th>
        </tr>
      </thead>
      <tbody class="divide-y divide-gray-200">
        {#if queued.length > 0}
          {#each queued as entry, i (entry.run_uuid || i)}
            <tr class="hover:bg-gray-50 transition-colors">
              <td class="py-3 px-4 font-semibold text-gray-900">
                {entry.owner_name || "Unknown"}
              </td>
              <td class="py-3 px-4 font-mono text-gray-600">
                {displayTime(entry.script_start_time, localTickOffset)}
              </td>
              <td class="py-3 px-4 font-mono text-xs text-gray-500">
                {(entry.uploaded_script_hash || "").substring(0, 10)}
              </td>
              <td class="py-3 px-4 font-mono">#{entry.run_number ?? "-"}</td>
              <td class="py-3 px-4 font-mono text-xs text-gray-500">
                {(entry.run_uuid || "").substring(0, 13)}...
              </td>
              <td class="py-3 px-4">
                <div class="flex flex-wrap items-center justify-center gap-2">
                  {#if vehicleStatus === "loading"}
                    <span class="text-xs text-gray-400 italic">
                      Loading cars...
                    </span>
                  {:else if vehicleStatus === "error"}
                    <button
                      type="button"
                      disabled={isRetryingVehicles}
                      class="px-2.5 py-1.5 text-xs font-medium text-red-700 bg-red-50 hover:bg-red-100 border border-red-300 rounded transition"
                      onclick={onRetryVehicles}
                    >
                      {isRetryingVehicles
                        ? "Retrying..."
                        : "Failed to load cars. Retry"}
                    </button>
                  {:else if availableCars.length === 0}
                    <span class="text-xs text-gray-400 italic">
                      No cars available
                    </span>
                  {:else}
                    {#each availableCars as plate (plate)}
                      {@const isBusy = busyPlates.has(plate)}
                      {@const isPending =
                        pendingRuns[`${entry.run_uuid}-${plate}`]}
                      <button
                        type="button"
                        disabled={isBusy || isPending}
                        title={isBusy
                          ? `${plate} is currently driving`
                          : `Run on ${plate}`}
                        class="px-2.5 py-1.5 text-xs font-mono font-medium rounded border transition
                          {isBusy
                          ? 'text-gray-400 bg-gray-100 border-gray-200 cursor-not-allowed'
                          : 'text-blue-700 bg-blue-50 hover:bg-blue-100 border-blue-300'}"
                        onclick={() => runScript(entry.run_uuid, plate)}
                      >
                        {isPending ? "Starting..." : `Run ${plate}`}
                      </button>
                    {/each}
                  {/if}
                </div>
              </td>
              <td class="py-3 px-4">
                <div class="flex items-center justify-center gap-2">
                  <button
                    type="button"
                    disabled={!entry.run_uuid || inspectingRuns[entry.run_uuid]}
                    class="px-3 py-1.5 text-xs font-medium text-indigo-700 bg-indigo-50 hover:bg-indigo-100 border border-indigo-300 transition rounded disabled:opacity-50 disabled:cursor-not-allowed"
                    onclick={() => handleInspect(entry.run_uuid)}
                  >
                    {entry.run_uuid && inspectingRuns[entry.run_uuid]
                      ? "Inspecting..."
                      : "Inspect"}
                  </button>
                  <button
                    type="button"
                    disabled={!entry.run_uuid || cancelingRuns[entry.run_uuid]}
                    class="px-3 py-1.5 text-xs font-medium text-rose-700 bg-rose-50 hover:bg-rose-100 border border-rose-300 transition rounded disabled:opacity-50 disabled:cursor-not-allowed"
                    onclick={() => cancel(entry.run_uuid)}
                  >
                    {entry.run_uuid && cancelingRuns[entry.run_uuid]
                      ? "Canceling..."
                      : "Cancel"}
                  </button>
                </div>
              </td>
            </tr>
          {/each}
        {:else}
          <tr>
            <td colspan="7" class="py-6 px-4 text-center text-gray-500 italic">
              Queue is currently empty.
            </td>
          </tr>
        {/if}
      </tbody>
    </table>
  </div>
</div>
