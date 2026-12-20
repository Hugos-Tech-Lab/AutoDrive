import { getContext, setContext } from 'svelte';

/**
 * A series is a line of cars that share hardware and firmware. The site
 * shows one series at a time: the one picked in the top bar. One choice is
 * shared by everything under the [locale] layout (see provideSeries), so
 * every tab shows the same series.
 */

export type Series = { id: string; name: string };

// Hardcoded until the cloud lists series. Names are product names, so they
// aren't translated.
export const ALL_SERIES: readonly Series[] = [
  // @wc-ignore
  { id: 'the-beginner-car', name: 'The Beginner Car' },
];

/**
 * The series a vehicle belongs to. The cloud doesn't report this yet, and
 * every car in the lab is a Beginner Car, so for now that's the answer for
 * every plate.
 */
export function seriesOfVehicle(_plate: string): Series['id'] {
  return 'the-beginner-car';
}

export function createSeriesState() {
  let currentId = $state(ALL_SERIES[0].id);
  const current = $derived(ALL_SERIES.find((s) => s.id === currentId) ?? ALL_SERIES[0]);

  return {
    get all() {
      return ALL_SERIES;
    },
    get current(): Series {
      return current;
    },
    select(id: Series['id']) {
      if (ALL_SERIES.some((s) => s.id === id)) currentId = id;
    },
  };
}

export type SeriesState = ReturnType<typeof createSeriesState>;

const SERIES_KEY = Symbol('series');

/** Share the chosen series with every page under a layout. */
export function provideSeries(series: SeriesState) {
  setContext(SERIES_KEY, series);
}

export function getSeries(): SeriesState {
  const series = getContext<SeriesState | undefined>(SERIES_KEY);
  if (!series) throw new Error('getSeries() used outside a layout that calls provideSeries()');
  return series;
}
