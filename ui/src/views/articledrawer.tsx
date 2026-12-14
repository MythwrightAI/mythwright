// A link to somewhere outside opened beside the page it is on, in the drawer (cards 966 and 1019), with its site and
// Open in browser in the drawer's head, its one line over the page (card 1214). Where the page lets itself be framed
// elsewhere, as the factory found when it fetched it once (`framed`: its X-Frame-Options and frame-ancestors), the page
// itself, in a frame of the factory's own page for it (`GET /api/bookmarks/framed`), sandboxed: the reader's browser
// asks the site for it, as a tab would. Where it does not (most news sites refuse), the article as the factory read it
// out of the page it fetched once (`POST /api/articles`, `kernel::article`): its headline, the picture its bookmark
// kept, and its words. A page that keeps its article for subscribers, draws it with its own scripts, says nothing, or
// did not answer is said to be so, and its head offers the browser all the same. Never a blank frame: a page is framed
// only where it said it may be. Nothing here makes the factory ask the site anything but what `POST /api/articles` asks
// once; links in the article open in the browser. Nothing of the page the link was on is asked but whether it says the
// link. Where the link is a row of a table of the page's project, that row is over it once Properties in the head is
// pressed, its fields set there (cards 1048 and 1214, `linkedrow.tsx`).

import { useEffect, useState } from 'preact/hooks';
import { call, shown } from '../api.ts';
import { FRAMED_MAY, keptOf } from '../bookmarkskept.ts';
import { openOutside, siteOf } from '../siteicons.ts';
import { drawer } from '../store.ts';
import { ArticleComments } from './articlewords.tsx';
import { LinkedProperties, LinkedRow } from './linkedrow.tsx';

interface Span {
  text: string;
  href?: string;
}

type Block =
  | { is: 'heading'; level: number; spans: Span[] }
  | { is: 'paragraph'; spans: Span[] }
  | { is: 'item'; depth: number; ordered: boolean; spans: Span[] }
  | { is: 'quote'; spans: Span[] }
  | { is: 'code'; text: string };

/** What the factory read of a page. */
interface Article {
  url: string;
  said: 'read' | 'kept' | 'scripted' | 'empty' | 'unreachable';
  title?: string | null;
  site?: string | null;
  blocks: Block[];
  /** Whether the page lets itself be framed elsewhere, as it answered when it was fetched. */
  framed?: boolean;
  /** What a comment on its words says it by, as a part of the page that links to it (card 1272). */
  part?: string;
}

/** Why the drawer has little of a page, by what the page let be read. */
const SAID: Record<Article['said'], string | null> = {
  read: null,
  kept: 'This site keeps the rest of the article for its subscribers. Open it in the browser to read it there.',
  scripted: 'This page draws its article with its own scripts, so there is little or nothing of it to read here. Open it in the browser.',
  empty: 'Nothing to read was found on this page. Open it in the browser.',
  unreachable: 'The site did not answer when the factory asked for this page. Open it in the browser.',
};

/** Opens the page `url` leads to beside the page `page` it is a link of, in the drawer. */
export function openBeside(url: string, page: string): void {
  drawer.value = { title: siteOf(url) ?? url, acts: () => <ArticleActs url={url} page={page} />, body: () => <ArticleRead key={url} url={url} page={page} /> };
}

/** At the drawer's head, the one line over the page (card 1214): the site at left, and here Properties, where the link is a row, and Open in browser, before the ». */
function ArticleActs({ url, page }: { url: string; page: string }) {
  return (
    <>
      <LinkedProperties url={url} page={page} />
      <button type="button" class="ghost article-outside" onClick={() => openOutside(url)}>
        Open in browser
      </button>
    </>
  );
}

function Spans({ spans }: { spans: Span[] }) {
  return (
    <>
      {spans.map((span, at) =>
        span.href ? (
          <a
            key={at}
            href={span.href}
            target="_blank"
            rel="noopener noreferrer"
            onClick={(event) => {
              if (event.button !== 0 || event.ctrlKey || event.metaKey || event.shiftKey) return;
              event.preventDefault();
              openOutside(span.href!);
            }}
          >
            {span.text}
          </a>
        ) : (
          span.text
        ),
      )}
    </>
  );
}

/** The number of each numbered item, counted through its list (the items of one depth, one after another). */
function numbered(blocks: Block[]): number[] {
  const counts: number[] = [];
  return blocks.map((block, at) => {
    if (block.is !== 'item') {
      counts.length = 0;
      return 0;
    }
    counts.length = block.depth + 1;
    const before = blocks[at - 1];
    const goesOn = before?.is === 'item' && (before.depth > block.depth || (before.depth === block.depth && before.ordered === block.ordered));
    counts[block.depth] = (goesOn ? (counts[block.depth] ?? 0) : 0) + 1;
    return counts[block.depth]!;
  });
}

function BlockRead({ block, nth }: { block: Block; nth: number }) {
  switch (block.is) {
    case 'heading':
      return (
        <div class={`article-heading level-${block.level}`} role="heading" aria-level={block.level + 1}>
          <Spans spans={block.spans} />
        </div>
      );
    case 'paragraph':
      return (
        <p>
          <Spans spans={block.spans} />
        </p>
      );
    case 'item':
      return (
        <div class={block.ordered ? 'article-item ordered' : 'article-item'} role="listitem" style={{ marginLeft: `${block.depth * 20}px` }}>
          <span class="article-mark" aria-hidden="true">
            {block.ordered ? `${nth}.` : '•'}
          </span>
          <span>
            <Spans spans={block.spans} />
          </span>
        </div>
      );
    case 'quote':
      return (
        <blockquote>
          <Spans spans={block.spans} />
        </blockquote>
      );
    case 'code':
      return <pre class="article-code">{block.text}</pre>;
  }
}

/** An article's blocks as they are shown: its first heading left out where it is its headline, said over it already. */
function shownOf(read: Article): Block[] {
  return read.blocks.filter((block, at) => !(at === 0 && block.is === 'heading' && read.title && block.spans.map((span) => span.text).join('') === read.title));
}

/** The page beside: framed where it may be, else its article, read once the drawer opens on it. */
export function ArticleRead({ url, page }: { url: string; page: string }) {
  const [read, setRead] = useState<Article | null>(null);
  const [wrong, setWrong] = useState<string | null>(null);
  // Its words, as their comments are found in them (card 1272).
  const [words, setWords] = useState<HTMLElement | null>(null);
  // What its bookmark kept, where it is one: whether it may be framed, said before anything is read, and its picture.
  const bookmark = keptOf(url).value;
  const framed = Boolean(bookmark?.kept && bookmark.framed) || Boolean(read?.framed);
  useEffect(() => {
    if (bookmark === null || (bookmark.kept && bookmark.framed)) return;
    let gone = false;
    call<Article>('POST', '/articles', { url, page })
      .then((article) => !gone && setRead(article))
      .catch((err: unknown) => !gone && setWrong(err instanceof Error ? err.message : String(err)));
    return () => {
      gone = true;
    };
  }, [url, page, bookmark === null, Boolean(bookmark?.kept && bookmark.framed)]);
  const site = siteOf(url) ?? '';
  const said = wrong ?? (read && !framed ? SAID[read.said] : null);
  const blocks = read && !framed ? shownOf(read) : [];
  const numbers = numbered(blocks);
  const picture = bookmark?.kept && bookmark.picture ? shown(`/api/bookmarks/picture?url=${encodeURIComponent(url)}`) : null;
  if (framed) {
    return (
      <article class="article-read beside-framed">
        <LinkedRow url={url} page={page} />
        {/* Named by `aria-label`, not `title`: a frame's title is drawn by the browser as a label wherever the pointer rests
            on it, and the pointer that pressed Open beside rests on the frame the drawer opens under it (on a phone, over
            the page), where the label stayed until something moved it. */}
        <iframe class="beside-frame" src={shown(`/api/bookmarks/framed?url=${encodeURIComponent(url)}`)} aria-label={`${read?.title || bookmark?.title || site}, beside the page`} sandbox={FRAMED_MAY} referrerpolicy="no-referrer" />
      </article>
    );
  }
  return (
    <article class="article-read" aria-busy={!read && !wrong}>
      <LinkedRow url={url} page={page} />
      {read?.title ? <h2 class="article-title">{read.title}</h2> : null}
      {picture && read ? <img class="article-picture" src={picture} alt="" decoding="async" /> : null}
      {!read && !wrong ? <p class="faint article-waiting">Reading the page…</p> : null}
      {said ? (
        <p class="article-said" role="note">
          {said}
        </p>
      ) : null}
      {read && !framed ? (
        <div class="article-words" data-part={read.part} ref={setWords}>
          {blocks.map((block, at) => (
            <BlockRead key={at} block={block} nth={numbers[at] ?? 0} />
          ))}
        </div>
      ) : null}
      {read?.part && !framed && blocks.length > 0 ? <ArticleComments page={page} part={read.part} words={words} /> : null}
    </article>
  );
}
