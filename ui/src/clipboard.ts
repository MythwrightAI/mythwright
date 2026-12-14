/**
 * Puts text on the clipboard wherever the page is served.
 *
 * The browser's own clipboard (`navigator.clipboard`) is given only to a
 * secure context: a page served over HTTPS or from this machine. A phone or
 * another machine that opens the factory by its address in the clear has
 * none, so the text is put in a hidden box, selected and copied the older
 * way. Throws when neither copied it, so the caller can say so.
 */
export async function toClipboard(text: string, place: Placed = globalThis as unknown as Placed): Promise<void> {
  try {
    if (place.navigator?.clipboard?.writeText) return await place.navigator.clipboard.writeText(text);
  } catch {
    /* refused (no permission, or the page not in front): the older way is tried */
  }
  const document = place.document;
  if (!document) throw new Error('not copied');
  const box = document.createElement('textarea');
  box.value = text;
  box.setAttribute('readonly', '');
  box.style.cssText = 'position:fixed;left:-9999px;top:0;opacity:0';
  // Selecting it takes the keyboard, which is given back to what had it (the button).
  const had = document.activeElement as HTMLElement | null;
  document.body.append(box);
  box.select();
  let done = false;
  try {
    done = document.execCommand('copy');
  } catch {
    done = false;
  }
  box.remove();
  had?.focus?.();
  if (!done) throw new Error('not copied');
}

/** What the copying is done with: the page's own navigator and document, or stand-ins for them. */
export type Placed = {
  navigator?: { clipboard?: { writeText?: (text: string) => Promise<void> } };
  document?: Pick<Document, 'createElement' | 'activeElement' | 'body' | 'execCommand'>;
};
