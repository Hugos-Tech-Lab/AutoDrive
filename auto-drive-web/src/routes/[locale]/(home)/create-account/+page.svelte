<script lang="ts">
  import { goto } from "$app/navigation";
  import { page } from "$app/state";
  import { supabase } from "$lib/supabaseClient";
  import { getAuth } from "$lib/auth.svelte";
  import AccountPanel from "$lib/components/Game/Account/AccountPanel.svelte";

  // Must match the check in supabase/migrations/0001_roles.sql.
  const USERNAME = /^[A-Za-z0-9_]{3,20}$/;
  const MIN_PASSWORD = 8;

  const auth = getAuth();
  const base = $derived(`/${page.params.locale}`);

  let username = $state("");
  let email = $state("");
  let password = $state("");
  let loading = $state(false);
  let error = $state("");
  let checkEmail = $state(false);

  // Signed in straight away (email confirmation off): go to the home page.
  $effect(() => {
    if (auth.current.status === "AUTHENTICATED")
      goto(base, { replaceState: true });
  });

  /** False if the name is taken; true if free or if the check could not run. */
  async function usernameFree(name: string): Promise<boolean> {
    const pattern = name.replace(/_/g, "\\_"); // "_" is a wildcard in ILIKE
    const { data, error: err } = await supabase
      .from("profiles")
      .select("id")
      .ilike("username", pattern)
      .limit(1);
    if (err) return true; // The database trigger still enforces uniqueness.
    return data.length === 0;
  }

  async function createAccount(event: SubmitEvent) {
    event.preventDefault();
    error = "";

    if (!USERNAME.test(username)) {
      error = "Username: 3 to 20 letters, numbers or underscores.";
      return;
    }
    if (password.length < MIN_PASSWORD) {
      error = `Password: at least ${MIN_PASSWORD} characters.`;
      return;
    }

    loading = true;
    try {
      if (!(await usernameFree(username))) {
        error = `"${username}" is already taken. Try another username.`;
        return;
      }

      const { data, error: err } = await supabase.auth.signUp({
        email,
        password,
        options: {
          data: { display_name: username },
          emailRedirectTo: `${location.origin}${base}`,
        },
      });

      if (err) {
        // The profile trigger fails when the username was taken in the meantime.
        error = /database error/i.test(err.message)
          ? `"${username}" is already taken. Try another username.`
          : err.code === "user_already_exists"
            ? "An account with this email already exists. Sign in instead."
            : err.message;
        return;
      }

      if (!data.session) checkEmail = true;
    } finally {
      loading = false;
    }
  }
</script>

<svelte:head>
  <title>Create account · AutoDrive</title>
</svelte:head>

<AccountPanel title="CREATE ACCOUNT">
  {#if checkEmail}
    <p class="message ok" role="status">
      Almost there. We sent a confirmation link to {email}. Open it to start
      playing.
    </p>
    <p class="switch">
      Confirmed? <a href={`${base}/sign-in`}>Sign in</a>
    </p>
  {:else}
    <form onsubmit={createAccount}>
      {#if error}
        <p class="message error" role="alert">{error}</p>
      {/if}

      <label>
        USERNAME
        <input
          type="text"
          autocomplete="username"
          bind:value={username}
          maxlength="20"
          required
        />
        <span class="hint">Shown on the leaderboard. Letters, numbers, _</span>
      </label>

      <label>
        EMAIL
        <input type="email" autocomplete="email" bind:value={email} required />
      </label>

      <label>
        PASSWORD
        <input
          type="password"
          autocomplete="new-password"
          bind:value={password}
          minlength={MIN_PASSWORD}
          required
        />
        <span class="hint">At least {MIN_PASSWORD} characters</span>
      </label>

      <button type="submit" class="submit" disabled={loading}>
        {loading ? "CREATING…" : "CREATE ACCOUNT"}
      </button>
    </form>

    <p class="switch">
      Already playing? <a href={`${base}/sign-in`}>Sign in</a>
    </p>
  {/if}
</AccountPanel>
