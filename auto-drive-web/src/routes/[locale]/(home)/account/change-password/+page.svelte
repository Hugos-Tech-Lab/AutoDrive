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

  let current = $state("");
  let password = $state("");
  let confirm = $state("");
  let loading = $state(false);
  let error = $state("");
  let done = $state(false);

  $effect(() => {
    if (auth.current.status === "GUEST")
      goto(`${base}/sign-in`, { replaceState: true });
  });

  async function changePassword(event: SubmitEvent) {
    event.preventDefault();
    error = "";
    if (auth.current.status !== "AUTHENTICATED") return;

    if (password.length < MIN_PASSWORD) {
      error = `New password: at least ${MIN_PASSWORD} characters.`;
      return;
    }
    if (password !== confirm) {
      error = "The new passwords don't match.";
      return;
    }

    loading = true;
    try {
      // Check the current password first, so someone at an unattended,
      // signed-in computer can't change it.
      const { error: wrong } = await supabase.auth.signInWithPassword({
        email: auth.current.session.user.email ?? "",
        password: current,
      });
      if (wrong) {
        error =
          wrong.code === "invalid_credentials"
            ? "Your current password is wrong."
            : wrong.message;
        return;
      }

      const { error: err } = await supabase.auth.updateUser({ password });
      if (err) {
        error =
          err.code === "same_password"
            ? "That's your current password. Pick a new one."
            : err.message;
        return;
      }

      done = true;
    } finally {
      loading = false;
    }
  }
</script>

<svelte:head>
  <title>Change password · AutoDrive</title>
</svelte:head>

<AccountPanel title="CHANGE PASSWORD">
  {#if done}
    <p class="message ok" role="status">
      Password changed. Use the new one next time you sign in.
    </p>
  {:else}
    <form onsubmit={changePassword}>
      {#if error}
        <p class="message error" role="alert">{error}</p>
      {/if}

      <label>
        CURRENT PASSWORD
        <input
          type="password"
          autocomplete="current-password"
          bind:value={current}
          required
        />
      </label>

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
        CONFIRM NEW PASSWORD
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

  <p class="switch">
    <a href={`${base}/account`}>Back to account</a>
  </p>
</AccountPanel>
