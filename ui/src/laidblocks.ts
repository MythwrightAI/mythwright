// The layout blocks of a page (card 1221), in the order they stand, each
// with its id where it says one (`blockids.ts`), its kind, its first words
// and the block it is inside: what the Design panel lists and chooses
// from, and what the daemon lists for an agent (`paged::topics::laid`,
// `GET /api/pages/{id}/blocks`), held to the same cases
// (`blockidcases.json`).
//
// A block inside another (a button in a column, a section in a tab) is
// listed after the block it is in, which it names by its place in the
// list (`in`); a tabs block is no layout block, and what it holds is the
// page's, as its words are. Where two blocks say the same id, the first
// keeps it and the second is said to be `again`: the panel and the drawn
// page go to the first, so that a block copied whole with its id leaves
// the one copied as it was.

import { namedOf } from './blockids.ts';
import type { StyleKey, Styled } from './blockstyles.ts';
import { headOf, isLayoutLanguage } from './layouts.ts';
import type { LayoutLanguage } from './layouts.ts';
import { read } from './prose.ts';
import { TABS } from './tabsblock.ts';

/** A layout block of a page. */
export interface LaidBlock {
  /** Its id, where it says one that reads. */
  id: string | null;
  kind: LayoutLanguage;
  /** Its first words, to know it by in a list: at most `WORDS`, their marks of Markdown taken off. */
  words: string;
  /** The block it is inside, by its place in the list; none for one of the page's own. */
  in: number | null;
  /** Where an earlier block of the page says the same id, which is that one's. */
  again?: true;
  /** What is wrong with the line saying its id, where something is. */
  wrong?: string;
  /** The keys of its style it says, as written, each with what is wrong with it (`blockstyles.ts`); none where it says none. */
  keys?: StyleKey[];
}

/** How many words a block is known by in a list. */
export const WORDS = 8;

/** The layout blocks that hold blocks of their own, whose words are their first words. */
const HOLDING: readonly string[] = ['section', 'columns', 'cards'];

/** A line of a block's head that says one of its keys, as the panel writes them: small letters, `.` and `-`. */
const STYLE_KEY = /^[a-z][a-z0-9.-]*[ \t]*:/;

/** A line's words with its marks of Markdown taken off: a heading's, a quote's, an item's and its box's, a link's. */
export function wordsOf(line: string): string {
  let said = line.trim();
  const off = (mark: RegExp) => {
    said = said.replace(mark, '').trimStart();
  };
  off(/^#{1,6}(?=[ \t])/);
  off(/^>/);
  off(/^[-*+](?=[ \t])/);
  off(/^\[[ xX]\](?=[ \t])/);
  off(/^\d{1,9}[.)](?=[ \t])/);
  // A link, or a picture, is its words: `[words](to)` and `![words](to)`, read as the daemon reads them, by hand.
  let out = '';
  for (;;) {
    const open = said.indexOf('[');
    const mid = open < 0 ? -1 : said.indexOf('](', open);
    const close = mid < 0 ? -1 : said.indexOf(')', mid + 2);
    if (close < 0) break;
    const bang = open > 0 && said[open - 1] === '!';
    out += said.slice(0, bang ? open - 1 : open) + said.slice(open + 1, mid);
    said = said.slice(close + 1);
  }
  return (out + said)
    .replace(/[*`]/g, '')
    .split(/\s+/)
    .filter(Boolean)
    .slice(0, WORDS)
    .join(' ');
}

/** The value a block's line `key: value` says, the first that says it. */
function valueOf(text: string, key: string): string {
  for (const line of text.split('\n')) {
    const found = /^([A-Za-z][\w-]*)[ \t]*:(?:[ \t]+(.*)|[ \t]*)$/.exec(line.trim());
    if (found && found[1] === key) return (found[2] ?? '').trim();
  }
  return '';
}

/** What a block of a kind is known by: a button's text, a component's or a form's name, a gallery's first caption, else its first line of words. */
export function firstWordsOf(kind: LayoutLanguage, text: string): string {
  if (kind === 'button') return wordsOf(valueOf(text, 'text'));
  if (kind === 'component' || kind === 'form') return wordsOf(valueOf(text, 'name'));
  const lines = text.split('\n');
  if (kind === 'gallery') {
    const line = lines.find((one) => one.trim().startsWith('!['))?.trim() ?? '';
    const end = line.indexOf(']');
    return end < 0 ? '' : wordsOf(line.slice(2, end));
  }
  let fence = 0;
  let head = true;
  for (const line of lines) {
    const said = line.trim();
    const marks = /^`{3,}/.exec(said)?.[0].length ?? 0;
    if (fence > 0) {
      if (marks >= fence && said === '`'.repeat(marks)) fence = 0;
      continue;
    }
    if (marks > 0) {
      fence = marks;
      head = false;
      continue;
    }
    if (said === '' || said === '---' || (head && STYLE_KEY.test(said))) continue;
    head = false;
    const words = wordsOf(said);
    if (words !== '') return words;
  }
  return '';
}

/** The layout blocks of a page's Markdown, in the order they stand, those inside a block after it. */
export function laidBlocks(text: string): LaidBlock[] {
  const found: LaidBlock[] = [];
  const walk = (text: string, within: number | null) => {
    for (const block of read(text)) {
      if (block.is !== 'code') continue;
      if (block.lang === TABS) walk(block.text, within);
      if (!isLayoutLanguage(block.lang)) continue;
      const named = namedOf(block.text);
      const rest = 'wrong' in named ? block.text : named.rest;
      const one: LaidBlock = { id: 'wrong' in named ? null : named.id, kind: block.lang, words: firstWordsOf(block.lang, rest), in: within };
      if ('wrong' in named) one.wrong = named.wrong;
      if (one.id !== null && found.some((other) => other.id === one.id)) one.again = true;
      const keys = HOLDING.includes(block.lang) ? headOf(block.lang as Styled, rest).keys : [];
      if (keys.length) one.keys = keys;
      const at = found.push(one) - 1;
      if (HOLDING.includes(block.lang)) walk(rest, at);
    }
  };
  walk(text, null);
  return found;
}

/** Every id the blocks of a page say: what a new one must not be. */
export const idsOf = (text: string): string[] => laidBlocks(text).flatMap((block) => (block.id === null ? [] : [block.id]));

/** The block of a page an id is of: the first that says it. */
export const blockOf = (text: string, id: string): LaidBlock | null => laidBlocks(text).find((block) => block.id === id) ?? null;
