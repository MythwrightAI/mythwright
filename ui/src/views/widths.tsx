// The edge at the right of a column's head, which is dragged to make the
// column wider or narrower (`widths.ts`).
//
// It is there only for whoever may save a view, and only where something
// points: a press on it is its own, never the head's (which opens the
// column's menu, or carries the column), since it is no part of the
// head's button. While it is held nobody is told and nothing is saved:
// the width goes onto the column's `<col>` once a frame (`held.ts`), and
// nothing else of the page is changed (card 1315: the table is laid out by
// its columns' widths, `colwidths.ts`), but for the cells that stay after a
// column that stays, which one rule kept on the page moves; and it is saved
// when it is let go, from the view as it then is. Held, it is held lightly
// (`holdingColumn`): one element over the page (card 1314). The width
// written stays until the save is answered, so the column does not spring
// back while the view is on its way, and goes then whatever the answer:
// where the save was refused the column is what the view still says. Pressed
// twice it is as wide as what is in it again. The arrows make it a step wider
// or narrower, saved as each step lands; Escape while it is held puts it back.

import { useRef } from 'preact/hooks';
import { hold, type Holding, holdingColumn } from '../held.ts';
import type { Change } from '../table.ts';
import { dragged, drawnWhileHeld, heldWidth, stayingLeft, stayingRules, stepWidth, widens } from '../widths.ts';
import { sizeOf } from './colwidths.ts';

let made = 0;

/**
 * The rules over the cells that stay after a held column, in one sheet kept on the page: put in as the column is first
 * moved, where each begins changed in place at each frame after, and taken out once the save is answered. A sheet made
 * for each drag and written whole at each of its frames was read again at every frame (card 1314). A property of the
 * table the cells read, handed down through the rows, had every cell of every row drawn worked out again at each frame;
 * one said of those cells alone (a registered property that is not handed down, said by a rule or on each cell) still
 * had all that is in them worked out again, twice as many as where they begin said outright (card 1315).
 */
let sheet: CSSStyleSheet | null = null;
const sheetOf = (): CSSStyleSheet => {
  sheet ??= document.head.appendChild(document.createElement('style')).sheet!;
  return sheet;
};

/** What lets go of a table held as wide as it was, where one is waiting for room to: by the table. */
const loosening = new WeakMap<HTMLElement, () => void>();

/**
 * Lets the table be as wide as its columns again, once that moves nothing. While an edge is held the table is held at
 * least as wide as it was taken hold at (what is left over is the empty column's at its end), so that a column made
 * narrower with the table scrolled to its end follows the pointer, as the room scrolled would otherwise shrink under
 * it and carry every column with it. Let go, it is let be as wide as its columns where the scroll stays where it is;
 * and where that would carry the columns (scrolled to the end still), it is held so until there is room at the right to
 * give up, as the reader scrolls back.
 */
function loosen(table: HTMLElement, held: string): void {
  loosening.get(table)?.();
  const room = table.parentElement;
  if (!room || table.style.minWidth !== held) return;
  const left = room.scrollLeft;
  table.style.minWidth = '';
  const slack = left - room.scrollLeft;
  if (slack < 0.5) return;
  table.style.minWidth = held;
  room.scrollLeft = left;
  const scrolled = () => {
    if (room.scrollWidth - room.scrollLeft - room.clientWidth < slack - 0.5) return;
    stop();
    if (table.style.minWidth === held) table.style.minWidth = '';
  };
  const stop = () => {
    room.removeEventListener('scroll', scrolled);
    loosening.delete(table);
  };
  room.addEventListener('scroll', scrolled, { passive: true });
  loosening.set(table, stop);
}

/** A drag of an edge, from the press that took hold of it. */
interface Held {
  holding: Holding;
  /** How wide the column was, the size of text, the table, the column's `<col>` and how wide the table is held. */
  from: number;
  size: number;
  table: HTMLElement;
  col: HTMLElement;
  wide: string;
  /** Moved yet, and the rules over the cells that stay after it, a rule a column. */
  moved: boolean;
  rules: CSSStyleRule[];
  mark: string;
  off: () => void;
}

interface Props {
  /** The column, by name, and what it is called at its head. */
  name: string;
  called: string;
  /** Which column it is among those drawn, from 0, and where each of those that stay while the rest are scrolled begins. */
  nth: number;
  stays: string[];
  /** How wide the view says it is, at the usual size, where it says. */
  width: number | null;
  /** Saves a change to the view: answered when it has been. */
  change: (change: Change) => unknown;
}

export function WidthEdge({ name, called, nth, stays, width, change }: Props) {
  const held = useRef<Held | null>(null);
  /** The table the edge is in, its head and its column. */
  const placed = (edge: HTMLElement) => {
    const table = edge.closest('table');
    return { head: edge.closest('th'), table, col: table?.querySelector<HTMLElement>(`:scope > colgroup > col:nth-child(${nth + 1})`) ?? null };
  };
  /** Takes what the drag put on the page away: the column's width written, the rule over the cells that stay after it and the mark it goes by where it is still this drag's, and the table's width held. */
  const unruled = (at: Held) => {
    if (!at.moved) return;
    at.col.style.removeProperty('width');
    for (const rule of at.rules) {
      const there = sheet ? [...sheet.cssRules].indexOf(rule) : -1;
      if (there >= 0) sheet!.deleteRule(there);
    }
    if (at.table.dataset.widthHeld === at.mark) delete at.table.dataset.widthHeld;
    loosen(at.table, at.wide);
  };
  const done = (edge: HTMLElement, at: { off: () => void }) => {
    at.off();
    edge.classList.remove('held');
    holdingColumn(false);
  };
  /** Let go however it ends: by the pointer let go, the drag called off, or the pointer taken from the edge by the system. */
  const end = (edge: HTMLElement, how: 'letGo' | 'callOff') => {
    const at = held.current;
    if (!at) return;
    held.current = null;
    const drawn = at.holding[how]();
    done(edge, at);
    // Called off, never moved, or back where it began: nobody is told.
    if (how === 'callOff' || !at.moved || Math.abs(drawn - at.from) < 0.5) return unruled(at);
    save(widens(name, dragged(at.from, drawn - at.from, at.size)), () => unruled(at));
  };
  const save = (next: Change, then?: () => void) => {
    const answered = change(next);
    void Promise.resolve(answered).finally(() => then?.());
  };
  return (
    <div
      class="width-edge"
      role="separator"
      aria-orientation="vertical"
      aria-label={`Resize ${called}`}
      aria-valuenow={width ?? undefined}
      title="Drag to resize, double-click to reset"
      tabIndex={0}
      onPointerDown={(event) => {
        if (event.button !== 0 || event.pointerType === 'touch') return;
        // A press on the edge is the edge's alone: the head under it neither opens its menu nor carries the column.
        event.preventDefault();
        const edge = event.currentTarget;
        const { head, table, col } = placed(edge);
        if (!head || !table || !col) return;
        const size = sizeOf(table);
        const from = head.getBoundingClientRect().width;
        const wide = heldWidth(table.getBoundingClientRect().width);
        const at: Held = { holding: null as unknown as Holding, from, size, table, col, wide, moved: false, rules: [], mark: String((made += 1)), off: () => {} };
        at.holding = hold({
          width: from,
          x: event.clientX,
          towards: 1,
          fit: (asked) => drawnWhileHeld(asked, size),
          draw: (drawn) => {
            // One width written a frame, on the column: the table is laid out by its columns' widths, and nothing else is changed.
            col.style.setProperty('width', heldWidth(drawn));
            // But the cells that stay after a column that stays, each moved by how far it has been dragged.
            if (at.moved) return at.rules.forEach((rule, k) => rule.style.setProperty('left', stayingLeft(stays[nth + 1 + k]!, drawn - from), 'important'));
            // What else it takes is put on as it is first moved: a press that never moves changes nothing.
            at.moved = true;
            loosening.get(table)?.();
            table.style.minWidth = wide;
            table.dataset.widthHeld = at.mark;
            const into = sheetOf();
            at.rules = stayingRules(at.mark, nth, stays, drawn - from).map((said) => into.cssRules[into.insertRule(said, into.cssRules.length)] as CSSStyleRule);
          },
        });
        // Escape puts it back, and is nobody else's while it is held.
        const key = (pressed: KeyboardEvent) => {
          if (pressed.key !== 'Escape' || held.current !== at) return;
          pressed.stopPropagation();
          pressed.preventDefault();
          at.holding.callOff();
          unruled(at);
          done(edge, at);
          held.current = null;
        };
        window.addEventListener('keydown', key, true);
        at.off = () => window.removeEventListener('keydown', key, true);
        held.current = at;
        edge.setPointerCapture(event.pointerId);
        edge.classList.add('held');
        holdingColumn(true);
      }}
      onPointerMove={(event) => held.current?.holding.move(event.clientX)}
      onPointerUp={(event) => end(event.currentTarget, 'letGo')}
      onPointerCancel={(event) => end(event.currentTarget, 'callOff')}
      // Where the pointer is taken from it without being let go, it is let go where it was last.
      onLostPointerCapture={(event) => end(event.currentTarget, 'letGo')}
      onClick={(event) => event.stopPropagation()}
      onDblClick={(event) => {
        event.stopPropagation();
        if (width !== null) save(widens(name, null));
      }}
      onKeyDown={(event) => {
        const by = event.key === 'ArrowLeft' ? -1 : event.key === 'ArrowRight' ? 1 : 0;
        if (!by) return;
        event.preventDefault();
        event.stopPropagation();
        const { head, table } = placed(event.currentTarget);
        if (!head || !table) return;
        save(stepWidth(name, by, head.getBoundingClientRect().width / sizeOf(table)));
      }}
    />
  );
}
