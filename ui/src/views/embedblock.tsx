// A page outside shown in a page, in a frame (card 1217): a block of code of the language `embed` whose line is the
// address. It is framed only where the factory found, as it fetched the page once, that the page lets itself be framed
// elsewhere, and then by the factory's own page for it (`GET /api/bookmarks/framed`, card 1019), held to that page's
// policy and sandboxed as a link opened beside is (`articledrawer.tsx`): the reader's browser asks the site for it, as
// a tab would, and the factory fetches nothing as the page is viewed. Anywhere else it says why, with the link.

import { shown } from '../api.ts';
import { FRAMED_MAY, keptOf } from '../bookmarkskept.ts';
import { iconsFetched, readIcons, siteOf } from '../siteicons.ts';

/** The address an embed's text says: its first line that says anything. */
export const embedded = (text: string): string => text.split('\n').map((line) => line.trim()).find(Boolean) ?? '';

export function EmbedBlock({ text }: { text: string }) {
  void readIcons();
  const url = embedded(text);
  const site = siteOf(url) ?? url;
  const read = keptOf(url).value;
  const kept = iconsFetched.value && read?.kept ? read : null;
  if (kept?.framed) {
    return (
      <div class="embed-block">
        <iframe class="embed-frame" src={shown(`/api/bookmarks/framed?url=${encodeURIComponent(url)}`)} aria-label={`${kept.title || site}, shown in the page`} sandbox={FRAMED_MAY} referrerpolicy="no-referrer" loading="lazy" />
      </div>
    );
  }
  const why = read === null ? 'Reading what the factory kept of the page…' : kept ? `${kept.site || site} does not let itself be shown in a frame elsewhere.` : (read.why ?? 'The factory has nothing of this page.');
  return (
    <div class="embed-block embed-unshown" aria-busy={read === null}>
      <a href={url} target="_blank" rel="noopener noreferrer">
        {kept?.title || url}
      </a>
      <p class="faint">{why}</p>
    </div>
  );
}
