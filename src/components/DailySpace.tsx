import { useState } from 'react';
import { invoke } from '@tauri-apps/api/core';
import { BookOpen, CalendarDays, Heart, Save, Sparkles } from 'lucide-react';
import { formatErrorMessage } from '../lib/markdown';
import { timeStamp } from '../lib/markdown';
import { todayLocalDate } from '../lib/tasks';

type Page = 'Daily' | 'Journal' | 'Manifesting' | 'Reflection';
const pages: { id: Page; label: string; icon: typeof BookOpen }[] = [
  { id: 'Daily', label: 'Quick note', icon: CalendarDays },
  { id: 'Journal', label: 'Journal', icon: BookOpen },
  { id: 'Manifesting', label: 'Manifesting', icon: Sparkles },
  { id: 'Reflection', label: 'Reflection', icon: Heart },
];

export default function DailySpace() {
  const [page, setPage] = useState<Page>('Daily');
  const [text, setText] = useState('');
  const [busy, setBusy] = useState(false);
  const [message, setMessage] = useState('');
  const save = async () => {
    const value = text.trim();
    if (!value || busy) return;
    setBusy(true); setMessage('');
    try {
      const entry = page === 'Daily' ? `- **${timeStamp()}** — ${value}` : `- **${timeStamp()}** — ${value}`;
      await invoke('daily_append_page', { page, content: entry, date: todayLocalDate() });
      setText(''); setMessage('Saved to your local Vault.');
    } catch (error) { setMessage(formatErrorMessage(error)); }
    finally { setBusy(false); }
  };

  return <section aria-label="Daily space" className="flex h-full min-h-0 flex-col rounded-xl border border-stone-900/10 bg-[#faf6ec] p-3 text-stone-800">
    <h2 className="mb-2 font-mono text-sm font-bold">Daily space</h2>
    <div role="tablist" aria-label="Daily pages" className="grid grid-cols-4 gap-1 border-b border-stone-900/15 pb-2">
      {pages.map(({ id, label, icon: Icon }) => <button key={id} role="tab" aria-selected={page === id} onClick={() => { setPage(id); setMessage(''); }} className={`flex min-w-0 flex-col items-center gap-1 rounded-lg px-1 py-1.5 text-[10px] focus-visible:outline focus-visible:outline-2 focus-visible:outline-stone-700 ${page === id ? 'bg-stone-200 font-semibold' : 'text-stone-500 hover:bg-stone-100'}`}><Icon size={14} aria-hidden="true"/><span className="truncate">{label}</span></button>)}
    </div>
    <p className="mt-3 text-[11px] text-stone-500">{page === 'Journal' ? 'What is on your mind today?' : page === 'Manifesting' ? 'What would you like to make space for?' : page === 'Reflection' ? 'What went well, and what would you change?' : 'Capture a thought in today’s note.'}</p>
    <textarea aria-label={`${page} entry`} value={text} onChange={event => setText(event.target.value)} className="mt-2 min-h-0 flex-1 resize-none rounded-lg border border-stone-300 bg-white/70 p-2 text-sm outline-none focus-visible:ring-2 focus-visible:ring-stone-700" placeholder="Write freely. Entries stay in your Vault." />
    <div className="mt-2 flex min-h-8 items-center justify-between gap-2">
      <p role="status" aria-live="polite" className="text-[10px] text-stone-600">{message}</p>
      <button onClick={save} disabled={!text.trim() || busy} className="flex items-center gap-1 rounded-lg bg-stone-800 px-3 py-1.5 text-xs font-semibold text-white hover:bg-stone-700 focus-visible:outline focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-stone-800 disabled:opacity-40"><Save size={13}/>{busy ? 'Saving…' : 'Save'}</button>
    </div>
  </section>;
}
