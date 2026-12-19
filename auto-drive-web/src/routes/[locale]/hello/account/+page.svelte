<script lang="ts">
  import { goto } from "$app/navigation";
  import { page } from "$app/state";
  import { getAuth } from "$lib/auth.svelte";
  import AccountPanel from "$lib/components/Game/Account/AccountPanel.svelte";

  const auth = getAuth();
  const base = $derived(`/${page.params.locale}/hello`);

  let signingOut = $state(false);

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
          page.params.locale === "cze" ? "cs" : page.params.locale === "ukr" ? "uk" : "en",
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
      <div>
        <dt>EMAIL</dt>
        <dd>{auth.current.session.user.email}</dd>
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

    <button type="button" class="submit" onclick={signOut} disabled={signingOut}>
      SIGN OUT
    </button>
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

  dt {
    color: var(--dim);
    font-size: 0.8rem;
  }

  dd {
    margin: 0;
    color: var(--text);
    text-align: right;
    overflow-wrap: anywhere;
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
