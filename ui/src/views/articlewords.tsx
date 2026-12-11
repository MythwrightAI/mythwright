// Comments on words of an article read beside the page that links to it (card 1272). The article is no record of its
// own: what is said on its words is said on the page whose link opened it, as on words of a part of the page that is
// not its text (`part`, here `article:` and the key the factory keeps the article by, which `POST /api/articles` says;
// `kernel::onarticle`). So it is the page's comment, read by whoever reads the page, listed in its Comments too, and an
// agent named in it is asked as on any of the page's words, given the article and the thread and not the page.
//
// Words chosen in the article have the bar over them with Comment alone, as a page's References do (`pagewords.tsx`,
// whose finding of words is used here); what was said on them is marked by the browser's highlights, so that nothing
// of the article is changed; a press on a mark opens its comments. They open at the foot of the drawer, over the
// article, which stays in sight above them; and every thread on the article is listed after its words.

import { useEffect, useMemo, useRef, useState } from 'preact/hooks';
import { keyOf, onWords } from '../anchored.ts';
import type { Thread } from '../anchored.ts';
import { aboutOf } from '../anchors.ts';
import type { Anchor } from '../anchors.ts';
import { comments } from '../journey.ts';
import { makeBar, placeBar } from '../write/barbuilt.ts';
import { ThreadCard } from './anchored.tsx';
import { useJourney } from './journey.tsx';
import { anchorIn, rangeOf } from './pagewords.tsx';

const box = (rect: DOMRect) => ({ top: rect.top, bottom: rect.bottom, left: rect.left, right: rect.right });

interface Marked {
  anchor: Anchor;
  seqs: number[];
}

/** The comments on words of the article whose part of the page `page` is `part`, in the article's words `words`. */
export function ArticleComments({ page, part, words }: { page: string; part: string; words: HTMLElement | null }) {
  const lines = useJourney(page);
  // Each thread on the article's words once, by its words, in the order they were first said.
  const marked: Marked[] = useMemo(() => {
    const by = new Map<string, Marked>();
    for (const one of onWords(comments(lines ?? []))) {
      if (one.anchor.part !== part) continue;
      const key = keyOf(one.anchor);
      const kept = by.get(key);
      if (kept) kept.seqs.push(one.seq);
      else by.set(key, { anchor: one.anchor, seqs: [one.seq] });
    }
    return [...by.values()];
  }, [lines, part]);
  const [opened, setOpened] = useState<Thread | null>(null);
  const [asked, setAsked] = useState(0);
  const open = (thread: Thread) => {
    setAsked((times) => times + 1);
    setOpened(thread);
  };
  const latest = useRef({ marked, opened, open });
  latest.current = { marked, opened, open };

  // Marked where they are, again as what was said, or which is open, changes.
  const said = JSON.stringify([marked.map((one) => one.seqs), opened && keyOf(opened.anchor)]);
  useEffect(() => {
    const host = words;
    const highlights = (globalThis as { CSS?: { highlights?: Map<string, unknown> } }).CSS?.highlights;
    const Highlighting = (globalThis as { Highlight?: new (...ranges: Range[]) => unknown }).Highlight;
    if (!host || !highlights || !Highlighting) return;
    const shown: Range[] = [];
    const now: Range[] = [];
    for (const one of marked) {
      const range = rangeOf(host, one.anchor);
      if (range) (opened && keyOf(opened.anchor) === keyOf(one.anchor) ? now : shown).push(range);
    }
    highlights.set('commented-article', new Highlighting(...shown));
    highlights.set('commented-article-open', new Highlighting(...now));
    return () => {
      highlights.delete('commented-article');
      highlights.delete('commented-article-open');
    };
  }, [said, words]);

  // Words chosen in the article: the bar over them, with Comment alone; a press on a mark opens its comments.
  useEffect(() => {
    const host = words;
    if (!host) return;
    let chosen: { anchor: Anchor; box: ReturnType<typeof box> } | null = null;
    const begin = () => {
      if (!chosen) return;
      bar.hide();
      latest.current.open({ anchor: chosen.anchor, seqs: [] });
      document.getSelection()?.removeAllRanges();
    };
    const bar = makeBar(
      (act) => 'comment' in act && begin(),
      () => undefined,
      () => undefined,
    );
    bar.el.classList.add('page-words-bar', 'article-words-bar');
    document.body.append(bar.el);
    const within = (node: Node) => host.contains(node);
    const look = () => {
      const selection = document.getSelection();
      if (!selection || selection.isCollapsed || selection.rangeCount === 0) {
        chosen = null;
        return bar.hide();
      }
      const range = selection.getRangeAt(0);
      if (!within(range.startContainer) || !within(range.endContainer)) {
        chosen = null;
        return bar.hide();
      }
      const anchor = anchorIn(host, range);
      if (!anchor) return bar.hide();
      chosen = { anchor, box: box(range.getBoundingClientRect()) };
      bar.show({ pressed: {}, color: null, bg: null, line: null, comment: true, onlyComment: true });
      placeBar(bar.el, host, chosen.box);
    };
    const pressed = (event: MouseEvent) => {
      if (bar.el.contains(event.target as Node)) return;
      if (!(document.getSelection()?.isCollapsed ?? true)) return look();
      const point = document.caretRangeFromPoint?.(event.clientX, event.clientY);
      if (!point) return;
      for (const one of latest.current.marked) {
        const range = rangeOf(host, one.anchor);
        if (range?.isPointInRange(point.startContainer, point.startOffset)) return latest.current.open({ anchor: one.anchor, seqs: one.seqs });
      }
    };
    // Ctrl or Cmd, Alt and M, as on a page.
    const keyed = (event: KeyboardEvent) => {
      if ((event.ctrlKey || event.metaKey) && event.altKey && !event.shiftKey && event.code === 'KeyM' && chosen) {
        event.preventDefault();
        begin();
      }
    };
    const scrolled = () => chosen && bar.isShown() && placeBar(bar.el, host, chosen.box);
    document.addEventListener('selectionchange', look);
    host.addEventListener('mouseup', pressed);
    window.addEventListener('keydown', keyed);
    window.addEventListener('scroll', scrolled, true);
    return () => {
      document.removeEventListener('selectionchange', look);
      host.removeEventListener('mouseup', pressed);
      window.removeEventListener('keydown', keyed);
      window.removeEventListener('scroll', scrolled, true);
      bar.el.remove();
    };
  }, [words, page, part]);

  return (
    <>
      {marked.length > 0 && (
        <section class="article-comments" aria-label="Comments on this article">
          <h3 class="article-comments-head">Comments on this article</h3>
          <ul>
            {marked.map((one) => (
              <li key={keyOf(one.anchor)}>
                <button type="button" class="ghost article-comment-open" onClick={() => open({ anchor: one.anchor, seqs: one.seqs })}>
                  <q>{aboutOf(one.anchor, 90)}</q>
                  <span class="faint">{one.seqs.length === 1 ? '1 comment' : `${one.seqs.length} comments`}</span>
                </button>
              </li>
            ))}
          </ul>
        </section>
      )}
      {opened && (
        <div class="article-thread">
          <ThreadCard key={keyOf(opened.anchor)} record={page} thread={opened} asked={asked} onClose={() => setOpened(null)} />
        </div>
      )}
    </>
  );
}
