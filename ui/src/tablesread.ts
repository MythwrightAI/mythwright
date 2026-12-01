// Reading what blueprints have declared for each project (its tables): what
// the side panel lists under a project and every page that names a table
// reads from here. A reading that fails (dropped on its way, as a browser
// drops what is in flight when the network changes, or the daemon away a
// moment) is asked again a few times, then at the next word the stream
// brings, and the side panel says of the project that its tables could not
// be read until one is in (card 689): before, a page that missed one
// reading lacked that project's tables until it was opened again.

import { signal } from '@preact/signals';
import { api, ApiError } from './api.ts';
import type { Collection } from './api.ts';
import { coalesce, stream } from './events.ts';

/** What blueprints have declared for each project: its board, once one has made it. */
export const collections = signal<Record<string, Collection[]>>({});

/** The projects whose tables this page could not read, with how many readings running failed. */
export const tablesUnread = signal<Record<string, number>>({});

/** How many times running a failed reading of a project's tables is asked again by itself, before the next word of a change asks. */
export const TABLE_TRIES = 3;

/** How long after its `failed`th failure in a row a reading of a project's tables is asked again: none past `TABLE_TRIES`, when the next event asks. */
export function againAfter(failed: number): number | null {
  if (failed < 1 || failed > TABLE_TRIES) return null;
  return 250 * 2 ** (failed - 1);
}

/** The projects unread, as a reading of `project` left them: one more failure where it failed, none where it came in. */
export function unreadAfter(unread: Record<string, number>, project: string, failed: boolean): Record<string, number> {
  if (failed) return { ...unread, [project]: (unread[project] ?? 0) + 1 };
  if (!(project in unread)) return unread;
  const { [project]: _read, ...rest } = unread;
  return rest;
}

// Which reading of each project's tables was last asked for, and which is in.
const tablesAsked: Record<string, number> = {};
const tablesIn: Record<string, number> = {};
// How many changes to each project's tables this page has had answered (a view saved): a reading
// asked for before one and in after it says how the tables were, and is taken again (`inturn.ts`).
const tablesChanged: Record<string, number> = {};
// A reading asked again after a failure, by project, while it waits; and how many readings of each are on their way.
const waiting = new Map<string, ReturnType<typeof setTimeout>>();
const onTheirWay: Record<string, number> = {};

/** A change this page made to one of a project's tables was answered. */
export function tablesChangedHere(project: string): void {
  tablesChanged[project] = (tablesChanged[project] ?? 0) + 1;
}

/** Reads what a project's blueprints have declared for it. */
export async function refreshCollections(project: string): Promise<void> {
  const asked = (tablesAsked[project] = (tablesAsked[project] ?? 0) + 1);
  const changes = tablesChanged[project] ?? 0;
  let declared: Collection[];
  onTheirWay[project] = (onTheirWay[project] ?? 0) + 1;
  try {
    // Read first and put in afterwards: two projects are read at once, and
    // what the others' were is whatever it is when this one's has come.
    declared = await api.collections(project);
  } catch (err) {
    // A project that is gone is taken out by its own event, and is not asked about again.
    if (err instanceof ApiError && err.status === 404) return void (tablesUnread.value = unreadAfter(tablesUnread.value, project, false));
    // One asked for after this one is in, or on its way: it says what this one would have.
    if (asked < (tablesAsked[project] ?? 0) || asked < (tablesIn[project] ?? 0)) return;
    tablesUnread.value = unreadAfter(tablesUnread.value, project, true);
    const wait = againAfter(tablesUnread.value[project] ?? 0);
    if (wait !== null && !waiting.has(project)) {
      waiting.set(
        project,
        setTimeout(() => {
          waiting.delete(project);
          void refreshCollections(project);
        }, wait),
      );
    }
    return;
  } finally {
    onTheirWay[project] -= 1;
  }
  // One asked for before the reading that is in says how the tables were before it.
  if (asked < (tablesIn[project] ?? 0)) return;
  if (changes !== (tablesChanged[project] ?? 0)) return void refreshCollections(project);
  tablesIn[project] = asked;
  collections.value = { ...collections.value, [project]: declared };
  tablesUnread.value = unreadAfter(tablesUnread.value, project, false);
}

/** Every project whose tables could not be read is read again, but those already waiting to be or being read. */
export function readUnreadAgain(): void {
  for (const project of Object.keys(tablesUnread.value)) if (!waiting.has(project) && !onTheirWay[project]) void refreshCollections(project);
}
// Many words come at once: they ask once.
const unreadAsked = coalesce(readUnreadAgain);

/** A project gone: nothing of its tables is kept or asked again. */
export function forgetTablesOf(project: string): void {
  const { [project]: _had, ...others } = collections.value;
  collections.value = others;
  tablesUnread.value = unreadAfter(tablesUnread.value, project, false);
  clearTimeout(waiting.get(project));
  waiting.delete(project);
}

/** Signed out: nothing is known of any project's tables. */
export function forgetTables(): void {
  collections.value = {};
  tablesUnread.value = {};
  for (const timer of waiting.values()) clearTimeout(timer);
  waiting.clear();
}

// The next word the stream brings, of anything, asks again what could not be read; and so does the stream coming back.
const unreadLeft = () => {
  if (Object.keys(tablesUnread.value).length > 0) unreadAsked();
};
stream.on('**', unreadLeft, unreadLeft);
stream.onStatus((up) => {
  if (up) unreadLeft();
});
