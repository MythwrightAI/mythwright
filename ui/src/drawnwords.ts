// What a block drawn in place of its text (`write/drawn.ts`) and what draws it
// say to each other, with nothing of either in it, so that what draws a block
// (`views/`) need not know the editor.

/**
 * The event a drawing sends from inside its block, its `detail` the block's text as it is to be: the editor writes it
 * as any change of the page, where the page is written; anywhere else nothing hears it.
 */
export const REWRITE = 'drawn-rewrite';

/** Asks for the block `from` is drawn inside to say `words`; whether it is in a page that is written. */
export function rewrite(from: Element, words: string): boolean {
  const host = from.closest('.writer-drawn');
  if (!host) return false;
  host.dispatchEvent(new CustomEvent(REWRITE, { detail: words }));
  return true;
}

/** Whether `at` is drawn in a page that is written, where its block's text may be changed from the drawing. */
export const written = (at: Element | null): boolean => at?.closest('.writer-drawn') !== null && at?.closest('.ProseMirror[contenteditable="true"]') !== null;
