// Where a page is, at the left of its top row: its wiki and each page above
// it, each pressed to open it, the last being the way up. A long path keeps
// the wiki and the last two, and the rest are a menu under `…`.
//
// Once the page's title has left the view, going under the top row as the
// page scrolls, the title is the path's last part (the owner, 2026-12-02:
// "make the title the end of the breadcrumb and when its clicked take the
// user to the top of the page"), cut where it is long, with its whole name
// as its tip. Pressed, or Enter on it, the page goes to its top, where the
// head is as it always is and the path ends where it did. Never both: the
// head held while the page is written (`topicheld.tsx`) shows its tools and
// no title from then on (`data-title-away`), and where what the head says
// beside the title (who is here, how saving stands) has gone under the row
// with it, that is said here too (`kept`, `data-says-away`).
//
// Nothing on the page moves as it comes or goes: the path is laid out as it
// was, unseen, so that the row is as tall as it was, and what is shown is
// one line drawn over it.

import type { ComponentChildren } from 'preact';
import { useLayoutEffect, useRef, useState } from 'preact/hooks';
import { scrollsItself } from '../returned.ts';
import { openTab } from '../store.ts';
import { classes } from '../util.ts';
import { crumbsOf } from '../wikipage.ts';
import type { Named } from '../wikipage.ts';
import { CARET_STAYS, HELD_HEAD } from '../write/placed.ts';
import { TopicIcon } from './pageicon.tsx';
import { offer } from './rowmenu.tsx';
import { pageHref } from './topicarticle.tsx';
import { scrollerOf } from './topiccontents.tsx';

const stillAsked = (): boolean => typeof matchMedia === 'function' && matchMedia('(prefers-reduced-motion: reduce)').matches;

/** The pages above it, and `end` after them where the title is their end. */
function Parts({ path, end }: { path: Named[]; end?: ComponentChildren }) {
  const { shown, folded } = crumbsOf(path);
  const fold = (event: MouseEvent) => {
    const from = event.currentTarget as HTMLElement;
    const box = from.getBoundingClientRect();
    const items = folded.map((page) => ({ label: page.title, act: () => openTab({ kind: 'topic', id: page.id, title: page.title }) }));
    offer({ x: box.left, y: box.bottom + 2 }, items, { from, label: 'The pages between' });
  };
  const sep = (
    <span class="topic-path-sep" aria-hidden="true">
      ›
    </span>
  );
  return (
    <>
      {shown.map((page, at) => (
        <span class="topic-path-part" key={page === 'fold' ? 'fold' : page.id}>
          {at > 0 && sep}
          {page === 'fold' ? (
            <button type="button" class="ghost topic-path-fold" aria-haspopup="menu" aria-label={`${folded.length} pages between`} onClick={fold}>
              …
            </button>
          ) : (
            <a class="topic-path-page" href={pageHref(page)} title={at === shown.length - 1 ? `Up to ${page.title}` : page.title}>
              <TopicIcon id={page.id} size={13} />
              {page.title}
            </a>
          )}
        </span>
      ))}
      {end && (
        <span class="topic-path-part is-end" key="end">
          {path.length > 0 && sep}
          {end}
        </span>
      )}
    </>
  );
}

/** What has gone under the top row as the page scrolled: its title, and what its head says beside it while it is written. */
interface Away {
  title: boolean;
  says: boolean;
}

/** What of the head of the page `where` is on has left the view, followed as the page scrolls and as anything of it changes size. */
function useAway(where: { current: HTMLElement | null }): Away {
  const [away, setAway] = useState<Away>({ title: false, says: false });
  useLayoutEffect(() => {
    const page = where.current?.closest<HTMLElement>('.topic-page');
    const row = where.current?.closest<HTMLElement>('.topic-top');
    if (!page || !row) return;
    const look = () => {
      const head = page.querySelector<HTMLElement>(':scope > .topic-page-head');
      const title = head?.querySelector('.topic-page-title');
      const end = page.querySelector(':scope > .topic-head-end');
      let now: Away = { title: false, says: false };
      if (head && title && end) {
        // Drawn nowhere (its tab behind another), nothing is known of it.
        if (row.offsetHeight === 0) return;
        const under = row.getBoundingClientRect().bottom;
        const box = head.getBoundingClientRect();
        // Where the title is in the page's own flow, wherever the head is held.
        const natural = end.getBoundingClientRect().top - (box.bottom - title.getBoundingClientRect().bottom);
        const says = head.querySelector('.topic-saved');
        const gone = natural <= under + 0.5;
        now = { title: gone, says: gone && says !== null && says.getBoundingClientRect().top < under - 1 };
      }
      head?.toggleAttribute('data-title-away', now.title);
      head?.toggleAttribute('data-says-away', now.says);
      setAway((was) => (was.title === now.title && was.says === now.says ? was : now));
    };
    look();
    const watching = new ResizeObserver(look);
    watching.observe(page);
    watching.observe(row);
    // The head drawn, or put away (the page seen as its source).
    const drawn = new MutationObserver(look);
    drawn.observe(page, { childList: true });
    document.addEventListener('scroll', look, { capture: true, passive: true });
    document.addEventListener(HELD_HEAD, look);
    window.addEventListener('resize', look);
    return () => {
      watching.disconnect();
      drawn.disconnect();
      document.removeEventListener('scroll', look, { capture: true });
      document.removeEventListener(HELD_HEAD, look);
      window.removeEventListener('resize', look);
    };
  }, []);
  return away;
}

export function PageWhere({ path, id, title, kept }: { path: Named[]; id: string; title: string; kept: ComponentChildren }) {
  const own = useRef<HTMLElement>(null);
  const away = useAway(own);
  // Where the keyboard was as the title was given it: a document being written is given it back.
  const from = useRef<Element | null>(null);
  const toTop = (event: MouseEvent) => {
    const page = own.current?.closest<HTMLElement>('.topic-page');
    if (!page) return;
    // Pressed by keys: the title here goes as the page comes to its top, and the keyboard with it, so it goes back to what
    // was being written, its caret where it was, or else to the title itself.
    if (document.activeElement === event.currentTarget) {
      const doc = from.current?.isConnected && page.contains(from.current) ? (from.current as HTMLElement) : null;
      if (doc) {
        CARET_STAYS.add(doc);
        doc.focus({ preventScroll: true });
      } else page.querySelector<HTMLElement>('.topic-page-head .topic-page-title')?.focus({ preventScroll: true });
    }
    scrollsItself();
    scrollerOf(page).scrollTo({ top: 0, behavior: stillAsked() ? 'auto' : 'smooth' });
  };
  const end = away.title && (
    <button
      type="button"
      class="ghost topic-path-title"
      title={title}
      aria-label={`${title}, to the top of the page`}
      // Pressed, what has the keyboard keeps it, with its caret and what is chosen.
      onMouseDown={(event) => event.preventDefault()}
      onFocus={(event) => {
        const was = event.relatedTarget;
        from.current = was instanceof Element ? was.closest('.topic-doc .ProseMirror') : null;
      }}
      onClick={toTop}
    >
      <TopicIcon id={id} size={13} />
      {title}
    </button>
  );
  const bare = path.length === 0;
  return (
    <nav ref={own} class={classes('topic-path', bare && 'is-bare', away.title && 'is-past')} aria-label="Where it is" aria-hidden={bare && !away.title ? 'true' : undefined}>
      {/* Its parts as laid out at the page's top, unseen, which the row stays as tall as. */}
      {away.title && !bare && (
        <span class="topic-path-rest" aria-hidden="true" inert>
          <Parts path={path} />
        </span>
      )}
      <span class="topic-path-line" key="line">
        <Parts path={path} end={end} />
        {away.says && kept && <span class="topic-path-kept">{kept}</span>}
      </span>
    </nav>
  );
}
