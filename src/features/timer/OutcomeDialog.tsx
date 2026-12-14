import { useState } from 'react';
import { Check, Play, Trash2, X } from 'lucide-react';
import type { SessionOutcome } from '../../lib/timer';

interface OutcomeDialogProps {
  saving: boolean;
  onChoose(outcome: SessionOutcome, note?: string): void;
  onCancel(): void;
}

export default function OutcomeDialog({ saving, onChoose, onCancel }: OutcomeDialogProps) {
  const [note, setNote] = useState('');
  return (
    <div className="fixed inset-0 z-50 bg-black/60 backdrop-blur-sm flex items-center justify-center p-4" onClick={onCancel}>
      <div className="glass-panel w-full max-w-sm rounded-2xl border border-stone-700 p-5 shadow-2xl" onClick={(event) => event.stopPropagation()}>
        <div className="flex items-center justify-between mb-3">
          <h2 className="text-sm font-bold text-stone-100">Bagaimana sesi ini?</h2>
          <button onClick={onCancel} className="text-stone-400 hover:text-white" aria-label="Tutup dialog"><X className="w-4 h-4" /></button>
        </div>
        <label className="block text-xs text-stone-400 mb-1.5" htmlFor="outcome-note">Catatan opsional</label>
        <textarea
          id="outcome-note"
          value={note}
          onChange={(event) => setNote(event.target.value)}
          maxLength={2000}
          rows={3}
          placeholder="Apa yang berhasil dikerjakan?"
          className="w-full resize-none rounded-xl bg-white/5 border border-stone-700 p-3 text-sm text-stone-100 outline-none focus:border-amber-400/70"
        />
        <div className="grid grid-cols-3 gap-2 mt-4">
          <button disabled={saving} onClick={() => onChoose('completed', note)} className="flex flex-col items-center gap-1 rounded-xl bg-emerald-500/15 border border-emerald-500/30 p-2 text-[11px] text-emerald-300 disabled:opacity-50">
            <Check className="w-4 h-4" /> Selesai
          </button>
          <button disabled={saving} onClick={() => onChoose('interrupted', note)} className="flex flex-col items-center gap-1 rounded-xl bg-amber-500/15 border border-amber-500/30 p-2 text-[11px] text-amber-300 disabled:opacity-50">
            <Play className="w-4 h-4" /> Lanjut
          </button>
          <button disabled={saving} onClick={() => onChoose('abandoned', note)} className="flex flex-col items-center gap-1 rounded-xl bg-rose-500/15 border border-rose-500/30 p-2 text-[11px] text-rose-300 disabled:opacity-50">
            <Trash2 className="w-4 h-4" /> Ditinggalkan
          </button>
        </div>
        {saving && <p className="mt-3 text-center text-[11px] text-stone-400">Menyimpan riwayat…</p>}
      </div>
    </div>
  );
}
