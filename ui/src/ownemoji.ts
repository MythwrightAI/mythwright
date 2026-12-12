// The factory's own emoji (card 1253): those people add beside the built-in
// ones (`emoji.ts`), each a name and a small picture, kept for everybody by
// the daemon (`emojis`). Written where people write as `:name:` and reacted
// with by that name; drawn as its picture wherever words are drawn
// (`Prose`, a reaction, the picker), and read as the name as it was written
// by whoever may not see them, or after one was removed.
//
// Read once the stream of events is there, and again whenever one is added,
// removed or given back, as the start screen is (`startscreenkept.ts`):
// never on a timer. Nobody's once nobody is signed in, and nobody's who
// does not hold `emoji:read`. The plain values have their cases in
// `ownemoji.test.ts`.

import { effect, signal } from '@preact/signals';
import { call, shown, upload } from './api.ts';
import { gathered, OWN } from './gathered.ts';
import { EMOJI } from './emoji.ts';
import { stream } from './events.ts';
import { covers } from './holds.ts';
import { me } from './store.ts';

/** One of the factory's own, as the daemon lists it to whoever asks. */
export interface Own {
  name: string;
  kind: string;
  bytes: number;
  by: string;
  by_name: string;
  at: number;
  may_remove?: boolean;
}

/** The factory's own emoji, by name, as they were last read: none until they are, or where they cannot be. */
export const ownEmoji = signal<Own[]>([]);
/** Whether the reader may add one, and the largest picture one is. */
export const ownMay = signal<{ add: boolean; most: number }>({ add: false, most: 256 * 1024 });

/** The fewest and the most characters a name is, as the daemon holds it (`kernel::emoji::NAMED`). */
export const NAMED = [2, 32] as const;
const NAME = /^[a-z0-9_-]+$/;

let asked = 0;
/** Reads them; of two reads at once, the later is kept. */
export async function readOwnEmoji(): Promise<void> {
  const who = me.value?.actor;
  if (!who || !covers(me.value?.principal.scopes ?? [], 'emoji:read')) {
    ownEmoji.value = [];
    return;
  }
  const nth = ++asked;
  const read = await gathered<{ emoji: Own[]; may_add: boolean; most_bytes: number }>('/emoji', OWN).catch(() => null);
  if (nth !== asked || me.value?.actor !== who || !read) return;
  ownEmoji.value = read.emoji;
  ownMay.value = { add: read.may_add, most: read.most_bytes };
}

stream.on(['emoji.added', 'emoji.removed', 'emoji.restored'], () => void readOwnEmoji(), () => void readOwnEmoji());
stream.onStatus((up) => {
  if (up && me.value) void readOwnEmoji();
});
effect(() => {
  if (!me.value) ownEmoji.value = [];
});

/** The one called `name` (with its colons or without), where the factory has it and the reader sees it. */
export function ownNamed(name: string, all: readonly Own[] = ownEmoji.value): Own | null {
  const bare = name.replace(/^:|:$/g, '');
  return all.find((one) => one.name === bare) ?? null;
}

/** Where its picture is fetched: by its name, and when it was added, so that a name added again is fetched again. */
export const ownPicture = (one: Pick<Own, 'name' | 'at'>) => shown(`/api/emoji/${encodeURIComponent(one.name)}?at=${one.at}`);

/** A part of words as they are drawn: words as they are, or one of the factory's own. */
export type OwnPart = string | { own: Own; written: string };

/** `text` with each `:name:` of the factory's own made that emoji, the rest left as it was written. */
export function ownParts(text: string, all: readonly Own[] = ownEmoji.value): OwnPart[] {
  if (all.length === 0 || !text.includes(':')) return [text];
  const parts: OwnPart[] = [];
  let from = 0;
  for (const found of text.matchAll(/:([a-z0-9_-]{2,32}):/g)) {
    const own = ownNamed(found[1]!, all);
    if (!own) continue;
    if (found.index > from) parts.push(text.slice(from, found.index));
    parts.push({ own, written: found[0] });
    from = found.index + found[0].length;
  }
  if (from < text.length) parts.push(text.slice(from));
  return parts.length ? parts : [text];
}

/** Those found by what was typed: whose name holds each word typed, those it begins with first; with nothing typed, all. */
export function ownFound(typed: string, all: readonly Own[] = ownEmoji.value): Own[] {
  const words = typed.toLowerCase().replace(/:/g, '').split(/[\s,_-]+/).filter(Boolean);
  if (words.length === 0) return [...all];
  const named = all.filter((one) => words.every((word) => one.name.includes(word)));
  return [...named.filter((one) => one.name.startsWith(words[0]!)), ...named.filter((one) => !one.name.startsWith(words[0]!))];
}

/** What a reaction or a chosen emoji is written as, for one of the factory's own: `:name:`. */
export const ownWritten = (one: Pick<Own, 'name'>) => `:${one.name}:`;

/** Whether `name` is a built-in emoji's: its shortcode, the first of its words with spaces written `_` (`emojis::shipped`). */
export const builtIn = (name: string): boolean => EMOJI.some(([, words]) => words.split(',')[0]!.trim().replace(/\s+/g, '_') === name);

/** What is wrong with `name` as a new one's name, as the daemon would say it, or nothing: the daemon has the last word. */
export function nameWrong(name: string, taken: readonly Own[] = ownEmoji.value, shipped: (name: string) => boolean = builtIn): string | null {
  const [fewest, most] = NAMED;
  if (!name) return 'Give it a name.';
  if (name.length < fewest || name.length > most) return `A name is ${fewest} to ${most} characters long.`;
  if (!NAME.test(name)) return 'A name is lower-case letters, digits, - and _.';
  if (shipped(name)) return `:${name}: is a built-in emoji's name.`;
  if (taken.some((one) => one.name === name)) return `The factory has :${name}: already.`;
  return null;
}

/** A name made of a file's: lower case, what is not a letter or a digit a `-`, as long as a name may be. */
export function nameOfFile(file: string): string {
  const bare = file.replace(/\.[a-z0-9]+$/i, '').toLowerCase();
  return bare
    .replace(/[^a-z0-9_-]+/g, '-')
    .replace(/^-+|-+$/g, '')
    .slice(0, NAMED[1]);
}

/** The kinds of picture one may be, as a file chooser asks for them. */
export const PICTURES = 'image/png,image/gif,image/webp,image/svg+xml';

/** Adds `name` with the picture in `file`: the one added. */
export async function addOwnEmoji(name: string, file: Blob): Promise<Own> {
  const named = new File([file], name, { type: file.type });
  const added = await upload<{ emoji: Own }>('/emoji', named);
  await readOwnEmoji();
  return added.emoji;
}

/** Removes `name` into the Trash: what it is there, where it went there. */
export async function removeOwnEmoji(name: string): Promise<{ trash: string | null; kept?: number | null }> {
  const done = await call<{ trash: string | null; kept?: number | null }>('DELETE', `/emoji/${encodeURIComponent(name)}`);
  await readOwnEmoji();
  return done;
}
