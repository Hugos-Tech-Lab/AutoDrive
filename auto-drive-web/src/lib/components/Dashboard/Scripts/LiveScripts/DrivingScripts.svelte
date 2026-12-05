<script lang="ts">
  import { endpointRoot } from "../../../../../endpoint";
  import { inspectScript } from "./inspectScript";
  import type { AutoScriptMetadata } from "../../../../../../../auto-drive-edge/api/auto-drive-edge-protocol/ts/AutoScriptMetadata";
  import type { AutoScriptLifecycle } from "../../../../../../../auto-drive-edge/api/auto-drive-edge-protocol/ts/AutoScriptLifecycle";

  interface Props {
    driving: Array<AutoScriptMetadata>;
  }

  let { driving = [] }: Props = $props();
  let inspectingRuns = $state<Record<string, boolean>>({});

  function lifecycle_to_string(lifecycle: AutoScriptLifecycle): string {
    if (lifecycle === "NeverStarted") {
      return "Never started";
    }

    if ("Active" in lifecycle) {
      return `Active (${lifecycle.Active})`;
    }

    if ("Stopped" in lifecycle) {
      return `Stopped (${lifecycle.Stopped})`;
    }

    const _exhaustive: never = lifecycle;
    return _exhaustive;
  }

  function restart(run_uuid: string | undefined) {
    if (!run_uuid) return;
    console.log("Restarting", run_uuid);
    // TODO: HTTP request to restart.
  }

  async function cancel(run_uuid: string | undefined) {
    if (!run_uuid) return;
    console.log("Canceling", run_uuid);
    try {
      const response = await fetch(`${endpointRoot()}/autoscript/cancel`, {
        method: "POST",
        headers: {
          "Content-Type": "application/json",
        },
        body: JSON.stringify({ run_uuid }),
      });
      if (!response.ok) {
        console.error("Failed to cancel run:", response.statusText);
      }
    } catch (error) {
      console.error("Error executing cancel request:", error);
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
    <span class="w-2.5 h-2.5 rounded-full bg-green-500 animate-pulse"></span>
    Driving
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
          <th class="py-3 px-4">Script Start</th>
          <th class="py-3 px-4">Run #</th>
          <th class="py-3 px-4">Run UUID</th>
          <th class="py-3 px-4">Upload Hash</th>
          <th class="py-3 px-4">Upload Comment</th>
          <th class="py-3 px-4">Number Plate</th>
          <th class="py-3 px-4">Lifecycle</th>
          <th class="py-3 px-4 text-center">Actions</th>
        </tr>
      </thead>
      <tbody class="divide-y divide-gray-200">
        {#if driving.length > 0}
          {#each driving as entry, i (entry.run_uuid || i)}
            <tr class="hover:bg-gray-50 transition-colors">
              <td class="py-3 px-4 font-semibold text-gray-900">
                {entry.owner_name || "Unknown"}
              </td>
              <td class="py-3 px-4 font-mono text-gray-600">
                {entry.script_start_time}
              </td>
              <td class="py-3 px-4 font-mono">#{entry.run_number ?? "-"}</td>
              <td class="py-3 px-4 font-mono text-xs text-gray-500">
                {(entry.run_uuid || "").substring(0, 13)}...
              </td>
              <td class="py-3 px-4 font-mono text-xs text-gray-500">
                {(entry.uploaded_script_hash || "").substring(0, 10)}
              </td>
              <td class="py-3 px-4 font-mono text-xs text-gray-500">
                {(entry.owner_comment || "").substring(0, 10)}
              </td>
              <td class="py-3 px-4 font-mono text-xs text-gray-500">
                {(entry.vehicle_number_plate || "").substring(0, 10)}
              </td>
              <td class="py-3 px-4 font-mono text-xs text-gray-500">
                {lifecycle_to_string(entry.lifecycle) || ""}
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
                    class="px-3 py-1.5 text-xs font-medium text-amber-700 bg-amber-50 hover:bg-amber-100 border border-amber-300 transition rounded"
                    onclick={() => restart(entry.run_uuid)}
                  >
                    Restart
                  </button>
                  <button
                    type="button"
                    class="px-3 py-1.5 text-xs font-medium text-rose-700 bg-rose-50 hover:bg-rose-100 border border-rose-300 transition rounded"
                    onclick={() => cancel(entry.run_uuid)}
                  >
                    Cancel
                  </button>
                </div>
              </td>
            </tr>
          {/each}
        {:else}
          <tr>
            <td colspan="9" class="py-6 px-4 text-center text-gray-500 italic">
              No cars currently driving.
            </td>
          </tr>
        {/if}
      </tbody>
    </table>
  </div>
</div>
