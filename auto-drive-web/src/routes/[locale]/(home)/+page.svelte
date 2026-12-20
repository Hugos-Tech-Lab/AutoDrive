<script lang="ts">
  import type { Component } from "svelte";
  import { getAuth, viewerOf, type Viewer } from "$lib/auth.svelte";
  import GuestHome from "$lib/components/Game/Home/GuestHome.svelte";
  import PlayerHome from "$lib/components/Game/Home/PlayerHome.svelte";
  import LabWorkerHome from "$lib/components/Game/Home/LabWorkerHome.svelte";
  import labPhoto from "../../../assets/hugo-in-the-lab.jpg";

  // HOME is a different page for each kind of visitor. To give a new role
  // its own home, add it to Role in auth.svelte.ts and a component here.
  const homes: Record<Viewer, Component> = {
    guest: GuestHome,
    player: PlayerHome,
    lab_worker: LabWorkerHome,
  };

  const auth = getAuth();
  // Nothing until the session has loaded, so a signed-in visitor never sees
  // the guest page flash first.
  const viewer = $derived(viewerOf(auth.current));
  const Home = $derived(viewer ? homes[viewer] : null);
</script>

<svelte:head>
  <title>AutoDrive: code a real car</title>
</svelte:head>

<!-- Full-page backdrop: fixed behind the whole shell (top bar and menu too). -->
<div class="backdrop" aria-hidden="true">
  <img src={labPhoto} alt="" />
</div>

{#if Home}
  <Home />
{/if}

<style>
  /* The shell is position: fixed, so it forms a stacking context: z-index -1
     puts this above the shell's dark background but under all its content. */
  .backdrop {
    position: fixed;
    inset: 0;
    z-index: -1;
    overflow: hidden;
    pointer-events: none;
  }

  .backdrop img {
    width: 100%;
    height: 100%;
    object-fit: cover;
    opacity: 0.18;
    filter: blur(10px) saturate(0.7);
    /* Scale up so the blur doesn't leave soft, see-through edges. */
    transform: scale(1.08);
  }
</style>
