<script lang="ts">
  import { onMount } from "svelte";
  import { page } from "$app/state";
  import { afterNavigate } from "$app/navigation";
  import { createAuthState, hasRole, provideAuth } from "$lib/auth.svelte";
  import {
    createVehicleList,
    provideVehicleList,
  } from "$lib/live/vehicles.svelte";
  import {
    createVehicleHealthFeed,
    provideVehicleHealth,
  } from "$lib/live/vehicleHealth.svelte";
  import { createLabFeed, provideLabFeed } from "$lib/live/labFeed.svelte";
  import {
    createAutoDeploy,
    provideAutoDeploy,
  } from "$lib/live/autoDeploy.svelte";
  import StatusLeds, {
    type StatusLed,
  } from "$lib/components/Game/Panel/StatusLeds.svelte";
  import Bug from "$lib/components/Game/Panel/Bug.svelte";
  import SeriesDropdown from "$lib/components/Game/Panel/SeriesDropdown.svelte";
  import { createSeriesState, provideSeries } from "$lib/series.svelte";

  let { children } = $props();

  const auth = createAuthState();
  provideAuth(auth);
  onMount(() => auth.destroy);

  const items = [
    { slug: "", label: "HOME" },
    { slug: "lab-floor", label: "LAB FLOOR" },
    { slug: "vehicles", label: "VEHICLES" },
    { slug: "leaderboards", label: "LEADERBOARDS" },
    { slug: "the-sdk", label: "THE SDK" },
  ];

  // These tabs expand into their pages while you're in them.
  const subPages: Record<string, { slug: string; label: string }[]> = {
    leaderboards: [
      { slug: "leaderboards/line-follower", label: "LINE FOLLOWER" },
      { slug: "leaderboards/checkpoint", label: "CHECKPOINT" },
    ],
    "the-sdk": [
      { slug: "the-sdk/editor", label: "WEB EDITOR (CYTH)" },
      { slug: "the-sdk/rust", label: "RUST" },
      { slug: "the-sdk/c-cpp", label: "C / C++" },
      { slug: "the-sdk/other-languages", label: "OTHER LANGUAGES" },
    ],
  };

  const base = $derived(`/${page.params.locale}`);
  const hrefFor = (slug: string) => (slug ? `${base}/${slug}` : base);

  const path = $derived(page.url.pathname.replace(/\/$/, ""));

  // Account pages live under HOME in the menu.
  // Pages nested under an account button (by its slug) that only show in the
  // menu while you're on them.
  const hiddenPages = [
    {
      parent: "sign-in",
      slug: "sign-in/forgot-password",
      label: "FORGOT PASSWORD",
    },
    {
      parent: "sign-in",
      slug: "sign-in/reset-password",
      label: "NEW PASSWORD",
    },
    {
      parent: "account",
      slug: "account/change-password",
      label: "CHANGE PASSWORD",
    },
  ];
  const accountSlugs = [
    "create-account",
    "sign-in",
    "account",
    ...hiddenPages.map((p) => p.slug),
  ];

  // A top-level item is current on its own page and on any page below it
  // (VEHICLES stays highlighted on /vehicles/<plate>, HOME on the account
  // pages).
  const isCurrent = (slug: string) => {
    const href = hrefFor(slug);
    if (!slug) {
      return path === href || accountSlugs.some((s) => path === hrefFor(s));
    }
    return path === href || path.startsWith(`${href}/`);
  };

  // HOME expands into the account buttons while you're in it: sign up or
  // sign in for guests, your account once signed in.
  const homeOpen = $derived(isCurrent(""));
  // The pages under SIGN IN keep the guest buttons, even on NEW PASSWORD,
  // where the emailed link has already signed the player in.
  const accountLinks = $derived(
    auth.current.status === "AUTHENTICATED" && !isCurrent("sign-in")
      ? [{ slug: "account", label: "ACCOUNT" }]
      : auth.current.status !== "LOADING"
        ? [
            { slug: "create-account", label: "CREATE ACCOUNT" },
            { slug: "sign-in", label: "SIGN IN" },
          ]
        : [],
  );

  const vehicleHref = (plate: string) =>
    `${hrefFor("vehicles")}/${encodeURIComponent(plate)}`;

  // VEHICLES expands into one button per connected car while you're in it.
  const vehiclesOpen = $derived(isCurrent("vehicles"));

  // The series picked in the top bar, shared with every page.
  const series = createSeriesState();
  provideSeries(series);

  // One list of vehicles from the cloud, shared with the pages and the number
  // plate lights, holding only the chosen series' cars. Always watched, since
  // the lights are on every page.
  const vehicles = createVehicleList(series);
  provideVehicleList(vehicles);
  onMount(() => vehicles.watch());

  // Each vehicle's connection and health, for its light and the pages.
  const health = createVehicleHealthFeed();
  provideVehicleHealth(health);
  onMount(() => health.start());

  // The button being pressed (by href) stays pressed in, keeping its normal
  // colour, from pointer-down until the new page has loaded; the current
  // page stays down and highlighted until then too. Without this, :active
  // ends on release and the button pops up for a moment before .active.
  let pressed = $state<string | null>(null);
  afterNavigate(() => (pressed = null));

  // One live connection to the lab, shared with the pages (home uses it too).
  const feed = createLabFeed();
  provideLabFeed(feed);
  onMount(() => feed.start());

  // Lab workers' auto deploy (switched on in the vehicle panel on LAB FLOOR). It lives
  // here so it carries on while they look at other pages.
  const autoDeploy = createAutoDeploy(feed);
  provideAutoDeploy(autoDeploy);
  onMount(() => autoDeploy.stop);
  const isLabWorker = $derived(hasRole(auth.current, "lab_worker"));
  $effect(() => {
    if (!isLabWorker) autoDeploy.stop();
  });

  // One light per vehicle, labelled with its number plate.
  function plateLed(plate: string): StatusLed {
    switch (health.of(plate).state) {
      case "connected":
        return { label: plate, state: "ok", detail: "connected" };
      case "disconnected":
        return { label: plate, state: "down", detail: "disconnected" };
      case "pending":
        return { label: plate, state: "pending", detail: "waiting for data" };
      default:
        return {
          label: plate,
          state: "unknown",
          detail: "unknown, health feed lost",
        };
    }
  }

  // Status lights on the top panel.
  const statusLeds = $derived.by((): StatusLed[] => {
    const cloud: StatusLed =
      feed.connection === "live"
        ? { label: "CLOUD", state: "ok", detail: "connected" }
        : feed.connection === "offline"
          ? { label: "CLOUD", state: "down", detail: "unreachable" }
          : { label: "CLOUD", state: "pending", detail: "connecting" };

    // Script updates only reach the cloud from the edge computer in the lab.
    const edge: StatusLed =
      feed.connection === "offline"
        ? {
            label: "EDGE",
            state: "unknown",
            detail: "unknown, cloud unreachable",
          }
        : feed.edgeReporting
          ? { label: "EDGE", state: "ok", detail: "reporting" }
          : { label: "EDGE", state: "pending", detail: "waiting for data" };

    // No camera status is published yet; these stay unlit until it is.
    const cam = (label: string): StatusLed => ({
      label,
      state: "unknown",
      detail: "no status available yet",
    });

    const leds = [
      cloud,
      edge,
      ...vehicles.plates.map(plateLed),
      cam("CAM 1"),
      cam("CAM 2"),
    ];
    // Only lit while it matters: cars are being driven from this tab.
    if (autoDeploy.plate) {
      leds.push({
        label: "AUTO",
        state: "ok",
        detail: `deploying to ${autoDeploy.plate}`,
      });
    } else if (autoDeploy.error) {
      leds.push({
        label: "AUTO",
        state: "down",
        detail: "stopped, see the vehicle",
      });
    }
    return leds;
  });

  const player = $derived(
    auth.current.status === "AUTHENTICATED"
      ? (auth.current.username || "PLAYER").toUpperCase()
      : auth.current.status === "GUEST"
        ? "GUEST"
        : null,
  );
</script>

<div class="shell">
  <header class="topbar">
    <div class="brand">
      <a class="title" href={hrefFor("")}>
        <span class="paint">AutoDrive</span>
      </a>
      <!-- Spray paint for the title's letters, used by .paint below. The
           letters are roughened at the edges and painted unevenly, over a
           speckled mist of overspray around them. -->
      <svg class="defs" aria-hidden="true">
        <filter
          id="spray"
          x="-15%"
          y="-40%"
          width="130%"
          height="180%"
          color-interpolation-filters="sRGB"
        >
          <feTurbulence
            type="fractalNoise"
            baseFrequency="0.9"
            numOctaves="2"
            seed="7"
            result="noise"
          />
          <feDisplacementMap
            in="SourceGraphic"
            in2="noise"
            scale="1.2"
            xChannelSelector="R"
            yChannelSelector="G"
            result="rough"
          />
          <feColorMatrix
            in="noise"
            values="0 0 0 0 0  0 0 0 0 0  0 0 0 0 0  1.1 0 0 0 0.5"
            result="coverage"
          />
          <feComposite in="rough" in2="coverage" operator="in" result="paint" />
          <feGaussianBlur in="SourceGraphic" stdDeviation="2.6" result="blur" />
          <feComponentTransfer in="blur" result="mist">
            <feFuncA type="linear" slope="2.2" />
          </feComponentTransfer>
          <feTurbulence
            type="fractalNoise"
            baseFrequency="1.6"
            numOctaves="1"
            seed="12"
            result="fine"
          />
          <feColorMatrix
            in="fine"
            values="0 0 0 0 0  0 0 0 0 0  0 0 0 0 0  14 0 0 0 -8"
            result="dots"
          />
          <feComposite in="mist" in2="dots" operator="in" result="overspray" />
          <!-- Inset, so the letters sit in the plate: shade inside their top
               left edges, a faint light inside the bottom right. Each edge
               is the letter minus itself shifted, softened, then kept
               within the paint. -->
          <feOffset in="rough" dx="1" dy="1" result="down" />
          <feComposite in="rough" in2="down" operator="out" result="topEdge" />
          <feGaussianBlur in="topEdge" stdDeviation="0.5" />
          <feColorMatrix
            values="0 0 0 0 0.12  0 0 0 0 0.02  0 0 0 0 0.02  0 0 0 0.75 0"
          />
          <feComposite in2="paint" operator="in" result="shade" />
          <feOffset in="rough" dx="-1" dy="-1" result="up" />
          <feComposite in="rough" in2="up" operator="out" result="bottomEdge" />
          <feGaussianBlur in="bottomEdge" stdDeviation="0.5" />
          <feColorMatrix
            values="0 0 0 0 1  0 0 0 0 0.85  0 0 0 0 0.82  0 0 0 0.35 0"
          />
          <feComposite in2="paint" operator="in" result="light" />
          <!-- A small dark outline: the letters grown a little, in near
               black, behind the paint. -->
          <feMorphology in="rough" operator="dilate" radius="0.5" />
          <feColorMatrix
            values="0 0 0 0 0.08  0 0 0 0 0.03  0 0 0 0 0.03  0 0 0 0.5 0"
            result="outline"
          />
          <feMerge>
            <feMergeNode in="overspray" />
            <feMergeNode in="outline" />
            <feMergeNode in="paint" />
            <feMergeNode in="shade" />
            <feMergeNode in="light" />
          </feMerge>
        </filter>
      </svg>
      <SeriesDropdown {series} />
    </div>
    <div class="top-leds">
      <StatusLeds leds={statusLeds} />
    </div>
    <span class="player">
      {#if auth.current.status === "LOADING"}
        <span class="blink">...</span>
      {:else if auth.current.status === "AUTHENTICATED"}
        {#if auth.current.role === "lab_worker"}
          <span class="badge" title="Lab worker">LAB</span>
        {/if}
        <a href={hrefFor("account")}>{player}</a>
      {:else}
        <a href={hrefFor("sign-in")}>GUEST</a>
      {/if}
    </span>
  </header>

  {#snippet menuButton(
    href: string,
    label: string,
    current: boolean,
    variant: "" | "sub" = "",
  )}
    <a
      {href}
      class:active={current}
      class:pressed={pressed === href}
      class:sub={variant === "sub"}
      draggable="false"
      aria-current={current && path === href ? "page" : undefined}
      onpointerdown={(e) => {
        if (e.button === 0) pressed = href;
      }}
      onpointerleave={(e) => {
        // Dragged off while still held: the click is cancelled.
        if (e.buttons !== 0) pressed = null;
      }}
      onpointercancel={() => (pressed = null)}
    >
      {label}
    </a>
  {/snippet}

  <nav class="menu">
    <ul>
      {#each items as item (item.slug)}
        <li>
          {@render menuButton(
            hrefFor(item.slug),
            item.label,
            isCurrent(item.slug),
          )}

          {#if subPages[item.slug] && isCurrent(item.slug)}
            <ul class="submenu" aria-label={item.label}>
              {#each subPages[item.slug] as sub (sub.slug)}
                <li>
                  {@render menuButton(
                    hrefFor(sub.slug),
                    sub.label,
                    isCurrent(sub.slug),
                    "sub",
                  )}
                </li>
              {/each}
            </ul>
          {/if}

          {#if item.slug === "" && homeOpen && accountLinks.length}
            <ul class="submenu" aria-label="Account">
              {#each accountLinks as link (link.slug)}
                <li>
                  <!-- SIGN IN and ACCOUNT stay highlighted on the pages
                       below them. -->
                  {@render menuButton(
                    hrefFor(link.slug),
                    link.label,
                    isCurrent(link.slug),
                    "sub",
                  )}

                  <!-- Pages like FORGOT PASSWORD only appear while you're
                       on them. -->
                  {#each hiddenPages.filter((p) => p.parent === link.slug && path === hrefFor(p.slug)) as sub (sub.slug)}
                    <ul class="submenu" aria-label={link.label}>
                      <li>
                        {@render menuButton(
                          hrefFor(sub.slug),
                          sub.label,
                          true,
                          "sub",
                        )}
                      </li>
                    </ul>
                  {/each}
                </li>
              {/each}
            </ul>
          {/if}

          {#if item.slug === "vehicles" && vehiclesOpen}
            <ul class="submenu" aria-label="Vehicles">
              {#each vehicles.plates as plate (plate)}
                <li>
                  {@render menuButton(
                    vehicleHref(plate),
                    plate,
                    path === vehicleHref(plate),
                    "sub",
                  )}
                </li>
              {:else}
                <!-- A lost list shows nothing here: the CARS light and the
                     page itself already say so. -->
                {#if vehicles.status !== "error"}
                  <li class="note">
                    {vehicles.status === "ready"
                      ? "NO CARS ONLINE"
                      : "SCANNING…"}
                  </li>
                {/if}
              {/each}
            </ul>
          {/if}
        </li>
      {/each}
    </ul>

    <div class="menu-footer">
      <div class="counter" title="Runs started in the lab">
        <span class="engraved">SCRIPTS RAN</span>
        <span class="digits">
          {feed.scriptsRan === null
            ? "---"
            : String(feed.scriptsRan).padStart(3, "0")}
        </span>
      </div>
    </div>

    <div class="bug-spot"><Bug angle={-35} /></div>
    <span class="gap" aria-hidden="true"></span>
  </nav>

  <main class="stage">
    {@render children()}
  </main>
</div>

<style>
  .shell {
    --bg: #07080d;
    --panel: #0e1119;
    --line: #1f2636;
    --text: #d8e1f0;
    --dim: #5c6780;
    --neon: #ff3c3c;

    /* Buttons: light block, dark text, hard black shadow (app.css style). */
    --btn-fill: #e6edf7;
    --btn-ink: #08060d;
    --btn-edge: #000;
    --btn-shadow: #000;

    position: fixed;
    inset: 0;
    display: grid;
    grid-template-columns: 15rem 1fr;
    grid-template-rows: auto 1fr;
    grid-template-areas:
      "top top"
      "menu stage";
    background: repeating-linear-gradient(
        0deg,
        transparent 0 3px,
        #ffffff05 3px 4px
      ),
      var(--bg);
    color: var(--text);
    letter-spacing: 0.08em;
  }

  .topbar {
    grid-area: top;
    position: relative;
    /* Title | lights | player: the outer columns share the spare room
       equally, so the lights sit in the middle of the bar. */
    display: grid;
    grid-template-columns: 1fr auto 1fr;
    align-items: center;
    gap: 1.5rem;
    padding: 1.25rem 2rem;
    border-bottom: 2px solid #000;
    font-size: 1.5rem;
  }

  .brand {
    display: flex;
    align-items: center;
    gap: 1.5rem;
  }

  /* The title is a small steel plate riveted to the bar, a little crooked,
     with the name spray painted on it in red. */
  .title {
    display: inline-block;
    padding: 0.15em 0.75em 0.2em;
    transform: rotate(-3deg);
    border: 1px solid #111;
    /* A rivet at each end, then the same brushed, worn metal as the panels
       but a lighter steel. */
    background: radial-gradient(
        circle at 0.35em 50%,
        #c9ced5 0 1.5px,
        #5d636c 2.5px,
        #15171b 3.2px 3.8px,
        #0000 4.2px
      ),
      radial-gradient(
        circle at calc(100% - 0.35em) 50%,
        #c9ced5 0 1.5px,
        #5d636c 2.5px,
        #15171b 3.2px 3.8px,
        #0000 4.2px
      ),
      var(--metal-texture), #737984;
    /* Bevelled edges, a hard shadow on the bar and a soft one under it. */
    box-shadow:
      inset 1px 1px 0 #ffffff4d,
      inset -1px -1px 0 #0000008c,
      2px 3px 0 #000000a6,
      3px 6px 8px #0000008c;
    text-decoration: none;
  }

  .title:focus-visible {
    outline: 2px dashed var(--text);
    outline-offset: 4px;
  }

  /* Matte red spray paint: see the #spray filter next to the title. */
  .paint {
    color: #dc1212;
    filter: url(#spray);
  }

  /* Holds the filter only: takes no room. */
  .defs {
    position: absolute;
    width: 0;
    height: 0;
  }

  .player {
    grid-column: 3;
    justify-self: end;
    display: flex;
    align-items: center;
    gap: 0.75rem;
    color: var(--text);
  }

  .player a {
    color: inherit;
    text-decoration: none;
  }

  .player a:hover,
  .player a:focus-visible {
    color: var(--neon);
    outline: none;
  }

  .badge {
    padding: 0.1rem 0.4rem;
    border: 1px solid var(--neon);
    color: var(--neon);
    font-size: 0.75rem;
  }

  .blink {
    animation: blink 1s steps(2, start) infinite;
  }

  .menu {
    grid-area: menu;
    position: relative;
    display: flex;
    flex-direction: column;
    gap: 2rem;
    padding: 2rem 1.5rem;
    border-right: 2px solid #000;
  }

  /* A small dark gap in the seam between the top bar and the side panel. */
  .gap {
    position: absolute;
    top: -1px;
    left: 2.5rem;
    z-index: 2;
    width: 16px;
    height: 4px;
    border-radius: 0 0 8px 8px;
    background: #0b0c0f;
  }

  /* Where the bug sits on the side panel. */
  .bug-spot {
    position: absolute;
    right: 2.25rem;
    bottom: 5.5rem;
    z-index: 2;
  }

  /* Bottom of the side panel: the scripts-ran counter. */
  .menu-footer {
    margin-top: auto;
    display: flex;
    flex-direction: column;
    gap: 0.9rem;
  }

  .counter {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 0.75rem;
  }

  .engraved {
    color: #0b0c0f;
    font-size: 0.7rem;
    letter-spacing: 0.12em;
    text-shadow: 0 1px 0 #ffffff38;
    user-select: none;
  }

  /* A small inset display window with red digits. */
  .digits {
    padding: 2px 6px;
    border: 1px solid #1c1f24;
    background: #0b0c0f;
    color: var(--neon);
    font-size: 0.9rem;
    font-variant-numeric: tabular-nums;
    letter-spacing: 0.15em;
  }

  /* Grey metal control panels (top bar and side menu): brushed grey, bevelled
     edges, and a screw in each corner. */
  .topbar,
  .menu {
    background: var(--metal);
    box-shadow:
      inset 1px 1px 0 #ffffff26,
      inset -1px -1px 0 #00000066;
  }

  .topbar::before,
  .topbar::after,
  .menu::before,
  .menu::after {
    content: "";
    position: absolute;
    left: 0.6rem;
    right: 0.6rem;
    height: 8px;
    pointer-events: none;
    background:
      radial-gradient(
          circle at 4px 4px,
          #9aa1ab 0 2px,
          #1c1f24 2.5px 3.5px,
          transparent 4px
        )
        left / 8px 8px no-repeat,
      radial-gradient(
          circle at 4px 4px,
          #9aa1ab 0 2px,
          #1c1f24 2.5px 3.5px,
          transparent 4px
        )
        right / 8px 8px no-repeat;
  }

  .topbar::before,
  .menu::before {
    top: 0.6rem;
  }

  .topbar::after,
  .menu::after {
    bottom: 0.6rem;
  }

  .menu ul {
    list-style: none;
    margin: 0;
    padding: 0;
    display: flex;
    flex-direction: column;
  }

  /* A stack of raised blocks that touch (shared 2px borders). Like the
     original app.css buttons: no hover change, pressing pushes the block
     right and down onto its shadow, and the current page stays pressed in.
     All items are positioned with z-index auto, so they paint in order:
     each sits in front of the one above, and a pressed item slides under
     the next one instead of covering it. */
  .menu li + li {
    margin-top: -2px;
  }

  .menu a {
    --fill: var(--btn-fill);
    display: flex;
    align-items: center;
    padding: 10px 0.75rem;
    position: relative;
    border: 2px solid var(--btn-edge);
    border-radius: 2px;
    background: var(--paint-wear), var(--fill);
    box-shadow: 4px 4px 0 var(--btn-shadow);
    color: var(--btn-ink);
    text-decoration: none;
    font-size: 1.1rem;
    user-select: none;
    -webkit-user-select: none;
    -webkit-user-drag: none;
    -webkit-touch-callout: none;
  }

  /* Stacked buttons would all show the same worn patch: shift the paint
     texture (the last layer of --paint-wear) on every other and every third
     one, so neighbours wear differently. */
  .menu li:nth-child(2n) > a {
    background-position:
      0 0,
      0 0,
      -131px -57px;
  }

  .menu li:nth-child(3n) > a {
    background-position:
      0 0,
      0 0,
      -213px -118px;
  }

  .menu a:focus-visible {
    outline: 2px dashed var(--text);
    outline-offset: 4px;
  }

  /* Pushed in: the current page (.active) and the item being pressed
     (.pressed, set by the script on pointer-down). Not :active, so dragging
     off a held button pops it back up. Only .active changes colour. */
  .menu a.pressed,
  .menu a.active {
    transform: translate(4px, 4px);
    box-shadow: 0 0 0 var(--btn-shadow);
  }

  .menu a.active {
    --fill: var(--neon);
  }

  /* Vehicle buttons under VEHICLES: indented, smaller, same press feel.
     They come after VEHICLES in the page, so they sit in front of it. */
  .menu ul.submenu {
    margin: -2px 0 0 1.25rem;
  }

  .menu a.sub {
    padding: 6px 0.75rem;
    font-size: 0.9rem;
  }

  /* Engraved into the panel, like its other labels. */
  .note {
    margin-top: 4px;
    padding: 6px 0.75rem;
    color: #0b0c0f;
    font-size: 0.8rem;
    letter-spacing: 0.12em;
    text-shadow: 0 1px 0 #ffffff38;
    user-select: none;
  }

  .stage {
    grid-area: stage;
    overflow: auto;
    padding: 2rem;
  }

  @keyframes blink {
    to {
      visibility: hidden;
    }
  }

  @media (max-width: 640px) {
    .shell {
      grid-template-columns: 1fr;
      grid-template-rows: auto auto 1fr;
      grid-template-areas:
        "top"
        "menu"
        "stage";
    }

    .top-leds,
    .menu-footer,
    .bug-spot {
      display: none;
    }

    .menu {
      flex-direction: row;
      padding: 1rem 1.25rem 1.25rem;
      border-right: none;
      border-bottom: 2px solid #000;
      overflow-x: auto;
    }

    .menu ul {
      flex-direction: row;
    }

    .menu li + li {
      margin-top: 0;
      margin-left: -2px;
    }

    .menu a {
      white-space: nowrap;
    }

    /* Vehicle buttons continue the row to the right of VEHICLES. */
    .menu li {
      display: flex;
      align-items: flex-start;
    }

    .menu ul.submenu {
      margin: 0 0 0 0.75rem;
    }
  }
</style>
