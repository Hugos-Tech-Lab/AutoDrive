<script lang="ts">
  import { page } from "$app/state";
  import { supabase } from "$lib/supabaseClient";
  import AccountPanel from "$lib/components/Game/Account/AccountPanel.svelte";

  const base = $derived(`/${page.params.locale}`);

  let email = $state("");
  let loading = $state(false);
  let error = $state("");
  let sent = $state(false);

  async function sendLink(event: SubmitEvent) {
    event.preventDefault();
    loading = true;
    error = "";

    // The link signs the player in on the reset page, where they pick a new
    // password. Supabase only redirects to URLs in its allow list.
    const { error: err } = await supabase.auth.resetPasswordForEmail(email, {
      redirectTo: `${location.origin}${base}/sign-in/reset-password`,
    });

    if (err) error = err.message;
    else sent = true;
    loading = false;
  }
</script>

<svelte:head>
  <title>Forgot password · AutoDrive</title>
</svelte:head>

<AccountPanel title="FORGOT PASSWORD">
  {#if sent}
    <!-- Same message whether or not the account exists, so the form can't
         be used to find out who has one. -->
    <p class="message ok" role="status">
      If an account uses {email}, a reset link is on its way. Open it to pick
      a new password.
    </p>
  {:else}
    <form onsubmit={sendLink}>
      {#if error}
        <p class="message error" role="alert">{error}</p>
      {/if}

      <label>
        EMAIL
        <input type="email" autocomplete="email" bind:value={email} required />
        <span class="hint">We'll email you a link to reset your password</span>
      </label>

      <button type="submit" class="submit" disabled={loading}>
        {loading ? "SENDING…" : "SEND RESET LINK"}
      </button>
    </form>
  {/if}

  <p class="switch">
    Remembered it? <a href={`${base}/sign-in`}>Sign in</a>
  </p>
</AccountPanel>
