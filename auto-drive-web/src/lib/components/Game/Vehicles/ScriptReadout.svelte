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
  import { currentAccessToken, getAuth } from "$lib/auth.svelte";
  import type { CarPose } from "$lib/components/Map.svelte";
  import type { VehicleListStatus } from "$lib/live/vehicles.svelte";
  import { streamScriptLogs } from "$lib/autoscript/logs";
  import { tick } from "svelte";

  let {
    runUuid,
    registered,
    listStatus,
    poses,
    onclose,
    onselectvehicle,
    onselectscript,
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
    /** Show another script (e.g. a fresh clone) instead of this one. */
    onselectscript: (runUuid: string) => void;
  } = $props();

  const feed = getLabFeed();
  const auth = getAuth();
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

  // The cloud lets only the run's owner, or a lab worker, deploy, clone or
  // cancel it.
  const mayAct = $derived.by(() => {
    const a = auth.current;
    if (a.status !== "AUTHENTICATED" || !meta) return false;
    return a.role === "lab_worker" || a.username === meta.owner_name;
  });
  const signedOut = $derived(auth.current.status === "GUEST");

  async function authHeaders(): Promise<Record<string, string>> {
    const token = await currentAccessToken();
    if (!token) throw new Error("Sign in first");
    return { "Content-Type": "application/json", Authorization: `Bearer ${token}` };
  }

  // Vehicles already driving a script can't take another.
  const busy = $derived(
    new Set(feed.driving.map((d) => d.plate).filter((p): p is string => !!p)),
  );

  // What is being sent where right now, and the outcome of the last try,
  // for this run only. A clone first queues a copy of the run, then deploys
  // the copy; `newRun` is the copy's uuid.
  type Action = { plate: string; clone: boolean };
  type Result = Action & { run: string } & (
      | { ok: true; newRun?: string }
      | { ok: false; message: string }
    );
  let sending = $state<Action | null>(null);
  let result = $state<Result | null>(null);
  const resultHere = $derived(result && result.run === runUuid ? result : null);
  const isSending = (plate: string, clone: boolean) =>
    sending?.plate === plate && sending.clone === clone;

  async function post(path: string, body: unknown) {
    const res = await fetch(`${endpointRoot()}${path}`, {
      method: "POST",
      headers: await authHeaders(),
      body: JSON.stringify(body),
    });
    const data = await res.json().catch(() => ({}));
    if (!res.ok || !data.success) {
      throw new Error(data.message || `HTTP ${res.status}`);
    }
    return data;
  }

  async function send(plate: string, clone: boolean) {
    if (sending) return;
    const run = runUuid;
    sending = { plate, clone };
    result = null;
    let newRun: string | undefined;
    try {
      if (clone) {
        const data = await post("/autoscript/clone", { existing_run_uuid: run });
        if (typeof data.run_uuid !== "string" || !data.run_uuid) {
          throw new Error("Cloud did not say which run the clone is");
        }
        newRun = data.run_uuid;
      }
      await post("/autoscript/run", { run_uuid: newRun ?? run, number_plate: plate });
      result = { run, plate, clone, ok: true, newRun };
    } catch (err) {
      const message =
        err instanceof TypeError ? "NETWORK ERROR" : err instanceof Error ? err.message : "FAILED";
      // A clone that was queued but not deployed is still worth pointing at.
      result = {
        run,
        plate,
        clone,
        ok: false,
        message: (newRun ? `Cloned, but deploy failed: ${message}` : message).toUpperCase(),
      };
    } finally {
      sending = null;
    }
  }

  // A run can be cancelled until it has stopped: a queued one stops at
  // once, a running one goes through CANCELLING first.
  const stopped = $derived(
    !!meta?.lifecycle && typeof meta.lifecycle === "object" && "Stopped" in meta.lifecycle,
  );
  const cancelling = $derived(
    !!meta?.lifecycle &&
      typeof meta.lifecycle === "object" &&
      "Active" in meta.lifecycle &&
      meta.lifecycle.Active === "Cancelling",
  );
  let cancelBusy = $state<string | null>(null);
  let cancelError = $state<{ run: string; message: string } | null>(null);
  const cancelErrorHere = $derived(cancelError?.run === runUuid ? cancelError.message : null);

  // Unlike run and clone, cancel answers in plain text, not JSON.
  async function cancel() {
    if (cancelBusy) return;
    const run = runUuid;
    cancelBusy = run;
    cancelError = null;
    try {
      const res = await fetch(`${endpointRoot()}/autoscript/cancel`, {
        method: "POST",
        headers: await authHeaders(),
        body: JSON.stringify({ run_uuid: run }),
      });
      if (!res.ok) {
        const text = await res.text().catch(() => "");
        throw new Error(text || `HTTP ${res.status}`);
      }
    } catch (err) {
      const message =
        err instanceof TypeError ? "NETWORK ERROR" : err instanceof Error ? err.message : "FAILED";
      cancelError = { run, message: message.toUpperCase() };
    } finally {
      cancelBusy = null;
    }
  }

  // Inspect: the cloud turns the uploaded Wasm into WAT text, which is
  // saved as a .wat file. Anyone may inspect, signed in or not.
  let inspectBusy = $state<string | null>(null);
  let inspectError = $state<{ run: string; message: string } | null>(null);
  const inspectErrorHere = $derived(inspectError?.run === runUuid ? inspectError.message : null);

  async function inspect() {
    if (inspectBusy || !meta) return;
    const run = runUuid;
    const fileName = `run-${String(meta.run_number ?? 0).padStart(3, "0")}-${meta.uploaded_script_hash.slice(0, 12)}.wat`;
    inspectBusy = run;
    inspectError = null;
    try {
      const res = await fetch(`${endpointRoot()}/autoscript/inspect`, {
        method: "POST",
        headers: { "Content-Type": "application/json" },
        body: JSON.stringify({ run_uuid: run }),
      });
      const text = await res.text().catch(() => "");
      if (!res.ok) throw new Error(text || `HTTP ${res.status}`);
      const url = URL.createObjectURL(new Blob([text], { type: "text/plain" }));
      const a = document.createElement("a");
      a.href = url;
      a.download = fileName;
      a.click();
      setTimeout(() => URL.revokeObjectURL(url), 0);
    } catch (err) {
      const message =
        err instanceof TypeError ? "NETWORK ERROR" : err instanceof Error ? err.message : "FAILED";
      inspectError = { run, message: message.toUpperCase() };
    } finally {
      inspectBusy = null;
    }
  }

  // Logs: the cloud replays the run's history, then streams new lines while
  // it is still going. One stream per selected run, hung up on when the
  // selection changes or the panel closes.
  type LogLine = { level?: string; text: string };
  let logLines = $state<LogLine[]>([]);
  let logState = $state<"connecting" | "open" | "ended" | "error">("connecting");
  let logError = $state("");
  let logEl = $state<HTMLElement | undefined>();

  async function pushLog(line: LogLine) {
    // Follow the bottom unless the viewer has scrolled up to read.
    const el = logEl;
    const atBottom = !el || el.scrollHeight - el.scrollTop - el.clientHeight < 24;
    logLines.push(line);
    if (atBottom) {
      await tick();
      logEl?.scrollTo({ top: logEl.scrollHeight });
    }
  }

  $effect(() => {
    const run = runUuid;
    const ctrl = new AbortController();
    logLines = [];
    logState = "connecting";
    logError = "";
    streamScriptLogs(run, ctrl.signal, (log) => {
      logState = "open";
      pushLog(
        typeof log === "string"
          ? { text: log }
          : { level: log.level, text: `${log.component_origin}: ${log.message}` },
      );
    })
      .then(() => {
        if (!ctrl.signal.aborted) logState = "ended";
      })
      .catch((err) => {
        if (ctrl.signal.aborted) return;
        logState = "error";
        logError = (
          err instanceof TypeError ? "NETWORK ERROR" : err instanceof Error ? err.message : "FAILED"
        ).toUpperCase();
      });
    return () => ctrl.abort();
  });

  // The clone's run number, once the feed shows it.
  const newRunNumber = $derived.by(() => {
    const id = resultHere?.ok ? resultHere.newRun : undefined;
    return id ? feed.scripts?.find((s) => s.run_uuid === id)?.run_number : undefined;
  });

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

    <div class="inspect">
      <button
        type="button"
        disabled={inspectBusy !== null}
        title={`Download the source of run ${runNo(meta.run_number)} as WebAssembly text (.wat)`}
        onclick={inspect}
      >
        {inspectBusy === runUuid ? "FETCHING SOURCE…" : "INSPECT SOURCE (.WAT)"}
      </button>
      {#if inspectErrorHere}
        <p class="note down" role="alert">{inspectErrorHere}</p>
      {/if}
    </div>

    {#if !stopped && mayAct}
      <div class="cancel">
        <button
          type="button"
          disabled={cancelling || cancelBusy !== null}
          title={queued
            ? `Remove run ${runNo(meta.run_number)} from the queue`
            : `Stop run ${runNo(meta.run_number)}`}
          onclick={cancel}
        >
          {cancelling ? "CANCELLING…" : cancelBusy === runUuid ? "SENDING CANCEL…" : "CANCEL"}
        </button>
        {#if cancelErrorHere}
          <p class="note down" role="alert">{cancelErrorHere}</p>
        {/if}
      </div>
    {/if}

    <div class="deploy">
      <h3>DEPLOY</h3>
      {#if !mayAct}
        <p class="hint">
          {signedOut
            ? "Sign in to deploy your runs."
            : auth.current.status === "LOADING"
              ? "CHECKING SIGN-IN…"
              : `Only ${meta.owner_name || "its author"} or a lab worker can deploy this run.`}
        </p>
      {:else if registered.length}
        <ul>
          {#each registered as p (p)}
            <li class="vehicle-row">
              <span class="plate">
                <span class="dot" class:on={p in poses} aria-hidden="true"></span>
                {p}
                {#if busy.has(p)}<span class="busy">DRIVING</span>{/if}
              </span>
              {#if queued}
                <button
                  type="button"
                  disabled={busy.has(p) || sending !== null}
                  title={busy.has(p)
                    ? `${p} is already driving`
                    : `Deploy run ${runNo(meta.run_number)} to ${p}${p in poses ? "" : " (not on the map)"}`}
                  onclick={() => send(p, false)}
                >
                  {isSending(p, false) ? `DEPLOYING TO ${p}…` : `DEPLOY TO ${p}`}
                </button>
              {/if}
              <button
                type="button"
                class="clone"
                disabled={busy.has(p) || sending !== null}
                title={busy.has(p)
                  ? `${p} is already driving`
                  : `Queue a copy of run ${runNo(meta.run_number)} and deploy it to ${p}`}
                onclick={() => send(p, true)}
              >
                {isSending(p, true) ? `CLONING TO ${p}…` : `CLONE AND DEPLOY TO ${p}`}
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

      {#if resultHere?.ok && resultHere.newRun}
        <p class="note ok">
          Cloned as
          <button type="button" class="link" onclick={() => onselectscript(resultHere.newRun!)}>
            {newRunNumber !== undefined ? `run ${runNo(newRunNumber)}` : "a new run"}
          </button>
          and sent to {resultHere.plate}.
        </p>
      {:else if resultHere?.ok}
        <p class="note ok">Sent to {resultHere.plate}.</p>
      {:else if resultHere && !resultHere.ok}
        <p class="note down" role="alert">{resultHere.plate}: {resultHere.message}</p>
      {/if}
    </div>

    <div class="logs">
      <div class="logs-head">
        <h3>LOGS</h3>
        {#if logState === "error"}
          <span class="down">SIGNAL LOST</span>
        {:else if logState === "connecting"}
          <span>CONNECTING…</span>
        {:else if !stopped && logState === "open"}
          <span class="ok">LIVE</span>
        {/if}
      </div>
      <!-- Not announced line by line: the panel above is aria-live. -->
      <ol class="console" bind:this={logEl} aria-live="off" aria-label="Script logs">
        {#each logLines as line, i (i)}
          <li data-level={line.level}>
            {#if line.level}<span class="level">{line.level.toUpperCase()}</span>{/if}
            {line.text}
          </li>
        {:else}
          <li class="empty">
            {logState === "error"
              ? logError
              : logState === "connecting"
                ? "Fetching logs…"
                : "No log lines yet."}
          </li>
        {/each}
      </ol>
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
    gap: 0.9rem;
  }

  /* One vehicle: its plate, then the buttons that send this run to it. */
  .vehicle-row {
    display: flex;
    flex-direction: column;
    gap: 0.5rem;
  }

  .plate {
    display: flex;
    align-items: center;
    gap: 0.45rem;
    color: var(--dim);
  }

  .busy {
    margin-left: auto;
    color: #3ddc6a;
    font-size: 0.65rem;
  }

  /* Full-width raised blocks, like GO HOME. */
  .deploy li button {
    display: flex;
    align-items: center;
    gap: 0.5rem;
    width: 100%;
    padding: 6px 0.75rem;
    border: 2px solid #000;
    border-radius: 2px;
    background: var(--paint-wear), var(--btn-fill);
    box-shadow: 4px 4px 0 #000;
    color: var(--btn-ink);
    font: inherit;
    font-size: 0.8rem;
    letter-spacing: 0.06em;
    text-align: left;
    cursor: pointer;
  }

  /* Cloning leaves the original alone: a quieter block than DEPLOY. */
  .deploy li button.clone {
    background: var(--paint-wear), #2a2e36;
    color: var(--text);
    font-size: 0.72rem;
  }

  .deploy li button:active:not(:disabled) {
    transform: translate(4px, 4px);
    box-shadow: none;
  }

  .deploy li button:focus-visible {
    outline: 1px dashed var(--text);
    outline-offset: 3px;
  }

  .deploy li button:disabled,
  .deploy li button.clone:disabled {
    background: #2a2e36;
    color: var(--dim);
    cursor: not-allowed;
  }

  .inspect {
    display: flex;
    flex-direction: column;
    gap: 0.5rem;
  }

  /* Same raised block as CLONE: reading the source changes nothing. */
  .inspect button {
    width: 100%;
    padding: 6px 0.75rem;
    border: 2px solid #000;
    border-radius: 2px;
    background: var(--paint-wear), #2a2e36;
    box-shadow: 4px 4px 0 #000;
    color: var(--text);
    font: inherit;
    font-size: 0.72rem;
    letter-spacing: 0.06em;
    text-align: left;
    cursor: pointer;
  }

  .inspect button:active:not(:disabled) {
    transform: translate(4px, 4px);
    box-shadow: none;
  }

  .inspect button:focus-visible {
    outline: 1px dashed var(--text);
    outline-offset: 3px;
  }

  .inspect button:disabled {
    color: var(--dim);
    cursor: wait;
  }

  .cancel {
    display: flex;
    flex-direction: column;
    gap: 0.5rem;
  }

  /* Same raised block as the deploy buttons, in the alarm colour. */
  .cancel button {
    width: 100%;
    padding: 6px 0.75rem;
    border: 2px solid #000;
    border-radius: 2px;
    background: var(--neon);
    box-shadow: 4px 4px 0 #000;
    color: #000;
    font: inherit;
    font-size: 0.8rem;
    letter-spacing: 0.06em;
    text-align: left;
    cursor: pointer;
  }

  .cancel button:active:not(:disabled) {
    transform: translate(4px, 4px);
    box-shadow: none;
  }

  .cancel button:focus-visible {
    outline: 1px dashed var(--text);
    outline-offset: 3px;
  }

  .cancel button:disabled {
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

  .logs {
    display: flex;
    flex-direction: column;
    gap: 0.5rem;
    padding-top: 0.8rem;
    border-top: 1px solid #1c1f24;
  }

  .logs-head {
    display: flex;
    align-items: baseline;
    justify-content: space-between;
    gap: 0.5rem;
    color: var(--dim);
    font-size: 0.65rem;
  }

  /* An inset window that scrolls, like the Web Deploy log. */
  .console {
    list-style: none;
    margin: 0;
    padding: 0.5rem 0.6rem;
    height: 14rem;
    overflow-y: auto;
    border: 1px solid #1c1f24;
    background: #050608;
    box-shadow: inset 2px 2px 0 #000a;
    font-size: 0.68rem;
    line-height: 1.55;
  }

  .console li {
    overflow-wrap: anywhere;
    white-space: pre-wrap;
  }

  .console li.empty {
    color: var(--dim);
  }

  .console li[data-level="Error"] {
    color: #ff7a7a;
  }

  .console li[data-level="Warn"] {
    color: #ffd36b;
  }

  .level {
    margin-right: 0.4rem;
    opacity: 0.7;
  }
</style>
