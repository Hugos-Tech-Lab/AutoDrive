<script lang="ts">
  import UserAccountButton from "../UserAccountButton.svelte";
  import type { AuthState } from "$lib/auth.svelte";
  import TimeTrials from "./TimeTrials/TimeTrials.svelte";
  import Vehicles from "./Vehicles/Vehicles.svelte";
  import Scripts from "./Scripts/Scripts.svelte";

  interface Props {
    session: AuthState;
  }

  let { session }: Props = $props();
  let userName = $state<string | undefined>();
  type View = "Time Trials" | "Scripts" | "Vehicles";
  let selectedView = $state<View>("Time Trials");

  const views: View[] = ["Time Trials", "Scripts", "Vehicles"];
</script>

<div class="con flex">
  <aside class="flex flex-col shrink-0">
    {#each views as view}
      <button
        type="button"
        class="button text-left px-3 py-2"
        class:selected={selectedView === view}
        aria-pressed={selectedView === view}
        onclick={() => (selectedView = view)}
      >
        {view}
      </button>
    {/each}
  </aside>

  <!-- Main Content Area -->
  <main class="flex-1 min-w-0">
    <!-- Centered Header (matches the 60rem center column below) -->
    <div class="max-w-[60rem] mx-auto">
      <div class="px-4 pt-4 flex items-start gap-8">
        <!-- <h1 class="text-4xl mb-4 min-w-0 flex-1">Dashboard</h1> -->
        <div class="flex flex-col items-end gap-2 shrink-0">
          <!-- <UserAccountButton authState={session} /> -->
        </div>
      </div>
    </div>

    <!-- Active View -->
    {#if selectedView === "Time Trials"}
      <TimeTrials />
    {:else if selectedView === "Scripts"}
      <div class="max-w-[60rem] mx-auto">
        <Scripts />
      </div>
    {:else if selectedView === "Vehicles"}
      <div class="max-w-[60rem] mx-auto">
        <Vehicles />
      </div>
    {/if}
  </main>
</div>

<style>
  .button {
    width: 100%;
  }

  .button.selected {
    background-color: #a4aeff;
  }

  .con {
    width: 100%;
    background-color: rgb(211, 229, 255);
    min-height: 100dvh;
    border: 3px solid black;
  }
</style>
