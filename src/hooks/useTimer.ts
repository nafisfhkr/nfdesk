import { useCallback, useEffect, useMemo, useState } from 'react';
import { listen } from '@tauri-apps/api/event';
import {
  getDurationSeconds,
  timerApi,
  type SessionOutcome,
  type TimerMode,
  type TimerSnapshot,
  type TimerStatus,
} from '../lib/timer';

const EMPTY_SNAPSHOT: TimerSnapshot = {
  mode: null,
  status: 'idle',
  remaining_seconds: 0,
  planned_duration_seconds: null,
  session_id: null,
  task_id: null,
  task_title: null,
  started_at: null,
  pause_count: 0,
};

export function useTimer() {
  const [snapshot, setSnapshot] = useState<TimerSnapshot>(EMPTY_SNAPSHOT);
  const [selectedMode, setSelectedMode] = useState<TimerMode>('focus');

  useEffect(() => {
    let unlistenTick: (() => void) | undefined;
    let unlistenStatus: (() => void) | undefined;
    let mounted = true;
    const initialize = async () => {
      try {
        unlistenTick = await listen<TimerSnapshot>('timer://tick', (event) => {
          if (mounted) setSnapshot(event.payload);
        });
        unlistenStatus = await listen<TimerSnapshot>('timer://status', (event) => {
          if (mounted) setSnapshot(event.payload);
        });
        const current = await timerApi.getState();
        if (mounted) {
          setSnapshot(current);
          if (current.mode) setSelectedMode(current.mode);
        }
      } catch (error) {
        console.error('Unable to connect to the Rust timer service:', error);
      }
    };
    void initialize();
    return () => {
      mounted = false;
      unlistenTick?.();
      unlistenStatus?.();
    };
  }, []);

  const run = useCallback(async (action: () => Promise<TimerSnapshot>) => {
    try {
      const next = await action();
      setSnapshot(next);
      if (next.mode) setSelectedMode(next.mode);
      return next;
    } catch (error) {
      console.error('Timer command failed:', error);
      throw error;
    }
  }, []);

  const start = useCallback((mode = selectedMode, taskId?: string, taskTitle?: string) =>
    run(() => timerApi.start(mode, getDurationSeconds(mode), taskId, taskTitle)), [run, selectedMode]);
  const pause = useCallback(() => run(timerApi.pause), [run]);
  const resume = useCallback(() => run(timerApi.resume), [run]);
  const stop = useCallback((outcome: SessionOutcome, note?: string) =>
    run(() => timerApi.stop(outcome, note)), [run]);
  const reset = useCallback(() => run(timerApi.reset), [run]);
  const switchMode = useCallback((mode: TimerMode) => {
    if (snapshot.status === 'idle') setSelectedMode(mode);
  }, [snapshot.status]);

  const mode = snapshot.mode ?? selectedMode;
  const startedAt = snapshot.started_at ? Date.parse(snapshot.started_at) : 0;
  return useMemo(() => ({
    mode,
    status: snapshot.status as TimerStatus,
    remaining: (snapshot.status === 'idle' ? getDurationSeconds(mode) : snapshot.remaining_seconds) * 1000,
    plannedDuration: snapshot.planned_duration_seconds ?? getDurationSeconds(mode),
    sessionId: snapshot.session_id,
    taskId: snapshot.task_id,
    taskTitle: snapshot.task_title,
    pauseCount: snapshot.pause_count,
    start,
    pause,
    resume,
    stop,
    reset,
    switchMode,
    startedAt,
  }), [mode, snapshot, start, pause, resume, stop, reset, switchMode, startedAt]);
}
