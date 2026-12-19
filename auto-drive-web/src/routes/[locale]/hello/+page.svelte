<script lang="ts">
  import { page } from "$app/state";
  import { getAuth } from "$lib/auth.svelte";
  import Monitor from "$lib/components/Game/Home/Monitor.svelte";
  import MediaSlot from "$lib/components/Game/Home/MediaSlot.svelte";
  import labPhoto from "../../../assets/hugo-in-the-lab.jpg";

  // The story told as you scroll. Each video lives in static/home/; if a
  // file is missing, its frame shows a placeholder instead.
  const steps = [
    {
      n: "01",
      title: "Write your script",
      kind: "video",
      src: "/home/01-write-code.webm",
      alt: "Someone writing a driving script in the AutoDrive editor",
      placeholder:
        "Screen recording: typing a short driving script in the editor, with code completion popping up.",
    },
    {
      n: "02",
      title: "Deploy and watch",
      kind: "video",
      src: "/home/02-deploy-and-watch.webm",
      alt: "The script being deployed and the car driving it in the lab",
      placeholder:
        "Pressing DEPLOY, then the car driving the script in the lab.",
    },
  ] as const;

  const auth = getAuth();
  const base = $derived(`/${page.params.locale}/hello`);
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
    <p>Write scripts to control vehicles remotely in our lab.</p>
  </header>

  <ol class="steps">
    {#each steps as step (step.n)}
      <li class="step">
        <h2>{step.title}</h2>
        <Monitor>
          <MediaSlot
            src={step.src}
            kind={step.kind}
            alt={step.alt}
            placeholder={step.placeholder}
          />
        </Monitor>
      </li>
    {/each}
  </ol>

  <div class="cta">
    <h2>How to get started?</h2>
    <p>Create an account and explore examples in the Web Editor.</p>
    <div class="buttons">
      {#if auth.current.status !== "AUTHENTICATED"}
        <a class="button primary" draggable="false" href={`${base}/create-account`}>
          CREATE ACCOUNT
        </a>
      {/if}
      <a class="button" draggable="false" href={`${base}/editor`}>WEB EDITOR ▸</a>
    </div>
  </div>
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

  /* The page fades in once when it opens. */
  .home {
    max-width: 46rem;
    margin: 0 auto;
    animation: fade-in 0.6s ease-out;
  }

  @keyframes fade-in {
    from {
      opacity: 0;
    }
  }

  /* Fills the first screen, so the steps start below the fold. */
  .hero {
    min-height: 50vh;
    display: flex;
    flex-direction: column;
    justify-content: center;
  }

  .hero h1 {
    margin: 0;
    font-size: clamp(1.8rem, 5vw, 3.25rem);
    line-height: 1.15;
    color: var(--text);
  }

  .hero em {
    font-style: normal;
    color: var(--neon);
  }

  .hero p {
    margin: 1rem 0 0;
    color: var(--dim);
    font-size: 1.1rem;
    letter-spacing: 0.04em;
  }

  .steps {
    list-style: none;
    margin: 0;
    padding: 0;
    display: flex;
    flex-direction: column;
    gap: 4rem;
  }

  .step h2 {
    margin: 0 0 1rem;
    color: var(--text);
    font-size: clamp(1.4rem, 3vw, 2rem);
  }

  /* Closing call to action. */
  .cta {
    margin: 4rem 0 0;
    padding-bottom: 3rem;
  }

  .cta h2 {
    margin: 0;
    color: var(--text);
    font-size: clamp(1.4rem, 3vw, 2rem);
  }

  .cta p {
    margin: 0.75rem 0 2rem;
    color: var(--dim);
    font-size: 1.1rem;
    letter-spacing: 0.04em;
  }

  .buttons {
    display: flex;
    flex-wrap: wrap;
    gap: 1.25rem;
  }

  /* Same raised block as the menu buttons: no hover change, pressing
     pushes it right and down onto its shadow. Colours from the layout. */
  .button {
    --fill: var(--btn-fill);
    display: inline-block;
    padding: 10px 1.25rem;
    border: 2px solid var(--btn-edge);
    border-radius: 2px;
    background: var(--fill);
    box-shadow: 4px 4px 0 var(--btn-shadow);
    color: var(--btn-ink);
    font-size: 16px;
    text-decoration: none;
    user-select: none;
    -webkit-user-select: none;
    -webkit-user-drag: none;
  }

  .button.primary {
    --fill: var(--neon);
  }

  .button:focus-visible {
    outline: 2px dashed var(--text);
    outline-offset: 4px;
  }

  .button:active {
    transform: translate(4px, 4px);
    box-shadow: 0 0 0 var(--btn-shadow);
  }

  @media (prefers-reduced-motion: reduce) {
    .home {
      animation: none;
    }
  }
</style>
