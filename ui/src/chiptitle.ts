// What a chip says on hovering it (cards 999 and 1181, held together by 1199): what its option means where its field
// says, else its whole words only where they are cut with an ellipsis. A chip that shows all it says has no title, so
// a word nothing describes says nothing more than itself, as `described.mjs` holds, and one cut says what was cut, as
// `unbroken.mjs` does. Whether a chip is cut changes with the room it is in, so one observer of their sizes, shared by
// every chip on the page, says it as each is drawn and again as its room changes.
//
// Nothing here imports from the page.

/** What a chip is titled: what its option means where said, else its words where they are cut, else nothing. */
export function chipTitle(described: string | null | undefined, words: string, cut: boolean): string | null {
  if (described) return described;
  return cut && words !== '' ? words : null;
}

/** Each chip's words held, by the element its words are cut in. */
const held = new WeakMap<Element, { chip: HTMLElement; words: string }>();
let sized: ResizeObserver | null = null;

/** Whether the words of an element are wider than its room, and so cut. */
const cutOf = (inner: Element) => inner.scrollWidth > inner.clientWidth;

/**
 * Titles `chip` with `words` wherever they are cut in `inner` (its `.tag-words`), as it is drawn and as its room
 * changes; nothing where they are whole. For a chip whose option says nothing of itself; the returned function stops it.
 */
export function titledWhereCut(chip: HTMLElement, inner: HTMLElement, words: string): () => void {
  if (typeof ResizeObserver === 'undefined') return () => undefined;
  sized ??= new ResizeObserver((entries) => {
    for (const entry of entries) {
      const one = held.get(entry.target);
      if (!one) continue;
      const title = chipTitle(null, one.words, cutOf(entry.target));
      if (title === null) one.chip.removeAttribute('title');
      else one.chip.setAttribute('title', title);
    }
  });
  held.set(inner, { chip, words });
  sized.observe(inner);
  return () => {
    held.delete(inner);
    sized?.unobserve(inner);
  };
}
