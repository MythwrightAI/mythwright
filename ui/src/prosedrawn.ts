// How what somebody wrote is drawn, once read by `prose.ts`: the one
// renderer of a text's blocks, in the client and on a project's site.
//
// Each kind of block and each mark is drawn here into elements a `Maker`
// makes: Preact's in the client (`Prose` in `ui.tsx`, an article's boxes in
// `views/boxes.tsx`, a table in `views/prosetable.tsx`), and HTML as text
// where a topic is a page of a project's site (`topicsite.ts`, which the
// daemon runs as it draws such a page: `design::topical`). What one place
// draws its own way is the maker's `own`: words (where the client finds
// somebody named, a card or a file), code, where a link opens, a link to a
// page, a footnote's marker and the list of sources, a picture, a block of
// code, a table's surround and a page run among the words. Which element
// each kind is, how it is marked, and what is left out where, is said here
// and nowhere else, so that a topic reads the same in the factory and on
// its site.

import { bookmarkPieces } from './bookmarks.ts';
import type { Bookmark } from './bookmarks.ts';
import { boxedOf } from './boxes.ts';
import type { InfoBox, Note as BoxNote, Series } from './boxes.ts';
import { lists } from './boxes.ts';
import { notesOf } from './cited.ts';
import type { Note, Notes } from './cited.ts';
import { headingsOf } from './contents.ts';
import type { Heading } from './contents.ts';
import type { StyleKey, StyleLibrary } from './blockstyles.ts';
import { layoutDrawn } from './layoutdrawn.ts';
import type { Embed } from './layoutdrawn.ts';
import { isLayoutLanguage } from './layouts.ts';
import { linesOf } from './livepage.ts';
import type { Named } from './livepage.ts';
import type { Picture } from './pictures.ts';
import { read, saidOf } from './prose.ts';
import { isTabs, NESTED, opened, TABS, tabsOf } from './tabsblock.ts';
import type { Block, Span } from './prose.ts';
import type { Align } from './tables.ts';

/** What an element is marked with, as the maker takes it. */
export type Attrs = Record<string, unknown>;

/** What a drawing is made of, in the place it is drawn. */
export interface Maker<N> {
  /** An element, with what it is marked with and what is in it. */
  el(tag: string, attrs: Attrs | null, kids?: N[]): N;
  /** Words, as they are (the maker keeps them words). */
  text(words: string): N;
  /** Several, one after another, drawn as one. */
  all(kids: N[], key?: string | number): N;
}

type Spanned<K extends Span['is']> = Extract<Span, { is: K }>;

/** What a place draws its own way. */
export interface Own<N> {
  /** Plain words. */
  words(text: string): N[];
  /** Words marked as code. */
  code(text: string): N[];
  /** What a link to `to` is marked with: nothing where it is not drawn as a link, its words standing alone. */
  href(to: string): Attrs | null;
  /** A link to a page of the topics, its words drawn. */
  page(span: Spanned<'page'>, inside: N[]): N[];
  /** A link to a project's library, its words drawn (card 1474). */
  libraryLink(span: Spanned<'library'>, inside: N[]): N[];
  /** A footnote's marker, its source drawn where it has one. */
  cite(note: Note, source: N[] | null): N[];
  /** A picture, in a line (`figure` false) or a figure of its own. */
  picture(picture: Picture, figure: boolean): N;
  /** A block of code, in its language where it says one. */
  codeBlock(text: string, lang: string | undefined): N;
  /** A table, its cells drawn by `drawn`: `tableDrawn`, and what stands around it. */
  table(block: Table, drawn: (spans: Span[]) => N[]): N;
  /** A page of a project run among the words. */
  among(page: Named, nth: number): N;
  /** The sources of the text, listed at its end. */
  notes(notes: Notes, drawn: (note: Note) => N[]): N;
  /** The custom property a token of the project's design library is here (`layoutdrawn.ts`). */
  variable(path: string): string;
  /** The design library a block's keys are held to here, where it is known (`blockstyles.ts`). */
  library?: StyleLibrary | null;
  /** A key of a layout block that does not read, drawn as if it were not there: said where this place says such things. */
  askew?(lang: string, key: StyleKey): void;
  /** What a link to a route of the site, or an address, a button leads to is marked with; nothing where it leads nowhere here. */
  route(to: string): Attrs | null;
  /** A component of the design library, or a form, drawn by the design's renderer from its tree. */
  embed(embed: Embed): N;
  /** A layout block that cannot be read: its code, and what is wrong with it. */
  undrawn(lang: string, text: string, wrong: string): N;
  /** A paragraph that is nothing but a link to a page, drawn as that page's block where it is a sub-page of the page the text is (card 905, B1); nothing where it is a link. */
  held?(topic: string): N | null;
  /** A run of bookmarks, as a feed (`bookmarks.ts`); where a place draws none, each is the link it is written as. */
  feed?(marks: Bookmark[]): N;
  /** A tabs block as a row of tabs, one tab's words shown (`views/tabsblock.tsx`), `same` how many blocks of tabs of the same names stand before it in the text; where a place draws none, every tab is drawn one after another under its heading, as it is printed. */
  tabs?(tabs: TabDrawn<N>[], same: number): N;
}

/** A tab of a tabs block as it is drawn: its heading's words, as they read and drawn, its slug where it is an article's heading (which its tab is known by), what the article hands beside its heading (its link mark), its heading drawn as a heading is with nothing beside it (what is printed), and what is under it. */
export interface TabDrawn<N> {
  title: string;
  words: N[];
  slug: string | null;
  beside: N | null;
  heading: N;
  panel: N[];
}

export type Table = Extract<Block, { is: 'table' }>;

/** How a text is drawn where it is. */
export interface Drawing<N> {
  m: Maker<N>;
  own: Own<N>;
  /** Whether the text is an article's post, whose boxes are drawn apart from it and left out of it. */
  apart?: boolean;
  /** What stands beside each heading of an article read, which puts each in a line with it. */
  beside?: ((heading: Heading) => N) | null;
  /** The page of a project a link names, where a line that is nothing but that link is the page run there. */
  pageOf?: ((href: string) => Named | null) | null;
  /** Whether the text's sources are listed at its end (`here`), or drawn apart from it by what draws it. */
  notes?: 'here' | 'apart';
  /** The sources of the page the text is a piece of, numbered there, where it is drawn apart from that page (a table in the editor); else its own. */
  noted?: Notes | null;
}

/** The class a cell of a column is drawn with, by where its words stand. */
const alignClass = (align: Align | undefined): string | undefined => (align ? `align-${align}` : undefined);

/** Spans as they are drawn: each mark as its element, and what a place draws its own way by `own`. */
export function spansDrawn<N>(spans: Span[], m: Maker<N>, own: Own<N>, noted: Notes): N[] {
  const drawn = (inside: Span[]) => spansDrawn(inside, m, own, noted);
  return spans.flatMap((span): N[] => {
    if (span.is === 'text') return own.words(span.text);
    if (span.is === 'code') return own.code(span.text);
    if (span.is === 'bold') return [m.el('strong', null, drawn(span.inside))];
    if (span.is === 'italic') return [m.el('em', null, drawn(span.inside))];
    if (span.is === 'underline') return [m.el('u', null, drawn(span.inside))];
    if (span.is === 'strike') return [m.el('s', null, drawn(span.inside))];
    // Only a name of the palette is ever here (`inks.ts`): drawn by the theme's colours for it (`inks.css`).
    if (span.is === 'ink') return [span.side === 'text' ? m.el('span', { class: 'ink', 'data-color': span.ink }, drawn(span.inside)) : m.el('mark', { class: 'ink-ground', 'data-bg': span.ink }, drawn(span.inside))];
    if (span.is === 'image') return [own.picture(span, false)];
    if (span.is === 'page') return own.page(span, drawn(span.inside));
    if (span.is === 'library') return own.libraryLink(span, drawn(span.inside));
    if (span.is === 'cite') {
      const note = noted.byLabel.get(span.label);
      return note ? own.cite(note, note.spans ? drawn(note.spans) : null) : [];
    }
    if (span.is !== 'link') return [];
    const attrs = own.href(span.to);
    return attrs ? [m.el('a', attrs, drawn(span.inside))] : drawn(span.inside);
  });
}

/** Where a browser may break a line inside a word: after a hyphen or a dash, and at a slash. */
const BREAKS_INSIDE = /[-\u2010-\u2014/]/;

/** Whether words are one word a line could be broken inside: `bigleagues-41`, `42–46`, `a/b`. */
export const breaksInside = (words: string): boolean => !/\s/.test(words.trim()) && BREAKS_INSIDE.test(words);

/**
 * The spans of a table's cell made into what is drawn of them in turn: a run of words as it is, and each word a line
 * could be broken inside, alone or as all a link says, held whole (`whole`), so that its column is at least as wide
 * as it and the long columns wrap instead (card 1175: a card's id stood `bigleagues-` on one line and `41` on the next,
 * which no CSS forbids, a hyphen being a place a line may break).
 */
export function cellParts(spans: Span[]): { whole: boolean; spans: Span[] }[] {
  const parts: { whole: boolean; spans: Span[] }[] = [];
  const plain = (span: Span) => {
    const last = parts.at(-1);
    const end = last && !last.whole ? last.spans.at(-1) : undefined;
    if (span.is === 'text' && end?.is === 'text') last!.spans[last!.spans.length - 1] = { is: 'text', text: end.text + span.text };
    else if (last && !last.whole) last.spans.push(span);
    else parts.push({ whole: false, spans: [span] });
  };
  for (const span of spans) {
    if (span.is === 'text') {
      for (const piece of span.text.split(/(\s+)/)) {
        if (piece === '') continue;
        if (breaksInside(piece)) parts.push({ whole: true, spans: [{ is: 'text', text: piece }] });
        else plain({ is: 'text', text: piece });
      }
    } else if ((span.is === 'link' || span.is === 'page' || span.is === 'library') && breaksInside(saidOf(span.inside))) parts.push({ whole: true, spans: [span] });
    else plain(span);
  }
  return parts;
}

/** A table: a rule over it and under its headings, its cells drawn as a line's words are. `around` marks its frame and its box (the client measures them for its sideways scroll). */
export function tableDrawn<N>(block: Table, m: Maker<N>, written: (spans: Span[]) => N[], around: { frame?: Attrs; box?: Attrs } = {}): N {
  const drawn = (spans: Span[]): N[] => cellParts(spans).flatMap((part, nth) => (part.whole ? [m.el('span', { class: 'prose-word', key: `w${nth}` }, written(part.spans))] : written(part.spans)));
  const head = m.el(
    'thead',
    null,
    [m.el('tr', null, block.head.map((cell, column) => m.el('th', { key: column, scope: 'col', class: alignClass(block.align[column]) }, drawn(cell))))],
  );
  const body = m.el(
    'tbody',
    null,
    block.rows.map((row, nth) => m.el('tr', { key: nth }, row.map((cell, column) => m.el('td', { key: column, class: alignClass(block.align[column]) }, drawn(cell))))),
  );
  // Reached by the keyboard, so that one wider than its column can be scrolled with the arrows.
  const box = m.el('div', { class: 'prose-table-box', ...around.box, tabIndex: 0, role: 'group', 'aria-label': 'Table' }, [m.el('table', { class: 'prose-table' }, [head, body])]);
  return m.el('div', { class: 'prose-table-frame wider', ...around.frame }, [box]);
}

/** A heading of an article, and what stands beside it. */
type HeadingAt<N> = { heading: Heading; beside: N };

/** One block, drawn as its kind is; a layout block's blocks as `inner` draws a text. A source is drawn in the list of them, at the end of what it is of, and not where it was written. */
function blockDrawn<N>(block: Block, m: Maker<N>, own: Own<N>, drawn: (spans: Span[]) => N[], inner: (text: string) => N, at?: HeadingAt<N>): N | null {
  switch (block.is) {
    case 'text':
      return m.el('div', { class: 'prose-text' }, drawn(block.spans));
    case 'heading': {
      const heading = m.el('div', { class: `prose-heading level-${block.level}`, role: 'heading', 'aria-level': block.level + 2 }, drawn(block.spans));
      return at ? m.el('div', { class: `prose-heading-line level-${block.level}`, 'data-section': at.heading.slug }, [heading, at.beside]) : heading;
    }
    case 'quote':
      return m.el('blockquote', { class: 'prose-quote' }, drawn(block.spans));
    case 'list':
      return m.el(
        'div',
        { class: 'prose-list', role: 'list' },
        block.items.map((item, nth) =>
          m.el('div', { class: item.done === undefined ? 'prose-item' : `prose-item prose-todo${item.done ? ' done' : ''}`, role: 'listitem', key: nth, style: item.depth > 0 ? { marginLeft: item.depth * 20 } : undefined }, [
            // A thing to do: its box, shown and not ticked here, where what is read is not changed.
            item.done === undefined ? m.el('span', { class: 'prose-mark' }, [m.text(item.mark)]) : m.el('span', { class: 'prose-mark' }, [m.el('input', { type: 'checkbox', checked: item.done, disabled: true, 'aria-label': 'Done' })]),
            m.el('span', null, drawn(item.spans)),
          ]),
        ),
      );
    case 'table':
      return own.table(block, drawn);
    case 'code':
      if (isLayoutLanguage(block.lang)) {
        return layoutDrawn(block.lang, block.text, {
          el: (tag, attrs, kids) => m.el(tag, attrs, kids),
          text: (words) => m.text(words),
          blocks: inner,
          variable: (path) => own.variable(path),
          library: own.library ?? null,
          askew: (lang, key) => own.askew?.(lang, key),
          route: (to) => own.route(to),
          picture: (picture) => own.picture(picture, true),
          embed: (embed) => own.embed(embed),
          undrawn: (lang, text, wrong) => own.undrawn(lang, text, wrong),
        });
      }
      return own.codeBlock(block.text, block.lang);
    case 'figure':
      return own.picture(block, true);
    case 'note':
      return null;
  }
}

/**
 * A text as it is drawn: each of its blocks as its kind is, a line that is
 * nothing but a link to a page of a project as that page run there (where
 * the drawing says which link names one), and its sources at its end.
 * Words and nothing else stay in the line they are put in, as they always
 * have. Inside an article (`beside`) each heading is known by its slug and
 * has what the article hands beside it; an article's boxes (`apart`) are
 * left out, drawn apart by the article.
 */
export function proseDrawn<N>(text: string, d: Drawing<N>): N {
  const { m, own } = d;
  const all = read(text);
  const apart = d.apart ? boxedOf(all).apart : null;
  const blocks = apart?.size ? all.filter((_block, at) => !apart.has(at)) : all;
  // Where a box was taken out from between two blocks, they keep the gap of the blank line that stood
  // around it, and do not close up to the gap between blocks that were written together.
  const gapped = new Set<Block>();
  if (apart?.size) all.forEach((block, at) => !apart.has(at) && at > 0 && apart.has(at - 1) && blocks[0] !== block && gapped.add(block));
  const noted = d.noted ?? notesOf(opened(blocks));
  const drawn = (spans: Span[]) => spansDrawn(spans, m, own, noted);
  // What a layout block holds is a text of its own, drawn as this one is, but for the article's headings and boxes.
  const held = (text: string) => proseDrawn(text, { ...d, apart: false, beside: null, notes: 'here', noted: null });
  const among = (block: Block) => (d.pageOf && block.is === 'text' ? pagesIn(block.spans, d.pageOf) : null);
  const marked = (block: Block) => (own.feed && block.is === 'text' ? bookmarkPieces(block.spans) : null);
  const only = blocks.length === 1 ? blocks[0] : undefined;
  if (only?.is === 'text' && noted.list.length === 0 && !among(only) && !marked(only) && !(own.held && heldOf(only.spans, own.held))) return m.el('span', null, drawn(only.spans));
  // What stands at the side has the words after it go round it, and nothing after the text.
  const aside = blocks.some((block) => block.is === 'figure' && block.place === 'side');
  const headings = d.beside ? headingsOf(blocks) : [];
  let nth = 0;
  const atOf = (block: Block): HeadingAt<N> | undefined => {
    const heading = block.is === 'heading' && d.beside ? headings[nth++] : undefined;
    return heading && d.beside ? { heading, beside: d.beside(heading) } : undefined;
  };
  // Words, with each line of them that is nothing but a link to a page of a project run there as that page.
  const words = (block: Block, inner: N[]) => {
    const page = among(block);
    if (!page) return false;
    page.forEach((piece, at) => inner.push('page' in piece ? own.among(piece.page, at) : m.el('div', { key: at, class: 'prose-text' }, drawn(piece.words))));
    return true;
  };
  const one = (block: Block, index: number | string): N => {
    const bookmarks = marked(block);
    const inner: N[] = [];
    if (gapped.has(block)) inner.push(m.el('div', { class: 'prose-gap', 'aria-hidden': 'true' }));
    const sub = own.held && block.is === 'text' ? heldOf(block.spans, own.held) : null;
    if (sub) inner.push(sub);
    else if (bookmarks && own.feed) {
      // Each run of bookmarks one feed, and the words between them as they are drawn anywhere.
      let run: Bookmark[] = [];
      const fed = (key: string) => {
        if (run.length > 0) inner.push(m.all([own.feed!(run)], key));
        run = [];
      };
      bookmarks.forEach((piece, at) => {
        if ('bookmark' in piece) {
          run.push(piece.bookmark);
          return;
        }
        fed(`feed${at}`);
        const text: Block = { is: 'text', spans: piece.words };
        const some: N[] = [];
        if (!words(text, some)) some.push(m.el('div', { class: 'prose-text' }, drawn(piece.words)));
        inner.push(m.all(some, `words${at}`));
      });
      fed('feed');
    } else if (!words(block, inner)) {
      const one = blockDrawn(block, m, own, drawn, held, atOf(block));
      if (one !== null) inner.push(one);
    }
    return m.all(inner, index);
  };
  // A tabs block's tabs: each heading counted among the article's, and what is under it drawn as the article's blocks are.
  const named = new Map<string, number>();
  const tabbed = (block: Extract<Block, { is: 'code' }>, index: number): N => {
    const found = tabsOf(block.text);
    if ('wrong' in found) return m.all([own.undrawn(block.lang ?? 'tabs', block.text, found.wrong)], index);
    const tabs = found.tabs.map((tab, nth): TabDrawn<N> => {
      const at = atOf(tab.heading);
      return {
        title: saidOf(tab.heading.spans).trim(),
        words: drawn(tab.heading.spans),
        slug: at?.heading.slug ?? null,
        beside: at?.beside ?? null,
        heading: blockDrawn(tab.heading, m, own, drawn, held)!,
        // Tabs inside a tab are not tabs: shown as their code, with why, as the daemon reads them as code (`tabs::seen`).
        panel: tab.blocks.map((under, where) => (isTabs(under) ? m.all([own.undrawn(TABS, under.text, NESTED)], `${nth}-${where}`) : one(under, `${nth}-${where}`))),
      };
    });
    const names = tabs.map((tab) => tab.title).join('\n');
    const same = named.get(names) ?? 0;
    named.set(names, same + 1);
    if (own.tabs) return m.all([own.tabs(tabs, same)], index);
    return m.el('div', { class: 'tabs-block tabs-all', key: index }, tabs.map((tab, nth) => m.el('section', { class: 'tabs-panel', key: nth }, [tab.heading, ...tab.panel])));
  };
  const kids: N[] = blocks.map((block, index) => (isTabs(block) ? tabbed(block, index) : one(block, index)));
  if (aside) kids.push(m.el('div', { class: 'prose-after-side', 'aria-hidden': 'true' }));
  if ((d.notes ?? 'here') === 'here' && noted.list.length > 0) kids.push(own.notes(noted, (note) => drawn(note.spans ?? [])));
  return m.all(kids);
}

/** A sub-page's block, where a paragraph is nothing but one link to a page and that page is one of the text's page's sub-pages. */
function heldOf<N>(spans: Span[], drawn: (topic: string) => N | null): N | null {
  const said = spans.filter((span) => !(span.is === 'text' && !span.text.trim()));
  const only = said.length === 1 ? said[0] : undefined;
  return only?.is === 'page' && only.reply === null ? drawn(only.topic) : null;
}

/** Words with each line of them that is nothing but a link to a page of a project taken out as that page; nothing where they have none. */
function pagesIn(spans: Span[], pageOf: (href: string) => Named | null) {
  const pieces = linesOf(spans, pageOf);
  return pieces.some((piece) => 'page' in piece) ? pieces : null;
}

/** How a box's lines are drawn: each as a line of text is, `line`; and its picture, `picture`. */
export interface BoxLines<N> {
  line(text: string): N;
  picture(picture: Picture): N;
}

/** An info box: its title, its picture, and its facts. */
export function infoBoxDrawn<N>(box: InfoBox, m: Maker<N>, b: BoxLines<N>): N {
  const kids: N[] = [m.el('div', { class: 'box-title' }, [b.line(box.title)])];
  if (box.picture) kids.push(m.el('div', { class: 'info-box-picture' }, [b.picture({ caption: box.picture.caption, to: box.picture.to, place: null })]));
  if (box.rows.length > 0) {
    const rows = box.rows.map((row, at) => m.el('tr', { key: at }, [m.el('th', { scope: 'row' }, [b.line(row.key)]), m.el('td', null, [b.line(row.value)])]));
    kids.push(m.el('table', { class: 'info-box-rows' }, [m.el('tbody', null, rows)]));
  }
  return m.el('section', { class: 'info-box', 'aria-label': box.title }, kids);
}

/** A series, with the page it is drawn on (`page`) marked among its pages, as where the reader is. */
export function seriesDrawn<N>(box: Series, page: string | null, m: Maker<N>, b: BoxLines<N>): N {
  const here = lists(box, page);
  const groups = box.groups.map((group, at) => {
    const kids: N[] = [];
    if (group.name) kids.push(m.el('div', { class: 'series-group-name' }, [b.line(group.name)]));
    kids.push(
      m.el(
        'ul',
        { class: 'series-pages' },
        group.pages.map((one, nth) => m.el('li', { key: nth, class: one.topic === page ? 'here' : undefined, 'aria-current': one.topic === page ? 'page' : undefined }, [b.line(one.line)])),
      ),
    );
    return m.el('div', { class: 'series-group', key: at }, kids);
  });
  return m.el('nav', { class: `series-box place-${box.place}`, 'aria-label': box.title, 'data-here': here ? '' : undefined }, [m.el('div', { class: 'box-title' }, [b.line(box.title)]), ...groups]);
}

/** A note pointing elsewhere: at an article's top (`head`), or where it was written. */
export function noteDrawn<N>(box: BoxNote, head: boolean, m: Maker<N>, b: BoxLines<N>): N {
  return m.el(
    'div',
    { class: head ? 'box-note head' : 'box-note', role: 'note' },
    box.lines.map((line, at) => m.el('p', { key: at }, [b.line(line)])),
  );
}
