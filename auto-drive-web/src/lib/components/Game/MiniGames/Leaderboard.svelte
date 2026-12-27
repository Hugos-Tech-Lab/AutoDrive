<script lang="ts">
  import { page } from "$app/state";
  import { formatDate } from "$lib/formatDate";
  import { formatSeconds } from "$lib/live/runStatus";
  import { leaderboardFor, recentWeeks, type MiniGame } from "$lib/miniGames";
  import HomePanel from "../Home/HomePanel.svelte";

  let {
    title,
    description,
    game,
  }: {
    title: string;
    /** Shown under the title. Nothing shows while it's empty. */
    description: string;
    game: MiniGame;
  } = $props();

  // The current week and the five before it.
  const weeks = recentWeeks(6);
  let selected = $state(0);

  const week = $derived(weeks[selected]);
  const entries = $derived(leaderboardFor(game, week));
  const locale = $derived(page.params.locale ?? "eng");
</script>

<div class="board">
  <header>
    <h1>{title}</h1>
    {#if description}<p class="description">{description}</p>{/if}
  </header>

  <div class="weeks" role="group" aria-label="Week">
    {#each weeks as w, i (w.firstDay.getTime())}
      <button
        type="button"
        class:active={i === selected}
        aria-pressed={i === selected}
        onclick={() => (selected = i)}
      >
        {#if i === 0}CURRENT WEEK{:else}WEEK {w.number}{/if}
      </button>
    {/each}
  </div>

  <HomePanel title="LEADERBOARD">
    {#snippet aside()}
      {formatDate(week.firstDay, locale)} – {formatDate(week.lastDay, locale)}
    {/snippet}

    {#if entries.length}
      <table>
        <thead>
          <tr>
            <th class="rank" scope="col">#</th>
            <th scope="col">PLAYER</th>
            <th class="time" scope="col">BEST TIME</th>
          </tr>
        </thead>
        <tbody>
          {#each entries as entry, i (entry.player)}
            <tr>
              <td class="rank">{i + 1}</td>
              <td class="player">{entry.player}</td>
              <td class="time">{formatSeconds(entry.seconds)}</td>
            </tr>
          {/each}
        </tbody>
      </table>
    {:else}
      <p class="empty">No results yet.</p>
    {/if}
  </HomePanel>
</div>

<style>
  .board {
    display: flex;
    flex-direction: column;
    gap: 1.5rem;
    max-width: 52rem;
    margin: 0 auto;
  }

  h1 {
    margin: 0;
    color: var(--text);
    font-size: clamp(1.8rem, 5vw, 3rem);
    line-height: 1.15;
    text-align: center;
  }

  .description {
    margin: 1rem 0 0;
    color: var(--dim);
    font-size: 1.1rem;
    letter-spacing: 0.04em;
    text-align: center;
  }

  .weeks {
    display: flex;
    flex-wrap: wrap;
    justify-content: center;
    gap: 0.6rem;
  }

  /* Raised blocks, like the menu: the selected one is pushed in, red. */
  button {
    padding: 6px 0.75rem;
    border: 2px solid var(--btn-edge);
    border-radius: 2px;
    background: var(--paint-wear), var(--btn-fill);
    box-shadow: 4px 4px 0 var(--btn-shadow);
    color: var(--btn-ink);
    font: inherit;
    font-size: 0.85rem;
    cursor: pointer;
  }

  button:active,
  button.active {
    transform: translate(4px, 4px);
    box-shadow: none;
  }

  button.active {
    background: var(--paint-wear), var(--neon);
  }

  button:focus-visible {
    outline: 2px dashed var(--text);
    outline-offset: 4px;
  }

  table {
    width: 100%;
    border-collapse: collapse;
  }

  th,
  td {
    padding: 0.5rem;
    text-align: left;
  }

  th {
    color: var(--dim);
    font-size: 0.75rem;
    font-weight: normal;
  }

  td {
    border-top: 1px solid var(--line);
    color: var(--text);
  }

  .rank {
    width: 3rem;
  }

  td.rank {
    color: var(--neon);
  }

  .player {
    overflow-wrap: anywhere;
  }

  .time {
    text-align: right;
    font-variant-numeric: tabular-nums;
  }

  .empty {
    margin: 0;
    padding: 1.5rem 0;
    color: var(--dim);
    text-align: center;
  }
</style>
