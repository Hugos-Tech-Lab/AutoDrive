<script lang="ts" module>
  import type { StopReason } from "../../../../../../auto-drive-edge/api/auto-drive-edge-protocol/ts/StopReason";

  const STOP_LABELS: Record<StopReason, string> = {
    ScriptEnd: "FINISHED",
    SafetyWatcher: "SAFETY STOP",
    HttpCancel: "CANCELLED",
    Disconnect: "DISCONNECTED",
  };
</script>

<script lang="ts">
  import { getLabFeed } from "$lib/live/labFeed.svelte";
  import type { AutoScriptMetadata } from "../../../../../../auto-drive-edge/api/auto-drive-edge-protocol/ts/AutoScriptMetadata";

  // How many rows each group shows; the rest are counted.
  const MAX_ROWS = 4;

  let {
    selected = null,
    onselect,
  }: {
    /** Run uuid of the selected script, or null when none is. */
    selected?: string | null;
    /** Select a script by run uuid, or null to clear the selection. */
    onselect: (runUuid: string | null) => void;
  } = $props();

  const feed = getLabFeed();

  type Row = { id: string; run: number; author: string; note: string };
  type Group = { key: string; title: string; rows: Row[]; more: number };

  const byRunDesc = (a: AutoScriptMetadata, b: AutoScriptMetadata) =>
    (b.run_number ?? 0) - (a.run_number ?? 0);

  function group(
    key: string,
    title: string,
    list: AutoScriptMetadata[],
    note: (s: AutoScriptMetadata) => string,
    order: (a: AutoScriptMetadata, b: AutoScriptMetadata) => number,
  ): Group {
    const sorted = [...list].sort(order);
    return {
      key,
      title,
      rows: sorted.slice(0, MAX_ROWS).map((s) => ({
        id: s.run_uuid,
        run: s.run_number,
        author: s.owner_name || "?",
        note: note(s),
      })),
      more: Math.max(0, sorted.length - MAX_ROWS),
    };
  }

  const groups = $derived.by((): Group[] | null => {
    const all = feed.scripts;
    if (!all) return null;

    const queued: AutoScriptMetadata[] = [];
    const running: AutoScriptMetadata[] = [];
    const stopped: AutoScriptMetadata[] = [];
    for (const s of all) {
      if (s.lifecycle === "NeverStarted") queued.push(s);
      else if ("Active" in s.lifecycle) running.push(s);
      else if ("Stopped" in s.lifecycle) stopped.push(s);
    }

    return [
      group(
        "running",
        "RUNNING",
        running,
        (s) => s.vehicle_number_plate ?? "",
        byRunDesc,
      ),
      // Next to run first.
      group(
        "queued",
        "QUEUED",
        queued,
        () => "",
        (a, b) => -byRunDesc(a, b),
      ),
      group(
        "stopped",
        "STOPPED",
        stopped,
        (s) =>
          typeof s.lifecycle === "object" && "Stopped" in s.lifecycle
            ? (STOP_LABELS[s.lifecycle.Stopped] ?? s.lifecycle.Stopped)
            : "",
        byRunDesc,
      ),
    ];
  });

  const runNo = (n: number) => `#${String(n ?? 0).padStart(3, "0")}`;
</script>

<section class="readout" aria-label="Scripts">
  <h2 class="head">SCRIPTS</h2>

  <p class="target">Pick a script to see it and deploy it.</p>

  {#if groups === null}
    <p class="empty">
      {feed.connection === "offline" ? "SIGNAL LOST" : "WAITING FOR DATA…"}
    </p>
  {:else}
    {#each groups as g (g.key)}
      <div class="group {g.key}">
        <h3>
          <span class="dot" aria-hidden="true"></span>
          {g.title}
          <span class="n">{g.rows.length + g.more}</span>
        </h3>
        {#if g.rows.length}
          <ul>
            {#each g.rows as r (r.id)}
              <li>
                <button
                  type="button"
                  class:active={r.id === selected}
                  aria-pressed={r.id === selected}
                  title={`Run ${runNo(r.run)} by ${r.author}`}
                  onclick={() => onselect(r.id === selected ? null : r.id)}
                >
                  <span class="run">{runNo(r.run)}</span>
                  <span class="author">{r.author}</span>
                  {#if r.note}<span class="note">{r.note}</span>{/if}
                </button>
              </li>
            {/each}
          </ul>
          {#if g.more}<p class="more">+{g.more} MORE</p>{/if}
        {:else}
          <p class="none">—</p>
        {/if}
      </div>
    {/each}
  {/if}
</section>

<style>
  /* A dark readout screen set into the metal frame. */
  .readout {
    display: flex;
    flex-direction: column;
    gap: 1rem;
    min-width: 0;
    padding: 0.8rem 0.9rem;
    border: 2px solid #000;
    background: #0b0c0f;
    box-shadow:
      -1px -1px 0 #00000066,
      1px 1px 0 #ffffff26;
    color: var(--text);
    font-size: 0.75rem;
  }

  .head {
    margin: 0;
    font-size: 0.8rem;
    font-weight: normal;
    color: var(--dim);
  }

  h3 {
    display: flex;
    align-items: center;
    gap: 0.45rem;
    margin: 0 0 0.4rem;
    font-size: 0.75rem;
    font-weight: normal;
  }

  .n {
    margin-left: auto;
    color: var(--dim);
    font-variant-numeric: tabular-nums;
  }

  .dot {
    width: 7px;
    height: 7px;
    border-radius: 50%;
    background: var(--dim);
  }

  .running .dot {
    background: #3ddc6a;
    box-shadow: 0 0 6px #3ddc6a;
  }

  .queued .dot {
    background: #ffbf00;
  }

  .stopped .dot {
    background: var(--neon);
  }

  ul {
    list-style: none;
    margin: 0;
    padding: 0;
    display: flex;
    flex-direction: column;
    gap: 0.3rem;
  }

  /* Each run is a flat row that lights up when hovered or selected. */
  li button {
    display: grid;
    grid-template-columns: auto minmax(0, 1fr);
    column-gap: 0.5rem;
    align-items: center;
    width: 100%;
    margin: 0;
    padding: 2px 4px;
    border: 1px solid transparent;
    background: none;
    color: inherit;
    font: inherit;
    text-align: left;
    cursor: pointer;
  }

  li button:hover {
    border-color: #2a2e36;
  }

  li button.active {
    border-color: var(--neon);
    background: #ff3c3c1a;
  }

  li button:focus-visible {
    outline: 1px dashed var(--text);
    outline-offset: 1px;
  }

  .run {
    color: var(--neon);
    font-variant-numeric: tabular-nums;
  }

  .author {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .note {
    grid-column: 2;
    grid-row: 2;
    color: var(--dim);
    font-size: 0.68rem;
  }

  .target {
    margin: -0.4rem 0 0;
    color: var(--dim);
    font-size: 0.68rem;
  }

  .empty,
  .none,
  .more {
    margin: 0;
    color: var(--dim);
  }

  .more {
    margin-top: 0.3rem;
    font-size: 0.68rem;
  }
</style>
