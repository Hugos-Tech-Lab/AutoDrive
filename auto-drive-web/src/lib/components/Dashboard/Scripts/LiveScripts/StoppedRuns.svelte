<script lang="ts">
  import { endpointRoot } from "../../../../../endpoint";
  import { inspectScript } from "./inspectScript";
  import type { AutoScriptMetadata } from "../../../../../../../auto-drive-edge/api/auto-drive-edge-protocol/ts/AutoScriptMetadata";
  import type { AutoScriptLifecycle } from "../../../../../../../auto-drive-edge/api/auto-drive-edge-protocol/ts/AutoScriptLifecycle";

  interface Props {
    stopped: Array<AutoScriptMetadata>;
  }

  let { stopped = [] }: Props = $props();
  let cloningRuns = $state<Record<string, boolean>>({});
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

  async function cloneScript(existing_run_uuid: string | undefined) {
    if (!existing_run_uuid) return;
    cloningRuns[existing_run_uuid] = true;

    try {
      const res = await fetch(`${endpointRoot()}/autoscript/clone`, {
        method: "POST",
        headers: {
          "Content-Type": "application/json",
        },
        body: JSON.stringify({ existing_run_uuid }),
      });

      if (!res.ok) {
        console.error("Failed to clone script:", res.statusText);
      }
    } catch (error) {
      console.error("Error executing clone request:", error);
    } finally {
      delete cloningRuns[existing_run_uuid];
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
    <span class="w-2.5 h-2.5 rounded-full bg-red-500"></span>
    Stopped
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
          <th class="py-3 px-4">Run #</th>
          <th class="py-3 px-4">Lifecycle</th>
          <th class="py-3 px-4">Run UUID</th>
          <th class="py-3 px-4">Upload Hash</th>
          <th class="py-3 px-4">Upload Comment</th>
          <th class="py-3 px-4">Number Plate</th>
          <th class="py-3 px-4 text-center">Actions</th>
        </tr>
      </thead>
      <tbody class="divide-y divide-gray-200">
        {#if stopped.length > 0}
          {#each stopped as entry, i (entry.run_uuid || i)}
            {@const fullLifecycle = lifecycle_to_string(entry.lifecycle) || ""}
            {@const isCloning = entry.run_uuid
              ? cloningRuns[entry.run_uuid]
              : false}
            <tr class="hover:bg-gray-50 transition-colors">
              <td class="py-3 px-4 font-semibold text-gray-900">
                {entry.owner_name || "Unknown"}
              </td>
              <td class="py-3 px-4 font-mono">
                #{entry.run_number ?? "-"}
              </td>
              <td
                class="py-3 px-4 font-mono text-xs text-gray-500"
                title={fullLifecycle}
              >
                {fullLifecycle.length > 10
                  ? `${fullLifecycle.substring(0, 10)}...`
                  : fullLifecycle}
              </td>
              <td
                class="py-3 px-4 font-mono text-xs text-gray-500 cursor-help"
                title={entry.run_uuid || ""}
              >
                {entry.run_uuid ? `${entry.run_uuid.substring(0, 4)}...` : "-"}
              </td>
              <td
                class="py-3 px-4 font-mono text-xs text-gray-500"
                title={entry.uploaded_script_hash || ""}
              >
                {(entry.uploaded_script_hash || "").substring(0, 10)}
              </td>
              <td
                class="py-3 px-4 font-mono text-xs text-gray-500"
                title={entry.owner_comment || ""}
              >
                {(entry.owner_comment || "").substring(0, 10)}
              </td>
              <td class="py-3 px-4 font-mono text-xs text-gray-500">
                {(entry.vehicle_number_plate || "").substring(0, 10)}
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
                    disabled={!entry.run_uuid || isCloning}
                    class="px-3 py-1.5 text-xs font-medium text-blue-700 bg-blue-50 hover:bg-blue-100 border border-blue-300 transition rounded disabled:opacity-50 disabled:cursor-not-allowed"
                    onclick={() => cloneScript(entry.run_uuid)}
                  >
                    {isCloning ? "Cloning..." : "Clone"}
                  </button>
                </div>
              </td>
            </tr>
          {/each}
        {:else}
          <tr>
            <td colspan="8" class="py-6 px-4 text-center text-gray-500 italic">
              No recently stopped runs.
            </td>
          </tr>
        {/if}
      </tbody>
    </table>
  </div>
</div>
