// A link to somewhere outside read in the drawer (card 966): the article of the page it leads to as plain words, as
// the factory read it out of the page it fetched once (`POST /api/articles`, `kernel::article`), with its headline
// and its site at its head beside Open in browser. A page that keeps its article for subscribers, draws it with its
// own scripts, says nothing, or did not answer is said to be so, and its head offers the browser all the same.
// Nothing here asks the site anything: links in the article open in the browser, and no picture of it is drawn.

import { useEffect, useState } from 'preact/hooks';
import { call, shown } from '../api.ts';
import { iconsFetched, openOutside, siteOf, without } from '../siteicons.ts';
import { drawer } from '../store.ts';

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
}

/** Why the drawer has little of a page, by what the page let be read. */
const SAID: Record<Article['said'], string | null> = {
  read: null,
  kept: 'This site keeps the rest of the article for its subscribers. Open it in the browser to read it there.',
  scripted: 'This page draws its article with its own scripts, so there is little or nothing of it to read here. Open it in the browser.',
  empty: 'Nothing to read was found on this page. Open it in the browser.',
  unreachable: 'The site did not answer when the factory asked for this page. Open it in the browser.',
};

/** Opens the drawer on the article of the page `url` leads to, from a link of the page `page`. */
export function openArticle(url: string, page: string): void {
  drawer.value = { title: siteOf(url) ?? url, body: () => <ArticleRead key={url} url={url} page={page} /> };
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

/** The article, read once the drawer opens on it. */
export function ArticleRead({ url, page }: { url: string; page: string }) {
  const [read, setRead] = useState<Article | null>(null);
  const [wrong, setWrong] = useState<string | null>(null);
  useEffect(() => {
    let gone = false;
    call<Article>('POST', '/articles', { url, page })
      .then((article) => !gone && setRead(article))
      .catch((err: unknown) => !gone && setWrong(err instanceof Error ? err.message : String(err)));
    return () => {
      gone = true;
    };
  }, [url, page]);
  const site = siteOf(url) ?? '';
  const icon = iconsFetched.value && site && !without.has(site) ? shown(`/api/icons/${encodeURIComponent(site)}`) : null;
  const said = wrong ?? (read ? SAID[read.said] : null);
  const blocks = read ? shownOf(read) : [];
  const numbers = numbered(blocks);
  return (
    <article class="article-read" aria-busy={!read && !wrong}>
      <header class="article-head">
        <div class="article-site">
          {icon ? <img class="article-icon" src={icon} alt="" width={14} height={14} onError={(event) => event.currentTarget.remove()} /> : null}
          <span>{read?.site || site}</span>
        </div>
        <button type="button" class="article-outside" onClick={() => openOutside(url)}>
          Open in browser
        </button>
      </header>
      {read?.title ? <h2 class="article-title">{read.title}</h2> : null}
      {!read && !wrong ? <p class="faint article-waiting">Reading the page…</p> : null}
      {said ? (
        <p class="article-said" role="note">
          {said}
        </p>
      ) : null}
      {read ? (
        <div class="article-words">
          {blocks.map((block, at) => (
            <BlockRead key={at} block={block} nth={numbers[at] ?? 0} />
          ))}
        </div>
      ) : null}
    </article>
  );
}
