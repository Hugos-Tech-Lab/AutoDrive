<script lang="ts">
  import { page } from "$app/state";
  import { supabase } from "$lib/supabaseClient";
  import { getAuth } from "$lib/auth.svelte";
  import { formatDate } from "$lib/formatDate";
  import AccountPanel from "$lib/components/Game/Account/AccountPanel.svelte";

  // One key per player (see supabase/migrations/0002_api_keys.sql).
  type ApiKey = {
    id: string;
    prefix: string;
    created_at: string;
    last_used_at: string | null;
  };

  const auth = getAuth();
  const base = $derived(`/${page.params.locale}`);
  const locale = $derived(page.params.locale ?? "eng");

  // undefined while loading, null when the player has no key.
  let key = $state<ApiKey | null | undefined>(undefined);
  let creating = $state(false);
  let error = $state("");

  // The key just made: shown once, until the player dismisses it.
  let newKey = $state<string | null>(null);
  // Hidden behind its prefix until the player presses SHOW.
  let revealed = $state(false);
  let copied = $state(false);
  let copiedTimer: ReturnType<typeof setTimeout> | undefined;

  // Same 12 characters the server stores as the key's prefix.
  const maskedKey = $derived(newKey ? `${newKey.slice(0, 12)}…` : "");

  $effect(() => () => clearTimeout(copiedTimer));

  // REVOKE asks again before deleting.
  let confirming = $state(false);
  let revoking = $state(false);

  const userId = $derived(
    auth.current.status === "AUTHENTICATED"
      ? auth.current.session.user.id
      : null,
  );

  $effect(() => {
    if (userId) loadKey();
    else key = undefined;
  });

  async function loadKey() {
    const { data, error: err } = await supabase
      .from("api_keys")
      .select("id, prefix, created_at, last_used_at")
      .maybeSingle();
    if (err) {
      error = err.message;
      return;
    }
    key = data;
  }

  async function createKey() {
    error = "";
    creating = true;
    try {
      const { data, error: err } = await supabase.rpc("create_api_key");
      if (err) {
        error = err.message;
        return;
      }
      newKey = data as string;
      revealed = false;
      copied = false;
      await loadKey();
    } finally {
      creating = false;
    }
  }

  async function copyKey() {
    if (!newKey) return;
    try {
      await navigator.clipboard.writeText(newKey);
      copied = true;
      clearTimeout(copiedTimer);
      copiedTimer = setTimeout(() => (copied = false), 2000);
    } catch {
      error = "Couldn't copy. Select the key and copy it by hand.";
    }
  }

  async function revoke() {
    if (!key) return;
    if (!confirming) {
      confirming = true;
      return;
    }
    confirming = false;
    revoking = true;
    error = "";
    try {
      const { error: err } = await supabase
        .from("api_keys")
        .delete()
        .eq("id", key.id);
      if (err) {
        error = err.message;
        return;
      }
      newKey = null;
      await loadKey();
    } finally {
      revoking = false;
    }
  }
</script>

<svelte:head>
  <title>API key · AutoDrive</title>
</svelte:head>

<AccountPanel title="API KEY">
  {#if auth.current.status === "LOADING"}
    <p class="loading">…</p>
  {:else if auth.current.status === "GUEST"}
    <p class="intro">An API key allows you to upload scripts to vehicles.</p>
    <a class="submit link" draggable="false" href={`${base}/sign-in`}>
      SIGN IN TO GET A KEY
    </a>
  {:else}
    <p class="intro">
      An API key allows you to upload scripts to vehicles. Anyone with the key
      can upload as you, so keep it secret.
    </p>

    {#if newKey}
      <div class="new-key">
        <p class="message ok" role="status">
          Key created. Copy it now: it won't be shown again.
        </p>
        <output class="key">
          {revealed ? newKey : maskedKey}
        </output>
        <div class="row">
          <button
            type="button"
            class="mini"
            aria-pressed={revealed}
            onclick={() => (revealed = !revealed)}
          >
            {revealed ? "HIDE" : "SHOW"}
          </button>
          <button type="button" class="mini copy" onclick={copyKey}>
            {copied ? "COPIED" : "COPY"}
          </button>
          <button type="button" class="mini" onclick={() => (newKey = null)}>
            DONE
          </button>
        </div>
      </div>
    {/if}

    {#if error}
      <p class="message error" role="alert">{error}</p>
    {/if}

    {#if key === undefined}
      {#if !error}<p class="loading">…</p>{/if}
    {:else if key === null}
      <button
        type="button"
        class="submit"
        disabled={creating}
        onclick={createKey}
      >
        GENERATE KEY
      </button>
    {:else}
      <h2>YOUR KEY</h2>
      <div class="current">
        <div class="key-info">
          <code>{key.prefix}…</code>
          <span class="dates">
            MADE {formatDate(key.created_at, locale)} · USED {key.last_used_at
              ? formatDate(key.last_used_at, locale)
              : "NEVER"}
          </span>
        </div>
        <button
          type="button"
          class="mini"
          class:danger={confirming}
          disabled={revoking}
          onclick={revoke}
          onblur={() => (confirming = false)}
        >
          {confirming ? "SURE?" : "REVOKE"}
        </button>
      </div>
      <p class="hint">Lost it? Revoke it and generate a new one.</p>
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

  .new-key {
    display: flex;
    flex-direction: column;
    gap: 0.6rem;
    margin-bottom: 1.5rem;
  }

  .message.error {
    margin-bottom: 1rem;
  }

  .hint {
    margin: 0.6rem 0 0;
  }

  /* The key in an inset display window. */
  .key {
    display: block;
    padding: 0.65rem 0.75rem;
    border: 1px solid #1c1f24;
    background: #0b0c0f;
    box-shadow: inset 2px 2px 0 #000a;
    color: var(--neon);
    font-size: 0.85rem;
    letter-spacing: 0.04em;
    overflow-wrap: anywhere;
  }

  /* Wide enough for COPIED, so the row doesn't shift when it swaps. */
  .mini.copy {
    min-width: 7.5ch;
  }

  .row {
    display: flex;
    justify-content: flex-end;
    gap: 0.6rem;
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

  /* Stamped onto the panel, like the account labels. */
  h2 {
    margin: 0 0 0.9rem;
    color: #c9d0db;
    font-size: 0.8rem;
    font-weight: normal;
    letter-spacing: 0.12em;
    text-shadow: 0 1px 0 #000a;
  }

  .current {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 0.75rem;
    padding: 0.6rem 0.75rem;
    border: 1px solid #1c1f24;
    background: #0b0c0f;
    box-shadow: inset 2px 2px 0 #000a;
  }

  .key-info {
    display: flex;
    flex-direction: column;
    gap: 0.2rem;
    min-width: 0;
  }

  code {
    color: var(--neon);
    font: inherit;
    font-size: 0.8rem;
  }

  .dates {
    color: #9aa1ab;
    font-size: 0.65rem;
    letter-spacing: 0.08em;
  }

  /* A small raised block, pressed in while held. */
  .mini {
    flex-shrink: 0;
    padding: 2px 6px;
    border: 2px solid var(--btn-edge);
    border-radius: 2px;
    background: var(--paint-wear), var(--btn-fill);
    box-shadow: 2px 2px 0 var(--btn-shadow);
    color: var(--btn-ink);
    font: inherit;
    font-size: 0.7rem;
    letter-spacing: 0.08em;
    text-shadow: none;
    cursor: pointer;
    user-select: none;
  }

  .mini.danger {
    background: var(--paint-wear), var(--neon);
  }

  .mini:active:not(:disabled),
  .mini:disabled {
    transform: translate(2px, 2px);
    box-shadow: 0 0 0 var(--btn-shadow);
  }

  .mini:disabled {
    opacity: 0.6;
    cursor: wait;
  }

  .mini:focus-visible {
    outline: 2px dashed var(--text);
    outline-offset: 3px;
  }

  .loading {
    color: var(--dim);
  }
</style>
