import goHomeWasmUrl from '$lib/assets/scripts/go-home.wasm?url';
import { endpointRoot } from '../../../../endpoint';
import { enqueueScript } from '../../../autoscript/enqueue';

/**
 * Sends a vehicle home: queues the go-home script with the cloud, then
 * deploys that run onto the vehicle.
 *
 *   POST /autoscript/enqueue  multipart { file, args } -> SSE; event "run_uuid" carries the run
 *   POST /autoscript/run      { run_uuid, number_plate } -> { success, message? }
 *
 * Both need the player's access token: the cloud only deploys a run for its
 * owner (or a lab worker).
 */

/** Stored as the run's comment, so the queue shows what it is (cloud limit: < 50 chars). */
const COMMENT = 'go home';

/** How long to wait for the cloud to report the new run's uuid. */
const ENQUEUE_TIMEOUT_MS = 15_000;

export type GoHomeStep = 'enqueuing' | 'deploying';

export async function sendHome(
  numberPlate: string,
  accessToken: string,
  onStep?: (step: GoHomeStep) => void,
): Promise<void> {
  onStep?.('enqueuing');
  const runUuid = await enqueueGoHome(accessToken);

  onStep?.('deploying');
  const res = await fetch(`${endpointRoot()}/autoscript/run`, {
    method: 'POST',
    headers: {
      'Content-Type': 'application/json',
      Authorization: `Bearer ${accessToken}`,
    },
    body: JSON.stringify({ run_uuid: runUuid, number_plate: numberPlate }),
  });
  const data = await res.json().catch(() => ({}));
  if (!res.ok || !data.success) {
    throw new Error(data.message || `Deploy failed (HTTP ${res.status})`);
  }
}

/** Uploads the script and returns its run uuid, then stops listening. */
async function enqueueGoHome(accessToken: string): Promise<string> {
  const wasm = await fetch(goHomeWasmUrl);
  if (!wasm.ok) throw new Error('Go-home script missing from the site');

  // The reply is a log stream that stays open for the whole run; only the
  // run uuid is needed, so hang up once that arrives.
  const abort = new AbortController();
  const timer = setTimeout(() => abort.abort(), ENQUEUE_TIMEOUT_MS);
  let runUuid = '';

  try {
    await enqueueScript({
      script: new Blob([await wasm.arrayBuffer()], { type: 'application/wasm' }),
      filename: 'go-home.wasm',
      comment: COMMENT,
      accessToken,
      signal: abort.signal,
      onEvent: ({ event, data }) => {
        if (event === 'run_uuid' && data.trim() && !runUuid) {
          runUuid = data.trim();
          abort.abort();
        }
      },
    });
    throw new Error('Cloud closed the stream before giving a run number');
  } catch (err) {
    if (runUuid) return runUuid;
    // Only the timer can have aborted without a run uuid.
    if (abort.signal.aborted) {
      throw new Error('Cloud took too long to queue the script');
    }
    throw err;
  } finally {
    clearTimeout(timer);
    // Hang up on the log stream (no-op if it already ended).
    abort.abort();
  }
}
