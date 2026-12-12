// How wide each of a table's columns is drawn, and which of them stay while the rest are scrolled sideways.
//
// A table at a desk is laid out as fixed (`table-layout: fixed`, `widths.css`): each column as wide as its `<col>`
// says, whatever its rows hold, and what is left of the room at its right taken by an empty column at its end, never
// shared out among its own (card 1315, as Notion's tables are). A column the view says a width of is that wide; one it
// says nothing of is as wide as the browser drew it once, laid out as it always was, by what is in it, the first time
// it was drawn with rows in it: measured then, at the usual size of text, and kept by the tab, so that it does not
// narrow or widen as rows pass, as rows are read in, or as its edge is held. So every column's width is known without
// asking the page, and what a column that stays begins at (the widths of those before it, added up) is the stylesheet's
// own sum of them: nothing is measured again as a column is made wider, and no row is drawn again for it. Only the
// room the table scrolls in is watched, for how many stay (`staying` in `columns.ts`): at a phone's width none, and
// there the table is laid out as it always was, by what is in it.

import { useLayoutEffect, useRef, useState } from 'preact/hooks';
import { staying } from '../columns.ts';
import { phone } from '../phone.ts';
import { useKept } from './returned.tsx';

/** What a column's `<col>` says of its width, by the size of the reader's text, from a width at the usual size. */
const sized = (width: number): string => `calc(${width}px * var(--size))`;

/** The size of text the table is drawn at, against the usual. */
export function sizeOf(table: Element): number {
  const said = parseFloat(getComputedStyle(table).getPropertyValue('--size'));
  return Number.isFinite(said) && said > 0 ? said : 1;
}

export interface Columns {
  table: { current: HTMLTableElement | null };
  /** Every column's width is known, and the table is laid out by them. */
  fixed: boolean;
  /** Some column's is not yet: the table is laid out by what is in it, as narrow as that, to be measured. */
  measuring: boolean;
  /** How many of the frozen columns stay. */
  stay: number;
  /** The style of the `nth` column's `<col>`. */
  col: (nth: number) => Record<string, string> | undefined;
  /** Where each column that stays begins, in the stylesheet's sums of the widths before it. */
  lefts: string[];
  /** The style that says where the `nth` column begins as it stays: nothing where it does not stay. */
  left: (nth: number) => string | undefined;
}

/**
 * The columns `names` of a table, in order, where the view says a width of those of `said` that are not nothing, the
 * first `count` of them frozen. `ready` says whether what the table has in it is drawn, so that a column is measured
 * by its rows and not by its head alone: a table read a window at a time has none drawn until they are read.
 */
export function useColumns(names: string[], said: (number | null)[], count: number, ready: () => boolean): Columns {
  const table = useRef<HTMLTableElement>(null);
  const desk = !phone.value;
  // Measured once, at the usual size of text, by name: kept by the tab, so a tab shown again is drawn as it was.
  const [natural, setNatural] = useKept<Record<string, number>>('rows.natural', {});
  // The room the table scrolls in, and the size of text, for how many of its frozen columns stay.
  const [room, setRoom] = useState<{ width: number; size: number }>({ width: 0, size: 1 });
  const widths = names.map((name, nth) => said[nth] ?? natural[name] ?? null);
  const unknown = names.filter((_, nth) => widths[nth] === null);
  const fixed = desk && unknown.length === 0;
  useLayoutEffect(() => {
    const grid = table.current;
    if (!grid || !desk || unknown.length === 0 || !ready()) return;
    const size = sizeOf(grid);
    const found: Record<string, number> = {};
    for (const name of unknown) {
      const head = grid.querySelector(`:scope > thead > tr:last-child > th[data-column="${CSS.escape(name)}"]`);
      if (head) found[name] = Math.round((head.getBoundingClientRect().width / size) * 100) / 100;
    }
    if (Object.keys(found).length > 0) setNatural((was) => ({ ...was, ...found }));
  });
  useLayoutEffect(() => {
    const grid = table.current;
    const box = grid?.parentElement;
    if (!grid || !box || count === 0 || typeof ResizeObserver === 'undefined') return;
    const put = () => {
      const next = { width: box.clientWidth, size: sizeOf(grid) };
      setRoom((was) => (was.width === next.width && was.size === next.size ? was : next));
    };
    put();
    const seen = new ResizeObserver(put);
    seen.observe(box);
    return () => seen.disconnect();
  }, [count > 0]);
  const known = widths.slice(0, count);
  const stay = fixed && count > 0 && room.width > 0 ? staying(known.map((width) => (width ?? 0) * room.size), count, room.width) : 0;
  const lefts: string[] = [];
  for (let nth = 0, at = 0; nth < stay; nth++) {
    lefts.push(`calc(${Math.round(at * 100) / 100}px * var(--size) - var(--side, 0px))`);
    at += known[nth] ?? 0;
  }
  return {
    table,
    fixed,
    measuring: desk && !fixed,
    stay,
    col: (nth) => {
      const width = widths[nth];
      return width === null || width === undefined ? undefined : { '--cw': sized(width) };
    },
    lefts,
    left: (nth) => (nth < stay ? `left:${lefts[nth]}` : undefined),
  };
}
