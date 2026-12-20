/** One server-sent event: its name and its data lines joined. */
export type SseEvent = { event: string; data: string };

/**
 * Reads a server-sent event stream from a fetch reply and reports each event
 * until the server ends the stream (or the fetch is aborted, which throws).
 */
export async function readSse(body: NonNullable<Response['body']>, onEvent: (event: SseEvent) => void) {
  const reader = body.pipeThrough(new TextDecoderStream()).getReader();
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

/** A log line from the lab (LogMessage in auto-drive-edge-protocol). */
export type LogMessage = {
  component_origin: string;
  level: string;
  message: string;
};
