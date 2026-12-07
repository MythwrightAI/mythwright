// Where a link to somewhere outside opens as it is pressed on a page (cards 966 and 1019): as the reader's Appearance
// says (`links`, *Links open in*), which is, until they choose, both offered at the pointer: Open in a browser tab, and
// Open beside, the page itself shown in the drawer (`views/articledrawer.tsx`). Ctrl or Cmd with a press opens a
// browser tab, as browsers do (the drawer, where the reader chose the browser). Each is a command too, with keys of its
// own, for the link that has the keyboard or that the caret is in (`link.beside`, `link.browser`). Beside reads what
// the factory fetched of the page, so it is offered only while the factory fetches pages (the setting of links' icons
// and bookmarks, `siteicons.ts`) and for a link of a page: anywhere else the link opens in a browser tab.

import { appearance } from './appearancekept.ts';
import { iconsFetched, openOutside, siteOf } from './siteicons.ts';
import { openBeside } from './views/articledrawer.tsx';
import { whereOpened } from './linkswhere.ts';
import { offer } from './views/rowmenu.tsx';
import { boundTo, keysSaid } from './views/keycaps.tsx';

/** The keys a choice is bound to, as its line of the menu says them. */
function keysFor(id: string): string | undefined {
  const bound = boundTo(id)[0];
  return bound ? keysSaid(bound.keys) : undefined;
}

/** Where a press was: the pointer, or, where it came from the keyboard, the foot of the link it pressed. */
function pointOf(event: MouseEvent): { x: number; y: number } {
  if (event.detail > 0) return { x: event.clientX, y: event.clientY };
  const link = event.target instanceof Element ? event.target.closest('a[href]') : null;
  const box = link?.getBoundingClientRect();
  return box ? { x: box.left, y: box.bottom + 2 } : { x: event.clientX, y: event.clientY };
}

/** Offers both ways of opening `href`, a link of the page `page`, at `at`. */
function offerBoth(href: string, page: string, at: { x: number; y: number }): void {
  offer(
    at,
    [
      { label: 'Open in a browser tab', hint: keysFor('link.browser'), act: () => void openOutside(href) },
      { label: 'Open beside', hint: keysFor('link.beside'), act: () => openBeside(href, page) },
    ],
    // Wide enough for each way and its keys whole.
    { label: 'Open the link', wide: 300 },
  );
}

/** Opens an outside link pressed on `page` (nothing where it is not a page's), as `event` pressed it. */
export function openLink(href: string, page: string | null, event: MouseEvent): boolean {
  if (!siteOf(href)) return openOutside(href);
  const where = whereOpened(appearance.peek().links, event.ctrlKey || event.metaKey, Boolean(page) && iconsFetched.peek());
  if (where === 'browser' || !page) return openOutside(href);
  if (where === 'beside') openBeside(href, page);
  else offerBoth(href, page, pointOf(event));
  return true;
}

/** The outside link that has the keyboard in `el`, or that the caret is in: its address and the page it is on. */
function linkAt(el: Element | null): { href: string; page: string | null } | null {
  const anchor = document.getSelection()?.anchorNode ?? null;
  const caret = anchor instanceof Element ? anchor : (anchor?.parentElement ?? null);
  const link = el?.closest<HTMLAnchorElement>('a[href]') ?? (caret && el?.contains(caret) ? caret.closest<HTMLAnchorElement>('a[href]') : null);
  const href = link?.getAttribute('href') ?? '';
  if (!link || !siteOf(href)) return null;
  return { href, page: link.closest<HTMLElement>('.topic-page[data-topic]')?.dataset.topic ?? null };
}

/** Opens the link that has the keyboard, or that the caret is in, `beside` or in a browser tab: whether there was one. */
export function openLinkAt(el: Element | null, how: 'beside' | 'browser'): boolean {
  const link = linkAt(el);
  if (!link) return false;
  if (how === 'beside' && link.page && iconsFetched.peek()) openBeside(link.href, link.page);
  else openOutside(link.href);
  return true;
}
