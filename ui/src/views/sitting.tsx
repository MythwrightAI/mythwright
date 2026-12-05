// A sitting's saves folded into one line of a history (card 853,
// `sittings.ts`): beside what the line says, Each save, which opens the
// saves under it, and What it changed, which shows in the drawer what the
// whole sitting changed (`openEarlier` from its oldest save to its newest).

import type { ComponentChildren } from 'preact';
import { useState } from 'preact/hooks';
import type { Folded, Foldable } from '../sittings.ts';
import { sittingSaid } from '../sittings.ts';
import { when } from '../util.ts';
import { openEarlier } from './earlier.tsx';

/** What a folded line offers, and its saves under it once opened; nothing for a line alone. */
export function SittingSaves<T extends Foldable>({ one, record, children }: { one: Folded<T>; record: string | null; children: (save: T) => ComponentChildren }) {
  const [open, setOpen] = useState(false);
  if (one.saves.length < 2) return null;
  const [newest, oldest] = [one.saves[0]!, one.saves.at(-1)!];
  return (
    <>
      <span class="sitting-acts">
        <button type="button" class="ghost link sitting-open" aria-expanded={open} onClick={() => setOpen(!open)}>
          {open ? 'Fold the saves' : 'Each save'}
        </button>
        {record && (
          <button type="button" class="ghost link sitting-changed" onClick={() => openEarlier(record, newest.seq, `${sittingSaid(one)} · ${when(newest.ts)}`, oldest.seq)}>
            What it changed
          </button>
        )}
      </span>
      {open && (
        <ol class="sitting-saves" aria-label="Each save, the newest first">
          {one.saves.map(children)}
        </ol>
      )}
    </>
  );
}
