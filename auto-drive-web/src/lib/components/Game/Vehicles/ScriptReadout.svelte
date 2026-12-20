<script lang="ts" module>
  import type { StopReason } from "../../../../../../auto-drive-edge/api/auto-drive-edge-protocol/ts/StopReason";
  import type { ActiveStage } from "../../../../../../auto-drive-edge/api/auto-drive-edge-protocol/ts/ActiveStage";

  const STOP_LABELS: Record<StopReason, string> = {
    ScriptEnd: "FINISHED",
    SafetyWatcher: "SAFETY STOP",
    HttpCancel: "CANCELLED",
    Disconnect: "DISCONNECTED",
  };

  const STAGE_LABELS: Record<ActiveStage, string> = {
    SendingToCoreMcu: "SENDING TO CAR",
    ReceivedByCoreMcu: "RECEIVED BY CAR",
    SendingToRunnerMcu: "LOADING",
    ReceivedByRunnerMcu: "LOADED",
    StartedCallingMain: "DRIVING",
    Cancelling: "CANCELLING",
  };
</script>

<script lang="ts">
  import { page } from "$app/state";
  import { getLabFeed } from "$lib/live/labFeed.svelte";
  import { formatDate } from "$lib/formatDate";
  import { endpointRoot } from "../../../../endpoint";
  import type { CarPose } from "$lib/components/Map.svelte";
  import type { VehicleListStatus } from "$lib/live/vehicles.svelte";

  let {
    runUuid,
    registered,
    listStatus,
    poses,
    onclose,
    onselectvehicle,
  }: {
    /** Run uuid of the selected script. */
    runUuid: string;
    /** Every vehicle registered with the lab: each gets a deploy button. */
    registered: string[];
    listStatus: VehicleListStatus;
    /** Latest position of every vehicle on the map, by plate. */
    poses: Record<string, CarPose>;
    /** Clear the selection. */
    onclose: () => void;
    /** Show a vehicle instead of this script. */
    onselectvehicle: (plate: string) => void;
  } = $props();

  const feed = getLabFeed();
  const locale = $derived(page.params.locale ?? "eng");

  const meta = $derived(feed.scripts?.find((s) => s.run_uuid === runUuid));

  const status = $derived.by((): { label: string; tone: string } | null => {
    const l = meta?.lifecycle;
    if (!l) return null;
    if (l === "NeverStarted") return { label: "QUEUED", tone: "idle" };
    if ("Active" in l) return { label: STAGE_LABELS[l.Active] ?? "RUNNING", tone: "ok" };
    return { label: STOP_LABELS[l.Stopped] ?? l.Stopped, tone: "down" };
  });

  const queued = $derived(meta?.lifecycle === "NeverStarted");

  // Vehicles already driving a script can't take another.
  const busy = $derived(
    new Set(feed.driving.map((d) => d.plate).filter((p): p is string => !!p)),
  );

  // Plate being deployed to, and the outcome of the last try, for this run only.
  let deploying = $state<string | null>(null);
  let result = $state<
    { run: string; plate: string; ok: true } | { run: string; plate: string; ok: false; message: string } | null
  >(null);
  const resultHere = $derived(result && result.run === runUuid ? result : null);

  async function deploy(plate: string) {
    if (deploying) return;
    const run = runUuid;
    deploying = plate;
    result = null;
    try {
      const res = await fetch(`${endpointRoot()}/autoscript/run`, {
        method: "POST",
        headers: { "Content-Type": "application/json" },
        body: JSON.stringify({ run_uuid: run, number_plate: plate }),
      });
      const data = await res.json().catch(() => ({}));
      result =
        res.ok && data.success
          ? { run, plate, ok: true }
          : { run, plate, ok: false, message: (data.message || "Deploy failed").toUpperCase() };
    } catch {
      result = { run, plate, ok: false, message: "NETWORK ERROR" };
    } finally {
      deploying = null;
    }
  }

  const runNo = (n: number) => `#${String(n ?? 0).padStart(3, "0")}`;
  const pad = (n: number) => String(n).padStart(2, "0");
  // 28/Oct/26 14:03:11, in the visitor's time zone.
  function stamp(iso: string | null) {
    if (!iso) return null;
    const d = new Date(iso);
    if (Number.isNaN(d.getTime())) return null;
    return `${formatDate(d, locale)} ${pad(d.getHours())}:${pad(d.getMinutes())}:${pad(d.getSeconds())}`;
  }

  const lapTime = $derived.by(() => {
    if (!meta) return null;
    if (meta.time_trials_dnf === true) return "DNF";
    if (!meta.time_trials_start_time || !meta.time_trials_finish_time) return null;
    const ms = Date.parse(meta.time_trials_finish_time) - Date.parse(meta.time_trials_start_time);
    return Number.isFinite(ms) && ms > 0 ? `${(ms / 1000).toFixed(2)} s` : null;
  });
</script>

<section class="readout" aria-label="Selected script" aria-live="polite">
  <header class="head">
    <h2>{meta ? `RUN ${runNo(meta.run_number)}` : "RUN"}</h2>
    <button type="button" class="close" aria-label="Close" onclick={onclose}>×</button>
  </header>

  {#if !meta}
    <p class="hint">
      {feed.scripts === null ? "WAITING FOR DATA…" : "This run is no longer in the feed."}
    </p>
  {:else}
    <dl>
      <dt>STATUS</dt>
      <dd class={status?.tone}>{status?.label}</dd>

      <dt>AUTHOR</dt>
      <dd class="clip" title={meta.owner_name}>{meta.owner_name || "?"}</dd>

      {#if meta.owner_comment}
        <dt>COMMENT</dt>
        <dd class="comment">{meta.owner_comment}</dd>
      {/if}

      {#if meta.vehicle_number_plate}
        <dt>VEHICLE</dt>
        <dd>
          <button
            type="button"
            class="link"
            title={`Show ${meta.vehicle_number_plate}`}
            onclick={() => onselectvehicle(meta.vehicle_number_plate!)}
          >
            {meta.vehicle_number_plate}
          </button>
        </dd>
      {/if}

      <dt>QUEUED</dt>
      <dd class="num">{stamp(meta.script_queue_time) ?? "—"}</dd>

      {#if stamp(meta.script_start_time)}
        <dt>STARTED</dt>
        <dd class="num">{stamp(meta.script_start_time)}</dd>
      {/if}

      {#if stamp(meta.script_stop_time)}
        <dt>STOPPED</dt>
        <dd class="num">{stamp(meta.script_stop_time)}</dd>
      {/if}

      {#if lapTime}
        <dt>LAP</dt>
        <dd class="num" class:down={lapTime === "DNF"}>{lapTime}</dd>
      {/if}

      {#if meta.permission_level !== "Standard"}
        <dt>ACCESS</dt>
        <dd class="idle">{meta.permission_level.toUpperCase()}</dd>
      {/if}

      <dt>HASH</dt>
      <dd class="num clip" title={meta.uploaded_script_hash}>
        {meta.uploaded_script_hash.slice(0, 12)}
      </dd>
    </dl>

    <div class="deploy">
      <h3>DEPLOY</h3>
      {#if !queued}
        <p class="hint">Only queued runs can be deployed.</p>
      {:else if registered.length}
        <ul>
          {#each registered as p (p)}
            <li>
              <button
                type="button"
                disabled={busy.has(p) || deploying !== null}
                title={busy.has(p)
                  ? `${p} is already driving`
                  : `Deploy run ${runNo(meta.run_number)} to ${p}${p in poses ? "" : " (not on the map)"}`}
                onclick={() => deploy(p)}
              >
                <span class="dot" class:on={p in poses} aria-hidden="true"></span>
                {deploying === p ? `DEPLOYING TO ${p}…` : `DEPLOY TO ${p}`}
              </button>
            </li>
          {/each}
        </ul>
      {:else}
        <p class="hint">
          {listStatus === "error"
            ? "SIGNAL LOST"
            : listStatus === "ready"
              ? "NO VEHICLES REGISTERED"
              : "SCANNING…"}
        </p>
      {/if}

      {#if resultHere?.ok}
        <p class="note ok">Sent to {resultHere.plate}.</p>
      {:else if resultHere && !resultHere.ok}
        <p class="note down" role="alert">{resultHere.plate}: {resultHere.message}</p>
      {/if}
    </div>
  {/if}
</section>

<style>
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
    display: flex;
    align-items: center;
    justify-content: space-between;
  }

  h2 {
    margin: 0;
    font-size: 1rem;
    font-weight: normal;
    color: var(--neon);
  }

  h3 {
    margin: 0;
    font-size: 0.7rem;
    font-weight: normal;
    color: var(--dim);
  }

  .close {
    padding: 0 0.35rem;
    border: 1px solid #1c1f24;
    background: none;
    color: var(--dim);
    font: inherit;
    font-size: 0.9rem;
    line-height: 1.2;
    cursor: pointer;
  }

  .close:hover,
  .close:focus-visible {
    color: var(--text);
    border-color: var(--dim);
    outline: none;
  }

  dl {
    display: grid;
    grid-template-columns: auto minmax(0, 1fr);
    gap: 0.45rem 0.75rem;
    margin: 0;
  }

  dt {
    color: var(--dim);
  }

  dd {
    margin: 0;
    text-align: right;
  }

  .num {
    font-variant-numeric: tabular-nums;
  }

  .clip {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .comment {
    overflow-wrap: anywhere;
  }

  .ok {
    color: #3ddc6a;
  }

  .idle {
    color: #ffbf00;
  }

  .down {
    color: var(--neon);
  }

  .hint {
    margin: 0;
    color: var(--dim);
  }

  .link {
    padding: 0;
    border: none;
    background: none;
    color: var(--neon);
    font: inherit;
    text-decoration: underline dotted;
    cursor: pointer;
  }

  .link:focus-visible {
    outline: 1px dashed var(--text);
    outline-offset: 2px;
  }

  .deploy {
    display: flex;
    flex-direction: column;
    gap: 0.5rem;
    padding-top: 0.8rem;
    border-top: 1px solid #1c1f24;
  }

  .deploy ul {
    list-style: none;
    margin: 0;
    padding: 0;
    display: flex;
    flex-direction: column;
    gap: 0.6rem;
  }

  /* Full-width raised blocks, like GO HOME. */
  .deploy button {
    display: flex;
    align-items: center;
    gap: 0.5rem;
    width: 100%;
    padding: 6px 0.75rem;
    border: 2px solid #000;
    border-radius: 2px;
    background: var(--btn-fill);
    box-shadow: 4px 4px 0 #000;
    color: var(--btn-ink);
    font: inherit;
    font-size: 0.8rem;
    letter-spacing: 0.06em;
    text-align: left;
    cursor: pointer;
  }

  .deploy button:active:not(:disabled) {
    transform: translate(4px, 4px);
    box-shadow: none;
  }

  .deploy button:focus-visible {
    outline: 1px dashed var(--text);
    outline-offset: 3px;
  }

  .deploy button:disabled {
    background: #2a2e36;
    color: var(--dim);
    cursor: not-allowed;
  }

  /* Lit green when the vehicle is on the map. */
  .dot {
    flex: none;
    width: 6px;
    height: 6px;
    border-radius: 50%;
    background: #555b66;
  }

  .dot.on {
    background: #1f9e45;
  }

  .note {
    margin: 0;
    font-size: 0.68rem;
    overflow-wrap: anywhere;
  }
</style>
