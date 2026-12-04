// Rows that make a tree (a process and what is under it), as the one
// table view sets them in: each by how deep it is under the rows the view
// shows. One whose row above it the view does not show (filtered away) is
// set in under the nearest above that it shows, so that what is drawn
// never looks to be under a row that is not there. Laid out as a table
// that is not sorted or gathered, and only so: sorted, the rows above one
// are not what it is under. A function of plain values, with its cases in
// `rowtree.test.ts`.

import type { Row } from './table.ts';

/**
 * How deep each row the view shows (`shown`) is under another it shows, by its id: none where it is under none. `all`
 * is every row, through which what is under a row the view leaves out is followed up.
 */
export function depthsOf(shown: readonly Row[], all: readonly Row[], under: (row: Row) => string | null): Map<string, number> {
  const every = new Map(all.map((row) => [row.id, row]));
  for (const row of shown) every.set(row.id, row);
  const showing = new Set(shown.map((row) => row.id));
  const depths = new Map<string, number>();
  // The nearest row above that the view shows: none at a root, or where `under` loops.
  const above = (row: Row): Row | null => {
    const passed = new Set([row.id]);
    let at = under(row);
    while (at !== null && !passed.has(at)) {
      const next = every.get(at);
      if (!next) return null;
      if (showing.has(at)) return next;
      passed.add(at);
      at = under(next);
    }
    return null;
  };
  const depthOf = (row: Row, path: Set<string>): number => {
    const known = depths.get(row.id);
    if (known !== undefined) return known;
    const parent = above(row);
    const depth = parent && !path.has(parent.id) ? depthOf(parent, new Set(path).add(row.id)) + 1 : 0;
    depths.set(row.id, depth);
    return depth;
  };
  for (const row of shown) depthOf(row, new Set());
  for (const [id, depth] of depths) if (depth === 0) depths.delete(id);
  return depths;
}
