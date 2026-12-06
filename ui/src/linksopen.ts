// Where a link to somewhere outside opens as it is pressed on a page (card 966): its article read in the drawer
// (`views/articledrawer.tsx`), or the browser, as the reader's Appearance says (`links`, *Links open in*), and the
// other way with Ctrl or Cmd held. The drawer reads what the factory fetched of the page, so it is there only while
// the factory fetches pages (the setting of links' icons and bookmarks, `siteicons.ts`) and for a link of a page:
// anywhere else the link opens in the browser.

import { appearance } from './appearancekept.ts';
import { iconsFetched, openOutside, siteOf } from './siteicons.ts';
import { openArticle } from './views/articledrawer.tsx';
import { whereOpened } from './linkswhere.ts';

/** Opens an outside link pressed on `page` (nothing where it is not a page's), `other` with Ctrl or Cmd held. */
export function openLink(href: string, page: string | null, other: boolean): boolean {
  if (!siteOf(href)) return openOutside(href);
  const where = whereOpened(appearance.peek().links, other, Boolean(page) && iconsFetched.peek());
  if (where === 'browser' || !page) return openOutside(href);
  openArticle(href, page);
  return true;
}
