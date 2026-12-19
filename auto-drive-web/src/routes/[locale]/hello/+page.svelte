<script lang="ts">
  import Monitor from "$lib/components/Game/Home/Monitor.svelte";
  import MediaSlot from "$lib/components/Game/Home/MediaSlot.svelte";
  import labPhoto from "../../../assets/hugo-in-the-lab.jpg";

  // The story told as you scroll. Drop the real files into static/home/
  // with these names and they replace the placeholders automatically.
  const steps = [
    {
      n: "01",
      title: "Write your script",
      screen: "EDITOR",
      kind: "image",
      src: "/home/01-write-code.gif",
      alt: "Someone writing a driving script in the AutoDrive editor",
      placeholder:
        "Screen recording: typing a short driving script in the editor, with code completion popping up.",
    },
    {
      n: "02",
      title: "Press deploy",
      screen: "DEPLOY",
      kind: "image",
      src: "/home/02-press-deploy.gif",
      alt: "The deploy button being pressed",
      placeholder:
        "Close-up: the cursor pressing DEPLOY, then the run appearing in the queue.",
    },
    {
      n: "03",
      title: "Watch it drive",
      screen: "CAM 01",
      kind: "video",
      src: "/home/03-car-driving.mp4",
      alt: "The car driving itself around the lab track",
      placeholder:
        "Overhead camera: the car driving around the lab track, ideally with the lap timer running.",
    },
  ] as const;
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
        <Monitor label={step.screen} live={step.kind === "video"}>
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
    max-width: 60rem;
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
    min-height: 70vh;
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
    padding: 0 0 6rem;
    display: flex;
    flex-direction: column;
    gap: 8rem;
  }

  .step h2 {
    margin: 0 0 1.25rem;
    color: var(--text);
    font-size: clamp(1.4rem, 3vw, 2rem);
  }

  @media (prefers-reduced-motion: reduce) {
    .home {
      animation: none;
    }
  }
</style>
