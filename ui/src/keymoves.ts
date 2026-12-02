// Where the keyboard goes by keys alone, worked out from what is on the
// page as plain values: a tree of the side panel as its lines, a table as
// rows and columns, a board as its columns of cards, and the frame as its
// panes. This is the pure part, with its cases (`keymoves.test.ts`); what
// reads the page and moves the keyboard is `treekeys.ts`, `gridkeys.ts`,
// `views/boardkeys.tsx` and `panekeys.ts`, each run by its commands
// (`commandlist.ts`), so that every key here is bound in the keymap and
// may be bound again.

/** A line of a tree as it shows: how deep it is (1 at the top), whether it is unfolded (`null`: nothing folds under it), and its name. */
export interface TreeLine {
  level: number;
  open: boolean | null;
  name: string;
}

export type TreeMove = 'down' | 'up' | 'open' | 'fold' | 'top' | 'end';

/** What a move in a tree comes to: the keyboard to another line, a line folded or unfolded, a line pressed (it opens its page). */
export type TreeStep = { focus: number } | { toggle: number } | { press: number };

/**
 * A move from line `at` of a tree, as the WAI-ARIA tree pattern has it: down and up through the lines showing; open
 * unfolds a folded line, goes into one unfolded, and presses one nothing folds under; fold folds an unfolded line and
 * goes up to the line over one that is not. Nothing where there is nowhere to go.
 */
export function treeStep(lines: TreeLine[], at: number, move: TreeMove): TreeStep | null {
  if (lines.length === 0) return null;
  if (at < 0 || at >= lines.length) return { focus: move === 'end' || move === 'up' ? lines.length - 1 : 0 };
  const line = lines[at]!;
  switch (move) {
    case 'down':
      return at + 1 < lines.length ? { focus: at + 1 } : null;
    case 'up':
      return at > 0 ? { focus: at - 1 } : null;
    case 'top':
      return at === 0 ? null : { focus: 0 };
    case 'end':
      return at === lines.length - 1 ? null : { focus: lines.length - 1 };
    case 'open':
      if (line.open === false) return { toggle: at };
      if (line.open === true) return lines[at + 1] && lines[at + 1]!.level > line.level ? { focus: at + 1 } : null;
      return { press: at };
    case 'fold': {
      if (line.open === true) return { toggle: at };
      for (let over = at - 1; over >= 0; over--) if (lines[over]!.level < line.level) return { focus: over };
      return null;
    }
  }
}

/**
 * The line a name typed in a tree comes to: the next after `at` whose name begins with what was typed, round again;
 * a letter typed over and over goes through the names that begin with it. -1 where none does.
 */
export function treeFind(lines: TreeLine[], at: number, typed: string): number {
  const query = typed.toLowerCase();
  if (!query) return -1;
  const same = [...query].every((one) => one === query[0]);
  // The same letter again goes on to the next that begins with it; more letters are matched from the line itself.
  const wanted = same && query.length > 1 ? query[0]! : query;
  const from = same && query.length > 1 ? at + 1 : query.length > 1 ? at : at + 1;
  for (let n = 0; n < lines.length; n++) {
    const one = (from + n + lines.length) % lines.length;
    if (lines[one]!.name.trim().toLowerCase().startsWith(wanted)) return one;
  }
  return -1;
}

/** A cell of a table, by its row and column as they are drawn. */
export interface GridAt {
  row: number;
  col: number;
}

export type GridMove = 'left' | 'right' | 'up' | 'down' | 'start' | 'end' | 'next' | 'prev';

/**
 * A move from cell `at` of a table `rows` by `cols`, as the WAI-ARIA grid pattern has it: the arrows stop at the
 * edges; Home and End go to the row's first and last cells; Tab goes on to the next cell and round to the next row,
 * and past the last cell (or before the first, back) leaves the table (`null`).
 */
export function gridStep(at: GridAt, move: GridMove, rows: number, cols: number): GridAt | null {
  if (rows <= 0 || cols <= 0) return null;
  const row = Math.min(Math.max(at.row, 0), rows - 1);
  const col = Math.min(Math.max(at.col, 0), cols - 1);
  switch (move) {
    case 'left':
      return { row, col: Math.max(0, col - 1) };
    case 'right':
      return { row, col: Math.min(cols - 1, col + 1) };
    case 'up':
      return { row: Math.max(0, row - 1), col };
    case 'down':
      return { row: Math.min(rows - 1, row + 1), col };
    case 'start':
      return { row, col: 0 };
    case 'end':
      return { row, col: cols - 1 };
    case 'next':
      if (col + 1 < cols) return { row, col: col + 1 };
      return row + 1 < rows ? { row: row + 1, col: 0 } : null;
    case 'prev':
      if (col > 0) return { row, col: col - 1 };
      return row > 0 ? { row: row - 1, col: cols - 1 } : null;
  }
}

/** A column of a board as the keyboard goes through it: its cards in the order shown, and whether more are to be read. */
export interface BoardLane {
  cards: string[];
  more: boolean;
}

export type BoardMove = 'left' | 'right' | 'up' | 'down' | 'top' | 'end';

/** Where a move on a board comes to: a card, or the column's Show more, which reads the cards not read yet. */
export type BoardStep = { column: number; card: number } | { more: number };

/**
 * A move from card `card` of column `column`: down and up in the column, down past its last card read to its Show
 * more; left and right to the nearest column beside it that has cards, at the same place in it or its last card; top
 * and end to the column's first and last. Nothing where there is nowhere to go.
 */
export function boardStep(lanes: BoardLane[], at: { column: number; card: number }, move: BoardMove): BoardStep | null {
  const lane = lanes[at.column];
  if (!lane) {
    const first = lanes.findIndex((one) => one.cards.length > 0);
    return first < 0 ? null : { column: first, card: 0 };
  }
  const last = lane.cards.length - 1;
  switch (move) {
    case 'down':
      if (at.card < last) return { column: at.column, card: at.card + 1 };
      return lane.more ? { more: at.column } : null;
    case 'up':
      return at.card > 0 ? { column: at.column, card: Math.min(at.card - 1, last) } : null;
    case 'top':
      return last >= 0 && at.card !== 0 ? { column: at.column, card: 0 } : null;
    case 'end':
      return last >= 0 && at.card !== last ? { column: at.column, card: last } : null;
    case 'left':
    case 'right': {
      const step = move === 'left' ? -1 : 1;
      for (let one = at.column + step; one >= 0 && one < lanes.length; one += step) {
        const beside = lanes[one]!;
        if (beside.cards.length > 0) return { column: one, card: Math.min(Math.max(at.card, 0), beside.cards.length - 1) };
      }
      return null;
    }
  }
}

/** The letters the columns of a board are chosen by while a card waits to be moved: a, b, c and on. */
export function columnLetters(count: number): string[] {
  return Array.from({ length: Math.min(count, 26) }, (_, nth) => String.fromCharCode(97 + nth));
}

/** The column a key chooses while a card waits to be moved: its letter, or its place counted from 1 (0 is the tenth). -1 for none. */
export function columnChosen(key: string, count: number): number {
  const at = /^[a-z]$/.test(key) ? key.charCodeAt(0) - 97 : /^[0-9]$/.test(key) ? (Number(key) + 9) % 10 : -1;
  return at >= 0 && at < Math.min(count, 26) ? at : -1;
}

/** The panes of the frame, in the order F6 goes through them: the rail, the side panel, a group's tabs and its page, the drawer. */
export type PaneKind = 'rail' | 'side' | 'tabs' | 'page' | 'drawer';
const ORDER: PaneKind[] = ['rail', 'side', 'tabs', 'page', 'drawer'];

/** A pane on the page: what it is, which group of tabs it is of (the tabs and the page), and where it is. */
export interface PaneBox {
  id: string;
  kind: PaneKind;
  left: number;
  top: number;
  right: number;
  bottom: number;
}

/** The panes in the order F6 goes through them: by kind, and the groups of a split in the order they stand, left to right, top to bottom. */
export function paneOrder(panes: PaneBox[]): PaneBox[] {
  // A group's tabs and its page go together: the groups in the order they stand, each its tabs then its page.
  const groupOf = (one: PaneBox) => (one.kind === 'tabs' || one.kind === 'page' ? (one.id.split(':')[1] ?? '') : null);
  const corners = new Map<string, { top: number; left: number }>();
  for (const one of panes) {
    const group = groupOf(one);
    if (group === null) continue;
    const was = corners.get(group);
    corners.set(group, { top: Math.min(was?.top ?? Infinity, one.top), left: Math.min(was?.left ?? Infinity, one.left) });
  }
  const groups = [...corners.entries()].sort(([, a], [, b]) => a.top - b.top || a.left - b.left).map(([group]) => group);
  const rank = (one: PaneBox) => {
    const group = groupOf(one);
    if (group === null) return one.kind === 'drawer' ? 1e6 : ORDER.indexOf(one.kind);
    return 10 + groups.indexOf(group) * 2 + (one.kind === 'page' ? 1 : 0);
  };
  return [...panes].sort((a, b) => rank(a) - rank(b));
}

/** The pane F6 (`step` 1) or Shift and F6 (-1) goes to from `from`, round again; the first (or last) where the keyboard is in none. */
export function paneCycle(panes: PaneBox[], from: string | null, step: 1 | -1): string | null {
  const order = paneOrder(panes);
  if (order.length === 0) return null;
  const at = order.findIndex((one) => one.id === from);
  if (at < 0) return order[step > 0 ? 0 : order.length - 1]!.id;
  return order[(at + step + order.length) % order.length]!.id;
}

/**
 * The pane beside `from` the way Ctrl and W then h, j, k or l go, as Vim's windows: of the panes wholly that way,
 * those that stand across from it first, then the nearest, then the one most in line with it. Nothing where none is.
 */
export function paneToward(panes: PaneBox[], from: string, way: 'h' | 'j' | 'k' | 'l'): string | null {
  const here = panes.find((one) => one.id === from);
  if (!here) return null;
  const SLACK = 2;
  const across = way === 'h' || way === 'l';
  const scored = panes
    .filter((one) => one.id !== from)
    .filter((one) => (way === 'h' ? one.right <= here.left + SLACK : way === 'l' ? one.left >= here.right - SLACK : way === 'k' ? one.bottom <= here.top + SLACK : one.top >= here.bottom - SLACK))
    .map((one) => {
      const gap = way === 'h' ? here.left - one.right : way === 'l' ? one.left - here.right : way === 'k' ? here.top - one.bottom : one.top - here.bottom;
      const overlap = across ? Math.min(one.bottom, here.bottom) - Math.max(one.top, here.top) : Math.min(one.right, here.right) - Math.max(one.left, here.left);
      const offset = across ? Math.abs((one.top + one.bottom) / 2 - (here.top + here.bottom) / 2) : Math.abs((one.left + one.right) / 2 - (here.left + here.right) / 2);
      return { one, gap: Math.max(0, gap), facing: overlap > 0, offset };
    })
    .sort((a, b) => Number(b.facing) - Number(a.facing) || a.gap - b.gap || a.offset - b.offset);
  return scored[0]?.one.id ?? null;
}
