// Protocol values are compared here, so nothing may be translated.
// @wc-ignore-file
import { getContext, setContext } from 'svelte';
import { currentAccessToken } from '$lib/auth.svelte';
import {
  deployRun,
  enqueueGoHome,
  GO_HOME_COMMENT,
} from '$lib/components/Game/Vehicles/goHome';
import type { AutoScriptMetadata } from '../../../../auto-drive-edge/api/auto-drive-edge-protocol/ts/AutoScriptMetadata';
import { endpointRoot } from '../../endpoint';
import type { LabFeed } from './labFeed.svelte';

/**
 * Lab workers' auto deploy: works through the queue on one vehicle, oldest
 * run first, sending the vehicle home after every script.
 *
 * It runs entirely in this tab, so it ends when the tab closes or reloads.
 * It never retries a failure by itself: it switches off and says why, so a
 * car that needs a person isn't driven any further.
 */

export type AutoDeployStep =
  | { kind: 'waiting' }
  | { kind: 'homing' }
  | { kind: 'deploying'; run: number }
  | { kind: 'driving'; run: number };

/** How long a deployed run may take to show up as started. */
const START_TIMEOUT_MS = 15_000;

type Ending = 'finished' | 'stopped' | 'cancelled' | 'reverted' | 'gone';

export function createAutoDeploy(feed: LabFeed) {
  let plate = $state<string | null>(null);
  let step = $state<AutoDeployStep>({ kind: 'waiting' });
  let error = $state<{ plate: string; message: string } | null>(null);
  let abort: AbortController | null = null;

  const find = (runUuid: string) => feed.scripts?.find((s) => s.run_uuid === runUuid);

  // The edge drives one run at a time in the whole lab, and doesn't report
  // which vehicle a run is on, so any active run means "not now".
  const idle = () =>
    feed.connection === 'live' && feed.scripts !== null && feed.driving.length === 0;

  /** The oldest queued script. Go-home runs are someone's button press, not a script. */
  function nextQueued(): AutoScriptMetadata | undefined {
    return (feed.scripts ?? [])
      .filter((s) => s.lifecycle === 'NeverStarted' && s.owner_comment !== GO_HOME_COMMENT)
      .sort((a, b) => a.run_number - b.run_number)[0];
  }

  /**
   * Resolves once `check` returns a value, re-checking whenever the feed
   * changes. Not a polling timer: browsers slow those down in hidden tabs.
   * Resolves to null on timeout, rejects when `signal` aborts.
   */
  function waitFor<T>(
    check: () => T | undefined,
    signal: AbortSignal,
    timeoutMs?: number,
  ): Promise<T | null> {
    return new Promise((resolve, reject) => {
      if (signal.aborted) return reject(signal.reason);
      const cleanup = () => {
        clearTimeout(timer);
        signal.removeEventListener('abort', onAbort);
        // Later, as this may be running inside the effect itself.
        queueMicrotask(() => stopWatching());
      };
      const onAbort = () => {
        cleanup();
        reject(signal.reason);
      };
      const timer =
        timeoutMs === undefined
          ? undefined
          : setTimeout(() => {
              cleanup();
              resolve(null);
            }, timeoutMs);
      signal.addEventListener('abort', onAbort);
      const stopWatching = $effect.root(() => {
        $effect(() => {
          const value = check();
          if (value === undefined) return;
          cleanup();
          resolve(value);
        });
      });
    });
  }

  async function token(): Promise<string> {
    const accessToken = await currentAccessToken();
    if (!accessToken) throw new Error('Sign in first');
    return accessToken;
  }

  /** Deploys a run and waits until the feed shows it started; false if it never does. */
  async function launch(runUuid: string, target: string, signal: AbortSignal) {
    await deployRun(runUuid, target, await token());
    const started = await waitFor(
      () => {
        const lifecycle = find(runUuid)?.lifecycle;
        return lifecycle && lifecycle !== 'NeverStarted' ? true : undefined;
      },
      signal,
      START_TIMEOUT_MS,
    );
    return started === true;
  }

  /** Waits for a started run to end, and says how it did. */
  async function ending(runUuid: string, signal: AbortSignal): Promise<Ending> {
    let cancelled = false;
    const result = await waitFor((): Ending | undefined => {
      const lifecycle = find(runUuid)?.lifecycle;
      if (!lifecycle) return 'gone';
      // The edge puts a run back in the queue if it couldn't reach the car.
      if (lifecycle === 'NeverStarted') return 'reverted';
      if ('Active' in lifecycle) {
        // A cancelled run ends as a normal ScriptEnd, so remember this.
        if (lifecycle.Active === 'Cancelling') cancelled = true;
        return undefined;
      }
      if (cancelled || lifecycle.Stopped === 'HttpCancel') return 'cancelled';
      return lifecycle.Stopped === 'ScriptEnd' ? 'finished' : 'stopped';
    }, signal);
    return result ?? 'gone';
  }

  /** Takes a go-home run that never started back out of the queue. */
  async function discard(runUuid: string) {
    try {
      await fetch(`${endpointRoot()}/autoscript/cancel`, {
        method: 'POST',
        headers: {
          'Content-Type': 'application/json',
          Authorization: `Bearer ${await token()}`,
        },
        body: JSON.stringify({ run_uuid: runUuid }),
      });
    } catch {
      // Only tidying up: nextQueued() skips it anyway.
    }
  }

  /** Sends the vehicle home. False if another run got in first. */
  async function home(target: string, signal: AbortSignal): Promise<boolean> {
    const runUuid = await enqueueGoHome(await token());
    let started = false;
    try {
      started = await launch(runUuid, target, signal);
    } finally {
      if (!started && !signal.aborted) await discard(runUuid);
    }
    if (!started) {
      if (feed.driving.length) return false;
      throw new Error(`${target} did not start going home. Is it connected?`);
    }

    const end = await ending(runUuid, signal);
    if (end !== 'finished') throw new Error(`${target} did not get home (${end})`);
    return true;
  }

  async function work(target: string, signal: AbortSignal) {
    for (;;) {
      step = { kind: 'waiting' };
      await waitFor(() => (idle() && nextQueued() ? true : undefined), signal);

      // Look again: things may have changed since the wait resolved.
      signal.throwIfAborted();
      const next = nextQueued();
      if (!next || !idle()) continue;

      step = { kind: 'deploying', run: next.run_number };
      if (!(await launch(next.run_uuid, target, signal))) {
        // Taken out of the queue, or beaten by another run: carry on.
        if (feed.driving.length || !find(next.run_uuid)) continue;
        throw new Error(`Run ${next.run_number} did not start on ${target}`);
      }

      step = { kind: 'driving', run: next.run_number };
      if ((await ending(next.run_uuid, signal)) === 'reverted') {
        throw new Error(`Run ${next.run_number} could not be sent to ${target}`);
      }

      // Home again, even if the queue is empty. If another run gets in first,
      // let it end and then try again.
      step = { kind: 'homing' };
      do {
        await waitFor(() => (idle() ? true : undefined), signal);
      } while (!(await home(target, signal)));
    }
  }

  /** Switches off. A run that is already driving carries on. */
  function stop() {
    abort?.abort();
    abort = null;
    plate = null;
    error = null;
  }

  /** Switches on for one vehicle, moving over from any other. */
  function start(target: string) {
    stop();
    const mine = new AbortController();
    abort = mine;
    plate = target;
    work(target, mine.signal).catch((err) => {
      if (mine.signal.aborted) return;
      stop();
      error = {
        plate: target,
        message:
          err instanceof TypeError
            ? 'network error'
            : err instanceof Error
              ? err.message
              : 'failed',
      };
    });
  }

  return {
    start,
    stop,
    /** The vehicle being deployed to, or null when off. */
    get plate() {
      return plate;
    },
    get step() {
      return step;
    },
    /** Why it switched itself off, if it did. */
    get error() {
      return error;
    },
  };
}

export type AutoDeploy = ReturnType<typeof createAutoDeploy>;

const AUTO_KEY = Symbol('auto-deploy');

/** Share one auto deploy with every page under a layout. */
export function provideAutoDeploy(auto: AutoDeploy) {
  setContext(AUTO_KEY, auto);
}

export function getAutoDeploy(): AutoDeploy {
  const auto = getContext<AutoDeploy | undefined>(AUTO_KEY);
  if (!auto) throw new Error('getAutoDeploy() used outside a layout that calls provideAutoDeploy()');
  return auto;
}
