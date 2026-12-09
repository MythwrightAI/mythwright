// A bookmark drawn as a card (card 967): the site's icon and name, with the day the article was written at the right
// of that line where its page says one (card 1018), the headline, a line of summary and the article's picture, as the
// factory kept them when the bookmark was first written (`bookmarks.ts`); a run of them is a feed, in one column, or a
// grid where the page is wide. Before the page was fetched, or with fetching off, it is a plain card of its link's
// words and its site. Pressed, it opens the link as any outside link does (`linksopen.ts`): both ways offered at the
// pointer, beside the page or in a browser tab, until the reader chooses one (card 1019).

import { render } from 'preact';
import type { Bookmark } from '../bookmarks.ts';
import { keptOf } from '../bookmarkskept.ts';
import { shown } from '../api.ts';
import { iconsAgain, iconsFetched, readIcons, siteOf, without } from '../siteicons.ts';
import { openLink } from '../linksopen.ts';
import { dayWritten, isDay } from '../days.ts';

/** One bookmark's card, on the page `page` where it is one's (its link then read in the drawer, card 966). */
export function BookmarkCard({ mark, page = null }: { mark: Bookmark; page?: string | null }) {
  void readIcons();
  const site = siteOf(mark.url) ?? '';
  const read = keptOf(mark.url).value;
  const kept = iconsFetched.value && read?.kept ? read : null;
  const headline = kept?.title || mark.words;
  // What somebody wrote for it stands over what the page says of itself.
  const summary = mark.summary ?? kept?.summary ?? null;
  const picture = kept?.picture ? shown(`/api/bookmarks/picture?url=${encodeURIComponent(mark.url)}`) : null;
  const icon = iconsFetched.value && site && !without.has(site) ? shown(`/api/icons/${encodeURIComponent(site)}`) : null;
  return (
    <a
      class={kept ? 'bookmark' : 'bookmark plain'}
      href={mark.url}
      target="_blank"
      rel="noopener noreferrer"
      data-bookmark={mark.url}
      // A plain card says why where it is pointed at (card 1217): fetching off, or the page gave nothing.
      title={kept ? undefined : (read?.why ?? undefined)}
      onClick={(event) => {
        // Shift with a press, or another button, does what the browser does with a link; Ctrl or Cmd opens a browser
        // tab, and a press alone offers both ways at the pointer, as the reader's setting says (`linksopen.ts`).
        if (event.button !== 0 || event.shiftKey) return;
        event.preventDefault();
        openLink(mark.url, page, event);
      }}
    >
      <span class="bookmark-words">
        <span class="bookmark-title">{headline}</span>
        {summary && <span class="bookmark-summary">{summary}</span>}
        <span class="bookmark-site">
          {icon ? (
            <img
          key={`${site}:${iconsAgain.value}`}
              class="bookmark-icon"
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
            <span class="bookmark-icon plain" aria-hidden="true" />
          )}
          <span class="bookmark-site-name">{kept?.site || site}</span>
          {kept?.published && isDay(kept.published) ? (
            <time class="bookmark-date" dateTime={kept.published}>
              {dayWritten(kept.published, 'en-GB')}
            </time>
          ) : null}
        </span>
      </span>
      {picture && <img class="bookmark-picture" src={picture} alt="" loading="lazy" decoding="async" />}
    </a>
  );
}

/** A run of bookmarks, as a feed. */
export function BookmarkFeed({ marks, page = null }: { marks: Bookmark[]; page?: string | null }) {
  return (
    <div class="bookmark-feed" role="list" aria-label="Bookmarks">
      {marks.map((mark, at) => (
        <div class="bookmark-item" role="listitem" key={`${at}:${mark.url}`}>
          <BookmarkCard mark={mark} page={page} />
        </div>
      ))}
    </div>
  );
}

/** Draws one bookmark into `host`, where the editor draws it in place of its line; what takes it away. */
export function drawBookmark(host: HTMLElement, mark: Bookmark, page: string | null): () => void {
  render(<BookmarkCard mark={mark} page={page} />, host);
  return () => render(null, host);
}
