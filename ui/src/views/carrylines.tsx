// A property carried to another line among a table's properties (card 1138), as Notion's are: by the grip at the
// left of its line, held and moved up or down, the lines standing as they would while it is carried and told to
// nobody until it is let go; or from the keyboard, Alt and an arrow on the grip moving it one line. Let go somewhere
// else, the table's column is put there for everybody (`placed.ts`, `PATCH …/fields/{field}`), and the table comes
// back in its new order as the daemon says it changed (`collection.fields`). The same in a row's and a document's
// properties and in Edit properties.

import { useRef, useState } from 'preact/hooks';
import type { JSX } from 'preact';
import type { Collection } from '../api.ts';
import { carriedTo, spotOf } from '../placed.ts';
import { placeColumn } from '../shaped.ts';
import { attempt } from '../store.ts';

/** What carrying lines gives whoever draws them: the order to draw them in, the one carried, and each line's grip's handlers. */
export interface Carrying {
  order: string[];
  carried: string | null;
  grip: (name: string, label: string) => JSX.Element | null;
}

/**
 * The lines called `shown`, among every column as they stand for the reader (`standing`), each the element `[data-carry=<name>]` of the list its grip is in (`[data-carry-list]`, or
 * the `dl` of a page's properties), carried among each other and put where they are let go in `table`'s order, where
 * `may`; drawn as they are where not.
 */
export function useCarrying(table: Collection, shown: string[], standing: string[], may: boolean): Carrying {
  const [carrying, setCarrying] = useState<{ name: string; to: number } | null>(null);
  const putting = useRef(false);
  const order = carrying ? carriedTo(shown, carrying.name, carrying.to) : shown;
  const put = async (name: string, to: number) => {
    const spot = spotOf(standing, shown, name, to);
    if (!spot || putting.current) return;
    putting.current = true;
    await attempt(() => placeColumn(table.project, table.name, name, spot, standing));
    putting.current = false;
  };
  const carry = (event: PointerEvent, name: string) => {
    const grip = event.currentTarget as HTMLElement;
    const list = grip.closest('[data-carry-list], dl');
    if (event.button !== 0 || !list) return;
    event.preventDefault();
    grip.setPointerCapture(event.pointerId);
    let to = shown.indexOf(name);
    setCarrying({ name, to });
    const onMove = (now: PointerEvent) => {
      // Its place is how many of the other lines' middles are above the pointer.
      const lines = [...list.querySelectorAll<HTMLElement>('[data-carry]')].filter((line) => line.dataset.carry !== name);
      const next = lines.filter((line) => {
        const box = line.getBoundingClientRect();
        return box.top + box.height / 2 < now.clientY;
      }).length;
      if (next === to) return;
      to = next;
      setCarrying({ name, to });
    };
    const onUp = () => {
      grip.removeEventListener('pointermove', onMove);
      grip.removeEventListener('pointerup', onUp);
      grip.removeEventListener('pointercancel', onUp);
      setCarrying(null);
      void put(name, to);
    };
    grip.addEventListener('pointermove', onMove);
    grip.addEventListener('pointerup', onUp);
    grip.addEventListener('pointercancel', onUp);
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
  return { order, carried: carrying?.name ?? null, grip };
}
