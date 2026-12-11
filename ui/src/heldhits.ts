// What the page already holds that answers a search by what it is called (card 1301): the projects, channels and
// pages it has read, found as the daemon finds what is called so (each word typed begins a word of a name), shown the
// moment a key is pressed while the daemon is asked; and the daemon's answer put after them, so that what was shown
// first stays where it was.

import type { Hit } from './api.ts';
import { chips } from './queried.ts';

/** What the page holds that a search may find by its name. */
export interface Held {
  projects: { id: string; name: string }[];
  channels: { id: string; name: string; project: string | null; title?: string; conversation?: boolean }[];
  pages: { id: string; title: string; project: string | null; summary: string | null }[];
}

/** The most of each that is shown before the daemon answers: the daemon lists a third of a page by name. */
const MOST_NAMED = 10;
const MOST_PAGES = 5;

const MARK_START = '\u{e000}';
const MARK_END = '\u{e001}';

/** The words of `text`, as the daemon reads what was typed (`kernel::sought::words`). */
export function wordsOf(text: string): string[] {
  return text
    .split(/[^\p{L}\p{N}_]+/u)
    .filter(Boolean)
    .map((word) => word.toLowerCase());
}

/** How well something called by `names` answers `typed`: 0 where a name is what was typed, 1 where one begins with it, 2 where each word typed begins a word of one; nothing where it does not. */
export function answers(typed: string[], names: string[]): number | null {
  if (typed.length === 0) return null;
  const theirs = names.flatMap(wordsOf);
  if (!typed.every((word) => theirs.some((their) => their.startsWith(word)))) return null;
  const whole = typed.join(' ');
  const said = names.map((name) => wordsOf(name).join(' '));
  return said.includes(whole) ? 0 : said.some((name) => name.startsWith(whole)) ? 1 : 2;
}

/** `name` with the start of each of its words that a word typed begins marked, as the daemon marks it. */
export function markedName(name: string, typed: string[]): string {
  return name.replace(/[\p{L}\p{N}_]+/gu, (word) => {
    const small = word.toLowerCase();
    const begun = Math.max(0, ...typed.filter((one) => small.startsWith(one)).map((one) => [...one].length));
    if (begun === 0) return word;
    const letters = [...word];
    return `${MARK_START}${letters.slice(0, begun).join('')}${MARK_END}${letters.slice(begun).join('')}`;
  });
}

/** Whether what was typed asks for more than words: a filter, a phrase or a word left out, which only the daemon reads. */
function narrowed(text: string): boolean {
  return chips(text).length > 0 || text.includes('"') || /(^|\s)-\S/.test(text);
}

/** Those of `held` that answer `text`, among `kind` where one is chosen: what is called so first, as the daemon ranks it, then pages. */
export function heldHits(text: string, kind: Hit['kind'] | null, held: Held): Hit[] {
  if (narrowed(text)) return [];
  const typed = wordsOf(text);
  if (typed.length === 0) return [];
  const among = (one: Hit['kind']) => kind === null || kind === one;
  const ranked: { rank: number; hit: Hit }[] = [];
  const add = (names: string[], hit: Omit<Hit, 'snippet'>, snippet?: string) => {
    const rank = answers(typed, names);
    if (rank !== null) ranked.push({ rank, hit: { ...hit, snippet: snippet ?? names.map((name) => markedName(name, typed)).join(' · ') } });
  };
  if (among('project')) {
    for (const one of held.projects) add([one.name, one.id], { reference: `project:${one.id}`, kind: 'project', project: one.id, title: one.name, place: null, link: { id: one.id } });
  }
  if (among('channel')) {
    for (const one of held.channels) {
      if (one.conversation) continue;
      const title = one.title ?? `#${one.name}`;
      add([title], { reference: `channel:${one.id}`, kind: 'channel', project: one.project, title, place: null, link: { channel: one.id } });
    }
  }
  const order = (one: { rank: number; hit: Hit }, other: { rank: number; hit: Hit }) =>
    one.rank - other.rank || one.hit.title.length - other.hit.title.length || (one.hit.title < other.hit.title ? -1 : one.hit.title > other.hit.title ? 1 : 0);
  const named = ranked.sort(order).slice(0, MOST_NAMED);
  ranked.length = 0;
  if (among('topic')) {
    for (const one of held.pages) {
      add([one.title], { reference: `row:${one.id}`, kind: 'topic', project: one.project, title: one.title, place: null, link: { id: one.id } }, one.summary ?? '');
    }
  }
  const pages = ranked.sort(order).slice(0, MOST_PAGES);
  return [...named, ...pages].map(({ hit }) => hit);
}

/**
 * What is shown of a search: `held`, found at once, where they were, each as the daemon says it where it found it too;
 * then what else the daemon found, in its order. Nothing (`null`) while there is neither.
 */
export function merged(held: Hit[], answered: Hit[] | null): Hit[] | null {
  if (answered === null) return held.length > 0 ? held : null;
  const theirs = new Map(answered.map((hit) => [hit.reference, hit]));
  const first = held.map((hit) => theirs.get(hit.reference) ?? hit);
  const shown = new Set(first.map((hit) => hit.reference));
  return [...first, ...answered.filter((hit) => !shown.has(hit.reference))];
}
