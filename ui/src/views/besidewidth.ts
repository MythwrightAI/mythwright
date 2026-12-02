// How wide a panel beside a page's body is (a document's comments, a
// table's tools): as wide as it was left, kept in the browser under its
// own name, the reader's as the Tools panel's width is beside a channel.
//
// The width is a property of the grid that holds the body and the panel,
// so that the panel's edge sets it straight onto the layout while it is
// held (`edge.tsx`). Until the reader says how wide it is, it is the usual
// width, which grows with the size of text; and the body keeps the greater
// share of a narrow tab, so that a heading's long word is not cut off for
// the panel.

import { signal } from '@preact/signals';
import { LEAST_WIDTH, widthOf } from '../context.ts';
import { PANEL_WIDTH } from './edge.tsx';

/** A panel's width, and what changes it. */
export interface BesideWidth {
  /** The style of what holds the body and, where it is open, the panel beside it. */
  style: (beside: boolean) => Record<string, string>;
  /** Makes it this wide; kept once the edge is let go of (`done`). */
  set: (width: number, done: boolean) => void;
}

/** The width of a panel kept under `saved` in the browser. */
export function besideWidth(saved: string): BesideWidth {
  const read = (): string | null => {
    try {
      return localStorage.getItem(saved);
    } catch {
      return null;
    }
  };
  const width = signal<number>(widthOf(typeof localStorage === 'undefined' ? null : read()));
  const said = signal<boolean>(typeof localStorage !== 'undefined' && read() !== null);
  return {
    style: (beside) => ({
      [PANEL_WIDTH]: said.value ? `${width.value}px` : `calc(${width.value}px * var(--size))`,
      gridTemplateColumns: beside ? `minmax(min(360px, 60%), 1fr) minmax(min(${LEAST_WIDTH}px, 40%), var(${PANEL_WIDTH}))` : 'minmax(0, 1fr)',
    }),
    set: (next, done) => {
      width.value = next;
      said.value = true;
      if (!done) return;
      try {
        localStorage.setItem(saved, String(next));
      } catch {
        /* not remembered */
      }
    },
  };
}
