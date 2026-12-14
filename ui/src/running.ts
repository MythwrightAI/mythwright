// The id of something running, wherever one is written.
//
// An instance is known to the factory by an id (`in_…`), and a step that
// starts one gives the id out: `instance: in_1m7qfzbgtp98vz92`. Written
// bare it says nothing: not what runs, and not that it can be opened. So
// wherever the client writes one it says beside it what it is (the
// blueprint it runs and its key, as the list of what is running does)
// and opens it on a press; and one that names nothing any more is said
// to be gone, and is not a way to nowhere.
//
// This is what of that has no page in it: what is known of each id, and
// where the ids are in a text. What an instance's blueprint and key are never
// changes for an instance, so each is read once (`views/running.tsx`) and
// kept here.

import { signal } from '@preact/signals';

/** What an id is of. */
export interface Known {
  blueprint: string;
  key: string;
  /** What it is called for what it does (Build times), where it was read with it (card 901). */
  name?: string;
  /** The project it was applied for, or none; not said by what told of it before that was asked. */
  project?: string | null;
}

/** What has been read of each id: what it is, or that it names nothing any more. One not read yet is not here. */
export const known = signal<Record<string, Known | 'gone'>>({});

/** Something read says what an id is. */
export function tell(id: string, what: Known | 'gone'): void {
  const now = known.value[id];
  if (now === what || (now && now !== 'gone' && what !== 'gone' && now.blueprint === what.blueprint && now.key === what.key && now.project === what.project && now.name === what.name)) return;
  known.value = { ...known.value, [id]: what };
}

/** The ids that have been asked about, so that each is asked about once however often it is drawn. */
export const asked = new Set<string>();

/** Lets go of everything read: whoever was signed in is no longer. */
export function forgetRunning(): void {
  known.value = {};
  asked.clear();
}

/** What an id is of, in words: the blueprint and the key, as the list of what is running says them. */
export function named(what: Known): string {
  return `${what.blueprint} · ${what.key}`;
}

/**
 * What stands for an id where there is room for one line of words and nothing to press: a tab's name. A process called
 * for what it does (card 901) is that, as its page's title is (Build times, never `std/fill@2 · fill-shop-fills-1`);
 * one called nothing is its blueprint and key, as its page's title is its blueprint.
 */
export function titled(id: string, what: Known | 'gone' | undefined): string {
  if (what === undefined) return lastNamed(id) ?? id;
  if (what === 'gone') return `${id} (gone)`;
  const title = what.name || named(what);
  keepNamed(id, title);
  return title;
}

// What each process was last called, kept in the browser: a tab of one opened again is drawn before the processes are
// read (the first load waits for no long list, card 1296), and showed its bare id until they were (train 180's head
// check). The newest few hundred are kept; a name is only what was shown, nothing more of the process.
const SAVED_NAMES = 'client.process.names';
const KEPT_NAMES = 300;
let names: Record<string, string> | null = null;
function namesKept(): Record<string, string> {
  if (names) return names;
  try {
    const read = JSON.parse(localStorage.getItem(SAVED_NAMES) ?? '{}');
    names = read && typeof read === 'object' && !Array.isArray(read) ? (read as Record<string, string>) : {};
  } catch {
    names = {};
  }
  return names;
}
function lastNamed(id: string): string | undefined {
  const name = namesKept()[id];
  return typeof name === 'string' && name ? name : undefined;
}
function keepNamed(id: string, title: string): void {
  const kept = namesKept();
  if (!title || title === id || kept[id] === title) return;
  delete kept[id];
  kept[id] = title;
  const ids = Object.keys(kept);
  for (const old of ids.slice(0, Math.max(0, ids.length - KEPT_NAMES))) delete kept[old];
  try {
    localStorage.setItem(SAVED_NAMES, JSON.stringify(kept));
  } catch {
    // A browser that keeps nothing shows the id until the processes are read, as before.
  }
}

// An id is `in_` and then letters and figures the journal gave it. A word
// such as `in_place` is not one: an id is long, and has a figure in it.
const ID = /(?<![A-Za-z0-9_])in_(?=[a-z]*\d)[0-9a-z]{10,}(?![A-Za-z0-9_])/g;

/** A text as what is around the ids in it and the ids, in order. A text with none is itself. */
export function parts(text: string): (string | { id: string })[] {
  const out: (string | { id: string })[] = [];
  let from = 0;
  for (const found of text.matchAll(ID)) {
    if (found.index > from) out.push(text.slice(from, found.index));
    out.push({ id: found[0] });
    from = found.index + found[0].length;
  }
  if (from < text.length) out.push(text.slice(from));
  return out;
}

/** The ids written in a text, each once. */
export function idsIn(text: string): string[] {
  return [...new Set(parts(text).flatMap((part) => (typeof part === 'string' ? [] : [part.id])))];
}
