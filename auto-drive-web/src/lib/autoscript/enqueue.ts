import { endpointRoot } from '../../endpoint';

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

export type EnqueueEvent = { event: string; data: string };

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

  const reader = res.body.pipeThrough(new TextDecoderStream()).getReader();
  let buffer = '';
  let event = 'message';
  let data: string[] = [];

  for (;;) {
    const { value, done } = await reader.read();
    if (done) break;
    buffer += value;

    let nl: number;
    while ((nl = buffer.indexOf('\n')) >= 0) {
      const line = buffer.slice(0, nl).replace(/\r$/, '');
      buffer = buffer.slice(nl + 1);

      if (line === '') {
        // A blank line ends one event.
        if (data.length) onEvent({ event, data: data.join('\n') });
        event = 'message';
        data = [];
      } else if (line.startsWith('event:')) {
        event = line.slice(6).trim();
      } else if (line.startsWith('data:')) {
        data.push(line.slice(5).replace(/^ /, ''));
      }
      // Lines starting with ':' are keep-alive comments.
    }
  }
}
