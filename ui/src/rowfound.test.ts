import assert from 'node:assert/strict';
import { test } from 'node:test';
import { openedRow, sweepFrom } from './rowfound.ts';

test("the row a drawer is open on is its table's where the drawer is that table's row, and nobody's otherwise", () => {
  assert.equal(openedRow({ tab: { kind: 'table', project: 'shop', name: 'runs' }, row: 'shop-runs-7' }, 'shop', 'runs'), 'shop-runs-7');
  assert.equal(openedRow({ tab: { kind: 'table', project: 'shop', name: 'runs' }, row: 'shop-runs-7' }, 'shop', 'notes'), null);
  assert.equal(openedRow({ tab: { kind: 'table', project: 'shop', name: 'runs' } }, 'shop', 'runs'), null);
  assert.equal(openedRow(undefined, 'shop', 'runs'), null);
});

test('a row whose drawer says its own page, a row with a page, is still the row its table marks', () => {
  assert.equal(openedRow({ tab: { kind: 'row', project: 'shop', name: 'notes', id: 'shop-notes-2' } }, 'shop', 'notes'), 'shop-notes-2');
  assert.equal(openedRow({ tab: { kind: 'row', project: 'shop', name: 'notes', id: 'shop-notes-2' } }, 'shop', 'runs'), null);
  assert.equal(openedRow({ tab: { kind: 'row', project: 'cafe', name: 'notes', id: 'cafe-notes-2' } }, 'shop', 'notes'), null);
});

/** A table row as far as marking it reads one: its box, its cells' boxes and whether it is marked. */
function fakeRow(): HTMLTableRowElement {
  const cell = { getBoundingClientRect: () => ({ left: 40 }), style: { setProperty: () => {} } };
  return {
    isConnected: true,
    getAttribute: (name: string) => (name === 'aria-current' ? 'true' : null),
    getBoundingClientRect: () => ({ left: 0 }),
    cells: [cell],
  } as unknown as HTMLTableRowElement;
}

test('the watch on a marked row ends as the mark leaves it, with no resize needed to end it', () => {
  const live = new Set<object>();
  const was = globalThis.ResizeObserver;
  globalThis.ResizeObserver = class {
    observe(): void {
      live.add(this);
    }
    unobserve(): void {}
    disconnect(): void {
      live.delete(this);
    }
  } as unknown as typeof ResizeObserver;
  try {
    // As Preact 11 holds a ref: called with the row, what it returns kept; as the ref leaves the row, what it returned
    // is called where it is a function, and the ref is called with nothing where it is not.
    const marked = (row: HTMLTableRowElement) => {
      const kept = sweepFrom(row);
      return () => (typeof kept === 'function' ? kept() : sweepFrom(null));
    };
    for (let time = 0; time < 3; time += 1) {
      const leave = marked(fakeRow());
      assert.equal(live.size, 1, 'the marked row watched once');
      leave();
      assert.equal(live.size, 0, 'nothing watched once the mark moved on');
    }
  } finally {
    globalThis.ResizeObserver = was;
  }
});
