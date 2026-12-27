<script lang="ts">
  import { page } from "$app/state";
  import { getAuth } from "$lib/auth.svelte";
  import { getLabFeed } from "$lib/live/labFeed.svelte";
  import { getVehicleList } from "$lib/live/vehicles.svelte";
  import { runStatus, runTime, formatSeconds } from "$lib/live/runStatus";
  import HomeButton from "./HomeButton.svelte";
  import HomePanel from "./HomePanel.svelte";

  // HOME for signed-in players: get them writing a script, and show how
  // their runs are going.

  // How many of the player's runs to list.
  const MAX_RUNS = 5;

  const auth = getAuth();
  const feed = getLabFeed();
  const vehicles = getVehicleList();

  const base = $derived(`/${page.params.locale}`);

  const username = $derived(
    auth.current.status === "AUTHENTICATED" ? auth.current.username : null,
  );

  // The player's runs among those the lab stream holds, newest first.
  // Runs are matched to the account by owner name.
  const myRuns = $derived.by(() => {
    if (!feed.scripts || !username) return null;
    const me = username.toLowerCase();
    return feed.scripts
      .filter((s) => s.owner_name.toLowerCase() === me)
      .sort(
        (a, b) =>
          Date.parse(b.script_queue_time) - Date.parse(a.script_queue_time),
      );
  });

  const myBest = $derived.by(() => {
    let best: number | null = null;
    for (const s of myRuns ?? []) {
      const t = runTime(s);
      if (t !== null && (best === null || t < best)) best = t;
    }
    return best;
  });

  const carsOnline = $derived(
    vehicles.status === "ready" ? vehicles.plates.length : null,
  );

  // Other ways into scripting, under the big button.
  const tools = $derived([
    {
      href: `${base}/the-sdk`,
      label: "HOW TO SCRIPT",
      hint: "A short guide to your first script.",
    },
    {
      href: `${base}/the-sdk/other-languages#web-deploy`,
      label: "WEB DEPLOY",
      hint: "Send a script to the lab queue.",
    },
    {
      href: `${base}/the-sdk/api-key`,
      label: "API KEY",
      hint: "Upload from your own tools.",
    },
  ]);

  const count = (n: number | null) =>
    n === null ? "--" : String(n).padStart(2, "0");
</script>

<div class="home">
  <header class="hero">
    <p class="kicker">PLAYER · {(username || "PLAYER").toUpperCase()}</p>
    <h1>THE HARDWARE IS <em>WAITING.</em></h1>
    <p class="lead">Write some code, send to the lab, and watch things move.</p>
    <div class="start">
      <HomeButton primary big href={`${base}/the-sdk/editor`}>
        START SCRIPTING
      </HomeButton>
    </div>
  </header>

  <ul class="tools">
    {#each tools as tool (tool.href)}
      <li>
        <HomeButton href={tool.href}>{tool.label}</HomeButton>
        <span>{tool.hint}</span>
      </li>
    {/each}
  </ul>

  <div class="panels">
    <HomePanel title="YOUR RUNS">
      {#snippet aside()}
        {#if myBest !== null}BEST {formatSeconds(myBest)}{/if}
      {/snippet}

      {#if myRuns === null}
        <p class="empty">
          {feed.connection === "offline"
            ? "The lab can't be reached right now."
            : "Loading…"}
        </p>
      {:else if myRuns.length === 0}
        <p class="empty">
          No runs yet. Your first one starts in the
          <a href={`${base}/the-sdk/editor`}>editor</a>.
        </p>
      {:else}
        <ol class="runs">
          {#each myRuns.slice(0, MAX_RUNS) as run (run.run_uuid)}
            {@const status = runStatus(run)}
            {@const time = runTime(run)}
            <li>
              <span class="num">#{run.run_number}</span>
              <span class="tone {status.tone}">{status.label}</span>
              <span class="where">{run.vehicle_number_plate ?? ""}</span>
              <span class="time">
                {time === null ? "" : formatSeconds(time)}
              </span>
            </li>
          {/each}
        </ol>
        {#if myRuns.length > MAX_RUNS}
          <p class="more">+{myRuns.length - MAX_RUNS} more</p>
        {/if}
      {/if}
    </HomePanel>

    <HomePanel title="LAB RIGHT NOW">
      <dl class="stats">
        <div>
          <dt>CARS ONLINE</dt>
          <dd>{count(carsOnline)}</dd>
        </div>
        <div>
          <dt>DRIVING</dt>
          <dd>{count(feed.scripts ? feed.driving.length : null)}</dd>
        </div>
        <div>
          <dt>IN QUEUE</dt>
          <dd>{count(feed.queued)}</dd>
        </div>
      </dl>
      {#if feed.bestRecent}
        <p class="best">
          Time to beat: <strong>
            {formatSeconds(feed.bestRecent.seconds)}
          </strong>
          by {feed.bestRecent.owner}
        </p>
      {/if}
    </HomePanel>
  </div>
</div>

<style>
  .home {
    max-width: 64rem;
    margin: 0 auto;
    padding-bottom: 3rem;
  }

  .hero {
    padding: 1rem 0 2.5rem;
    text-align: center;
  }

  .kicker {
    margin: 0 0 0.75rem;
    color: var(--neon);
    font-size: 0.9rem;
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

  .lead {
    margin: 1rem 0 2.25rem;
    color: var(--dim);
    font-size: 1.1rem;
    letter-spacing: 0.04em;
  }

  .tools {
    list-style: none;
    margin: 0 0 3rem;
    padding: 0;
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(14rem, 1fr));
    gap: 1.5rem;
  }

  .tools li {
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 0.75rem;
    text-align: center;
  }

  .tools span {
    color: var(--dim);
    font-size: 0.9rem;
    letter-spacing: 0.04em;
  }

  .panels {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(min(100%, 22rem), 1fr));
    gap: 2rem;
  }

  .empty,
  .more,
  .best {
    margin: 0;
    color: var(--dim);
    letter-spacing: 0.04em;
  }

  .more {
    margin-top: 0.75rem;
    font-size: 0.85rem;
  }

  .empty a {
    color: var(--neon);
  }

  .runs {
    list-style: none;
    margin: 0;
    padding: 0;
    display: flex;
    flex-direction: column;
    gap: 0.5rem;
    font-variant-numeric: tabular-nums;
  }

  .runs li {
    display: grid;
    grid-template-columns: 4rem 1fr auto auto;
    gap: 1rem;
    align-items: baseline;
  }

  .num,
  .where {
    color: var(--dim);
  }

  .time {
    color: var(--text);
  }

  .tone.queued {
    color: #ffb347;
  }

  .tone.driving {
    color: var(--neon);
  }

  .tone.good {
    color: #3cff8e;
  }

  .tone.bad {
    color: var(--dim);
  }

  .stats {
    margin: 0 0 1rem;
    display: flex;
    flex-wrap: wrap;
    gap: 1.5rem 2.5rem;
  }

  .stats dt {
    color: var(--dim);
    font-size: 0.75rem;
  }

  .stats dd {
    margin: 0.25rem 0 0;
    color: var(--neon);
    font-size: 1.8rem;
    font-variant-numeric: tabular-nums;
  }

  .best strong {
    color: var(--text);
    font-weight: normal;
  }
</style>
