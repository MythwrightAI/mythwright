// A question asked in a channel's message, answered where it is said (card 1372): a `decide` block of a message's
// words, which the daemon reads as a page's (`talk::decided`) and hands with the message (`decided`), each block with
// its id, its question, its answer and its history. Drawn as a page's are (`views/decideblock.tsx`), its choices to
// press: the message's words are drawn with each block read in place (`placeAsked`), and the drawing finds its
// answers in the message it is in (`AskedIn`). What the daemon says of an answer (`channel.decided`) has the
// message read again wherever it is held. Nothing of it is ever written into the message.

import { createContext } from 'preact';
import { call } from './api.ts';
import type { Message } from './api.ts';
import { DECIDE, DRAWN } from './decide.ts';
import type { Decide } from './decide.ts';
import type { Asked, Decided } from './decided.ts';
import { stream } from './events.ts';
import { TABS } from './tabsblock.ts';
import { changeMessage } from './reactions.ts';

/** The message a question's block is drawn in, and its questions as the daemon read them: nothing outside one. */
export const AskedIn = createContext<{ message: string; channel: string; blocks: Decided[] } | null>(null);

/** A question as the daemon read it, as a drawing is handed a block read in its place (`decide.ts`, `drawnOf`). */
export function blockOfDecided(one: Decided): Decide {
  const block: Decide = { id: one.block, question: one.question, choices: one.choices, asks: one.asks, who: one.who, wrong: one.wrong };
  if (one.many) block.many = true;
  if (one.groups?.length) block.groups = one.groups;
  return block;
}

/** The first word after a fence, in small letters: the block's language. */
const languageOf = (info: string): string => (info.trim().split(/\s+/)[0] ?? '').toLowerCase();

/**
 * Where each fence of `decide` stands among `lines` from `from` to `to`, in order: a tabs block's lines are read too
 * (card 1275), each question in a tab where it stands, as the daemon reads a message (`decide::decides`); tabs inside
 * a tab are no tabs, and nothing in them is read.
 */
function fencesIn(lines: string[], from: number, to: number, tabs: boolean): { from: number; to: number; inset: string }[] {
  const at: { from: number; to: number; inset: string }[] = [];
  for (let line = from; line < to; line += 1) {
    const open = /^(\s*(?:>\s?)*)(`{3,}|~{3,})(.*)$/.exec(lines[line]!);
    if (!open) continue;
    const mark = open[2]!;
    if (mark[0] === '`' && open[3]!.includes('`')) continue;
    const closing = new RegExp(`^\\s*(?:>\\s?)*${mark[0] === '`' ? '`' : '~'}{${mark.length},}\\s*$`);
    let end = line + 1;
    while (end < to && !closing.test(lines[end]!)) end += 1;
    const language = languageOf(open[3]!);
    if (language === DECIDE) at.push({ from: line, to: end, inset: open[1]! });
    else if (language === TABS && tabs) at.push(...fencesIn(lines, line + 1, end, false));
    line = end;
  }
  return at;
}

/**
 * A message's words with each question's block read in its place, as the daemon read it: each fence of `decide`, in
 * order, holds the block it is (`{"decide": …}`), so that its drawing knows its id and its question; one in a tab of a
 * tabs block too, drawn in its tab. Where the fences and what the daemon read do not agree (none read, or a count
 * apart), the words are as they were written, and the blocks are drawn from their words alone, with nothing to press.
 */
export function placeAsked(body: string, blocks: readonly Decided[] | undefined): string {
  if (!blocks?.length) return body;
  const lines = body.split('\n');
  const at = fencesIn(lines, 0, lines.length, true);
  if (at.length !== blocks.length) return body;
  for (let nth = at.length - 1; nth >= 0; nth -= 1) {
    const { from, to, inset } = at[nth]!;
    lines.splice(from + 1, to - from - 1, `${inset}${JSON.stringify({ [DRAWN]: blockOfDecided(blocks[nth]!) })}`);
  }
  return lines.join('\n');
}

/** Answers the question `block` of `message`; the message is changed wherever it is held, at once. */
export async function answerMessage(message: Pick<Message, 'id' | 'channel'>, block: string, asked: Asked): Promise<void> {
  await call('POST', `/messages/${encodeURIComponent(message.id)}/decide`, { block, ...asked });
  await readAsked(message.id, message.channel);
}

/** Reads the questions of `message` again, and keeps them on it wherever it is held. */
async function readAsked(message: string, channel: string | undefined): Promise<void> {
  try {
    const read = await call<{ message: string; channel: string; blocks: Decided[] }>('GET', `/messages/${encodeURIComponent(message)}/decided`);
    changeMessage(channel ?? read.channel, message, (said) => ({ ...said, decided: read.blocks }));
  } catch {
    // One no longer read is read no more.
  }
}

stream.on('channel.decided', (event) => {
  const { id, channel } = event.data as { id?: string; channel?: string };
  if (id) void readAsked(id, channel);
});

// A message that comes as it is said carries no questions of its own (the event says its words, not what the daemon
// read of them): one whose words may hold a `decide` block has them read, so that it is pressable at once, as one read
// with its channel is.
stream.on('channel.message', (event) => {
  const { id, channel, body } = event.data as { id?: string; channel?: string; body?: string };
  if (id && body?.includes(DECIDE)) void readAsked(id, channel);
});
