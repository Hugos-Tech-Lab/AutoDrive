<script lang="ts">
  import { page } from "$app/state";
  import Monitor from "./Monitor.svelte";
  import MediaSlot from "./MediaSlot.svelte";
  import HomeButton from "./HomeButton.svelte";

  // HOME for signed-out visitors: what AutoDrive is, and how to join.

  // The story told as you scroll. Each video lives in static/home/; if a
  // file is missing, its frame shows a placeholder instead.
  const steps = [
    {
      n: "01",
      title: "Write your script",
      kind: "video",
      src: "/home/01-write-code.webm",
      cursor: "vertical-text",
      alt: "Someone writing a driving script in the AutoDrive editor",
      placeholder:
        "Screen recording: typing a short driving script in the editor, with code completion popping up.",
    },
    {
      n: "02",
      title: "Deploy and watch",
      kind: "video",
      src: "/home/02-deploy-and-watch.webm",
      cursor: "crosshair",
      alt: "The script being deployed and the car driving it in the lab",
      placeholder:
        "Pressing DEPLOY, then the car driving the script in the lab.",
    },
  ] as const;

  const base = $derived(`/${page.params.locale}`);
</script>

<div class="home">
  <header class="hero">
    <h1>THINK YOU CAN CODE? <em>PROVE IT.</em></h1>
    <p>Write scripts to control vehicles remotely in our lab.</p>
  </header>

  <ol class="steps">
    {#each steps as step (step.n)}
      <li class="step">
        <h2>{step.title}</h2>
        <div style:cursor={step.cursor}>
          <Monitor>
            <MediaSlot
              src={step.src}
              kind={step.kind}
              alt={step.alt}
              placeholder={step.placeholder}
            />
          </Monitor>
        </div>
      </li>
    {/each}
  </ol>

  <div class="cta">
    <h2>Get Started</h2>
    <p>Create an account and explore examples in the Web Editor.</p>
    <div class="buttons">
      <HomeButton primary href={`${base}/create-account`}>CREATE ACCOUNT</HomeButton>
      <HomeButton href={`${base}/the-sdk/editor`}>WEB EDITOR</HomeButton>
    </div>
  </div>
</div>

<style>
  .hero {
    max-width: 46rem;
    margin: 0 auto;
    padding: 1rem 0 3rem;
    text-align: center;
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
    /* Fixed-width steps that sit side by side when the screen is wide
       enough, else stack. */
    display: grid;
    grid-template-columns: repeat(auto-fit, min(100%, 36rem));
    justify-content: center;
    gap: 4rem 3rem;
  }

  .step h2 {
    margin: 0 0 1rem;
    text-align: center;
    color: var(--text);
    font-size: clamp(1.4rem, 3vw, 2rem);
  }

  .cta {
    margin: 4rem 0 0;
    padding-bottom: 3rem;
    text-align: center;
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
    justify-content: center;
    gap: 1.25rem;
  }
</style>
