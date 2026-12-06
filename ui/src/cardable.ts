// A plain table that becomes cards where its own room is narrow (card 942; the owner, 2026-12-04: "lets make it so
// tables are responsive and become cards when squished / mobile view"). Which width that is, is the table's own
// container's (`views/cardable.tsx`, `cardable.css`), never the window's: a drawer squeezes a page and the window stays
// as it was. As cards, each row is a card: its first cell its title, each other cell a line under it said by its
// column's head, and a cell of actions alone (no head, only something to press) at the card's corner. The heads are
// read here, a function of the table as it is drawn, and given to each cell as `data-label`.

/** What each column of `table` is called, by its last row of heads: a head said by `aria-label` where it has no words. */
export function headsOf(table: HTMLTableElement): string[] {
  const row = table.tHead?.rows[table.tHead.rows.length - 1];
  if (!row) return [];
  const heads: string[] = [];
  for (const cell of Array.from(row.cells)) {
    const said = (cell.textContent ?? '').trim() || (cell.getAttribute('aria-label') ?? '').trim();
    for (let span = 0; span < Math.max(1, cell.colSpan); span++) heads.push(said);
  }
  return heads;
}

/** Gives each cell of `table`'s rows what its column is called (`data-label`), and marks a cell of actions alone (`data-acts`). */
export function labelled(table: HTMLTableElement): void {
  // A table with no heads is cards all the same: a title and its lines, unsaid.
  const heads = headsOf(table);
  for (const body of Array.from(table.tBodies)) {
    for (const row of Array.from(body.rows)) {
      let at = 0;
      for (const cell of Array.from(row.cells)) {
        const head = heads[at] ?? '';
        if (heads.length > 0 && cell.dataset.label !== head) cell.dataset.label = head;
        // Something to press and nothing said, under no head: the row's actions, which stand at the card's corner.
        const acts = head === '' && at > 0 && cell.querySelector('button, a, [role="button"]') !== null && (cell.textContent ?? '').trim().length <= 2;
        if (acts !== (cell.dataset.acts === '')) {
          if (acts) cell.dataset.acts = '';
          else delete cell.dataset.acts;
        }
        at += Math.max(1, cell.colSpan);
      }
    }
  }
}
