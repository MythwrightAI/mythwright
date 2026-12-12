// The tools panel beside a channel: whether it is open, which tabs the reader gave it and which of them is showing, how
// wide it is, and who or what is read about in it. It came out of `store.ts` at its ceiling (card 1320), which offers
// each under its old name.

import { effect, signal } from '@preact/signals';
import { frontOf, keptOf, MEMBERS, tabNow, tabsOf, widthOf } from './context.ts';
import { askMembers } from './membersshown.ts';
import { clearSide } from './sidepanel.ts';
import { active, openTab } from './store.ts';
import { toolsKeeper } from './toolsback.ts';

// The tools panel beside a channel: whether it is open, which tabs the
// reader gave it, and which of them is showing. All three are theirs, and
// are kept in this browser.
export const SAVED_CONTEXT = 'client.context';
export function keptContext(key: string): string | null {
  try {
    return localStorage.getItem(`${SAVED_CONTEXT}.${key}`);
  } catch {
    return null;
  }
}
export function keepContext(key: string, value: string): void {
  try {
    localStorage.setItem(`${SAVED_CONTEXT}.${key}`, value);
  } catch {
    /* not remembered */
  }
}
const browser = typeof localStorage !== 'undefined';
export const contextOpen = signal<boolean>(browser && keptContext('open') === 'yes');
export const contextTabs = signal<string[]>(tabsOf(browser ? keptContext('tabs') : null));
// One kept under a name from before (agents and people were two tabs) is the tab that took their place.
const keptTab = browser ? keptContext('tab') : null;
export const contextTab = signal<string | null>(keptTab === null ? null : tabNow(keptTab));
/** How wide it is. It is kept when the reader lets go of its edge, not at every step of the way. */
export const contextWidth = signal<number>(widthOf(browser ? keptContext('width') : null));
/** Whether the reader has said how wide it is: until they do it is the usual width, which grows with the size of text. */
export const contextWidthSaid = signal<boolean>(browser && keptContext('width') !== null);
export function setContextWidth(width: number, done: boolean): void {
  contextWidth.value = width;
  contextWidthSaid.value = true;
  if (done) keepContext('width', String(width));
}
/**
 * Whoever is being read about in the tools panel, as they take part
 * (`agent:<slot>`, `bot:<name>`, `user:<id>`); none when none is. They are
 * read about under Channel there: the list, and then the one who was pressed.
 */
export const contextMember = signal<string | null>(null);
/**
 * Which of the panel's passing tabs is in front of the reader's own: the
 * thread that is open, the message being written at length, or neither.
 * Whatever was asked for last.
 */
export const contextFront = signal<'thread' | 'write' | null>(browser ? frontOf(keptContext('front')) : null);
// Which of them it was is kept, for the two that are still there when the page is read again.
if (browser) effect(() => keepContext('front', contextFront.value ?? ''));
/** What was being written in channels, kept while the browser's tab is: it is gone with the tab, and when whoever wrote it leaves. */
export const SAVED_WRITTEN = 'client.channel.written';
/** Shows what there is to know about an agent: in the tools panel where the reader is in a channel, and anywhere else on the Members page's Agents tab. */
export function showAgent(slot: string): void {
  if (!active.value.startsWith('channel:')) {
    askMembers('agents');
    return openTab({ kind: 'members' });
  }
  showMember(`agent:${slot}`);
}
/**
 * Shows somebody who takes part in a channel, where the reader is in one:
 * under Channel in the tools panel, which is given that tab if the reader
 * had taken it away; or, given nobody, everybody in it there. Anywhere else
 * there is no channel for them to be of.
 */
export function showMember(actor: string | null): void {
  if (!active.value.startsWith('channel:')) return;
  // What the panel showed is a step back from here, where this was pressed in it (`toolsback.ts`).
  toolsKeeper.leaving();
  contextMember.value = actor;
  contextFront.value = null;
  if (!contextTabs.value.includes(MEMBERS)) setContextTabs([...contextTabs.value, MEMBERS]);
  showContextTab(MEMBERS);
  toolsKeeper.came();
  clearSide();
  if (!contextOpen.value) foldContext();
}
/** The card being looked at in the tools panel's board, by its id; none when the board is. */
export const contextCard = signal<string | null>(null);
/** The comment on that card it was opened at, by its place in the card's history: none for a card opened as itself. */
export const contextAt = signal<number | null>(null);
/**
 * Shows a card that was named somewhere: in the tools panel where the
 * reader is in a channel, which has one, and on its board anywhere else.
 * `at` is a comment on it to be shown at, as a line of the inbox opens one.
 */
export function showCard(card: string, project: string, at?: number): void {
  if (!active.value.startsWith('channel:')) {
    openTab({ kind: 'board', project }, at === undefined ? { item: card } : { item: card, at });
    return;
  }
  toolsKeeper.leaving();
  contextAt.value = at ?? null;
  contextCard.value = card;
  contextFront.value = null;
  if (!contextTabs.value.includes('board')) setContextTabs([...contextTabs.value, 'board']);
  showContextTab('board');
  toolsKeeper.came();
  if (!contextOpen.value) foldContext();
}
export function foldContext(): void {
  contextOpen.value = !contextOpen.value;
  keepContext('open', contextOpen.value ? 'yes' : 'no');
}
export function showContextTab(id: string): void {
  contextTab.value = id;
  keepContext('tab', id);
}
/** Whoever keeps the panel's tabs with the account (`toolspins.ts`) is told each change of them. */
let toolsTold: (tabs: string[]) => void = () => undefined;
export function tellsTools(told: (tabs: string[]) => void): void {
  toolsTold = told;
}
export function setContextTabs(tabs: string[]): void {
  contextTabs.value = tabs;
  keepContext('tabs', keptOf(tabs));
  toolsTold(tabs);
}

