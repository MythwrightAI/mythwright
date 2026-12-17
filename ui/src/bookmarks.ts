// A page's bookmarks (card 967): a paragraph that is nothing but a link outside, drawn as a card of what the page it
// links to says of itself, which the factory fetched once as the bookmark was written, behind the same setting as
// links' icons (`siteicons.ts`); a list of them is a feed. Which paragraph is one is read as the daemon reads it
// (`kernel::bookmarks`), case for case (`bookmarkcases.json`). With the setting off, or before the page was fetched, a
// bookmark is a plain card of its link's words. Pure: what the factory kept of each is read by `bookmarkskept.ts`.
//
// What a layout block holds is the page's words too: a paragraph alone in a tab of a tabs block, a section, a column or
// a card is a bookmark as one at the top is, drawn where it stands (`prosedrawn.ts`, and in the editor
// `write/bookmarked.ts`) and fetched by the daemon alike.

import { layoutOf } from './layouts.ts';
import { read, saidOf, spans } from './prose.ts';
import type { Block, Span } from './prose.ts';
import { siteOf } from './siteof.ts';
import { isTabs, tabsOf } from './tabsblock.ts';

/** One bookmark: the address, the words of the link, and the summary its title says, where it says one. */
export interface Bookmark {
  url: string;
  words: string;
  summary: string | null;
}

/** The bookmark a paragraph's spans are, where they are nothing but one link outside, over `http` or `https`. */
export function bookmarkOfSpans(all: Span[]): Bookmark | null {
  const [only, ...rest] = all;
  if (!only || rest.length > 0 || only.is !== 'link' || only.mention || !siteOf(only.to) || !/^https?:\/\//i.test(only.to)) return null;
  const words = saidOf(only.inside);
  return words.trim() ? { url: only.to, words, summary: only.title ?? null } : null;
}

/** Words read as they are written, or a bookmark where a paragraph of them was nothing but one. */
export type Piece = { words: Span[] } | { bookmark: Bookmark };

const blank = (span: Span) => span.is === 'text' && !span.text.trim();

/**
 * A text block's words with each paragraph of them that is a bookmark taken out as that bookmark: a line with a blank
 * line or the block's edge on each side, nothing but one link outside, nothing before it on the line. The words round
 * it are kept as they were written, less the blank lines between them and it. Nothing where there is none.
 */
export function bookmarkPieces(all: Span[]): Piece[] | null {
  const lines: Span[][] = [[]];
  for (const span of all) {
    if (span.is !== 'text') {
      lines.at(-1)!.push(span);
      continue;
    }
    span.text.split('\n').forEach((part, at) => {
      if (at > 0) lines.push([]);
      if (part) lines.at(-1)!.push({ is: 'text', text: part });
    });
  }
  const empty = (line: Span[] | undefined) => !line || line.every(blank);
  const pieces: Piece[] = [];
  let words: Span[][] = [];
  const done = () => {
    while (words.length && empty(words[0])) words.shift();
    while (words.length && empty(words.at(-1))) words.pop();
    if (words.length) pieces.push({ words: words.flatMap((line, at) => (at > 0 ? [{ is: 'text', text: '\n' } as Span, ...line] : line)) });
    words = [];
  };
  lines.forEach((line, at) => {
    // Trailing space is no part of what a line says.
    let said = line;
    while (said.length > 1 && blank(said.at(-1)!)) said = said.slice(0, -1);
    const bookmark = empty(lines[at - 1]) && empty(lines[at + 1]) ? bookmarkOfSpans(said) : null;
    if (bookmark) {
      done();
      pieces.push({ bookmark });
    } else words.push(line);
  });
  if (!pieces.some((piece) => 'bookmark' in piece)) return null;
  done();
  return pieces;
}

/** The bookmark a line of Markdown is (`[words](https://… "summary")`), where it is one. */
export function bookmarkOfLine(line: string): Bookmark | null {
  return line.includes('\n') ? null : bookmarkOfSpans(spans(line.trim()));
}

/** The bookmarks of a text, in the order they stand: at its top, and in what its layout blocks hold. */
export function held(body: string): Bookmark[] {
  return heldIn(read(body), false);
}

/** The bookmarks of blocks, and of what each that holds words holds, as the page draws them; tabs in a tab are their code. */
function heldIn(blocks: Block[], inTab: boolean): Bookmark[] {
  return blocks.flatMap((block): Bookmark[] => {
    if (block.is === 'text') return (bookmarkPieces(block.spans) ?? []).flatMap((piece) => ('bookmark' in piece ? [piece.bookmark] : []));
    if (block.is !== 'code') return [];
    const { lang, text } = block;
    if (isTabs(block)) {
      const found = inTab ? null : tabsOf(text);
      return found && 'tabs' in found ? found.tabs.flatMap((tab) => heldIn(tab.blocks, true)) : [];
    }
    if (lang !== 'section' && lang !== 'columns' && lang !== 'cards') return [];
    const found = layoutOf(lang, text);
    if (!('layout' in found)) return [];
    const { layout } = found;
    const texts = layout.is === 'section' ? [layout.text] : layout.is === 'columns' ? layout.columns : layout.is === 'cards' ? layout.cards : [];
    return texts.flatMap((text) => heldIn(read(text), false));
  });
}
