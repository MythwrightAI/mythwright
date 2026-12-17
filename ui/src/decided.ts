// What a page's questions were answered (card 1237), as the daemon keeps it
// beside the page (`topics::decided`): read once a page shows a question's
// block, again as an answer of it is said (`topic.decided`) and as the page is
// revised (its blocks may be others), and answered here as whoever is signed
// in. Nothing of it is written into the page.

import { signal } from '@preact/signals';
import { call } from './api.ts';
import { stream } from './events.ts';
import { covers } from './holds.ts';
import { me } from './store.ts';

/** One answer, as kept: a choice, a comment or both. */
export interface Answered {
  nth: number;
  /** Its choice; several, where the block takes many, between ` | ` (`chosen` lists them). */
  choice: string | null;
  chosen?: string[] | null;
  comment: string | null;
  by: string;
  who: string;
  at: number;
}

/** A block as the daemon reads it from the page as saved, with its answer (its last choice) and every answer before. */
export interface Decided {
  block: string;
  question: string;
  choices: string[];
  who: string;
  asks: string[];
  /** Whether an answer is several of its choices (`many: yes`). */
  many?: boolean;
  /** The headings its choices are put under (`group:`, card 1479); none where it says none. */
  groups?: { name: string; choices: string[] }[];
  wrong: string | null;
  answer: { choice: string; chosen?: string[]; by: string; who: string; at: number } | null;
  history: Answered[];
}

/** Each page's blocks as last read, by page. */
export const pageDecided = signal<Record<string, Decided[]>>({});
const asked = new Set<string>();

/** Reads `page`'s blocks with their answers, once it shows one; again whenever asked after one was answered. */
export async function readDecided(page: string, again = false): Promise<void> {
  if (asked.has(page) && !again) return;
  asked.add(page);
  try {
    const read = await call<{ page: string; blocks: Decided[] }>('GET', `/pages/${encodeURIComponent(page)}/decided`);
    pageDecided.value = { ...pageDecided.peek(), [page]: read.blocks };
  } catch {
    asked.delete(page);
  }
}

/** Answers block `block` of `page` with a choice, a comment, or both; keeps what the daemon answers at once. */
export async function decide(page: string, block: string, asked: Asked): Promise<void> {
  const answer = await call<{ page: string; block: Decided | null }>('POST', `/pages/${encodeURIComponent(page)}/decide`, { block, ...asked });
  const now = answer.block;
  if (!now) return;
  const blocks = (pageDecided.peek()[page] ?? []).map((one) => (one.block === block ? now : one));
  pageDecided.value = { ...pageDecided.peek(), [page]: blocks.some((one) => one.block === block) ? blocks : [...blocks, now] };
}

/** What an answer asks: a choice (several, where the block takes many), words of one's own, or both. */
export interface Asked {
  choice?: string | string[];
  comment?: string;
}

/** The choices an answer holds: those it lists, or its one choice. */
export const chosenOf = (answer: Pick<Answered, 'choice' | 'chosen'> | null | undefined): string[] => answer?.chosen ?? (answer?.choice ? [answer.choice] : []);

/**
 * Where a question is answered: a page's, whose answering takes what commenting on it does, or a message's (card
 * 1372), whose answering takes what writing in its channel does.
 */
export type Where = { page: string } | { message: string; channel: string };

/** What answering a question where it is takes, and what it is called in a sentence. */
const takes = (where: Where): [string, string] => ('page' in where ? ['records:write', 'comment on the page'] : ['channels:write', 'write in the channel']);

/**
 * Why whoever is signed in may not answer a block for `who`, where they may not: an agent a block for people, a
 * person one for agents, and anybody who may not say something on the page. Nothing where they may.
 */
export function notTheirs(who: string, where: Where): string | null {
  const principal = me.value?.principal;
  if (!principal) return 'Sign in to answer.';
  const person = principal.kind === 'user';
  if (who === 'people' && !person) return 'Answered by people: an agent never answers for a person.';
  if (who === 'agents' && person) return 'Answered by agents.';
  const [scope, said] = takes(where);
  if (!covers(principal.scopes, scope)) return `Answering takes being allowed to ${said}.`;
  return null;
}

/**
 * Why whoever is signed in may not say a comment under a question, where they may not. A comment with no choice
 * answers nothing (card 1290): a person or an agent says one under any block, an agent under one for people too.
 */
export function mayNotReply(where: Where): string | null {
  const principal = me.value?.principal;
  if (!principal) return 'Sign in to comment.';
  if (principal.kind !== 'user' && principal.kind !== 'agent') return 'Commenting takes a person or an agent.';
  const [scope, said] = takes(where);
  if (!covers(principal.scopes, scope)) return `Commenting takes being allowed to ${said}.`;
  return null;
}

/** Whether a comment under a question is an agent's: marked so wherever it is listed, and a reply, never a choice. */
export function byAgent(one: Pick<Answered, 'by'>): boolean {
  return one.by.startsWith('agent:');
}

/** What History says of one answer: who chose what, who commented, or which agent replied. */
export function didOf(one: Pick<Answered, 'by' | 'choice' | 'chosen'>): string {
  if (one.choice) return `chose ${chosenOf(one).join(', ')}`;
  return byAgent(one) ? 'replied' : 'commented';
}

stream.on(['topic.decided', 'topic.revised'], (event) => {
  const page = (event.data as { record?: string }).record;
  if (page && asked.has(page)) void readDecided(page, true);
});
stream.onStatus((up) => {
  if (!up) return;
  for (const page of asked) void readDecided(page, true);
});
