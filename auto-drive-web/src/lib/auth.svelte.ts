import { getContext, setContext } from 'svelte';
import { supabase } from '$lib/supabaseClient';
import { getUsername } from '$lib/getUsername';
import type { AuthSession } from '@supabase/supabase-js';
import { jwtDecode } from 'jwt-decode';

/**
 * Account types. Everyone signs up as a `player`; lab workers are promoted by
 * hand in Supabase (see supabase/migrations/0001_roles.sql).
 */
export type Role = 'player' | 'lab_worker';

export type AuthState =
  | { status: 'LOADING'; session: null; username: null; role: null }
  | { status: 'GUEST'; session: null; username: null; role: null }
  | { status: 'AUTHENTICATED'; session: AuthSession; username: string | null; role: Role };

export type Auth = ReturnType<typeof createAuthState>;

function roleFromToken(accessToken: string): Role {
  try {
    const { user_role } = jwtDecode<{ user_role?: string }>(accessToken);
    return user_role === 'lab_worker' ? 'lab_worker' : 'player';
  } catch {
    return 'player';
  }
}

export function createAuthState() {
  let state = $state<AuthState>({
    status: 'LOADING',
    session: null,
    username: null,
    role: null
  });

  async function updateAuth(session: AuthSession | null) {
    if (!session) {
      state = { status: 'GUEST', session: null, username: null, role: null };
      return;
    }

    const role = roleFromToken(session.access_token);
    const username = await getUsername(session.user);
    state = { status: 'AUTHENTICATED', session, username, role };
  }

  supabase.auth.getSession().then(({ data }) => {
    updateAuth(data.session);
  });

  const { data: { subscription } } = supabase.auth.onAuthStateChange((_event, session) => {
    updateAuth(session);
  });

  return {
    get current() { return state; },
    signOut: () => supabase.auth.signOut(),
    destroy: () => subscription.unsubscribe()
  };
}

/** True when the signed-in user has `role` (lab workers can do everything players can). */
export function hasRole(state: AuthState, role: Role): boolean {
  if (state.status !== 'AUTHENTICATED') return false;
  return role === 'player' || state.role === 'lab_worker';
}

/**
 * Who is looking at the site: a signed-out `guest`, or a signed-in account's
 * role. Pages that differ per person (like HOME) switch on this one value.
 * Null while the session is still loading.
 */
export type Viewer = 'guest' | Role;

export function viewerOf(state: AuthState): Viewer | null {
  if (state.status === 'LOADING') return null;
  if (state.status === 'GUEST') return 'guest';
  return state.role;
}

/**
 * The signed-in session's access token, refreshed first if it has expired,
 * or null when signed out. The cloud accepts it as `Authorization: Bearer`.
 */
export async function currentAccessToken(): Promise<string | null> {
  const { data } = await supabase.auth.getSession();
  return data.session?.access_token ?? null;
}

const AUTH_KEY = Symbol('auth');

/** Call once in a layout, during component init. */
export function provideAuth(auth: Auth) {
  setContext(AUTH_KEY, auth);
}

/** Read the auth state provided by the nearest layout. */
export function getAuth(): Auth {
  const auth = getContext<Auth | undefined>(AUTH_KEY);
  if (!auth) throw new Error('getAuth() used outside a layout that calls provideAuth()');
  return auth;
}
