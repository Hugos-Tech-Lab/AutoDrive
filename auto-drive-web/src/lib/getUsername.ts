import type { User } from "@supabase/supabase-js";
import { supabase } from "./supabaseClient";

export const getUsername = async (user: User) => {
  let username = "";
  try {
    const userId = user.id;
    // Renamed from `username:` when this started reading the profile, so
    // older cached display names are not reused.
    const storageKey = `profile-username:${userId}`;
    const cacheDuration = 60 * 60 * 1000; // 1 hour

    const cached = localStorage.getItem(storageKey);

    if (cached !== null) {
      const { username: cachedUsername, timestamp } = JSON.parse(cached);

      if (Date.now() - timestamp < cacheDuration) {
        username = cachedUsername;
        return username;
      }
    }

    username = await getUsernameFromSupabase(user);

    if (username !== null) {
      localStorage.setItem(
        storageKey,
        JSON.stringify({
          username,
          timestamp: Date.now(),
        }),
      );
    }
  } finally {
    //
  }

  return username;
};

/**
 * The username in the player's profile: the name runs are queued under, and
 * what the cloud compares when deciding who may deploy or cancel a run. It
 * can differ from the sign-up `display_name`, which is cleaned up to make it.
 */
export const getUsernameFromSupabase = async (user: User): Promise<string> => {
  const { data } = await supabase
    .from("profiles")
    .select("username")
    .eq("id", user.id)
    .maybeSingle();
  return data?.username ?? user.user_metadata?.display_name;
};