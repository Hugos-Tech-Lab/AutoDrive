import { endpointRoot } from "../../endpoint";
import { currentAccessToken } from "$lib/auth.svelte";

export type StreamToken = {
  /** Takes the place of the stream's id in the player's URL. */
  token: string;
  /** Unix time in seconds. */
  expires_at: number;
};

export async function fetchStreamToken(
  signal: AbortSignal,
): Promise<StreamToken> {
  const accessToken = await currentAccessToken();
  const res = await fetch(`${endpointRoot()}/stream/token`, {
    headers: { Authorization: `Bearer ${accessToken}` },
    signal,
  });
  if (!res.ok) throw new Error(`Stream token failed (HTTP ${res.status})`);
  return (await res.json()) as StreamToken;
}
