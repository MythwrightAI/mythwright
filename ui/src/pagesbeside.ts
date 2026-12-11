// A page with another drawn beside it in the same view (card 1221, the page builder's P7): the page and one of its
// branches, or two branches, side by side, each written in place by its own editor, live with others, as each is on
// its own (`views/designbranches.tsx`). One beside each page at most, by the page's id, as long as the client is open:
// what is beside is how it is read now, nothing of the page's own.

import { signal } from '@preact/signals';

/** What is drawn beside each page, by the page's id. */
export const besides = signal<Record<string, string | null>>({});

/** Draws `beside` beside the page `page`, or nothing beside it. */
export function showBeside(page: string, beside: string | null): void {
  besides.value = { ...besides.value, [page]: beside === page ? null : beside };
}
