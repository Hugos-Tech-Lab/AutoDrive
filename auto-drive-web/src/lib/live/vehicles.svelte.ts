import { getContext, setContext } from 'svelte';
import { endpointRoot } from '../../endpoint';

/**
 * The vehicles registered with the lab, by number plate, as the cloud reports
 * them. One list is shared by everything under the [locale] layout (see
 * provideVehicleList), so the cloud is polled once.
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

export type VehicleList = ReturnType<typeof createVehicleList>;

const LIST_KEY = Symbol('vehicle-list');

/** Share one vehicle list (one poll of the cloud) with every page under a layout. */
export function provideVehicleList(list: VehicleList) {
  setContext(LIST_KEY, list);
}

export function getVehicleList(): VehicleList {
  const list = getContext<VehicleList | undefined>(LIST_KEY);
  if (!list) throw new Error('getVehicleList() used outside a layout that calls provideVehicleList()');
  return list;
}
