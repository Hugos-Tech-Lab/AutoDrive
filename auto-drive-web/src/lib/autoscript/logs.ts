import { endpointRoot } from '../../endpoint';
import { readSse, type LogMessage } from './sse';

/**
 * Streams a run's logs from the cloud:
 *
 *   GET /autoscript/logs?run_uuid=...  -> SSE
 *
 * The cloud first replays the run's log history, then keeps the stream open
 * and sends new lines live while the run is still going. Each `log` event is
 * a LogMessage as JSON.
 */
export async function streamScriptLogs(
  runUuid: string,
  signal: AbortSignal,
  onLog: (log: LogMessage | string) => void,
): Promise<void> {
  const res = await fetch(`${endpointRoot()}/autoscript/logs?run_uuid=${encodeURIComponent(runUuid)}`, {
    signal,
  });
  if (!res.ok || !res.body) {
    const text = await res.text().catch(() => '');
    throw new Error(text || `Logs failed (HTTP ${res.status})`);
  }
  await readSse(res.body, ({ event, data }) => {
    if (event !== 'log') return;
    try {
      onLog(JSON.parse(data) as LogMessage);
    } catch {
      onLog(data);
    }
  });
}
