// Emoji in what people write, and reactions on what was written (card 1168).
//
// Writing: an emoji is the characters themselves, put in where the caret
// is from the picker on a composer's bar (`views/emojipicker.tsx`) or by a
// shortcode typed after `:` (`:thumbs_up:`), offered as it is typed, as a
// name is after `@`. The shortcodes are the words each emoji of
// `emoji.ts` is found by, spaces written `_`; nothing is fetched.
//
// Reacting: an emoji put on a message (`talk::reacted`) or on what was
// said on a record (`topics::reacted`) by whoever may read it, counted by
// emoji with who put each, and taken back by the same press. What the
// daemon says of each (`channel.reaction`) changes the messages held at
// once; a comment's (`comment.reacted`) has whatever shows the comment
// read it again, as an edit does.
//
// The emoji somebody chose last are offered first, kept in this browser.
// The plain values here have their cases in `reactions.test.ts`.

import { signal } from '@preact/signals';
import { call } from './api.ts';
import type { Message, Reaction } from './api.ts';
import { EMOJI, emojiFound } from './emoji.ts';
import { ownFound, ownNamed, ownWritten } from './ownemoji.ts';
import { stream } from './events.ts';
import { messages, threads } from './said.ts';

/** The shortcode an emoji is written as after `:`: the first of its words, spaces written `_`, or the name of one of the factory's own (`:shipit:`, `ownemoji.ts`); none for one not offered. */
export function shortcodeOf(emoji: string): string | null {
  const own = /^:([a-z0-9_-]{2,32}):$/.exec(emoji);
  if (own) return own[1]!;
  const words = EMOJI.find(([one]) => one === emoji)?.[1];
  return words ? words.split(',')[0]!.trim().replace(/\s+/g, '_') : null;
}

/** The shortcode being typed where the caret is: from its `:`, and what follows it, two letters at least. */
export function colonTyping(text: string, caret: number): { from: number; typed: string } | null {
  const before = text.slice(0, caret);
  const found = /(^|[\s(])(:([a-z0-9_+-]{2,}))$/i.exec(before);
  if (!found) return null;
  return { from: caret - found[2]!.length, typed: found[3]!.toLowerCase() };
}

/** The emoji a shortcode being typed finds: the factory's own whose name holds it first, then those whose words begin with it. */
export function shortcodeFound(typed: string, most = 8): string[] {
  return [...ownFound(typed).map(ownWritten), ...emojiFound(typed.replace(/_/g, ' '))].slice(0, most);
}

/** The emoji a finished shortcode (`:tada:`, its two colons typed) is, where one is called exactly that. */
export function shortcodeWhole(text: string, caret: number): { from: number; emoji: string } | null {
  const found = /(^|[\s(]):([a-z0-9_+-]{2,}):$/i.exec(text.slice(0, caret));
  if (!found) return null;
  const code = found[2]!.toLowerCase();
  // One of the factory's own is written as its name, as it was typed: no built-in that is also found by that word takes its place.
  if (ownNamed(code)) return null;
  const one = EMOJI.find(([, words]) => words.split(',').some((word) => word.trim().replace(/\s+/g, '_') === code));
  return one ? { from: caret - code.length - 2, emoji: one[0] } : null;
}

/** `text` with what runs from `from` to the caret made `emoji`, and where the caret is then. */
export function putEmoji(text: string, caret: number, from: number, emoji: string): { text: string; caret: number } {
  const after = text.slice(caret);
  const spaced = after.startsWith(' ') || after === '' ? '' : ' ';
  const put = `${emoji}${spaced || (after === '' ? ' ' : '')}`;
  return { text: text.slice(0, from) + put + after, caret: from + put.length };
}

/** `reactions` with `actor`'s `emoji` put on (`on`) or taken off, as the daemon keeps them: each emoji in the order it was first put. */
export function reacted(reactions: readonly Reaction[], emoji: string, who: { actor: string; name: string }, on: boolean): Reaction[] {
  const at = reactions.findIndex((one) => one.emoji === emoji);
  if (on) {
    if (at < 0) return [...reactions, { emoji, by: [who] }];
    if (reactions[at]!.by.some((one) => one.actor === who.actor)) return [...reactions];
    return reactions.map((one, nth) => (nth === at ? { ...one, by: [...one.by, who] } : one));
  }
  if (at < 0) return [...reactions];
  const by = reactions[at]!.by.filter((one) => one.actor !== who.actor);
  return by.length ? reactions.map((one, nth) => (nth === at ? { ...one, by } : one)) : reactions.filter((_, nth) => nth !== at);
}

/** The reactions a comment's line keeps (`topics::reacted`), as the daemon wrote them: none where it keeps none. */
export function reactionsOf(data: Record<string, unknown> | null | undefined): Reaction[] {
  const kept = data?.reactions;
  return Array.isArray(kept) ? (kept as Reaction[]).filter((one) => one && typeof one.emoji === 'string' && Array.isArray(one.by) && one.by.length > 0) : [];
}

/** Whether `actor` put `emoji` on what holds `reactions`. */
export const mine = (reaction: Reaction, actor: string | null | undefined) => !!actor && reaction.by.some((one) => one.actor === actor);

/** What a reaction says of itself where it is pointed at: who put it there, the reader first. */
export function whoReacted(reaction: Reaction, actor?: string | null): string {
  // The reader first, as You, then the rest in the order they reacted.
  const yours = reaction.by.some((one) => one.actor === actor);
  const names = [...(yours ? ['You'] : []), ...reaction.by.filter((one) => one.actor !== actor).map((one) => one.name)];
  const said = names.length <= 1 ? names.join('') : `${names.slice(0, -1).join(', ')} and ${names.at(-1)}`;
  return `${said} reacted ${reaction.emoji}`;
}

/** Where the emoji chosen last are kept in this browser, and how many. */
const RECENT = 'client.emoji.recent';
const RECENT_MOST = 16;

function keptRecent(): string[] {
  try {
    const kept = JSON.parse(localStorage.getItem(RECENT) ?? '[]');
    return Array.isArray(kept) ? kept.filter((one) => typeof one === 'string').slice(0, RECENT_MOST) : [];
  } catch {
    return [];
  }
}

/** The emoji chosen last, the latest first. */
export const recentEmoji = signal<string[]>(typeof localStorage === 'undefined' ? [] : keptRecent());

/** That `emoji` was chosen: first among the recent from now. */
export function chosenEmoji(emoji: string): void {
  recentEmoji.value = [emoji, ...recentEmoji.value.filter((one) => one !== emoji)].slice(0, RECENT_MOST);
  try {
    localStorage.setItem(RECENT, JSON.stringify(recentEmoji.value));
  } catch {
    // A browser that keeps nothing offers them in their usual order.
  }
}

/** The emoji offered for what was typed: with nothing typed, the recent first and then the rest, once each. */
export function offeredEmoji(typed: string, recent: readonly string[]): string[] {
  const found = emojiFound(typed);
  if (typed.trim()) return found;
  return [...recent, ...found.filter((one) => !recent.includes(one))];
}

/** Puts `emoji` on the message (`on`) or takes the reader's back: its reactions now. */
export const reactToMessage = (message: string, emoji: string, on: boolean) =>
  call<{ changed: boolean; reactions: Reaction[] }>(on ? 'PUT' : 'DELETE', `/messages/${encodeURIComponent(message)}/reactions/${encodeURIComponent(emoji)}`);

/** Puts `emoji` on what was said on `record` at `seq` (`on`) or takes the reader's back: its reactions now. */
export const reactToComment = (record: string, seq: number, emoji: string, on: boolean) =>
  call<{ changed: boolean; reactions: Reaction[] }>(on ? 'PUT' : 'DELETE', `/records/${encodeURIComponent(record)}/comments/${seq}/reactions/${encodeURIComponent(emoji)}`);

/** Changes the message `id` wherever it is held (a channel's, a thread's). */
export function changeMessage(channel: string | undefined, id: string, change: (said: Message) => Message): void {
  const all = (said: Message[]) => (said.some((one) => one.id === id) ? said.map((one) => (one.id === id ? change(one) : one)) : said);
  if (channel && messages.value[channel]) messages.value = { ...messages.value, [channel]: all(messages.value[channel]!) };
  threads.value = Object.fromEntries(Object.entries(threads.value).map(([root, said]) => [root, all(said)]));
}

type Said = { id?: string; channel?: string; emoji?: string; did?: string; by?: string; by_name?: string };

stream.on('channel.reaction', (event) => {
  const { id, channel, emoji, did, by, by_name } = event.data as Said;
  if (!id || !emoji || !by) return;
  changeMessage(channel, id, (said) => ({ ...said, reactions: reacted(said.reactions ?? [], emoji, { actor: by, name: by_name ?? by }, did === 'added') }));
});
