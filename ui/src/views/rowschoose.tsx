// Rows of a table chosen to be acted on together (card 1091), in the table
// laid out as a table (`windowed.tsx`): a box at each row's start, shown as
// the row is pointed at and on every row once any is chosen, and one in the
// head that chooses every row the view shows (`rowschosen.ts`).
//
// By the pointer: a press on a box chooses its row or lets it go, Shift with
// it chooses the run from the row pressed last, and Ctrl or Cmd with a press
// anywhere on a row adds or takes that row. On a phone a finger resting on a
// row begins choosing, and while any is chosen a tap chooses. By the keys:
// Shift and Space chooses the row the keyboard is on, Shift and an arrow
// goes to the next row and carries the run to it, Ctrl or Cmd and A chooses
// every row, and Escape lets go (the page's, `records.tsx`).
//
// The rows are drawn again only where one of them is chosen or let go of
// (`Kept`), so what a box does is read from a ref as it is pressed, never
// from what the row was drawn with.

import { useRef } from 'preact/hooks';
import { gridMoved } from '../gridkeys.ts';
import { chooseAll, EVERY, flip, has, headOf, headPressed, runOf } from '../rowschosen.ts';
import type { Anchor, Chosen } from '../rowschosen.ts';
import { LONG_PRESS } from '../viewmenu.ts';
import type { PagedDrawing } from './pagedrows.tsx';

/** What a page that lets rows be chosen hands its table. */
export interface RowsChoosing {
  chosen: Chosen;
  onChoose: (next: Chosen) => void;
  /** How many rows the view shows. */
  shown: number;
  /** The ids of `count` rows of a band (`null` for a view gathered by no column) from the rank `from`, as the view stands: read where they are not in hand. */
  read: (band: string | null, from: number, count: number) => Promise<string[]>;
}

/** What a press on a row is, as it was pressed. */
type How = 'flip' | 'run';

/** Where a press is put: on what is no row's own way (its Open, a relation's arrow, a link), and not on the box, which is its own. */
const OWN = '.grid-choose, .grid-open, .grid-open-named, .grid-turn, a, .cell-edit, .grid-button';

/** The band a key is of: `null` for the one band of a view gathered by no column (`windowed.tsx`). */
const bandOf = (key: string): string | null => (key.startsWith('=') ? key.slice(1) : null);

/**
 * What a table that lets rows be chosen does with presses and keys: what
 * it hands each row's box and its head, and the handlers of its rows and
 * of what scrolls it. Nothing where the page lets no row be chosen.
 */
export function usePicks(choosing: RowsChoosing | undefined, drawing: PagedDrawing) {
  const now = useRef({ choosing, drawing });
  now.current = { choosing, drawing };
  const touched = useRef<{ timer: ReturnType<typeof setTimeout> | null; took: boolean }>({ timer: null, took: false });
  const kept = useRef<ReturnType<typeof make> | null>(null);
  function make() {
    const said = () => now.current.choosing;
    /** The row `tr` is, as a run is chosen from. */
    const anchorOf = (tr: HTMLElement): Anchor | null => {
      const id = tr.dataset.row;
      const key = tr.dataset.band;
      const rank = Number(tr.dataset.rank);
      return id && key !== undefined && Number.isFinite(rank) ? { id, key, rank } : null;
    };
    /** The ids of the rows of a run, read where they are not in hand. */
    const runIds = async (key: string, from: number, to: number): Promise<string[]> => {
      const { drawing, choosing } = now.current;
      const ids: (string | undefined)[] = [];
      for (let rank = from; rank <= to; rank++) ids.push(drawing.rowAt(key, rank)?.id);
      const first = ids.findIndex((one) => one === undefined);
      if (first < 0 || !choosing) return ids as string[];
      const last = ids.length - 1 - [...ids].reverse().findIndex((one) => one === undefined);
      const offset = drawing.span?.(key)?.from ?? 0;
      const read = await choosing.read(bandOf(key), from + first + offset, last - first + 1);
      return ids.map((one, at) => one ?? read[at - first]).filter((one): one is string => one !== undefined);
    };
    const pick = async (at: Anchor, how: How) => {
      const choosing = said();
      if (!choosing) return;
      const run = how === 'run' ? runOf(choosing.chosen, at) : null;
      if (!run) return choosing.onChoose(flip(choosing.chosen, at));
      const ids = await runIds(at.key, run.from, run.to);
      const latest = said();
      latest?.onChoose({ ...chooseAll(latest.chosen, ids), anchor: latest.chosen.anchor });
    };
    const pickRow = (tr: Element | null | undefined, how: How) => {
      const at = tr instanceof HTMLElement ? anchorOf(tr) : null;
      if (at) void pick(at, how);
    };
    return {
      /** The box at a row's start. */
      box: (row: string, key: string, rank: number, called: string, chosen: boolean) => (
        <input
          type="checkbox"
          class="grid-choose"
          tabIndex={-1}
          checked={chosen}
          aria-label={`Choose ${called}`}
          onClick={(event) => {
            // The row's box says what is chosen as it is drawn: a run that keeps it chosen is not undone by the press.
            event.preventDefault();
            void pick({ id: row, key, rank }, event.shiftKey ? 'run' : 'flip');
          }}
        />
      ),
      /** The head's box: every row the view shows, or none. */
      head: () => {
        const choosing = said();
        if (!choosing) return null;
        const state = headOf(choosing.chosen, choosing.shown);
        return (
          <input
            type="checkbox"
            class="grid-choose grid-choose-all"
            checked={state === 'all'}
            ref={(box) => {
              if (box) box.indeterminate = state === 'some';
            }}
            aria-label={state === 'all' ? 'Let go of every row' : 'Choose every row'}
            title={state === 'all' ? 'Let go of every row' : 'Choose every row this view shows'}
            onClick={(event) => {
              event.preventDefault();
              said()?.onChoose(headPressed(choosing.chosen, choosing.shown));
            }}
          />
        );
      },
      /** A press anywhere on a row with Ctrl or Cmd, or Shift once something is chosen, or a tap while choosing on a phone. */
      clicked: (event: MouseEvent) => {
        const choosing = said();
        const target = event.target instanceof Element ? event.target : null;
        if (!choosing || !target || target.closest(OWN)) return;
        if (touched.current.took) {
          touched.current.took = false;
          event.preventDefault();
          event.stopPropagation();
          return;
        }
        const tr = target.closest('tr[data-row]');
        const any = choosing.chosen.every || choosing.chosen.ids.length > 0;
        const tap = (event as PointerEvent).pointerType === 'touch' && any;
        const how: How | null = event.ctrlKey || event.metaKey ? 'flip' : event.shiftKey && any ? 'run' : tap ? 'flip' : null;
        if (!tr || !how) return;
        event.preventDefault();
        event.stopPropagation();
        pickRow(tr, how);
      },
      /** A finger resting on a row chooses it: let go of where it moves away or lifts first. */
      pressed: (event: PointerEvent) => {
        if (event.pointerType !== 'touch' || !said()) return;
        const target = event.target instanceof Element ? event.target : null;
        const tr = target?.closest('tr[data-row]');
        if (!tr || target?.closest(OWN)) return;
        const from = { x: event.clientX, y: event.clientY };
        const end = () => {
          if (touched.current.timer) clearTimeout(touched.current.timer);
          touched.current.timer = null;
          window.removeEventListener('pointermove', moved);
          window.removeEventListener('pointerup', end);
          window.removeEventListener('pointercancel', end);
        };
        const moved = (next: PointerEvent) => Math.hypot(next.clientX - from.x, next.clientY - from.y) > 8 && end();
        window.addEventListener('pointermove', moved);
        window.addEventListener('pointerup', end);
        window.addEventListener('pointercancel', end);
        touched.current.timer = setTimeout(() => {
          end();
          touched.current.took = true;
          pickRow(tr, 'flip');
        }, LONG_PRESS);
      },
      /** The keys that choose, where the keyboard is in a row and no cell is being changed. */
      keyed: (event: KeyboardEvent) => {
        const choosing = said();
        const target = event.target instanceof Element ? event.target : null;
        if (!choosing || !target || target.closest('.cell-edit, td.editing')) return;
        const tr = target.closest('tr[data-row]');
        const all = (event.ctrlKey || event.metaKey) && !event.altKey && !event.shiftKey && event.key.toLowerCase() === 'a';
        if (all && (tr || target.matches('.grid-scroll'))) {
          event.preventDefault();
          event.stopPropagation();
          return choosing.onChoose(EVERY);
        }
        if (!tr || !event.shiftKey || event.ctrlKey || event.metaKey || event.altKey) return;
        if (event.key === ' ') {
          event.preventDefault();
          event.stopPropagation();
          return pickRow(tr, 'flip');
        }
        if (event.key !== 'ArrowDown' && event.key !== 'ArrowUp') return;
        event.preventDefault();
        event.stopPropagation();
        // Begun here where nothing is chosen yet: the row left is chosen first, and the run carried on from it.
        const here = tr instanceof HTMLElement ? anchorOf(tr) : null;
        if (here && !choosing.chosen.anchor) choosing.onChoose(has(choosing.chosen, here.id) ? { ...choosing.chosen, anchor: here } : flip(choosing.chosen, here));
        gridMoved(target, event.key === 'ArrowDown' ? 'down' : 'up');
        requestAnimationFrame(() => pickRow(document.activeElement?.closest('tr[data-row]'), 'run'));
      },
    };
  }
  kept.current ??= make();
  return choosing ? kept.current : null;
}
