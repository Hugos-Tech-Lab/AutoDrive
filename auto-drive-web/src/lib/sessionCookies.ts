import type { SupportedStorage } from '@supabase/supabase-js';

/**
 * Keeps the Supabase session in cookies instead of localStorage, so the
 * editor (editor.autodrive.hugostechlab.com) shares the sign-in of the main
 * site (autodrive.hugostechlab.com). localStorage is separate for every
 * subdomain; a cookie for `autodrive.hugostechlab.com` is sent to both.
 *
 * The editor has its own copy of this file (auto-drive-editor/src/
 * sessionCookies.js): keep the two the same, or they stop reading each
 * other's session.
 *
 * A session is a few KB of JSON, more than one cookie holds, so each value
 * is base64url encoded and split over `<key>.0`, `<key>.1`, …
 */

/** Room left in a cookie (about 4 KB) for the name and attributes. */
const CHUNK = 3000;
/** Browsers cap cookie lifetime at 400 days. */
const MAX_AGE = 400 * 24 * 60 * 60;
const SITE = 'autodrive.hugostechlab.com';

/** Shared with the editor's subdomain in production; host-only elsewhere (localhost shares across ports anyway). */
function domainAttribute(): string {
  const host = location.hostname;
  return host === SITE || host.endsWith(`.${SITE}`) ? `; Domain=${SITE}` : '';
}

function writeCookie(name: string, value: string, maxAge: number) {
  const secure = location.protocol === 'https:' ? '; Secure' : '';
  document.cookie = `${name}=${value}; Path=/; Max-Age=${maxAge}; SameSite=Lax${domainAttribute()}${secure}`;
}

function readCookies(): Map<string, string> {
  const cookies = new Map<string, string>();
  for (const pair of document.cookie.split('; ')) {
    const eq = pair.indexOf('=');
    if (eq > 0) cookies.set(pair.slice(0, eq), pair.slice(eq + 1));
  }
  return cookies;
}

function toBase64Url(text: string): string {
  const bytes = new TextEncoder().encode(text);
  let binary = '';
  for (const b of bytes) binary += String.fromCharCode(b);
  return btoa(binary).replace(/\+/g, '-').replace(/\//g, '_').replace(/=+$/, '');
}

function fromBase64Url(encoded: string): string {
  const binary = atob(encoded.replace(/-/g, '+').replace(/_/g, '/'));
  return new TextDecoder().decode(Uint8Array.from(binary, (c) => c.charCodeAt(0)));
}

function chunkCount(cookies: Map<string, string>, key: string): number {
  let n = 0;
  while (cookies.has(`${key}.${n}`)) n++;
  return n;
}

function getItem(key: string): string | null {
  const cookies = readCookies();
  const n = chunkCount(cookies, key);
  if (n === 0) return null;
  let encoded = '';
  for (let i = 0; i < n; i++) encoded += cookies.get(`${key}.${i}`);
  try {
    return fromBase64Url(encoded);
  } catch {
    return null;
  }
}

function setItem(key: string, value: string) {
  const old = chunkCount(readCookies(), key);
  const encoded = toBase64Url(value);
  let n = 0;
  for (let i = 0; i < encoded.length; i += CHUNK) {
    writeCookie(`${key}.${n++}`, encoded.slice(i, i + CHUNK), MAX_AGE);
  }
  // Drop chunks left over from a longer value.
  for (let i = n; i < old; i++) writeCookie(`${key}.${i}`, '', 0);
}

function removeItem(key: string) {
  const n = chunkCount(readCookies(), key);
  for (let i = 0; i < n; i++) writeCookie(`${key}.${i}`, '', 0);
}

export const sessionCookies: SupportedStorage = {
  getItem(key) {
    const value = getItem(key);
    if (value !== null) return value;

    // Sessions from before the move to cookies: carry them over once, so
    // nobody is signed out by it.
    const legacy = localStorage.getItem(key);
    if (legacy !== null) {
      setItem(key, legacy);
      localStorage.removeItem(key);
    }
    return legacy;
  },
  setItem,
  removeItem(key) {
    removeItem(key);
    localStorage.removeItem(key);
  },
};
