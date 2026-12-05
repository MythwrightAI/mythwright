// A bookmark drawn as a card (card 967): the site's icon and name, the headline, a line of summary and the article's
// picture, as the factory kept them when the bookmark was first written (`bookmarks.ts`); a run of them is a feed, in
// one column, or a grid where the page is wide. Before the page was fetched, or with fetching off, it is a plain card
// of its link's words and its site. Pressed, it opens the link as any outside link does (`openOutside`).

import { render } from 'preact';
import type { Bookmark } from '../bookmarks.ts';
import { keptOf } from '../bookmarkskept.ts';
import { shown } from '../api.ts';
import { iconsFetched, openOutside, readIcons, siteOf, without } from '../siteicons.ts';

/** One bookmark's card. */
export function BookmarkCard({ mark }: { mark: Bookmark }) {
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
      onClick={(event) => {
        // Ctrl, Cmd or Shift with a press, or another button, does what the browser does with a link.
        if (event.button !== 0 || event.ctrlKey || event.metaKey || event.shiftKey) return;
        event.preventDefault();
        openOutside(mark.url);
      }}
    >
      <span class="bookmark-words">
        <span class="bookmark-title">{headline}</span>
        {summary && <span class="bookmark-summary">{summary}</span>}
        <span class="bookmark-site">
          {icon ? (
            <img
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
        </span>
      </span>
      {picture && <img class="bookmark-picture" src={picture} alt="" loading="lazy" decoding="async" />}
    </a>
  );
}

/** A run of bookmarks, as a feed. */
export function BookmarkFeed({ marks }: { marks: Bookmark[] }) {
  return (
    <div class="bookmark-feed" role="list" aria-label="Bookmarks">
      {marks.map((mark, at) => (
        <div class="bookmark-item" role="listitem" key={`${at}:${mark.url}`}>
          <BookmarkCard mark={mark} />
        </div>
      ))}
    </div>
  );
}

/** Draws one bookmark into `host`, where the editor draws it in place of its line; what takes it away. */
export function drawBookmark(host: HTMLElement, mark: Bookmark): () => void {
  render(<BookmarkCard mark={mark} />, host);
  return () => render(null, host);
}
