<script lang="ts">
  import { onDestroy, tick } from "svelte";
  import { page } from "$app/state";
  import { currentAccessToken, getAuth } from "$lib/auth.svelte";
  import {
    enqueueScript,
    MAX_COMMENT,
    MAX_SCRIPT_BYTES,
  } from "$lib/autoscript/enqueue";
  import AccountPanel from "$lib/components/Game/Account/AccountPanel.svelte";

  // A log line from the lab (LogMessage in auto-drive-edge-protocol).
  type LogMessage = {
    component_origin: string;
    level: string;
    message: string;
  };

  type Line = { kind: "cloud" | "log" | "error"; level?: string; text: string };

  const auth = getAuth();
  const base = $derived(`/${page.params.locale}`);

  let files = $state<FileList | undefined>();
  let comment = $state("");
  let error = $state("");

  let running = $state(false);
  let runUuid = $state<string | null>(null);
  let lines = $state<Line[]>([]);
  let abort: AbortController | null = null;
  let consoleEl = $state<HTMLElement | undefined>();

  // Hang up on the stream when leaving the page (the run carries on).
  onDestroy(() => abort?.abort());

  async function push(line: Line) {
    // Follow the bottom unless the player has scrolled up to read.
    const el = consoleEl;
    const atBottom =
      !el || el.scrollHeight - el.scrollTop - el.clientHeight < 24;
    lines.push(line);
    if (atBottom) {
      await tick();
      consoleEl?.scrollTo({ top: consoleEl.scrollHeight });
    }
  }

  function logLine(data: string): Line {
    try {
      const log = JSON.parse(data) as LogMessage;
      return {
        kind: "log",
        level: log.level,
        text: `${log.component_origin}: ${log.message}`,
      };
    } catch {
      return { kind: "log", text: data };
    }
  }

  async function deploy(event: SubmitEvent) {
    event.preventDefault();
    error = "";
    if (auth.current.status !== "AUTHENTICATED") return;

    const file = files?.[0];
    if (!file) {
      error = "Pick a compiled script (.wasm) to send.";
      return;
    }
    if (file.size > MAX_SCRIPT_BYTES) {
      error = `That file is ${Math.ceil(file.size / 1024)} KB. Scripts can be at most ${MAX_SCRIPT_BYTES / 1024} KB.`;
      return;
    }
    if ([...comment].length >= MAX_COMMENT) {
      error = `Comment: at most ${MAX_COMMENT - 1} characters.`;
      return;
    }

    abort = new AbortController();
    running = true;
    runUuid = null;
    lines = [];

    try {
      const accessToken = await currentAccessToken();
      if (!accessToken) throw new Error("Sign in first");
      await enqueueScript({
        script: file,
        filename: file.name,
        comment: comment.trim(),
        accessToken,
        signal: abort.signal,
        onEvent: ({ event, data }: { event: string; data: string }) => {
          if (event === "run_uuid") runUuid = data.trim();
          else if (event === "cloud") push({ kind: "cloud", text: data });
          else if (event === "log") push(logLine(data));
        },
      });
    } catch (err) {
      if (!abort.signal.aborted) {
        const message = err instanceof Error ? err.message : String(err);
        if (lines.length) push({ kind: "error", text: message });
        else error = message;
      }
    } finally {
      running = false;
      abort = null;
    }
  }

  function stopListening() {
    abort?.abort();
    push({
      kind: "cloud",
      text: "Stopped listening. The run carries on in the lab.",
    });
  }
</script>

<svelte:head>
  <title>Web deploy · AutoDrive</title>
</svelte:head>

<AccountPanel title="WEB DEPLOY" wide>
  {#if auth.current.status === "LOADING"}
    <p class="loading">…</p>
  {:else if auth.current.status === "GUEST"}
    <p class="intro">Upload a Wasm script to the lab's queue.</p>
    <a class="submit link" draggable="false" href={`${base}/sign-in`}>
      SIGN IN TO DEPLOY
    </a>
  {:else}
    <p class="intro">
      Send a compiled script (.wasm, up to {MAX_SCRIPT_BYTES / 1024} KB) straight
      to the lab's queue, and watch its log here.
    </p>

    <form onsubmit={deploy}>
      <label>
        SCRIPT FILE
        <input
          type="file"
          accept=".wasm,application/wasm"
          bind:files
          disabled={running}
        />
      </label>

      <label>
        COMMENT
        <input
          type="text"
          bind:value={comment}
          maxlength={MAX_COMMENT - 1}
          placeholder="optional, shown in the queue"
          autocomplete="off"
          disabled={running}
        />
      </label>

      {#if error}
        <p class="message error" role="alert">{error}</p>
      {/if}

      {#if running}
        <button type="button" class="submit stop" onclick={stopListening}>
          STOP LISTENING
        </button>
      {:else}
        <button type="submit" class="submit">QUEUE SCRIPT</button>
      {/if}
    </form>

    {#if running || lines.length}
      <div class="run-head">
        <h2>LOG</h2>
        <span class="run">RUN {runUuid ?? "…"}</span>
      </div>
      <ol class="console" bind:this={consoleEl} aria-live="polite">
        {#each lines as line, i (i)}
          <li class={line.kind} data-level={line.level}>
            {#if line.level}<span class="level">
                {line.level.toUpperCase()}
              </span>{/if}
            {line.text}
          </li>
        {:else}
          <li class="cloud">Sending…</li>
        {/each}
      </ol>
    {/if}
  {/if}
</AccountPanel>

<style>
  .intro {
    margin: 0 0 1.25rem;
    color: #c9d0db;
    font-size: 0.85rem;
    letter-spacing: 0.02em;
    line-height: 1.5;
    text-shadow: 0 1px 0 #000a;
  }

  /* The link version of the panel's raised button. */
  .link {
    display: block;
    box-sizing: border-box;
    text-align: center;
    text-decoration: none;
    user-select: none;
    -webkit-user-drag: none;
  }

  .submit.stop {
    background: var(--paint-wear), var(--btn-fill);
  }

  input[type="file"] {
    padding: 0.5rem 0.75rem;
    color: #9aa1ab;
    font-size: 0.85rem;
    cursor: pointer;
  }

  /* The browser's CHOOSE FILE button, painted like the panel's raised
     buttons so it stands apart from the "No file chosen" window. */
  input[type="file"]::file-selector-button {
    margin: 0 0.85rem 0 0;
    padding: 0.35rem 0.75rem;
    border: 2px solid var(--btn-edge);
    border-radius: 2px;
    background: var(--paint-wear), var(--btn-fill);
    box-shadow: 3px 3px 0 var(--btn-shadow);
    color: var(--btn-ink);
    font: inherit;
    font-size: 0.8rem;
    letter-spacing: 0.08em;
    cursor: pointer;
  }

  input[type="file"]:hover:not(:disabled)::file-selector-button {
    background: var(--paint-wear), var(--neon);
  }

  input[type="file"]:active:not(:disabled)::file-selector-button {
    transform: translate(3px, 3px);
    box-shadow: 0 0 0 var(--btn-shadow);
  }

  input[type="file"]:disabled {
    opacity: 0.6;
  }

  input[type="file"]:disabled,
  input[type="file"]:disabled::file-selector-button {
    cursor: not-allowed;
  }

  .run-head {
    display: flex;
    justify-content: space-between;
    align-items: baseline;
    gap: 1rem;
    margin: 2rem 0 0.9rem;
  }

  /* Stamped onto the panel, like the account labels. */
  h2,
  .run {
    margin: 0;
    color: #c9d0db;
    font-size: 0.8rem;
    font-weight: normal;
    letter-spacing: 0.12em;
    text-shadow: 0 1px 0 #000a;
  }

  .run {
    font-size: 0.65rem;
    overflow-wrap: anywhere;
    text-align: right;
  }

  /* An inset display window that scrolls, like a terminal. */
  .console {
    list-style: none;
    margin: 0;
    padding: 0.65rem 0.75rem;
    height: 18rem;
    overflow-y: auto;
    border: 1px solid #1c1f24;
    background: #0b0c0f;
    box-shadow: inset 2px 2px 0 #000a;
    font-size: 0.75rem;
    letter-spacing: 0.02em;
    line-height: 1.6;
  }

  .console li {
    color: var(--text);
    overflow-wrap: anywhere;
    white-space: pre-wrap;
  }

  .console li.cloud {
    color: var(--dim);
  }

  .console li.error,
  .console li[data-level="Error"] {
    color: #ff7a7a;
  }

  .console li[data-level="Warn"] {
    color: #ffd36b;
  }

  .level {
    margin-right: 0.5rem;
    opacity: 0.7;
  }

  .loading {
    color: var(--dim);
  }
</style>
