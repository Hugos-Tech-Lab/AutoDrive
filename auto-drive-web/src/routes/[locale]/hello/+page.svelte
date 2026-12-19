<script lang="ts">
  import { onMount } from "svelte";
  import { page } from "$app/state";
  import { getAuth } from "$lib/auth.svelte";
  import { createLabFeed } from "$lib/live/labFeed.svelte";
  import LabCam from "$lib/components/Game/Home/LabCam.svelte";
  import DemoMonitor from "$lib/components/Game/Home/DemoMonitor.svelte";
  import LabStatus from "$lib/components/Game/Home/LabStatus.svelte";
  import HowItWorks from "$lib/components/Game/Home/HowItWorks.svelte";
  import labPhoto from "../../../assets/hugo-in-the-lab.jpg";

  const auth = getAuth();
  const feed = createLabFeed();
  onMount(() => feed.start());

  const base = $derived(`/${page.params.locale}/hello`);

  let wall: HTMLElement;
  let flash = $state(false);
  let flashTimer: ReturnType<typeof setTimeout> | undefined;

  // Until the Vehicles section exists, WATCH LIVE points at the live monitors.
  function watchLive() {
    const smooth = !matchMedia("(prefers-reduced-motion: reduce)").matches;
    wall.scrollIntoView({
      behavior: smooth ? "smooth" : "auto",
      block: "start",
    });
    flash = true;
    clearTimeout(flashTimer);
    flashTimer = setTimeout(() => (flash = false), 1600);
  }

  onMount(() => () => clearTimeout(flashTimer));
</script>

<svelte:head>
  <title>AutoDrive: code a real car</title>
</svelte:head>

<!-- Full-page backdrop: fixed behind the whole shell (top bar and menu too). -->
<div class="backdrop" aria-hidden="true">
  <img src={labPhoto} alt="" />
</div>

<div class="home">
  <header class="hero">
    <h1>THINK YOU CAN CODE? <em>PROVE IT.</em></h1>
    <p>Write scripts to control tiny vehicles in our lab.</p>
  </header>

  <div class="wall" bind:this={wall}>
    <div class="main">
      <LabCam {feed} {flash} />
      <div class="ctas">
        <button type="button" class="cta primary" onclick={watchLive}>
          ▸ WATCH LIVE
        </button>
        {#if auth.current.status === "AUTHENTICATED"}
          <a class="cta" draggable="false" href={`${base}/play`}>PLAY ▸</a>
        {:else if auth.current.status === "GUEST"}
          <a class="cta" draggable="false" href={`${base}/create-account`}>CREATE ACCOUNT</a>
        {/if}
      </div>
    </div>

    <div class="side">
      <DemoMonitor />
      <LabStatus {feed} {flash} />
    </div>
  </div>

  <HowItWorks />
</div>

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

  .home {
    max-width: 72rem;
    margin: 0 auto;
    display: flex;
    flex-direction: column;
    gap: 2rem;
  }

  .hero h1 {
    margin: 0;
    font-size: clamp(1.6rem, 4vw, 2.75rem);
    line-height: 1.15;
    color: var(--text);
  }

  .hero em {
    font-style: normal;
    color: var(--neon);
    text-shadow: 0 0 16px #ff3c3c66;
  }

  .hero p {
    margin: 0.75rem 0 0;
    color: var(--dim);
    letter-spacing: 0.04em;
  }

  .wall {
    display: grid;
    grid-template-columns: 2fr 1fr;
    gap: 1.25rem;
    align-items: start;
    scroll-margin-top: 1rem;
  }

  .main,
  .side {
    display: flex;
    flex-direction: column;
    gap: 1.25rem;
    min-width: 0;
  }

  .ctas {
    display: flex;
    flex-wrap: wrap;
    gap: 1rem;
  }

  /* Same feel as the original buttons in app.css: a light block with a hard
     black shadow, no hover change, and pressing pushes it into the page
     (right and down onto its shadow). Colours come from the shell layout. */
  .cta {
    --fill: var(--btn-fill);
    display: inline-block;
    padding: 10px 1.25rem;
    border: 2px solid var(--btn-edge);
    border-radius: 2px;
    background: var(--fill);
    box-shadow: 4px 4px 0 var(--btn-shadow);
    color: var(--btn-ink);
    font: inherit;
    font-size: 16px;
    letter-spacing: inherit;
    text-decoration: none;
    cursor: pointer;
    user-select: none;
    -webkit-user-select: none;
    -webkit-user-drag: none;
  }

  .cta:focus-visible {
    outline: 2px dashed var(--text);
    outline-offset: 4px;
  }

  .cta:active {
    transform: translate(4px, 4px);
    box-shadow: 0 0 0 var(--btn-shadow);
  }

  .cta.primary {
    --fill: var(--neon);
  }

  @media (max-width: 900px) {
    .wall {
      grid-template-columns: 1fr;
    }
  }

</style>
