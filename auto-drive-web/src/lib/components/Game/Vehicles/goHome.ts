import goHomeWasmUrl from '$lib/assets/scripts/go-home.wasm?url';
import { endpointRoot } from '../../../../endpoint';

/**
 * Sends a vehicle home: queues the go-home script with the cloud, then
 * deploys that run onto the vehicle.
 *
 *   POST /autoscript/enqueue  multipart { file, args } -> SSE; event "run_uuid" carries the run
 *   POST /autoscript/run      { run_uuid, number_plate } -> { success, message? }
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
    headers: { 'Content-Type': 'application/json' },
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

  const form = new FormData();
  form.append(
    'file',
    new Blob([await wasm.arrayBuffer()], { type: 'application/wasm' }),
    'go-home.wasm',
  );
  form.append('args', COMMENT);

  // The reply is a log stream that stays open for the whole run; only the
  // run uuid is needed, so stop reading (and close it) once that arrives.
  const abort = new AbortController();
  const timer = setTimeout(() => abort.abort(), ENQUEUE_TIMEOUT_MS);

  try {
    const res = await fetch(`${endpointRoot()}/autoscript/enqueue`, {
      method: 'POST',
      headers: { Authorization: `Bearer ${accessToken}` },
      body: form,
      signal: abort.signal,
    });
    if (!res.ok || !res.body) {
      const text = await res.text().catch(() => '');
      throw new Error(text || `Enqueue failed (HTTP ${res.status})`);
    }

    const reader = res.body.pipeThrough(new TextDecoderStream()).getReader();
    let buffer = '';
    let event = '';
    for (;;) {
      const { value, done } = await reader.read();
      if (done) break;
      buffer += value;

      let nl: number;
      while ((nl = buffer.indexOf('\n')) >= 0) {
        const line = buffer.slice(0, nl).replace(/\r$/, '');
        buffer = buffer.slice(nl + 1);

        if (line.startsWith('event:')) event = line.slice(6).trim();
        else if (line.startsWith('data:') && event === 'run_uuid') {
          const uuid = line.slice(5).trim();
          if (uuid) return uuid;
        } else if (line === '') event = '';
      }
    }
    throw new Error('Cloud closed the stream before giving a run number');
  } catch (err) {
    // Only the timer can have aborted by now (finally hasn't run yet).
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
