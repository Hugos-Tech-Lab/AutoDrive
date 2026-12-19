import { endpointRoot } from '../../endpoint';

/**
 * The vehicles connected to the lab, by number plate.
 * Uses GET /vehicle/overview -> { number_plates: string[] }.
 */

export type VehicleListStatus = 'idle' | 'loading' | 'ready' | 'error';

const POLL_MS = 30_000;

export function createVehicleList() {
  let plates = $state<string[]>([]);
  let status = $state<VehicleListStatus>('idle');

  async function refresh() {
    // Keep showing the last list while refreshing; only the first load shows "loading".
    if (status !== 'ready') status = 'loading';
    try {
      const res = await fetch(`${endpointRoot()}/vehicle/overview`);
      if (!res.ok) throw new Error(`HTTP ${res.status}`);
      const data: { number_plates?: string[] } = await res.json();
      plates = [...(data.number_plates ?? [])].sort();
      status = 'ready';
    } catch {
      status = 'error';
    }
  }

  /** Load now and keep the list fresh. Returns a cleanup function. */
  function watch() {
    refresh();
    const timer = setInterval(refresh, POLL_MS);
    return () => clearInterval(timer);
  }

  return {
    refresh,
    watch,
    get plates() {
      return plates;
    },
    get status() {
      return status;
    },
  };
}
