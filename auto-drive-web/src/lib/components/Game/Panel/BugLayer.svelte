<script lang="ts">
  import { onMount } from "svelte";

  let {
    max = 1,
    onsquash,
  }: {
    /** Most bugs crawling on this panel at once. */
    max?: number;
    /** Called each time a bug is squashed. */
    onsquash?: () => void;
  } = $props();

  type Bug = {
    id: number;
    x: number;
    y: number;
    heading: number; // radians, 0 = right
    speed: number; // px per second
    restUntil: number; // timestamp; bugs stop for a moment now and then
    resting: boolean;
  };
  type Splat = { id: number; x: number; y: number; rot: number };

  const SIZE = 16;
  const SPLAT_MS = 4000;

  let w = $state(0);
  let h = $state(0);
  let bugs = $state<Bug[]>([]);
  let splats = $state<Splat[]>([]);
  let nextId = 0;
  let reduced = false;
  let spawnTimer: ReturnType<typeof setTimeout> | undefined;

  const rand = (a: number, b: number) => a + Math.random() * (b - a);

  // Bugs are rare: the next one turns up after a good while.
  function scheduleSpawn(min = 45_000, maxDelay = 120_000) {
    clearTimeout(spawnTimer);
    spawnTimer = setTimeout(spawn, rand(min, maxDelay));
  }

  function spawn() {
    if (w > SIZE * 2 && h > SIZE * 2 && bugs.length < max) {
      // Crawl in from a random edge, heading roughly inwards.
      const edge = Math.floor(Math.random() * 4);
      const x = edge === 0 ? 0 : edge === 1 ? w : rand(SIZE, w - SIZE);
      const y = edge === 2 ? 0 : edge === 3 ? h : rand(SIZE, h - SIZE);
      const heading = Math.atan2(h / 2 - y, w / 2 - x) + rand(-0.6, 0.6);
      bugs.push({
        id: nextId++,
        x,
        y,
        heading,
        speed: reduced ? 0 : rand(18, 34),
        restUntil: 0,
        resting: false,
      });
    }
    if (bugs.length < max) scheduleSpawn();
  }

  function squash(bug: Bug, e: PointerEvent) {
    e.preventDefault();
    e.stopPropagation();
    bugs = bugs.filter((b) => b.id !== bug.id);
    const splat = { id: bug.id, x: bug.x, y: bug.y, rot: rand(0, 360) };
    splats.push(splat);
    setTimeout(() => (splats = splats.filter((s) => s.id !== splat.id)), SPLAT_MS);
    onsquash?.();
    scheduleSpawn();
  }

  function step(bug: Bug, dt: number, now: number) {
    if (bug.speed === 0) return;
    if (now < bug.restUntil) return;
    if (bug.resting) bug.resting = false;
    if (Math.random() < dt * 0.15) {
      bug.restUntil = now + rand(400, 1800);
      bug.resting = true;
      return;
    }

    // Wander, and steer back towards the middle near the edges.
    bug.heading += rand(-2.5, 2.5) * dt;
    const margin = SIZE * 1.5;
    if (bug.x < margin || bug.x > w - margin || bug.y < margin || bug.y > h - margin) {
      const home = Math.atan2(h / 2 - bug.y, w / 2 - bug.x);
      const diff = Math.atan2(Math.sin(home - bug.heading), Math.cos(home - bug.heading));
      bug.heading += diff * Math.min(1, dt * 3);
    }

    bug.x = Math.min(w, Math.max(0, bug.x + Math.cos(bug.heading) * bug.speed * dt));
    bug.y = Math.min(h, Math.max(0, bug.y + Math.sin(bug.heading) * bug.speed * dt));
  }

  onMount(() => {
    reduced = matchMedia("(prefers-reduced-motion: reduce)").matches;
    scheduleSpawn(15_000, 45_000);

    let last = performance.now();
    let frame = requestAnimationFrame(function loop(now) {
      const dt = Math.min(0.1, (now - last) / 1000);
      last = now;
      for (const bug of bugs) step(bug, dt, Date.now());
      frame = requestAnimationFrame(loop);
    });

    return () => {
      cancelAnimationFrame(frame);
      clearTimeout(spawnTimer);
    };
  });
</script>

<div class="layer" bind:clientWidth={w} bind:clientHeight={h} aria-hidden="true">
  {#each splats as splat (splat.id)}
    <svg
      class="splat"
      viewBox="0 0 20 20"
      width="20"
      height="20"
      style:transform={`translate(${splat.x - 10}px, ${splat.y - 10}px) rotate(${splat.rot}deg)`}
    >
      <path
        d="M10 3 L12 7 L17 5 L14 9 L18 12 L13 12 L13 17 L10 13 L6 17 L7 12 L2 11 L6 8 L3 4 L8 6 Z"
        fill="#5a7a2a"
      />
    </svg>
  {/each}

  {#each bugs as bug (bug.id)}
    <button
      type="button"
      class="bug"
      class:walking={bug.speed > 0 && !bug.resting}
      tabindex="-1"
      style:transform={`translate(${bug.x - SIZE / 2}px, ${bug.y - SIZE / 2}px) rotate(${bug.heading + Math.PI / 2}rad)`}
      onpointerdown={(e) => squash(bug, e)}
    >
      <!-- A small beetle, drawn facing up. -->
      <svg viewBox="0 0 16 16" width={SIZE} height={SIZE}>
        <g class="legs" stroke="#15171b" stroke-width="1" stroke-linecap="round">
          <line x1="5" y1="6" x2="1.5" y2="4" />
          <line x1="5" y1="9" x2="1" y2="9" />
          <line x1="5" y1="12" x2="1.5" y2="14" />
          <line x1="11" y1="6" x2="14.5" y2="4" />
          <line x1="11" y1="9" x2="15" y2="9" />
          <line x1="11" y1="12" x2="14.5" y2="14" />
        </g>
        <circle cx="8" cy="3.5" r="2" fill="#15171b" />
        <ellipse cx="8" cy="9.5" rx="3.6" ry="4.6" fill="#22262c" />
        <line x1="8" y1="5.5" x2="8" y2="14" stroke="#15171b" stroke-width="0.6" />
      </svg>
    </button>
  {/each}
</div>

<style>
  .layer {
    position: absolute;
    inset: 0;
    z-index: 2;
    overflow: hidden;
    pointer-events: none;
  }

  /* Reset the global app.css button look. */
  .bug {
    all: unset;
    position: absolute;
    top: 0;
    left: 0;
    width: 16px;
    height: 16px;
    cursor: crosshair;
    pointer-events: auto;
    /* A bigger, invisible hit area so they can actually be caught. */
    padding: 4px;
    margin: -4px;
  }

  .bug svg {
    display: block;
  }

  .walking .legs {
    transform-origin: 8px 9px;
    animation: scuttle 0.12s steps(2) infinite alternate;
  }

  @keyframes scuttle {
    to {
      transform: scaleY(0.85);
    }
  }

  .splat {
    position: absolute;
    top: 0;
    left: 0;
    animation: fade 4s ease-in forwards;
  }

  @keyframes fade {
    to {
      opacity: 0;
    }
  }

  @media (prefers-reduced-motion: reduce) {
    .walking .legs,
    .splat {
      animation: none;
    }
  }
</style>
