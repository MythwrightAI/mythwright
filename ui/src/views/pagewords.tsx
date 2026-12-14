// Comments on words of a topic's page that are not written in its editor:
// its References, a table or a diagram drawn in the article, its info box
// and series, its note at the top. Each such part says what it is
// (`data-part`), and words chosen in one have the bar over them with
// Comment alone (`barbuilt.ts`), and Ctrl or Cmd, Alt and M: the comment is
// anchored as one in the article is, by the words, a few either side and
// the part they are in (`part` of `kernel::anchor`), and found again there
// as the page changes. What was said on them is marked by the browser's
// highlights (`CSS.highlights`), so that nothing of the page is changed; a
// press on a mark opens its card, which stands beside its words in the
// margin as an article's does (`topicmargin.tsx`, told where the marks are
// by `elsewhere`). A picture takes no comment, and pressed it says so.

import { useEffect, useRef } from 'preact/hooks';
import { keyOf } from '../anchored.ts';
import type { OnWords } from '../anchored.ts';
import { BESIDE, MOST_QUOTED } from '../anchors.ts';
import type { Anchor } from '../anchors.ts';
import { makeBar, placeBar } from '../write/barbuilt.ts';
import type { Box } from '../write/selected.ts';
import type { Placed } from '../write/writer.tsx';
import { useAwayRef } from '../away.ts';

/** Where the marks of words outside the editor are, by the comments each stands for (`1 4`, as the editor's marks say them). */
export const elsewhere = new Map<string, Range>();
/** Said on the window as those marks are drawn anew, for the margin to stand its cards beside them. */
export const ELSEWHERE = 'topic-words-elsewhere';

/** What the page round it does with comments on its words (`useTopicWords`). */
export interface PageWords {
  marked: OnWords[];
  opened: number[];
  begin(anchor: Anchor, placed: Placed): void;
  open(seqs: number[], anchor: Anchor, placed: Placed): void;
}

const PICTURE = 'A picture takes no comment: choose words beside it to comment on them.';

/** The part of the page a place is in, where it is one whose words are not written in the editor. */
function partAt(node: Node | null, page: Element): HTMLElement | null {
  const at = node instanceof Element ? node : (node?.parentElement ?? null);
  const part = at?.closest<HTMLElement>('[data-part]') ?? null;
  return part && page.contains(part) ? part : null;
}

/** A part's words as one text, each of its characters where it is in the page. */
function textOf(part: HTMLElement): { text: string; at: { node: Text; offset: number }[] } {
  const at: { node: Text; offset: number }[] = [];
  let text = '';
  const walk = document.createTreeWalker(part, NodeFilter.SHOW_TEXT, {
    acceptNode: (node) => (node.parentElement?.closest('button, [aria-hidden="true"], svg, .chart-view') ? NodeFilter.FILTER_REJECT : NodeFilter.FILTER_ACCEPT),
  });
  for (let node = walk.nextNode() as Text | null; node; node = walk.nextNode() as Text | null) {
    for (let offset = 0; offset < node.data.length; offset++) at.push({ node, offset });
    text += node.data;
  }
  return { text, at };
}

const flat = (words: string) => words.replace(/\s+/g, ' ');

/** Where in a part's text a place of the page is. */
function offsetOf(all: ReturnType<typeof textOf>, node: Node, offset: number): number {
  const range = document.createRange();
  range.setStart(node, offset);
  for (let nth = 0; nth < all.at.length; nth++) {
    const one = all.at[nth]!;
    if (range.comparePoint(one.node, one.offset) >= 0) return nth;
  }
  return all.at.length;
}

/** What words chosen in a part are, as a comment keeps them; nothing where they are no words, or too many. */
export function anchorIn(part: HTMLElement, range: Range): Anchor | null {
  const all = textOf(part);
  const from = offsetOf(all, range.startContainer, range.startOffset);
  const to = offsetOf(all, range.endContainer, range.endOffset);
  const quote = flat(all.text.slice(from, to)).trim();
  if (!quote || quote.length > MOST_QUOTED) return null;
  const before = flat(all.text.slice(Math.max(0, from - BESIDE), from)).trimStart();
  const after = flat(all.text.slice(to, to + BESIDE)).trimEnd();
  return { quote, ...(before ? { before } : {}), ...(after ? { after } : {}), part: part.dataset.part ?? '' };
}

/** Where a comment's words are in a part as it is now: of the places its words are, the one whose words either side are most like those kept. */
export function rangeOf(part: HTMLElement, anchor: Anchor): Range | null {
  const all = textOf(part);
  const text = flat(all.text);
  const quote = flat(anchor.quote);
  let best: { at: number; score: number } | null = null;
  for (let at = text.indexOf(quote); at >= 0; at = text.indexOf(quote, at + 1)) {
    const before = anchor.before ?? '';
    const after = anchor.after ?? '';
    const score = (text.slice(0, at).endsWith(before) ? before.length : 0) + (text.slice(at + quote.length).startsWith(after) ? after.length : 0);
    if (!best || score > best.score) best = { at, score };
  }
  if (!best) return null;
  // `flat` keeps one character for each run of spaces it folds: the place in the folded text, counted back in the text.
  let seen = 0;
  let start = -1;
  let end = -1;
  for (let nth = 0; nth <= all.text.length; nth++) {
    if (seen === best.at && start < 0) start = nth;
    if (seen === best.at + quote.length) {
      end = nth;
      break;
    }
    if (nth < all.text.length && !(/\s/.test(all.text[nth]!) && /\s/.test(all.text[nth - 1] ?? ''))) seen++;
  }
  if (start < 0 || end < 0 || start >= all.at.length) return null;
  const range = document.createRange();
  range.setStart(all.at[start]!.node, all.at[start]!.offset);
  const last = all.at[Math.max(start, end - 1)]!;
  range.setEnd(last.node, last.offset + 1);
  return range;
}

const boxOf = (rect: DOMRect): Box => ({ top: rect.top, bottom: rect.bottom, left: rect.left, right: rect.right });

/** Comments on words of the topic page `page` that are not written in its editor; `words` nothing where nobody may comment there. */
export function usePageWords(page: string | null, words: PageWords | null): void {
  const awayRef = useAwayRef();
  const latest = useRef(words);
  latest.current = words;
  // Marked where they are, again as the page or what was said changes.
  useEffect(() => {
    const host = page ? document.querySelector<HTMLElement>(`.topic-page[data-topic="${CSS.escape(page)}"]`) : null;
    const highlights = (globalThis as { CSS?: { highlights?: Map<string, unknown> } }).CSS?.highlights;
    const Highlighting = (globalThis as { Highlight?: new (...ranges: Range[]) => unknown }).Highlight;
    if (!host) return;
    let frame = 0;
    const mark = () => {
      elsewhere.clear();
      const shown: Range[] = [];
      const open: Range[] = [];
      const now = latest.current;
      const by = new Map<string, { anchor: Anchor; seqs: number[] }>();
      for (const one of now?.marked ?? []) {
        if (!one.anchor.part) continue;
        const key = keyOf(one.anchor);
        const kept = by.get(key);
        if (kept) kept.seqs.push(one.seq);
        else by.set(key, { anchor: one.anchor, seqs: [one.seq] });
      }
      for (const { anchor, seqs } of by.values()) {
        const parts = [...host.querySelectorAll<HTMLElement>(`[data-part="${CSS.escape(anchor.part!)}"]`)];
        const range = parts.map((part) => rangeOf(part, anchor)).find((one) => one !== null);
        if (!range) continue;
        elsewhere.set(seqs.join(' '), range);
        (seqs.some((seq) => now?.opened.includes(seq)) ? open : shown).push(range);
      }
      if (highlights && Highlighting) {
        highlights.set('commented-elsewhere', new Highlighting(...shown));
        highlights.set('commented-elsewhere-open', new Highlighting(...open));
      }
      window.dispatchEvent(new Event(ELSEWHERE));
    };
    const soon = () => {
      cancelAnimationFrame(frame);
      frame = requestAnimationFrame(mark);
    };
    mark();
    const changed = new MutationObserver((changes) => {
      if (changes.some((change) => !(change.target instanceof Element && change.target.closest('.topic-margin, .select-bar')))) soon();
    });
    changed.observe(host, { subtree: true, childList: true, characterData: true });
    window.addEventListener(MARKED, soon);
    return () => {
      cancelAnimationFrame(frame);
      changed.disconnect();
      window.removeEventListener(MARKED, soon);
      highlights?.delete('commented-elsewhere');
      highlights?.delete('commented-elsewhere-open');
      elsewhere.clear();
    };
  }, [page]);
  // What was said, or which card is open, changed: marked anew.
  const said = JSON.stringify([words?.marked.map((one) => one.seq), words?.opened]);
  useEffect(() => void window.dispatchEvent(new Event(MARKED)), [said]);

  // Words chosen in a part: the bar over them, with Comment alone; a picture pressed: the bar saying it takes none.
  useEffect(() => {
    const host = page ? document.querySelector<HTMLElement>(`.topic-page[data-topic="${CSS.escape(page)}"]`) : null;
    if (!host) return;
    let chosen: { anchor: Anchor; box: Box } | null = null;
    const begin = () => {
      const now = chosen;
      if (!now || !latest.current) return;
      bar.hide();
      latest.current.begin(now.anchor, { top: 0, margin: null, box: now.box });
    };
    const bar = makeBar(
      (act) => 'comment' in act && begin(),
      () => undefined,
      () => undefined,
    );
    bar.el.classList.add('page-words-bar');
    document.body.append(bar.el);
    const look = () => {
      const selection = document.getSelection();
      if (!selection || selection.isCollapsed || selection.rangeCount === 0 || !latest.current) {
        chosen = null;
        if (!bar.el.querySelector('.bar-said:not([hidden])')) bar.hide();
        return;
      }
      const range = selection.getRangeAt(0);
      const part = partAt(range.startContainer, host);
      if (!part || part !== partAt(range.endContainer, host)) {
        chosen = null;
        return bar.hide();
      }
      const anchor = anchorIn(part, range);
      if (!anchor) return bar.hide();
      chosen = { anchor, box: boxOf(range.getBoundingClientRect()) };
      bar.show({ pressed: {}, color: null, bg: null, line: null, comment: true, onlyComment: true });
      placeBar(bar.el, host, chosen.box);
    };
    const pressed = (event: MouseEvent) => {
      const target = event.target as Element | null;
      if (bar.el.contains(target)) return;
      // A drag that chose words ends here: the bar over them stays (the selection changes no more as the pointer lets go).
      if (!(document.getSelection()?.isCollapsed ?? true)) return look();
      // A picture of the page, pressed: it takes no comment, and says so.
      const picture = target?.closest('img, figure, .prose-figure');
      if (picture && host.contains(picture) && latest.current) {
        bar.show({ pressed: {}, color: null, bg: null, line: null, comment: false, said: PICTURE });
        placeBar(bar.el, host, boxOf(picture.getBoundingClientRect()));
        return;
      }
      bar.hide();
      // A press on marked words opens what was said on them.
      const point = document.caretRangeFromPoint?.(event.clientX, event.clientY);
      if (!point || !latest.current) return;
      for (const [key, range] of elsewhere) {
        if (!range.isPointInRange(point.startContainer, point.startOffset)) continue;
        const seqs = key.split(' ').map(Number);
        const anchor = latest.current.marked.find((one) => seqs.includes(one.seq))?.anchor;
        if (anchor) latest.current.open(seqs, anchor, { top: 0, margin: null, box: boxOf(range.getBoundingClientRect()) });
        return;
      }
    };
    // Ctrl or Cmd, Alt and M, as in the article.
    const keyed = (event: KeyboardEvent) => {
      if (awayRef.current) return;
      if ((event.ctrlKey || event.metaKey) && event.altKey && !event.shiftKey && event.code === 'KeyM' && chosen) {
        event.preventDefault();
        begin();
      }
    };
    document.addEventListener('selectionchange', look);
    host.addEventListener('mouseup', pressed);
    window.addEventListener('keydown', keyed);
    const scrolled = () => chosen && bar.isShown() && placeBar(bar.el, host, chosen.box);
    window.addEventListener('scroll', scrolled, true);
    return () => {
      document.removeEventListener('selectionchange', look);
      host.removeEventListener('mouseup', pressed);
      window.removeEventListener('keydown', keyed);
      window.removeEventListener('scroll', scrolled, true);
      bar.el.remove();
    };
  }, [page]);
}

/** Said on the window as what was said, or which card is open, changes: the marks are drawn anew. */
const MARKED = 'topic-words-marked';
