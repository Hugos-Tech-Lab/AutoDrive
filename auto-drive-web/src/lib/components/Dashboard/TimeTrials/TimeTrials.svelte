<script lang="ts">
  type SideOption = "Leaderboard" | "Algorithms";
  let selectedSideOption = $state<SideOption>("Leaderboard");

  const sideOptions: SideOption[] = ["Leaderboard", "Algorithms"];
</script>

<aside class="flex flex-col border-r-2 border-black shrink-0">
  {#each sideOptions as sideOption}
    <button
      type="button"
      class="button block"
      class:selected={selectedSideOption === sideOption}
      aria-pressed={selectedSideOption === sideOption}
      onclick={() => (selectedSideOption = sideOption)}
    >
      {sideOption}
    </button>
  {/each}
</aside>

<div
  class="grid grid-cols-1 xl:grid-cols-[1fr_minmax(0,60rem)_1fr] items-start"
>
  <div
    class="flex flex-row xl:flex-col items-stretch xl:items-end justify-start xl:px-0"
  >
    <!-- {#each sideOptions as sideOption}
      <button
        type="button"
        class="button block"
        class:selected={selectedSideOption === sideOption}
        aria-pressed={selectedSideOption === sideOption}
        onclick={() => (selectedSideOption = sideOption)}
      >
        {sideOption}
      </button>
    {/each} -->
  </div>

  <div class="min-w-0 p-4">
    {#if selectedSideOption === "Leaderboard"}
      <h2 class="text-2xl mb-4">No leaderboard yet.</h2>
    {:else if selectedSideOption === "Algorithms"}
      <h2 class="text-2xl mb-4">No algorithms yet.</h2>
    {/if}
  </div>
</div>

<style>
  .button.selected {
    background-color: #a4aeff;
  }
</style>
