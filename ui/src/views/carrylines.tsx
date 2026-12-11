// A property carried to another line among a table's properties (card 1138), as Notion's are: by the grip at the
// left of its line, held and moved up or down, the lines standing as they would while it is carried and told to
// nobody until it is let go; or from the keyboard, Alt and an arrow on the grip moving it one line. Let go somewhere
// else, the table's column is put there for everybody (`placed.ts`, `PATCH …/fields/{field}`), and the table comes
// back in its new order as the daemon says it changed (`collection.fields`). The same in a row's and a document's
// properties and in Edit properties.
//
// A press is no carrying (card 1211): the line is carried only once the pointer has gone `CARRIED_PAST` from where
// the grip was pressed, and a press let go before that moves and saves nothing. Escape while a line is carried puts it
// back and saves nothing. Let go, the line stands where it was put until the table comes back in its new order, and is
// put back where saying it was refused.

import { useEffect, useRef, useState } from 'preact/hooks';
import type { JSX } from 'preact';
import type { Collection } from '../api.ts';
import { CARRIED_PAST, carriedTo, placeAt, spanOf, spotOf } from '../placed.ts';
import { placeColumn } from '../shaped.ts';
import { attempt } from '../store.ts';

/** What carrying lines gives whoever draws them: the order to draw them in, the one carried, and each line's grip's handlers. */
export interface Carrying {
  /** The lines as they are to be drawn: carried, or let go and not yet back in the table's new order. */
  order: string[];
  /** Whether that is other than the order they were handed in. */
  moved: boolean;
  carried: string | null;
  grip: (name: string, label: string) => JSX.Element | null;
}

/**
 * The lines called `shown`, among every column as they stand for the reader (`standing`), each the element `[data-carry=<name>]` of the list its grip is in (`[data-carry-list]`, or
 * the `dl` of a page's properties), carried among each other and put where they are let go in `table`'s order, where
 * `may`; drawn as they are where not.
 */
export function useCarrying(table: Collection, shown: string[], standing: string[], may: boolean): Carrying {
  // `held`: let go there, and drawn so until the table's order comes back other than it was as it was let go.
  const [carrying, setCarrying] = useState<{ name: string; to: number; held?: string } | null>(null);
  const putting = useRef(false);
  const order = carrying ? carriedTo(shown, carrying.name, carrying.to) : shown;
  const now = shown.join('\n');
  useEffect(() => {
    if (carrying?.held !== undefined && carrying.held !== now) setCarrying(null);
  }, [now]);
  const put = async (name: string, to: number) => {
    const spot = spotOf(standing, shown, name, to);
    if (!spot || putting.current) return false;
    putting.current = true;
    const done = await attempt(() => placeColumn(table.project, table.name, name, spot, standing));
    putting.current = false;
    return done !== undefined && done !== null;
  };
  const carry = (event: PointerEvent, name: string) => {
    const grip = event.currentTarget as HTMLElement;
    const list = grip.closest('[data-carry-list], dl');
    if (event.button !== 0 || !list) return;
    event.preventDefault();
    grip.setPointerCapture(event.pointerId);
    const from = shown.indexOf(name);
    const pressed = event.clientY;
    let to = from;
    let carried = false;
    let drawn = false;
    const onMove = (now: PointerEvent) => {
      // A hand that presses moves a pixel or two: not yet a line carried.
      if (!carried && Math.abs(now.clientY - pressed) < CARRIED_PAST) return;
      carried = true;
      // Its place is how many of the other lines' middles are above the pointer: the lines of this list alone, each
      // where its parts are drawn (a property's line draws nothing of its own).
      const lines = [...list.querySelectorAll<HTMLElement>('[data-carry]')].filter((line) => line.dataset.carry !== name && shown.includes(line.dataset.carry ?? ''));
      const next = placeAt(
        lines.map((line) => spanOf(line.getBoundingClientRect(), [...line.children].map((part) => part.getBoundingClientRect()))),
        now.clientY,
      );
      if (next === to && drawn) return;
      drawn = true;
      to = next;
      setCarrying({ name, to });
    };
    const done = (keep: boolean) => {
      grip.removeEventListener('pointermove', onMove);
      grip.removeEventListener('pointerup', onUp);
      grip.removeEventListener('pointercancel', onCancel);
      window.removeEventListener('keydown', onKey, true);
      if (grip.hasPointerCapture(event.pointerId)) grip.releasePointerCapture(event.pointerId);
      if (!carried || !keep || to === from) return setCarrying(null);
      // Drawn where it was let go while that is said, and put back where it was refused.
      setCarrying({ name, to, held: shown.join('\n') });
      void put(name, to).then((taken) => taken || setCarrying(null));
    };
    const onUp = () => done(true);
    const onCancel = () => done(false);
    const onKey = (key: KeyboardEvent) => {
      if (key.key !== 'Escape') return;
      key.preventDefault();
      key.stopPropagation();
      done(false);
    };
    grip.addEventListener('pointermove', onMove);
    grip.addEventListener('pointerup', onUp);
    grip.addEventListener('pointercancel', onCancel);
    window.addEventListener('keydown', onKey, true);
  };
  const grip = (name: string, label: string) =>
    may ? (
      <button
        type="button"
        class="select-grip carry-grip"
        aria-label={`Move ${label}`}
        title="Drag to put it somewhere else among the properties, for everybody; or Alt and an arrow"
        disabled={shown.length < 2}
        onPointerDown={(event) => carry(event, name)}
        onKeyDown={(event) => {
          const by = event.altKey ? { ArrowUp: -1, ArrowDown: 1 }[event.key] : undefined;
          const at = shown.indexOf(name);
          if (by === undefined || at + by < 0 || at + by >= shown.length) return;
          event.preventDefault();
          event.stopPropagation();
          void put(name, at + by);
        }}
      />
    ) : null;
  return { order, moved: carrying !== null, carried: carrying && carrying.held === undefined ? carrying.name : null, grip };
}
