<script lang="ts">
  import { goto } from "$app/navigation";
  import { page } from "$app/state";
  import { getAuth } from "$lib/auth.svelte";
  import AccountPanel from "$lib/components/Game/Account/AccountPanel.svelte";

  const auth = getAuth();
  const base = $derived(`/${page.params.locale}`);

  let signingOut = $state(false);
  let showEmail = $state(false);

  $effect(() => {
    if (auth.current.status === "GUEST" && !signingOut) {
      goto(`${base}/sign-in`, { replaceState: true });
    }
  });

  async function signOut() {
    signingOut = true;
    await auth.signOut();
    goto(base);
  }

  const since = $derived(
    auth.current.status === "AUTHENTICATED"
      ? new Date(auth.current.session.user.created_at).toLocaleDateString(
          page.params.locale === "cze"
            ? "cs"
            : page.params.locale === "ukr"
              ? "uk"
              : "en",
        )
      : "",
  );
</script>

<svelte:head>
  <title>Account · AutoDrive</title>
</svelte:head>

<AccountPanel title="ACCOUNT">
  {#if auth.current.status === "AUTHENTICATED"}
    <dl>
      <div>
        <dt>USERNAME</dt>
        <dd>{auth.current.username ?? "--"}</dd>
      </div>
      <div class="email-row">
        <dt>EMAIL</dt>
        <dd>
          <!-- Hidden until asked for, in case someone is watching the screen.
               Shown, it gets a line of its own and can only break after
               the @. -->
          {#if showEmail}
            {@const [name, domain] = (auth.current.session.user.email ?? "").split("@")}
            <span class="address">{name}@<wbr />{domain}</span>
          {:else}
            <span class="masked" aria-label="Hidden">•••</span>
          {/if}
          <button
            type="button"
            class="mini"
            aria-pressed={showEmail}
            onclick={() => (showEmail = !showEmail)}
          >
            {showEmail ? "HIDE" : "SHOW"}
          </button>
        </dd>
      </div>
      <div>
        <dt>ROLE</dt>
        <dd>
          {#if auth.current.role === "lab_worker"}
            <span class="role lab">LAB WORKER</span>
          {:else}
            <span class="role">PLAYER</span>
          {/if}
        </dd>
      </div>
      <div>
        <dt>PLAYING SINCE</dt>
        <dd>{since}</dd>
      </div>
    </dl>

    <div class="actions">
      <a
        class="submit secondary"
        draggable="false"
        href={`${base}/account/change-password`}
      >
        CHANGE PASSWORD
      </a>
      <button
        type="button"
        class="submit"
        onclick={signOut}
        disabled={signingOut}
      >
        SIGN OUT
      </button>
    </div>
  {:else}
    <p class="loading">…</p>
  {/if}
</AccountPanel>

<style>
  dl {
    margin: 0 0 1.5rem;
    display: grid;
    gap: 0.9rem;
  }

  dl div {
    display: flex;
    justify-content: space-between;
    gap: 1rem;
    align-items: baseline;
  }

  /* Stamped onto the panel, like the form labels. */
  dt {
    color: #c9d0db;
    font-size: 0.8rem;
    letter-spacing: 0.12em;
    text-shadow: 0 1px 0 #000a;
  }

  dd {
    margin: 0;
    color: #fff;
    text-align: right;
    overflow-wrap: anywhere;
    text-shadow: 0 1px 0 #000a;
  }

  /* EMAIL and the SHOW button share the top line (with the dots while
     hidden); the shown address takes the full width of the line below. */
  dl div.email-row {
    display: grid;
    grid-template-columns: 1fr auto auto;
    align-items: center;
    gap: 0.4rem 0.6rem;
  }

  .email-row dd {
    display: contents;
  }

  .email-row .mini {
    grid-column: 3;
    grid-row: 1;
  }

  .address {
    grid-column: 1 / -1;
    grid-row: 2;
    color: #fff;
    text-align: right;
    overflow-wrap: normal;
  }

  .masked {
    letter-spacing: 0.1em;
  }

  /* A small raised block, pressed in while held. */
  .mini {
    flex-shrink: 0;
    padding: 2px 6px;
    border: 2px solid var(--btn-edge);
    border-radius: 2px;
    background: var(--btn-fill);
    box-shadow: 2px 2px 0 var(--btn-shadow);
    color: var(--btn-ink);
    font: inherit;
    font-size: 0.7rem;
    letter-spacing: 0.08em;
    text-shadow: none;
    cursor: pointer;
    user-select: none;
  }

  .mini:active {
    transform: translate(2px, 2px);
    box-shadow: 0 0 0 var(--btn-shadow);
  }

  .mini:focus-visible {
    outline: 2px dashed var(--text);
    outline-offset: 3px;
  }

  .actions {
    display: flex;
    flex-direction: column;
    gap: 0.75rem;
  }

  /* The link version of the panel's raised button, in the light colour. */
  .actions .secondary {
    display: block;
    box-sizing: border-box;
    background: var(--btn-fill);
    text-align: center;
    text-decoration: none;
    user-select: none;
    -webkit-user-drag: none;
  }

  .role {
    padding: 0.1rem 0.5rem;
    border: 1px solid var(--line);
    font-size: 0.85rem;
  }

  .role.lab {
    border-color: var(--accent);
    color: var(--accent);
  }

  .loading {
    color: var(--dim);
  }
</style>
