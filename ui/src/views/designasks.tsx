// How the project's designer stands, in the bar across the top of the
// canvas (card 811): one small pill beside Ask designer saying the card
// that matters most ("Designing… turn 2" while one is being made, with a
// spinner; "1 to review"; "Not made"), which opens a small panel of its
// latest cards: each one's request whole, what is happening to it, a
// refusal it is being asked again over as a plain sentence (in red only
// once the card has failed for good), and Open card. Nothing of it lies
// over the board or the inspector.

import { useRef, useState } from 'preact/hooks';
import type { Ask } from '../designagent.ts';
import { standing } from '../designagent.ts';
import { Popover } from './popover.tsx';

/** What the pill says of the cards: the one being made first, then those waiting for review, then one that failed. */
function said(shown: readonly Ask[]): string {
  const making = shown.find((ask) => ask.status === 'making');
  if (making) return `Designing…${making.turns > 1 ? ` turn ${making.turns}` : ''}`;
  const review = shown.filter((ask) => ask.status === 'review').length;
  if (review) return `${review} to review`;
  return 'Not made';
}

export function AsksPill({ asks, onOpen }: { asks: readonly Ask[]; onOpen: (ask: Ask) => void }) {
  const opener = useRef<HTMLButtonElement>(null);
  const [open, setOpen] = useState(false);
  const shown = asks.filter((ask) => ask.status === 'making' || ask.status === 'review' || ask.status === 'failed').slice(0, 4);
  if (!shown.length) return null;
  const making = shown.some((ask) => ask.status === 'making');
  return (
    <>
      <button ref={opener} type="button" class="ghost design-pill design-asks-pill" data-making={making} aria-haspopup="dialog" aria-expanded={open} aria-label={`The designer's cards: ${said(shown)}`} title="The designer's cards" onClick={() => setOpen((was) => !was)}>
        {making && <span class="design-spinner" aria-hidden="true" />}
        {said(shown)}
      </button>
      {open && (
        <Popover opener={opener} label="The designer's cards" class="design-asks" width={320} onClose={() => setOpen(false)}>
          <ul class="canvas-asks" aria-label="The designer's cards">
            {shown.map((ask) => (
              <li key={ask.id} data-ask={ask.id} data-status={ask.status}>
                <p class="design-asks-title">{ask.title}</p>
                <p class="faint">{standing(ask)}</p>
                {ask.why && <p class={ask.status === 'failed' ? 'design-why' : 'design-asks-why'}>{ask.why}</p>}
                <button type="button" class="ghost small" aria-label={`Open card: ${ask.title}`} onClick={() => (setOpen(false), onOpen(ask))}>
                  Open card
                </button>
              </li>
            ))}
          </ul>
        </Popover>
      )}
    </>
  );
}
