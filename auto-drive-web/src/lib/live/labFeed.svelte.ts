import { getContext, setContext } from 'svelte';
import { endpointRoot } from '../../endpoint';
import type { AutoScriptMetadata } from '../../../../auto-drive-edge/api/auto-drive-edge-protocol/ts/AutoScriptMetadata';

/**
 * A read-only summary of what is happening in the lab right now, for public
 * pages: cars online, the run(s) driving, the queue, and the best recent time.
 *
 * Uses the same endpoints as the dashboard's LiveScripts view:
 *   GET /vehicle/overview         -> { number_plates: string[] }
 *   SSE /autoscript/overview      -> event "overview" { auto_scripts: AutoScriptMetadata[] }
 */

export type FeedConnection = 'connecting' | 'live' | 'offline';

export type DrivingRun = {
  runUuid: string;
  owner: string;
  plate: string | null;
  /** Seconds since the run started, or null if the start time is unknown. */
  elapsedSeconds: number | null;
};

const VEHICLE_POLL_MS = 30_000;

const toMs = (iso: string | null) => (iso ? Date.parse(iso) : NaN);

function isActive(s: AutoScriptMetadata) {
  return typeof s.lifecycle === 'object' && 'Active' in s.lifecycle;
}

function isQueued(s: AutoScriptMetadata) {
  return s.lifecycle === 'NeverStarted';
}

/** A finished, non-DNF time-trial run, in seconds. */
function finishSeconds(s: AutoScriptMetadata): number | null {
  if (s.time_trials_dnf !== false) return null;
  const ms = toMs(s.time_trials_finish_time) - toMs(s.time_trials_start_time);
  return Number.isFinite(ms) && ms > 0 ? ms / 1000 : null;
}

export function createLabFeed() {
  let connection = $state<FeedConnection>('connecting');
  let carsOnline = $state<number | null>(null);
  let scripts = $state<AutoScriptMetadata[] | null>(null);
  let now = $state(Date.now());

  async function loadVehicles() {
    try {
      const res = await fetch(`${endpointRoot()}/vehicle/overview`);
      if (!res.ok) throw new Error(`HTTP ${res.status}`);
      const data: { number_plates?: string[] } = await res.json();
      carsOnline = data.number_plates?.length ?? 0;
    } catch {
      carsOnline = null;
    }
  }

  /** Opens the connections. Returns a cleanup function for onMount. */
  function start() {
    loadVehicles();
    const poll = setInterval(loadVehicles, VEHICLE_POLL_MS);
    const ticker = setInterval(() => (now = Date.now()), 1000);

    const source = new EventSource(`${endpointRoot()}/autoscript/overview`);
    source.onopen = () => (connection = 'live');
    source.onerror = () => (connection = 'offline');
    source.addEventListener('overview', (event: MessageEvent<string>) => {
      try {
        const parsed = JSON.parse(event.data) as { auto_scripts?: unknown };
        if (!Array.isArray(parsed.auto_scripts)) return;
        scripts = parsed.auto_scripts as AutoScriptMetadata[];
        connection = 'live';
      } catch {
        // Ignore one bad message; the next one will refresh everything.
      }
    });

    return () => {
      clearInterval(poll);
      clearInterval(ticker);
      source.close();
    };
  }

  return {
    start,
    get connection() {
      return connection;
    },
    get carsOnline() {
      return carsOnline;
    },
    /** True once the edge has sent script data through the cloud. */
    get edgeReporting() {
      return scripts !== null;
    },
    /**
     * How many runs the lab has started. Run numbers count up from 0, so this
     * is the highest started run number + 1 (still right if old runs drop off
     * the stream).
     */
    get scriptsRan(): number | null {
      if (!scripts) return null;
      let highest = -1;
      for (const s of scripts) {
        if (!isQueued(s)) highest = Math.max(highest, s.run_number ?? -1);
      }
      return highest + 1;
    },
    get queued(): number | null {
      return scripts ? scripts.filter(isQueued).length : null;
    },
    get driving(): DrivingRun[] {
      return (scripts ?? []).filter(isActive).map((s) => {
        const started = toMs(s.time_trials_start_time ?? s.script_start_time);
        return {
          runUuid: s.run_uuid,
          owner: s.owner_name,
          plate: s.vehicle_number_plate,
          elapsedSeconds: Number.isFinite(started)
            ? Math.max(0, (now - started) / 1000)
            : null,
        };
      });
    },
    /** Best finished time among the runs the stream currently holds. */
    get bestRecent(): { seconds: number; owner: string } | null {
      let best: { seconds: number; owner: string } | null = null;
      for (const s of scripts ?? []) {
        const seconds = finishSeconds(s);
        if (seconds !== null && (!best || seconds < best.seconds)) {
          best = { seconds, owner: s.owner_name };
        }
      }
      return best;
    },
  };
}

export type LabFeed = ReturnType<typeof createLabFeed>;

const FEED_KEY = Symbol('lab-feed');

/** Share one feed (one SSE connection) with every page under a layout. */
export function provideLabFeed(feed: LabFeed) {
  setContext(FEED_KEY, feed);
}

export function getLabFeed(): LabFeed {
  const feed = getContext<LabFeed | undefined>(FEED_KEY);
  if (!feed) throw new Error('getLabFeed() used outside a layout that calls provideLabFeed()');
  return feed;
}
