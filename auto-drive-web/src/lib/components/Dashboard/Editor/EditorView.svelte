<script lang="ts">
  import Editor from "./Editor.svelte";

  type SideOption = "Hi World" | "Forward";
  let selectedSideOption = $state<SideOption>("Hi World");

  const sideOptions: SideOption[] = ["Hi World", "Forward"];
</script>

<div class="side-options-container">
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
</div>

<Editor />

<style>
  .side-options-container {
    display: flex;
    flex-direction: column;
    align-items: flex-end;
    position: absolute;
    /* THIS MUST MATCH: THE MAIN WIDTH */
    right: calc(50% + 30rem);
  }

  .button.selected {
    background-color: #a4aeff;
  }
</style>
