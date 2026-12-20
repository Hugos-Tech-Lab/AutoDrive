<script lang="ts">
  import Monitor from "$lib/components/Game/Home/Monitor.svelte";

  let {
    label = "CAM 1",
    videoId = "liY2gGPdK6k",
  }: {
    /** Shown in the monitor's title bar. */
    label?: string;
    /** YouTube video id of the live stream. */
    videoId?: string;
  } = $props();

  // Strip as much of YouTube's chrome as the embed allows: no controls,
  // keyboard, fullscreen, annotations or related videos; muted so autoplay
  // is permitted. The privacy-enhanced domain sets no tracking cookies.
  const params = new URLSearchParams({
    autoplay: "1",
    mute: "1",
    controls: "0",
    disablekb: "1",
    fs: "0",
    iv_load_policy: "3",
    rel: "0",
    playsinline: "1",
    modestbranding: "1",
  });
  const src = $derived(
    `https://www.youtube-nocookie.com/embed/${videoId}?${params}`,
  );
</script>

<Monitor {label} live>
  <div class="slot">
    <iframe
      {src}
      title={label}
      allow="autoplay; encrypted-media; picture-in-picture"
      referrerpolicy="strict-origin-when-cross-origin"
      loading="lazy"
      tabindex="-1"
    ></iframe>
  </div>
</Monitor>

<style>
  .slot {
    position: relative;
    aspect-ratio: 16 / 9;
    background: #050608;
    overflow: hidden;
  }

  iframe {
    position: absolute;
    inset: 0;
    width: 100%;
    height: 100%;
    border: 0;
    transform: scale(1);
    pointer-events: none;
  }
</style>
