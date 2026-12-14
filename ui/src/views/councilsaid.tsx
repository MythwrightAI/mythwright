// What a council said as it came to something (`std/council-session`):
// what it came to, and each seat's word and reason folded under it, shown
// when asked (card 1076). Each seat's whole answer is in the council's room.

import { useState } from 'preact/hooks';
import { foldOf } from '../council.ts';
import { Prose } from '../ui.tsx';

/** A council's message: folded where it says each seat's word after what it came to, else as any message is. */
export function CouncilSaid({ body }: { body: string }) {
  const [open, setOpen] = useState(false);
  const fold = foldOf(body);
  if (!fold) return <Prose text={body} />;
  return (
    <>
      <Prose text={fold.head} />
      <button type="button" class="ghost link council-folded" aria-expanded={open} onClick={() => setOpen(!open)}>
        {open ? 'Hide the seats’ answers' : fold.count === 1 ? 'The seat’s answer' : `Each seat’s answer (${fold.count})`}
      </button>
      {open && (
        <div class="council-seats-said">
          <Prose text={fold.seats} />
        </div>
      )}
    </>
  );
}
