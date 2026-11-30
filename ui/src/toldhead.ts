// What a told line's page is headed with where the line is about a card,
// and how its words are laid out under that head.
//
// A fleet tells of a card in a sentence that begins with the card
// (`deciding::told`): "shop-1: its agent could not do what it needed,
// and it is left for a person: <what the agent said>", and an agent's
// own words often begin with the card and the word it ended with again
// ("shop-1: blocked."). Said as the page's title that was the card and
// its state twice over. Where the line is about a card, the page is
// headed by the card (its id and title, which open it) and its state as
// a badge, read from why the line is there (`why`, which the fleet sets
// to what it tells of), and the words under it say neither again.
//
// What the agent asks of a person is set apart where its words have a
// section for it: a heading (a `#` line, or a line that is all bold)
// whose words say so, or a line ending in a colon that does, followed by
// a list. Nothing is read into the words beyond those headings and lists.
//
// Holds nothing of the page, so that its tests can read it.

import { cutAtWord } from './inbox.ts';
import type { Line } from './inbox.ts';

/** How a state is drawn: the badge's colour, by what the page's badges are coloured for. */
export type Tone = 'failed' | 'warning' | 'running';

/** What a told line says of the state of what it is about: its word (why it was told), what it is called, how it is coloured. */
export interface ToldState {
  word: string;
  called: string;
  tone: Tone;
}

/** The states a fleet tells of, by why it tells (`deciding::told::Of`). Another blueprint's own words have none. */
const STATES: Record<string, { called: string; tone: Tone }> = {
  blocked: { called: 'Blocked', tone: 'failed' },
  left: { called: 'Left for a person', tone: 'warning' },
  asked: { called: 'Waits on an answer', tone: 'warning' },
  review: { called: 'Needs review', tone: 'warning' },
  held: { called: 'Waits on a press', tone: 'warning' },
  plan: { called: 'Plan waits', tone: 'warning' },
  failed: { called: 'Failed', tone: 'failed' },
  slow: { called: 'Running long', tone: 'running' },
};

/** How a card left for having been sent back as often as it may be is told (`deciding::told`). */
const SENT_BACK = /^\S+ was sent back (\d+) times?, which is as often as it may be/;

/**
 * The state a told line says what it is about is in, from why it was told:
 * a card left after being sent back as often as it may be says how often.
 * Nothing for a line of anything else, or told for a reason of a
 * blueprint's own.
 */
export function stateOf(line: Line): ToldState | null {
  if (line.kind !== 'told') return null;
  const known = STATES[line.why];
  if (!known) return null;
  const back = line.why === 'left' ? SENT_BACK.exec((line.says ?? '').trim()) : null;
  if (back) return { word: 'sent-back', called: back[1] === '1' ? 'Sent back once' : `Sent back ${back[1]} times`, tone: 'warning' };
  return { word: line.why, ...known };
}

const escaped = (text: string) => text.replace(/[.*+?^${}()|[\]\\]/g, '\\$&');

/**
 * The words of a line about the card `card` as its page says them under a
 * head that names the card: without the card said first as what the line
 * is of (`shop-1: …`), and without the card and the one word its agent
 * ended with said again where the agent's words begin (`shop-1: blocked.`).
 * A sentence whose subject is the card (`shop-1 is left for a person`)
 * keeps it.
 */
export function wordsShown(says: string, card: string): string {
  const id = escaped(card);
  let text = says.trim();
  // The agent's words alone, begun with the card and its word.
  text = text.replace(new RegExp(`^${id}: [\\w-]+\\.(?:\\s+|$)`), '');
  // The fleet's sentence, then the agent's words begun so: on the first line only.
  const end = text.indexOf('\n');
  const [first, rest] = end < 0 ? [text, ''] : [text.slice(0, end), text.slice(end)];
  text = first.replace(new RegExp(`: ${id}: [\\w-]+\\.(?=\\s|$)`), ':') + rest;
  const labelled = new RegExp(`^${id}: +`);
  if (labelled.test(text)) {
    text = text.replace(labelled, '');
    text = text.charAt(0).toUpperCase() + text.slice(1);
  }
  return text.trim();
}

/** A heading as an agent writes one: a `#` line, or a line that is all bold, with a colon after it or none. */
const HEADED = /^(?:#{1,3} +(.+?)|\*\*([^*\n]+?)\*\*:?|__([^_\n]+?)__:?)\s*$/;
/** What a heading or a line before a list says where what is under it is asked of a person. */
const ASKING = /\b(?:needs?|needed|ask|asks|asked|asking|questions?|decide|decision|unblock|you|person|help)\b/i;
/** A line that is an item of a list, dotted or numbered. */
const ITEM = /^\s*(?:[-*•]|\d{1,9}[.)]) +\S/;
/** A line that begins or ends a block of code. */
const FENCE = /^\s*(?:```|~~~)/;

/** Words, with the part that asks something of a person apart from what is before and after it; `asks` is nothing where there is none. */
export interface Asked {
  before: string;
  asks: string | null;
  after: string;
}

/**
 * Where `text` has a part that asks something of a person: a heading whose
 * words say so (`**What I need**`, `## Questions for you`) and the list
 * straight under it, or where there is none what is under it to the next
 * heading; or a line that says so ending in a colon, and the list straight
 * after it. The first of either, heading and all; nothing
 * inside a block of code.
 */
export function asksIn(text: string): Asked {
  const lines = text.split('\n');
  let fenced = false;
  const outside = lines.map((line) => {
    const was = fenced;
    if (FENCE.test(line)) fenced = !fenced;
    return !was && !FENCE.test(line);
  });
  const heading = (at: number) => outside[at] && HEADED.exec(lines[at]!.trim());
  const blank = (at: number) => (lines[at] ?? '').trim() === '';
  const goesOn = (at: number) => at < lines.length && (ITEM.test(lines[at]!) || /^\s+\S/.test(lines[at]!));
  // Where the list that begins at or after `from` past empty lines ends: past what goes on under an item further in
  // and the empty lines between its items. Nothing where no list begins there.
  const listEnd = (from: number): number | null => {
    let end = from;
    while (end < lines.length && blank(end)) end += 1;
    if (end >= lines.length || !ITEM.test(lines[end]!)) return null;
    while (end < lines.length) {
      if (goesOn(end)) end += 1;
      else if (blank(end)) {
        let after = end;
        while (after < lines.length && blank(after)) after += 1;
        if (!goesOn(after)) break;
        end = after;
      } else break;
    }
    return end;
  };
  for (let at = 0; at < lines.length; at += 1) {
    const head = heading(at);
    let end: number | null = null;
    if (head && ASKING.test(head[1] ?? head[2] ?? head[3] ?? '')) {
      // A heading over a list is the list; over anything else, what is under it to the next heading.
      end = listEnd(at + 1);
      if (end === null) {
        end = at + 1;
        while (end < lines.length && !heading(end)) end += 1;
      }
    } else if (outside[at] && !head && /:\s*$/.test(lines[at]!) && ASKING.test(lines[at]!)) end = listEnd(at + 1);
    if (end === null) continue;
    return {
      before: lines.slice(0, at).join('\n').trim(),
      asks: lines.slice(at, end).join('\n').trim(),
      after: lines.slice(end).join('\n').trim(),
    };
  }
  return { before: text.trim(), asks: null, after: '' };
}

/** How many letters of a card's title a tab says, with its state after it. */
const TAB_LETTERS = 32;

/**
 * What the tab of a line about a card is called (`whole`: what it says
 * where it is pointed at): the card's title and its state, never the card
 * and its state said twice. Nothing for a line about no card, or about one
 * whose title is not yet read.
 */
export function cardCalled(line: Line, title: string | null, whole = false): string | null {
  if (title === null) return null;
  const called = title.trim() || line.place;
  const state = stateOf(line);
  const said = whole ? called : cutAtWord(called, state ? TAB_LETTERS : TAB_LETTERS + 8);
  return state ? `${said} · ${state.called}` : said;
}

/** What a card a line is about is called, from its row as it was read: its title, or its id where it has none. */
export function cardTitle(data: Record<string, unknown> | undefined, id: string): string {
  const title = data?.title;
  return typeof title === 'string' && title.trim() ? title.trim() : id;
}

/**
 * Whose words a told line hands on, where the daemon kept that they are an
 * agent's (`agent` of the line: the card's agent that said why it could not
 * go on, as it was then). Nothing for a line told before that was kept, and
 * never whoever the card is given to now, which may be somebody else.
 */
export function agentOf(line: Line): string | null {
  const agent = line.kind === 'told' ? line.agent?.trim() : '';
  return agent ? agent : null;
}
