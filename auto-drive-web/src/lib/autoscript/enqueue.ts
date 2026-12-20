import { endpointRoot } from '../../endpoint';
import { readSse, type SseEvent } from './sse';

/**
 * Queues a script with the cloud:
 *
 *   POST /autoscript/enqueue  multipart { file, args } -> SSE
 *
 * The reply is a stream that stays open while the script runs. Its events:
 *   cloud     what the cloud server just did (first and last messages)
 *   run_uuid  the new run's id
 *   log       a LogMessage as JSON, from the script and the lab
 */

/** The cloud refuses comments this long or longer. */
export const MAX_COMMENT = 50;
/** The cloud refuses uploads over 32 KB. */
export const MAX_SCRIPT_BYTES = 32 * 1024;

export type EnqueueEvent = SseEvent;

export type EnqueueOptions = {
  script: Blob;
  filename: string;
  comment: string;
  accessToken: string;
  /** Abort to hang up on the stream; the run itself carries on. */
  signal?: AbortSignal;
  onEvent: (event: EnqueueEvent) => void;
};

/** Uploads the script and reports each event until the cloud ends the stream. */
export async function enqueueScript({
  script,
  filename,
  comment,
  accessToken,
  signal,
  onEvent,
}: EnqueueOptions): Promise<void> {
  const form = new FormData();
  form.append('file', script, filename);
  form.append('args', comment);

  const res = await fetch(`${endpointRoot()}/autoscript/enqueue`, {
    method: 'POST',
    headers: { Authorization: `Bearer ${accessToken}` },
    body: form,
    signal,
  });
  if (!res.ok || !res.body) {
    const text = await res.text().catch(() => '');
    throw new Error(text || `Enqueue failed (HTTP ${res.status})`);
  }

  await readSse(res.body, onEvent);
}
