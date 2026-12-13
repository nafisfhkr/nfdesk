import { useEffect, useState } from 'react';
import Mascot, { type MascotStatus } from '../../components/Mascot';
import { useTimer } from '../../hooks/useTimer';
import { formatErrorMessage } from '../../lib/markdown';

export default function FocusCompanion() {
  const timer = useTimer();
  const [error, setError] = useState('');
  const minutes = Math.floor(timer.remaining / 60_000).toString().padStart(2, '0');
  const seconds = Math.floor((timer.remaining % 60_000) / 1_000).toString().padStart(2, '0');
  const status: MascotStatus = timer.status === 'paused' ? 'PAUSED' : timer.status === 'completed' ? 'SUCCESS' : timer.status === 'idle' ? 'IDLE' : timer.mode === 'focus' ? 'FOCUS' : 'BREAK';
  useEffect(() => { document.title = 'NFDesk Focus Companion'; }, []);
  const end = async () => {
    try {
      await timer.stop('interrupted');
      await timer.reset();
    } catch (cause) { setError(formatErrorMessage(cause)); }
  };
  return <main className="flex h-screen flex-col items-center justify-center rounded-2xl border border-white/15 bg-stone-950/85 p-4 text-center text-stone-100 shadow-2xl backdrop-blur-xl">
    <header className="flex w-full items-center justify-between text-xs font-semibold tracking-wide text-stone-300"><span>NFDesk</span><span>{timer.mode?.replace('_', ' ') ?? 'Focus'}</span></header>
    <div className="my-2"><Mascot status={status}/></div>
    <h1 className="max-w-full truncate text-sm font-semibold" title={timer.taskTitle ?? 'Focus session'}>{timer.taskTitle || 'Focus session'}</h1>
    <p className="font-mono text-5xl font-bold tabular-nums" aria-live="off">{minutes}:{seconds}</p>
    <div className="mt-2 h-1.5 w-full overflow-hidden rounded bg-stone-700" role="progressbar" aria-label="Session progress" aria-valuemin={0} aria-valuemax={timer.plannedDuration} aria-valuenow={Math.max(0, timer.plannedDuration - Math.ceil(timer.remaining / 1000))}><div className="h-full bg-amber-400 transition-[width] duration-500" style={{ width: `${Math.min(100, Math.max(0, 100 - (timer.remaining / (timer.plannedDuration * 1000)) * 100))}%` }}/></div>
    <div className="mt-3 flex gap-2">
      {timer.status === 'running' && <button onClick={() => void timer.pause()} className="rounded-lg bg-stone-700 px-3 py-2 text-xs font-semibold hover:bg-stone-600 focus-visible:outline focus-visible:outline-2 focus-visible:outline-amber-300">Pause</button>}
      {timer.status === 'paused' && <button onClick={() => void timer.resume()} className="rounded-lg bg-amber-500 px-3 py-2 text-xs font-semibold text-stone-950 hover:bg-amber-400 focus-visible:outline focus-visible:outline-2 focus-visible:outline-white">Resume</button>}
      <button onClick={end} className="rounded-lg border border-stone-600 px-3 py-2 text-xs font-semibold text-stone-300 hover:text-white focus-visible:outline focus-visible:outline-2 focus-visible:outline-white">End session</button>
    </div>
    {error && <p role="alert" className="mt-2 text-xs text-rose-300">{error}</p>}
  </main>;
}
