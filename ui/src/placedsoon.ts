// A page's words read with its answers (card 1290), where the parser that reads them is fetched only for a page that
// has a question's or a tabs block (card 1321): it is the editor's, and was in the client's first script for every page.
// Until it is in, such a page's blocks are drawn from their words alone, as where they cannot be placed; then the page
// is drawn again with them read in place, by whatever read `placer` as it was drawn.

import { signal } from '@preact/signals';
import { partMissing } from './store.ts';

/** What reads a page's words with its answers, once it is fetched: nothing before. */
export const placer = signal<((markdown: string) => string) | null>(null);
let asked = false;

/** Whether `markdown` has a block that is read in its page: a question's or a tabs block. */
export const hasPlaced = (markdown: string): boolean => /(`{3,}|~{3,})\s*(decide|tabs)/i.test(markdown);

/** `markdown` read with its answers by `read` (`placer`'s value), or as it is until that is fetched, which this asks for. */
export function readPlacedWith(read: ((markdown: string) => string) | null, markdown: string): string {
  if (!hasPlaced(markdown)) return markdown;
  if (read) return read(markdown);
  if (!asked) {
    asked = true;
    void import('./decideplaced.ts').then((code) => (placer.value = code.readPlaced), partMissing);
  }
  return markdown;
}
