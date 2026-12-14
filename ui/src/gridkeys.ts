// A table by keys alone, as the WAI-ARIA grid pattern has one: the table
// is tabbed into once (its scroller), the arrows and h, j, k and l go cell
// by cell, Enter or F2 changes the cell, Escape leaves it with the
// keyboard back on the cell, Tab goes on to the next cell (changing one, it
// keeps what was written first), and Ctrl and Enter opens the row. Home,
// End and the page keys stay the scroller's, which go to the table's ends.
// A table drawn a window at a time (`views/windowed.tsx`) has rows that
// are not on the page: a move past the last row drawn scrolls the next one
// into the window and goes to it as it is drawn. Where the keyboard goes
// is the pure part (`keymoves.ts`, `gridStep`).

import { gridStep } from './keymoves.ts';
import type { GridMove } from './keymoves.ts';

/** What has the keyboard in a cell: its button, the words of one that is only read, a flag's box. */
const IN_CELL = ':scope > button.cell, :scope > .cell.read, :scope > label.cell > input';

const rowsOf = (table: Element) => [...table.querySelectorAll<HTMLTableRowElement>(':scope > tbody > tr[data-row]')];
// Neither the place a column is added from nor the empty column that takes what is left of the room (card 1315) is a
// cell the keyboard goes to: a Tab into the empty one went nowhere, and on out of the table.
const cellsOf = (row: Element) => [...row.querySelectorAll<HTMLTableCellElement>(':scope > td:not(.grid-adds, .grid-fill)')];
const targetIn = (cell: Element | undefined) => (cell?.querySelector<HTMLElement>(IN_CELL) ?? null) as HTMLElement | null;

/** The table `element` is in, the row and the cell, where it is in a cell of one. */
function placeOf(element: Element | null): { scroller: HTMLElement; table: HTMLTableElement; row: HTMLTableRowElement; cell: HTMLTableCellElement } | null {
  const cell = element?.closest<HTMLTableCellElement>('table.grid > tbody > tr[data-row] > td') ?? null;
  const row = cell?.parentElement as HTMLTableRowElement | null;
  const table = row?.closest<HTMLTableElement>('table.grid') ?? null;
  const scroller = table?.closest<HTMLElement>('.grid-scroll') ?? null;
  return cell && row && table && scroller ? { scroller, table, row, cell } : null;
}

/** Whether a cell is being changed where `element` is. */
const editingAt = (element: Element | null) => Boolean(element?.closest('td.editing, .cell-edit'));

function focusCell(cell: Element | undefined): boolean {
  const target = targetIn(cell);
  if (!target) return false;
  target.focus({ preventScroll: true });
  target.closest('td')?.scrollIntoView({ block: 'nearest', inline: 'nearest' });
  return true;
}

/** Waits a few frames for what is drawn as the table scrolls, and goes to the cell `find` finds then. */
function whenDrawn(find: () => Element | undefined, frames = 12): void {
  const look = (left: number) => {
    if (focusCell(find()) || left === 0) return;
    requestAnimationFrame(() => look(left - 1));
  };
  requestAnimationFrame(() => look(frames));
}

/** The first row of the table in sight under its heads. */
function firstInSight(scroller: HTMLElement, table: Element): HTMLTableRowElement | undefined {
  const head = table.querySelector('thead')?.getBoundingClientRect().bottom ?? scroller.getBoundingClientRect().top;
  return rowsOf(table).find((row) => row.getBoundingClientRect().bottom > head + 2);
}

/** A move from the cell `element` is in, or into the table from its scroller: whether it was one of a table's. */
export function gridMoved(element: Element | null, move: GridMove): boolean {
  if (element instanceof HTMLElement && element.matches('.grid-scroll')) {
    const table = element.querySelector('table.grid');
    const row = table && firstInSight(element, table);
    return row ? focusCell(cellsOf(row)[0]) : false;
  }
  const at = placeOf(element);
  if (!at || editingAt(element)) return false;
  const rows = rowsOf(at.table);
  const cells = cellsOf(at.row);
  const here = { row: rows.indexOf(at.row), col: cells.indexOf(at.cell) };
  const step = gridStep(here, move, rows.length, cells.length);
  if (!step) return false;
  // Past the last row drawn, or before the first, where the table has more: scrolled to, and gone to as it is drawn.
  const past = (move === 'down' && here.row === rows.length - 1) || (move === 'next' && step.row > here.row && here.row === rows.length - 1);
  const before = (move === 'up' && here.row === 0) || (move === 'prev' && step.row < here.row && here.row === 0);
  if ((past || before) && (past ? at.scroller.scrollTop + at.scroller.clientHeight < at.scroller.scrollHeight - 1 : at.scroller.scrollTop > 0)) {
    const id = at.row.dataset.row;
    at.scroller.scrollTop += (past ? 1 : -1) * at.row.offsetHeight;
    const col = move === 'next' ? 0 : move === 'prev' ? cells.length - 1 : here.col;
    whenDrawn(() => {
      const now = rowsOf(at.table);
      const was = now.findIndex((row) => row.dataset.row === id);
      const row = was < 0 ? undefined : now[was + (past ? 1 : -1)];
      return row ? cellsOf(row)[col] : undefined;
    });
    return true;
  }
  return focusCell(cellsOf(rows[step.row]!)[step.col]);
}

/** Changes the cell `element` is on, as pressing it does: whether it is one that is changed. */
export function gridEdit(element: Element | null): boolean {
  const at = placeOf(element);
  if (!at || editingAt(element)) return false;
  const target = targetIn(at.cell);
  if (!target || target.matches('.cell.read')) return false;
  target.click();
  return true;
}

/** Opens the row `element` is in, as its Open does. */
export function gridOpen(element: Element | null): boolean {
  const at = placeOf(element);
  const open = at?.row.querySelector<HTMLElement>('.grid-open');
  if (!open) return false;
  open.click();
  return true;
}

/**
 * Goes to the cell of row `id` at column `col` once it is drawn again, and keeps the keyboard there for the moments the
 * row is drawn again as what was written is kept (a row drawn anew loses the keyboard to the table): only while
 * nothing else took it, a box being written in or anything outside the table.
 */
let holding = 0;
function backTo(scroller: HTMLElement, id: string, col: number): void {
  // The latest cell left is the one held to: an earlier one still held lets go.
  const mine = ++holding;
  const look = (left: number) => {
    if (mine !== holding) return;
    const now = document.activeElement;
    const free = !now || now === document.body || now === scroller;
    const row = rowsOf(scroller.querySelector('table.grid') ?? scroller).find((one) => one.dataset.row === id);
    const target = targetIn(row ? cellsOf(row)[col] : undefined);
    if (target && free) {
      target.focus({ preventScroll: true });
      target.closest('td')?.scrollIntoView({ block: 'nearest', inline: 'nearest' });
    }
    if (left > 0 && (free || now === target || now?.closest('td.editing'))) requestAnimationFrame(() => look(left - 1));
  };
  requestAnimationFrame(() => look(30));
}

/** Tab, or Shift and Tab, from a cell: to the next cell, or the one before, keeping what was written in one being changed. */
export function gridTab(element: Element | null, step: 1 | -1): boolean {
  const at = placeOf(element);
  if (!at) return false;
  if (!editingAt(element)) return gridMoved(element, step > 0 ? 'next' : 'prev');
  const rows = rowsOf(at.table);
  const cells = cellsOf(at.row);
  const to = gridStep({ row: rows.indexOf(at.row), col: cells.indexOf(at.cell) }, step > 0 ? 'next' : 'prev', rows.length, cells.length);
  if (!to) return false;
  // Leaving the box keeps what was written in it, as the caret leaving does.
  (document.activeElement as HTMLElement | null)?.blur();
  backTo(at.scroller, rows[to.row]!.dataset.row ?? '', to.col);
  return true;
}

/**
 * Keeps the keyboard in a table whose cell was left by Enter or Escape: on that cell once it is drawn again, until the
 * function this hands back is called.
 */
export function keepGrid(scroller: HTMLElement): () => void {
  const left = (event: KeyboardEvent) => {
    if ((event.key !== 'Enter' && event.key !== 'Escape') || event.ctrlKey || event.metaKey || event.altKey || event.shiftKey) return;
    const from = event.target instanceof Element ? event.target : null;
    const at = from?.closest('td.editing') ? placeOf(from) : null;
    if (at) backTo(scroller, at.row.dataset.row ?? '', cellsOf(at.row).indexOf(at.cell));
  };
  scroller.addEventListener('keydown', left, true);
  return () => scroller.removeEventListener('keydown', left, true);
}
