// The rows of a table drawn a window at a time (`TableLayout`, `windowed.tsx`): the room above and below them, the
// heads of the bands, the rows in hand and the room of each still to be read, and what scrolling does to them.

import type { ComponentChildren } from 'preact';
import { useEffect, useLayoutEffect, useRef } from 'preact/hooks';
import type { Placed, Reading } from '../rowsread.ts';
import { said as liveSaid } from '../rowslive.ts';
import type { Mark } from '../rowslive.ts';
import type { Row } from '../table.ts';
import { anchorAt, drawn, keyOf, measured, paged, roomFor, shifted, totalOf, yOf } from '../window.ts';
import type { Odd, Segment } from '../window.ts';
import type { PagedDrawing } from './pagedrows.tsx';
import { useKept } from './returned.tsx';

/** How tall a row and a band's head are taken to be before one was drawn. */
const FIRST = 34;

/** Where the reader is: what scrolls, where the room's top stands among the rows, and how much is on the screen below the heads. */
interface Place {
  top: number;
  base: number;
  view: number;
  /** Where the rows begin inside what scrolls: under the heads. */
  head: number;
}

/**
 * The rows drawn a window at a time: the room above and below them, the
 * heads of the bands, the rows in hand and the room of each still to be
 * read, and what scrolling does to them. Where they are read as they are
 * wanted (`reading`), what is drawn is asked for, and what changed since
 * is marked and counted.
 */
export function useWindowed(
  drawing: PagedDrawing,
  reading: Reading | undefined,
  going: { page: number; placed: () => Placed | null; took: () => void },
  wrap: boolean,
  wide: number,
  line: (row: Row, band: string, rank?: number, kept?: string, mark?: Mark, marked?: boolean) => ComponentChildren,
) {
  const scroller = useRef<HTMLDivElement>(null);
  const body = useRef<HTMLTableSectionElement>(null);
  // The scrollbar beside the rows alone, never over the head (card 977): its track begins where the head ends, as tall as
  // it is measured, said as `--grid-head` (`table.css`), and again as the head changes height (a group's headings, a size).
  useEffect(() => {
    const box = scroller.current;
    const head = box?.querySelector(':scope > table > thead');
    if (!box || !head) return;
    const said = () => box.style.setProperty('--grid-head', `${head.getBoundingClientRect().height}px`);
    said();
    const sized = new ResizeObserver(said);
    sized.observe(head);
    return () => sized.disconnect();
  }, []);
  const [place, setPlace] = useKept<Place>('rows.place', { top: 0, base: 0, view: 800, head: FIRST });
  // How tall a row is (the first drawn, measured), a band's head, and the rows measured otherwise, by band.
  const [sizes, setSizes] = useKept<{ each: number; head: number; odd: Record<string, Odd> }>('rows.sizes', { each: FIRST, head: FIRST, odd: {} });
  const segments: Segment[] = drawing.bands.map((band) => ({ key: band.key, head: band.headed ? sizes.head : 0, count: band.count, open: band.open, odd: sizes.odd[band.key] ?? [] }));
  const total = totalOf(segments, sizes.each);
  const room = roomFor(total);
  const y0 = place.top + place.base;
  const shown = drawn(segments, sizes.each, y0, y0 + place.view);
  // Where the page puts what scrolls itself: what it set is no move of the reader's.
  const putting = useRef<number | null>(null);
  const was = useRef<{ segments: Segment[]; each: number } | null>(null);

  // The rows of what is drawn, asked for as they are wanted.
  useEffect(() => {
    if (!reading) return;
    for (const piece of shown.pieces) {
      if (piece.head) continue;
      // Of a page, its ranks are among every row of the band from where the page begins.
      const span = drawing.span?.(piece.key) ?? null;
      const from = span?.from ?? 0;
      reading.want(bandOf(piece.key), piece.from + from, piece.to + from, span);
    }
  });

  const read = () => {
    const box = scroller.current;
    const rows = body.current;
    if (!box || !rows) return;
    const top = box.scrollTop;
    const head = rows.getBoundingClientRect().top - box.getBoundingClientRect().top + top;
    // Where the page put what scrolls itself is where the reader was: what it set is no move of theirs.
    const from = putting.current === null ? place : { top: putting.current, base: place.base };
    putting.current = null;
    const next = paged(from, top, total, Math.max(1, box.clientHeight - head));
    if (next.put !== undefined) {
      putting.current = next.put;
      box.scrollTop = next.put;
    }
    const now = { top: next.put ?? top, base: next.base, view: box.clientHeight - head, head };
    if (now.top !== place.top || now.base !== place.base || now.view !== place.view || now.head !== place.head) setPlace(now);
  };

  // Measured as it is drawn: what is on the screen and how tall rows are. How wide each column is was measured once and
  // kept (`colwidths.ts`): a column does not narrow or widen as rows pass.
  useLayoutEffect(() => {
    const box = scroller.current;
    const rows = body.current;
    if (!box || !rows) return;
    let { each, head } = sizes;
    const odd = { ...sizes.odd };
    const lines = [...rows.querySelectorAll<HTMLTableRowElement>(':scope > tr[data-rank]')];
    const tall = (row: HTMLTableRowElement) => {
      const next = row.nextElementSibling;
      return row.getBoundingClientRect().height + (next instanceof HTMLTableRowElement && next.classList.contains('grid-within') ? next.getBoundingClientRect().height : 0);
    };
    const plain = lines.find((row) => !(row.nextElementSibling instanceof HTMLTableRowElement && row.nextElementSibling.classList.contains('grid-within')));
    if (plain && !wrap) each = Math.round(plain.getBoundingClientRect().height * 100) / 100;
    const gatheredRow = rows.querySelector<HTMLElement>(':scope > tr.grid-gathered');
    if (gatheredRow) head = Math.round(gatheredRow.getBoundingClientRect().height * 100) / 100;
    for (const row of lines) {
      const key = row.dataset.band ?? keyOf(null);
      const rank = Number(row.dataset.rank);
      odd[key] = measured(each, odd[key] ?? [], rank, tall(row), shown.pieces[0] && !shown.pieces[0].head ? shown.pieces[0].from : 0);
    }
    if (wrap && lines.length > 0 && Object.values(odd).every((list) => list.length === 0)) each = tall(lines[0]!);
    if (each !== sizes.each || head !== sizes.head || JSON.stringify(odd) !== JSON.stringify(sizes.odd)) setSizes({ each, head, odd });
  });

  // What stands at the top of the screen stays there as what is above it is measured, read in or counted again.
  useLayoutEffect(() => {
    const box = scroller.current;
    const now = { segments, each: sizes.each };
    const before = was.current;
    was.current = now;
    if (!box || !before || before.segments.length === 0) return;
    const y = place.top + place.base;
    if (y <= 0) return;
    const there = shifted(before, now, y);
    if (Math.abs(there - y) < 0.5) return;
    const top = Math.max(0, there - place.base);
    putting.current = top;
    box.scrollTop = top;
    setPlace({ ...place, top });
  });

  const turnedTo = useRef(going.page);
  useLayoutEffect(() => {
    if (turnedTo.current === going.page) return;
    turnedTo.current = going.page;
    if (scroller.current) scroller.current.scrollTop = 0;
  }, [going.page]);

  // A row read about once the view was read again is kept where it was, and one gone to is brought into view.
  useLayoutEffect(() => {
    const placed = going.placed();
    const box = scroller.current;
    if (!placed || !box) return;
    const segment = segments.find((one) => one.key === placed.key);
    // Gone to in a band that is folded: the band is opened first, and the row placed once it is drawn.
    if (segment && !segment.open && placed.from === null) return drawing.unfold(placed.key);
    // Read a page at a time, it is placed among its page's rows, once that is the page drawn.
    const span = drawing.span?.(placed.key) ?? null;
    if (span && (placed.to < span.from || placed.to >= span.to)) return;
    const to = yOf(segments, sizes.each, placed.key, placed.to - (span?.from ?? 0));
    const from = placed.from === null || span ? null : yOf(segments, sizes.each, placed.key, placed.from);
    // Not yet counted as far as it stands: placed once it is.
    if (to === null || (placed.from !== null && !span && from === null)) return;
    going.took();
    if (from !== null) {
      const top = Math.max(0, place.top + (to - from));
      putting.current = top;
      box.scrollTop = top;
      return setPlace({ ...place, top });
    }
    // Brought into view a few rows from the top, as a reader dragging the scrollbar there would: a jump past the cap is a jump among all the rows.
    const y = Math.max(0, to - 2 * sizes.each);
    const most = room - place.view;
    const near = y - place.base;
    box.scrollTop = total <= room || (near >= 0 && near <= most && Math.abs(near - place.top) <= 2 * place.view) ? near : Math.round(Math.min(1, y / Math.max(1, total - place.view)) * most);
  });

  // The room on the screen changes with the window.
  useEffect(() => {
    const box = scroller.current;
    if (!box || typeof ResizeObserver === 'undefined') return;
    read();
    const seen = new ResizeObserver(() => read());
    seen.observe(box);
    return () => seen.disconnect();
  }, []);

  // Past the cap the page puts back where it was itself, since a place in the room is no place among the rows by itself.
  useLayoutEffect(() => {
    const box = scroller.current;
    if (!box || total <= room || place.top === 0) return;
    putting.current = place.top;
    box.scrollTop = place.top;
  }, []);

  // Where the keyboard was in a row that is no longer drawn, what scrolls has it, so that the keys go on scrolling.
  const had = useRef(false);
  useLayoutEffect(() => {
    if (had.current && scroller.current && (document.activeElement === document.body || document.activeElement === null)) scroller.current.focus({ preventScroll: true });
    had.current = scroller.current?.contains(document.activeElement) ?? false;
  });
  const focused = () => (had.current = true);
  // Given to something else outside it (the drawer, by its keys), the keyboard is not the table's to take back as it is
  // drawn again: only where it went to nothing, as it does with the row it was in, is it kept here. Read as it leaves,
  // since the table may not be drawn again before then (a row's drawer opened over it, card 976).
  useEffect(() => {
    const box = scroller.current;
    if (!box) return;
    const left = (event: FocusEvent) => {
      const to = event.relatedTarget;
      if (to instanceof Node && !box.contains(to)) had.current = false;
    };
    box.addEventListener('focusout', left);
    return () => box.removeEventListener('focusout', left);
  }, []);

  const pieces: ComponentChildren[] = [];
  // Room as tall as nothing is not drawn: a table whose rows are all on the screen is its rows alone.
  const empty = (key: string, height: number) =>
    height > 0 && (
      <tr key={key} class="grid-room" aria-hidden="true">
        <td colSpan={wide} style={`height:${height}px`} />
      </tr>
    );
  pieces.push(empty('room-before', Math.max(0, shown.top - place.base)));
  for (const piece of shown.pieces) {
    const band = bandOf(piece.key);
    if (piece.head) {
      pieces.push(
        <tr key={`head ${piece.key}`} class="grid-gathered">
          <td colSpan={wide}>{drawing.head(piece.key)}</td>
        </tr>,
      );
      continue;
    }
    const odd = sizes.odd[piece.key] ?? [];
    // Read again in part, a row may be held at two places for a moment: it is drawn at one.
    const seen = new Set<string>();
    let waiting = 0;
    let waitFrom = piece.from;
    const flush = (rank: number) => {
      if (waiting > 0) pieces.push(empty(`wait ${piece.key} ${waitFrom}`, waiting));
      waiting = 0;
      waitFrom = rank;
    };
    for (let rank = piece.from; rank < piece.to; rank++) {
      const row = drawing.rowAt(piece.key, rank);
      if (!row || seen.has(row.id)) {
        if (waiting === 0) waitFrom = rank;
        waiting += odd.find(([at]) => at === rank)?.[1] ?? sizes.each;
        continue;
      }
      flush(rank);
      seen.add(row.id);
      pieces.push(line(row, band ?? '', rank, piece.key, reading?.live.marks[row.id], reading?.marked === row.id));
    }
    flush(piece.to);
  }
  pieces.push(empty('room-after', Math.max(0, room - (shown.bottom - place.base))));
  // What changed since the view was read, counted at the top of the table, with the one press that reads it again where the reader is.
  const changed = reading && liveSaid(reading.live);
  const showAgain = () => {
    const at = anchorAt(segments, sizes.each, place.top + place.base);
    const id = at && at.rank >= 0 ? drawing.rowAt(at.key, at.rank)?.id : undefined;
    // Read a page at a time, the page is read again where it is: reading about the row at the top would read past it.
    reading?.again(at && id && !drawing.span ? { key: at.key, id, rank: at.rank } : undefined);
  };
  // Shown as it comes (the owner, 2026-12-01: "can we just make it update in real time?"): a moment after the last
  // change is heard, the view is read again where the reader is, so what stands at the top of the screen stays there.
  const again = useRef(showAgain);
  again.current = showAgain;
  useEffect(() => {
    if (!changed) return;
    const soon = setTimeout(() => again.current(), SHOWN_AFTER_MS);
    return () => clearTimeout(soon);
  }, [changed]);
  const live = changed && (
    <div class="grid-live" style={`top:${place.head}px`}>
      <div class="grid-live-line" role="status">
        <span>{changed}</span>
        <button type="button" onClick={showAgain}>
          Show
        </button>
      </div>
    </div>
  );
  return { scroller, body, onScroll: read, focused, drawn: pieces, paging: total > room, live };
}

/** How long after the last change heard the view is read again by itself: long enough for a burst to be read once. */
const SHOWN_AFTER_MS = 500;

/** The band a key is of: `null` for the one band of a view gathered by no column. */
export function bandOf(key: string): string | null {
  return key.startsWith('=') ? key.slice(1) : null;
}
