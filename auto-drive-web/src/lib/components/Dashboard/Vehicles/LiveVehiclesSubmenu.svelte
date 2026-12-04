<script lang="ts">
  import { onMount } from "svelte";
  import { endpointRoot } from "../../../../endpoint";

  let {
    selectedVehicleNumberPlate = $bindable(),
  }: { selectedVehicleNumberPlate: string } = $props();

  type ConnectionStatus = "loading" | "connected" | "error";

  let numberPlates = $state<string[]>([]);
  let status = $state<ConnectionStatus>("loading");
  let isRetrying = $state(false);

  async function loadVehicles(retry = false) {
    if (retry) {
      isRetrying = true;
    }

    try {
      const res = await fetch(`${endpointRoot()}/vehicle/overview`);
      if (!res.ok) throw new Error(`HTTP ${res.status}`);

      const data: { number_plates: string[] } = await res.json();
      numberPlates = data.number_plates;
      status = "connected";
    } catch (err) {
      console.error("Failed to fetch vehicle overview", err);
      status = "error";
    } finally {
      isRetrying = false;
    }
  }

  onMount(() => {
    loadVehicles(false);
  });
</script>

<div class="row">
  {#if status === "connected"}
    {#each numberPlates as plate}
      <button
        type="button"
        class="button block"
        class:selected={selectedVehicleNumberPlate === plate}
        aria-pressed={selectedVehicleNumberPlate === plate}
        onclick={() => (selectedVehicleNumberPlate = plate)}
      >
        {plate}
      </button>
    {/each}
  {:else if status === "error"}
    <button
      type="button"
      class="button block"
      disabled={isRetrying}
      onclick={() => loadVehicles(true)}
    >
      {isRetrying ? "Retrying..." : "NETWORK ERROR. Press to retry."}
    </button>
  {/if}
</div>

<style>
  .row {
    display: flex;
  }

  .row .button {
    width: auto;
  }

  .button.selected {
    background-color: #a4aeff;
  }
</style>
