import { invoke } from '@tauri-apps/api/core';

export type TimerMode = 'focus' | 'short_break' | 'long_break';
export type TimerStatus = 'idle' | 'running' | 'paused' | 'completed';
export type SessionOutcome = 'completed' | 'interrupted' | 'abandoned';

export interface TimerSnapshot {
  mode: TimerMode | null;
  status: TimerStatus;
  remaining_seconds: number;
  planned_duration_seconds: number | null;
  session_id: string | null;
  task_id: string | null;
  task_title: string | null;
  started_at: string | null;
  pause_count: number;
}

export const DURATION_KEYS = {
  focus: 'nfdesk-focus-time',
  short_break: 'nfdesk-break-time',
  long_break: 'nfdesk-long-break-time',
} as const;

const DEFAULT_DURATION_MIN: Record<TimerMode, number> = {
  focus: 25,
  short_break: 5,
  long_break: 15,
};

export function getDurationMin(mode: TimerMode): number {
  const raw = localStorage.getItem(DURATION_KEYS[mode]);
  const value = Number(raw);
  return Number.isFinite(value) && value > 0 ? value : DEFAULT_DURATION_MIN[mode];
}

export function getDurationSeconds(mode: TimerMode): number {
  return Math.round(getDurationMin(mode) * 60);
}

export function formatTime(ms: number): string {
  const totalSec = Math.max(0, Math.ceil(ms / 1000));
  const m = Math.floor(totalSec / 60);
  const s = totalSec % 60;
  return `${String(m).padStart(2, '0')}:${String(s).padStart(2, '0')}`;
}

export const timerApi = {
  getState: () => invoke<TimerSnapshot>('timer_get_state'),
  start: (mode: TimerMode, durationSeconds: number, taskId?: string, taskTitle?: string) =>
    invoke<TimerSnapshot>('timer_start', {
      mode,
      durationSeconds,
      taskId: taskId ?? null,
      taskTitle: taskTitle ?? null,
    }),
  pause: () => invoke<TimerSnapshot>('timer_pause'),
  resume: () => invoke<TimerSnapshot>('timer_resume'),
  stop: (outcome: SessionOutcome, note?: string) =>
    invoke<TimerSnapshot>('timer_stop', { outcome, note: note ?? null }),
  reset: () => invoke<TimerSnapshot>('timer_reset'),
};
