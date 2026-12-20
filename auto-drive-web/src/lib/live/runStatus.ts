import type { AutoScriptMetadata } from '../../../../auto-drive-edge/api/auto-drive-edge-protocol/ts/AutoScriptMetadata';
import type { StopReason } from '../../../../auto-drive-edge/api/auto-drive-edge-protocol/ts/StopReason';

/** How a run is shown in short lists: a word and a colour. */
export type RunTone = 'queued' | 'driving' | 'good' | 'bad';
export type RunStatus = { label: string; tone: RunTone };

const STOP_LABELS: Record<StopReason, string> = {
  ScriptEnd: 'FINISHED',
  SafetyWatcher: 'SAFETY STOP',
  HttpCancel: 'CANCELLED',
  Disconnect: 'DISCONNECTED',
};

export function runStatus(s: AutoScriptMetadata): RunStatus {
  if (s.lifecycle === 'NeverStarted') return { label: 'QUEUED', tone: 'queued' };
  if ('Active' in s.lifecycle) return { label: 'DRIVING', tone: 'driving' };
  const reason = s.lifecycle.Stopped;
  return {
    label: STOP_LABELS[reason] ?? reason,
    tone: reason === 'ScriptEnd' ? 'good' : 'bad',
  };
}

/** The time-trial time of a finished run, in seconds, or null (DNF, unfinished). */
export function runTime(s: AutoScriptMetadata): number | null {
  if (s.time_trials_dnf !== false || !s.time_trials_start_time || !s.time_trials_finish_time) {
    return null;
  }
  const ms = Date.parse(s.time_trials_finish_time) - Date.parse(s.time_trials_start_time);
  return Number.isFinite(ms) && ms > 0 ? ms / 1000 : null;
}

/** 83.4 -> "1:23.40" */
export function formatSeconds(seconds: number, decimals = 2): string {
  const m = Math.floor(seconds / 60);
  const s = (seconds % 60).toFixed(decimals).padStart(decimals ? 3 + decimals : 2, '0');
  return `${m}:${s}`;
}
