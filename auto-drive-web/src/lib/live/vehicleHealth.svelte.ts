import { getContext, setContext } from 'svelte';
import { endpointRoot } from '../../endpoint';
import type { VehicleHealth } from '../../../../auto-drive-edge/api/auto-drive-edge-protocol/ts/VehicleHealth';
import type { VehicleHealthInfo } from '../../../../auto-drive-edge/api/auto-drive-edge-protocol/ts/VehicleHealthInfo';

/**
 * Whether each vehicle is connected to the edge, and how its MCUs are doing.
 *
 * Uses SSE /vehicle/health -> event "status": VehicleHealth[] (every vehicle,
 * each time one changes; empty until the edge has reported).
 */

/**
 * unknown:      the stream is down, so the last report can't be trusted
 * pending:      no report for this vehicle yet
 * disconnected: the edge has no connection to the vehicle
 * connected:    `info` is null until the vehicle has sent its health
 */
export type PlateHealth =
  | { state: 'unknown' | 'pending' | 'disconnected' }
  | { state: 'connected'; info: VehicleHealthInfo | null };

export function createVehicleHealthFeed() {
  let offline = $state(false);
  let healths = $state<VehicleHealth[]>([]);

  /** Opens the connection. Returns a cleanup function for onMount. */
  function start() {
    const source = new EventSource(`${endpointRoot()}/vehicle/health`);
    source.onopen = () => (offline = false);
    source.onerror = () => (offline = true);
    source.addEventListener('status', (event: MessageEvent<string>) => {
      try {
        const parsed: unknown = JSON.parse(event.data);
        if (Array.isArray(parsed)) healths = parsed as VehicleHealth[];
      } catch {
        // Ignore one bad message; the next one will refresh everything.
      }
    });
    return () => source.close();
  }

  function of(plate: string): PlateHealth {
    if (offline) return { state: 'unknown' };
    const status = healths.find((h) => h.number_plate === plate)?.health_status;
    if (!status) return { state: 'pending' };
    // The only plain string is "Disconnected". Comparing with it would make
    // wuchale treat it as text to translate, which would break the check.
    if (typeof status === 'string') return { state: 'disconnected' };
    return { state: 'connected', info: status.HealthInfo.health_info };
  }

  return { start, of };
}

export type VehicleHealthFeed = ReturnType<typeof createVehicleHealthFeed>;

const HEALTH_KEY = Symbol('vehicle-health');

/** Share one health feed (one SSE connection) with every page under a layout. */
export function provideVehicleHealth(feed: VehicleHealthFeed) {
  setContext(HEALTH_KEY, feed);
}

export function getVehicleHealth(): VehicleHealthFeed {
  const feed = getContext<VehicleHealthFeed | undefined>(HEALTH_KEY);
  if (!feed) throw new Error('getVehicleHealth() used outside a layout that calls provideVehicleHealth()');
  return feed;
}
