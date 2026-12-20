<script lang="ts">
  import { goto } from "$app/navigation";
  import { page } from "$app/state";
  import { supabase } from "$lib/supabaseClient";
  import { getAuth } from "$lib/auth.svelte";
  import AccountPanel from "$lib/components/Game/Account/AccountPanel.svelte";

  const auth = getAuth();
  const base = $derived(`/${page.params.locale}`);

  let email = $state("");
  let password = $state("");
  let loading = $state(false);
  let error = $state("");

  // Signed in, either already or just now: go back to the home page.
  $effect(() => {
    if (auth.current.status === "AUTHENTICATED")
      goto(base, { replaceState: true });
  });

  async function signIn(event: SubmitEvent) {
    event.preventDefault();
    loading = true;
    error = "";

    const { error: err } = await supabase.auth.signInWithPassword({
      email,
      password,
    });

    if (err) {
      error =
        err.code === "invalid_credentials"
          ? "Wrong email or password."
          : err.code === "email_not_confirmed"
            ? "Confirm your email first: check your inbox for the link."
            : err.message;
    }
    loading = false;
  }
</script>

<svelte:head>
  <title>Sign in · AutoDrive</title>
</svelte:head>

<AccountPanel title="SIGN IN">
  <form onsubmit={signIn}>
    {#if error}
      <p class="message error" role="alert">{error}</p>
    {/if}

    <label>
      EMAIL
      <input type="email" autocomplete="email" bind:value={email} required />
    </label>

    <label>
      PASSWORD
      <input
        type="password"
        autocomplete="current-password"
        bind:value={password}
        required
      />
    </label>
    <a class="forgot" href={`${base}/sign-in/forgot-password`}>Forgot password?</a>

    <button type="submit" class="submit" disabled={loading}>
      {loading ? "SIGNING IN…" : "SIGN IN"}
    </button>
  </form>

  <p class="switch">
    New here? <a href={`${base}/create-account`}>Create an account</a>
  </p>
</AccountPanel>
