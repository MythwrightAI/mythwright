// The layout block chosen on a page (card 1221), by its id: what the Design
// panel outlines and changes. Kept by id and never by where the block is
// drawn, so that it stays the same block as blocks are put in before it,
// as it or another is opened as its text and drawn again, and as others
// write the page (`blockids.ts`, `write/blockmarked.ts`).
//
// The Design panel chooses (`pagedesign.ts`, a press on the page while it is
// open); a check may too (`window.__chooseBlock`, as `app.tsx` offers
// `__turnTabs`). A block that says no id is given one by the editor it is
// drawn in, asked by an event from where it is drawn (`askBlockNamed`).

import { signal } from '@preact/signals';
import { useEffect } from 'preact/hooks';

/** The block chosen: of which page, and its id. */
export const chosenBlock = signal<{ page: string; id: string } | null>(null);

/** Chooses the block `id` of the page `page`, or none. */
export function chooseBlock(page: string | null, id: string | null): void {
  chosenBlock.value = page === null || id === null ? null : { page, id };
}

if (typeof window !== 'undefined') (window as unknown as { __chooseBlock: typeof chooseBlock }).__chooseBlock = chooseBlock;

/** What a block drawn in an editor asks it, from where it is drawn: to be given an id where it says none. */
export const NAME_ASKED = 'block-name-asked';

/**
 * The id of the block drawn at `drawn`, given one by the editor it is drawn in where it says none (written into its
 * text, `write/blockmarked.ts`); nothing where no editor that may be written heard.
 */
export function askBlockNamed(drawn: Element): string | null {
  const asked = { id: null as string | null };
  drawn.dispatchEvent(new CustomEvent(NAME_ASKED, { bubbles: true, detail: asked }));
  return asked.id;
}

/** An id as a value of a selector, quoted. */
const quoted = (id: string) => `"${id.replace(/["\\]/g, '\\$&')}"`;

/**
 * Where the block `id` is in `root`: drawn (`data-block`), else shown as its text, or inside the text of the block it
 * is in (`data-block-text`); the first in the page where two say it.
 */
export function blockElement(root: ParentNode, id: string): HTMLElement | null {
  return root.querySelector<HTMLElement>(`[data-block=${quoted(id)}]`) ?? root.querySelector<HTMLElement>(`[data-block-text~=${quoted(id)}]`);
}

/**
 * Outlines the block chosen of the page `page` where it is drawn in what `rootOf` gives, again as the page is drawn
 * anew. A block shown as its text is marked by the editor (`blockmarked.ts`), which draws its own nodes.
 */
export function useChosenOutline(rootOf: () => Element | null | undefined, page: string | null): void {
  const chosen = chosenBlock.value;
  const id = chosen && page !== null && chosen.page === page ? chosen.id : null;
  useEffect(() => {
    const root = rootOf();
    if (!root) return;
    const mark = () => {
      const drawn = id === null ? null : root.querySelector<HTMLElement>(`[data-block=${quoted(id)}]`);
      for (const one of root.querySelectorAll<HTMLElement>('[data-block][data-chosen]')) if (one !== drawn) one.removeAttribute('data-chosen');
      if (drawn && !drawn.hasAttribute('data-chosen')) drawn.setAttribute('data-chosen', '');
    };
    mark();
    if (id === null) return;
    // Only what is put in and taken out is watched: the mark is an attribute, which wakes nothing here.
    const watching = new MutationObserver(mark);
    watching.observe(root, { childList: true, subtree: true });
    return () => {
      watching.disconnect();
      for (const one of root.querySelectorAll('[data-block][data-chosen]')) one.removeAttribute('data-chosen');
    };
  }, [id, rootOf()]);
}
