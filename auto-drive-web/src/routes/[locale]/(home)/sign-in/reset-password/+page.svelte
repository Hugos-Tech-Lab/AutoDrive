<script lang="ts">
  import { goto } from "$app/navigation";
  import { page } from "$app/state";
  import { supabase } from "$lib/supabaseClient";
  import { getAuth } from "$lib/auth.svelte";
  import AccountPanel from "$lib/components/Game/Account/AccountPanel.svelte";

  // Same rule as on the create account page.
  const MIN_PASSWORD = 8;

  const auth = getAuth();
  const base = $derived(`/${page.params.locale}`);

  let password = $state("");
  let confirm = $state("");
  let loading = $state(false);
  let error = $state("");

  // The emailed link signs the player in when this page loads. Without a
  // session the link was old, already used, or this page was opened directly.
  const noSession = $derived(auth.current.status === "GUEST");

  async function savePassword(event: SubmitEvent) {
    event.preventDefault();
    error = "";

    if (password.length < MIN_PASSWORD) {
      error = `Password: at least ${MIN_PASSWORD} characters.`;
      return;
    }
    if (password !== confirm) {
      error = "The passwords don't match.";
      return;
    }

    loading = true;
    const { error: err } = await supabase.auth.updateUser({ password });
    loading = false;

    if (err) {
      error =
        err.code === "same_password"
          ? "That's your current password. Pick a new one."
          : err.message;
      return;
    }

    goto(base, { replaceState: true });
  }
</script>

<svelte:head>
  <title>New password · AutoDrive</title>
</svelte:head>

<AccountPanel title="NEW PASSWORD">
  {#if auth.current.status === "LOADING"}
    <p class="message" role="status">Checking your link…</p>
  {:else if noSession}
    <p class="message error" role="alert">
      This reset link has expired or was already used. Ask for a new one.
    </p>
    <p class="switch">
      <a href={`${base}/sign-in/forgot-password`}>Send a new link</a>
    </p>
  {:else}
    <form onsubmit={savePassword}>
      {#if error}
        <p class="message error" role="alert">{error}</p>
      {/if}

      <label>
        NEW PASSWORD
        <input
          type="password"
          autocomplete="new-password"
          bind:value={password}
          minlength={MIN_PASSWORD}
          required
        />
        <span class="hint">At least {MIN_PASSWORD} characters</span>
      </label>

      <label>
        CONFIRM PASSWORD
        <input
          type="password"
          autocomplete="new-password"
          bind:value={confirm}
          required
        />
      </label>

      <button type="submit" class="submit" disabled={loading}>
        {loading ? "SAVING…" : "SAVE PASSWORD"}
      </button>
    </form>
  {/if}
</AccountPanel>
