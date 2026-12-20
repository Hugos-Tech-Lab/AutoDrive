import { createClient } from "@supabase/supabase-js";
import { sessionCookies } from "./sessionCookies.js";

/**
 * The editor uses the sign-in of the main site: the session is kept in
 * cookies both sites read (see sessionCookies.js). Sign in, out or up there.
 */
export const SIGN_IN_URL = "https://autodrive.hugostechlab.com/eng/sign-in";

// Public values (the same as the main site's VITE_SUPABASE_URL and
// VITE_SUPABASE_PUBLISHABLE_KEY): they only identify the project.
const SUPABASE_URL = "https://zldybjfuxctpqpdbekak.supabase.co";
const SUPABASE_PUBLISHABLE_KEY = "sb_publishable_HxxjKigzAOHgS_oTfgEQDw_52iMN42G";

const supabase = createClient(SUPABASE_URL, SUPABASE_PUBLISHABLE_KEY, {
  auth: { storage: sessionCookies, detectSessionInUrl: false },
});

/**
 * The signed-in player's access token, refreshed first if it has expired,
 * or null when nobody is signed in on the main site. The cloud accepts it as
 * `Authorization: Bearer`.
 */
export async function accessToken() {
  const { data } = await supabase.auth.getSession();
  return data.session?.access_token ?? null;
}
