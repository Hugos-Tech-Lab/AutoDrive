import { endpointRoot } from "../../endpoint";
import { currentAccessToken } from "$lib/auth.svelte";

export type StreamToken = {
  /** Takes the place of the stream's id in the player's URL. */
  token: string;
  /** Unix time in seconds. */
  expires_at: number;
};

/** Where Cloudflare serves the stream that a token opens. */
export function streamUrl(token: string): string {
  return `https://customer-gjcik9tdue37fy30.cloudflarestream.com/${token}`;
}

/**
 * Whether the camera is streaming right now; null if Cloudflare didn't say.
 *
 * Asks to play the stream over WebRTC, as the player does: Cloudflare answers
 * 409 while there is no broadcast. The player only retries on that, forever,
 * and doesn't tell the page.
 */
export async function fetchStreamLive(
  token: string,
  signal: AbortSignal,
): Promise<boolean | null> {
  let peer: RTCPeerConnection | undefined;
  try {
    peer = new RTCPeerConnection();
    peer.addTransceiver("video", { direction: "recvonly" });
    peer.addTransceiver("audio", { direction: "recvonly" });
    const offer = await peer.createOffer();
    const res = await fetch(`${streamUrl(token)}/webRTC/play`, {
      method: "POST",
      headers: { "Content-Type": "application/sdp" },
      body: offer.sdp,
      signal: AbortSignal.any([signal, AbortSignal.timeout(5_000)]),
    });
    if (res.status === 409) return false;
    // 406 is an offer in return, so there is a broadcast too.
    if (!res.ok && res.status !== 406) return null;
    // Only the answer was wanted: give the session back.
    const session = res.headers.get("Location");
    if (session) {
      fetch(new URL(session, res.url), { method: "DELETE" }).catch(() => {});
    }
    return true;
  } catch {
    return null;
  } finally {
    peer?.close();
  }
}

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
