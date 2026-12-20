<script lang="ts">
  import { onMount } from "svelte";

  let {
    src,
    kind,
    alt,
    placeholder,
  }: {
    /** Path under static/, e.g. "/home/write-code.gif". */
    src: string;
    /** "image" for GIFs/stills, "video" for looping MP4s. */
    kind: "image" | "video";
    /** What the media shows, for screen readers. */
    alt: string;
    /** Describes the shot to film while the file is missing. */
    placeholder: string;
  } = $props();

  // Shows a placeholder until the real file exists in static/.
  let missing = $state(false);
  let reducedMotion = $state(false);

  onMount(() => {
    reducedMotion = matchMedia("(prefers-reduced-motion: reduce)").matches;
  });
</script>

<div class="slot">
  {#if missing}
    <div class="placeholder" role="img" aria-label={alt}>
      <span class="tag">{kind === "video" ? "VIDEO" : "GIF"} PLACEHOLDER</span>
      <p class="what">{placeholder}</p>
      <code class="file">static{src}</code>
    </div>
  {:else if kind === "video"}
    <video
      {src}
      autoplay={!reducedMotion}
      controls={reducedMotion}
      muted
      loop
      playsinline
      preload="metadata"
      aria-label={alt}
      onerror={() => (missing = true)}
    ></video>
  {:else}
    <img {src} {alt} loading="lazy" onerror={() => (missing = true)} />
  {/if}
</div>

<style>
  .slot {
    aspect-ratio: 16 / 9;
    background: #000;
  }

  video,
  img {
    display: block;
    width: 100%;
    height: 100%;
    object-fit: cover;
  }

  .placeholder {
    box-sizing: border-box;
    height: 100%;
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    gap: 0.75rem;
    padding: 1.5rem;
    border: 2px dashed var(--line, #1f2636);
    background: var(--panel, #0e1119);
    text-align: center;
  }

  .tag {
    color: var(--neon, #ff3c3c);
    font-size: 0.8rem;
  }

  .what {
    margin: 0;
    max-width: 32rem;
    color: var(--text, #d8e1f0);
    font-size: 0.95rem;
    line-height: 1.5;
    letter-spacing: 0.03em;
  }

  .file {
    color: var(--dim, #5c6780);
    font-size: 0.75rem;
  }
</style>
