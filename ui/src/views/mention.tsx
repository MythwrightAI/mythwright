// A mention of a page outside among a page's words (card 1217): a chip of the site's icon and the page's headline, as
// the factory kept them when the mention was chosen or written (`bookmarkskept.ts`, the same fetch as a bookmark's);
// its words and its site until then, or where the page gave nothing or fetching is off. Pressed, it opens as any
// outside link does (`linksopen.ts`), Ctrl or Cmd with a press in a browser tab.

import { render } from 'preact';
import { shown } from '../api.ts';
import { keptOf } from '../bookmarkskept.ts';
import { openLink } from '../linksopen.ts';
import { iconsAgain, iconsFetched, readIcons, siteOf, without } from '../siteicons.ts';

/** The chip of a mention of `url`, called `words` until its page is fetched, on the page `page`. */
export function MentionChip({ url, words, page = null }: { url: string; words: string; page?: string | null }) {
  void readIcons();
  const site = siteOf(url) ?? '';
  const read = keptOf(url).value;
  const kept = iconsFetched.value && read?.kept ? read : null;
  const icon = iconsFetched.value && site && !without.has(site) ? shown(`/api/icons/${encodeURIComponent(site)}`) : null;
  return (
    <span
      class={kept ? 'link-mention-inner' : 'link-mention-inner plain'}
      title={kept ? `${kept.site || site} · ${url}` : (read?.why ?? url)}
      onClick={(event) => {
        if (event.button !== 0 || event.shiftKey) return;
        event.preventDefault();
        event.stopPropagation();
        openLink(url, page, event);
      }}
    >
      {icon ? (
        <img
          key={`${site}:${iconsAgain.value}`}
          class="link-mention-icon"
          src={icon}
          alt=""
          width={14}
          height={14}
          onError={(event) => {
            without.add(site);
            event.currentTarget.remove();
          }}
        />
      ) : (
        <span class="link-mention-icon plain" aria-hidden="true" />
      )}
      <span class="link-mention-title">{kept?.title || words}</span>
    </span>
  );
}

/** Draws a mention's chip into `host`, the editor's node of it; what takes it away. */
export function drawMention(host: HTMLElement, url: string, words: string, page: string | null): () => void {
  render(<MentionChip url={url} words={words} page={page} />, host);
  return () => render(null, host);
}
