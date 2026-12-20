<script lang="ts">
  import { page } from "$app/state";
  import ComingSoon from "$lib/components/Game/ComingSoon.svelte";

  const plate = $derived(page.params.plate ?? "");
</script>

<svelte:head>
  <title>{plate} · AutoDrive</title>
</svelte:head>

<!-- Status, logs, position, telemetry and control for this car go here. -->
{#key plate}
  <ComingSoon label={plate} />
{/key}
