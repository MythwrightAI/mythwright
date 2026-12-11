// The factory's topics as the page has them: read once the
// Topics panel is first shown (or something asks for one by its title),
// and followed. What a topic is, and what the panel works out from them, is
// `topicpage.ts`.
//
// What is read is every topic's line (its title, status, the first line of
// its summary, where it is and how many replies it has) and never a body:
// a topic's page reads its own whole. It is read again, once for several
// things said together, whenever the daemon says something of the topics'
// table at the factory's place (`record.*` of `@`) or of a topic
// (`topic.*`), and when the stream comes back; of two readings on their
// way, only the one asked for last is kept, so that a reading the daemon
// took before something was said is never kept over one it took after.

import { signal } from '@preact/signals';
import { call } from './api.ts';
import { coalesce, stream } from './events.ts';
import { isPartRow } from './projectparts.ts';
import type { Reply } from './replies.ts';
import { lineOf, named, topicOfEvent } from './topicpage.ts';
import type { Handed, TopicLine } from './topicpage.ts';

const at = (id: string) => encodeURIComponent(id);

/** What a topic's page sends as it saves itself; `live`, the room of the document written with others it saves from, and its version there. */
export interface Saving {
  fields: Record<string, string>;
  base: Record<string, string>;
  sitting: string;
  live?: Version;
}

/**
 * A version of a document written with others: the room's, and how far it came; and, where the text saved holds steps of
 * the page's own the room had not yet taken, what the document says at that version (`text`), which the room goes from
 * (card 1063).
 */
export interface Version {
  room: string;
  version: number;
  text?: string;
  /** The document itself at `version`, where the text it is saved as is read as another (card 1209): what a page that joins goes from. */
  doc?: Record<string, unknown>;
}

/** A document of a topic written by several at once, as the daemon holds it: the text its steps go from (at version `based`), the steps since, and the version they come to. */
export interface Joined {
  /** The room's name: a page with another's versions (the daemon was started again since) joins afresh. */
  room: string;
  base: string;
  based: number;
  /** The document `base` is, where the page that saved it said its text is read as another: what the page goes from (card 1209). */
  doc?: Record<string, unknown> | null;
  version: number;
  steps: { version: number; step: unknown; client: string }[];
}

/** What steps sent came to: taken, at the version they come to; or the steps the page has not seen; or that it is to join afresh, or save first. */
export interface Sent {
  taken: boolean;
  version?: number;
  steps?: Joined['steps'];
  rejoin?: boolean;
  save?: boolean;
}

/** A place of a document saved while it was changed elsewhere: what both agree it says, or, where both changed it differently, each side and what it said before. */
export type Place = { agreed: string } | { mine: string; was: string; theirs: string };

/** A document both a save and somebody else changed in the same lines differently: what it says now, and its places, to choose between. */
export interface Choosing {
  there: string;
  places: Place[];
}

/** What a save came to: the topic as it is now, and each document both it and somebody else changed in the same lines differently, which is not written. */
export interface Saved {
  page: Handed;
  conflicts?: Record<string, Choosing>;
}

/** A branch of a page as its page lists it (card 1221, P7). */
export interface BranchLine {
  id: string;
  name: string;
  title: string;
}

/** What the daemon does with pages (the code's topics), as whoever is signed in (`/api/pages`). */
export const topicsApi = {
  // A part's row is drawn nowhere until its project's tree is (card 905, B3): the daemon lists none, and none is kept here.
  list: () => call<{ pages: Handed[] }>('GET', '/pages').then((read) => read.pages.filter((one) => !isPartRow(one as { home?: unknown }))),
  /** A topic whole, by its id or its title, with its replies, oldest first. */
  read: (named: string) => call<{ page: Handed; replies: Record<string, unknown>[]; path?: unknown[]; pages?: unknown[]; branches?: unknown[] }>('GET', `/pages/${at(named)}`),
  /** Each revision of what it says, oldest first: its title, post and summary whole each time, who and when. */
  revisions: (named: string) => call<{ revisions: Record<string, unknown>[] }>('GET', `/pages/${at(named)}/revisions`).then((read) => read.revisions),
  /** Makes one, where it is said to be or in the usual workspace; whoever manages the factory makes the first, which sets topics up. */
  make: (title: string, place: { workspace?: string; project?: string }, body = '', discussion = false) =>
    call<Handed>('POST', '/pages', { title, body, discussion, ...place }),
  /** Makes a page under a page, of its wiki's place and after every page there is; with its discussion on where `discussion` says so. */
  makeUnder: (title: string, under: string, discussion = false) => call<Handed>('POST', '/pages', { title, body: '', under, discussion }),
  /** Moves a page under another (or to the top, where it is a wiki of its own: `under` nothing), before a page beside it there or at the end. */
  move: (page: string, under: string | null, before: string | null) => call<Handed>('POST', `/pages/${at(page)}/move`, { under, before }),
  /** Gives a page, with every page under it, to another project or workspace; one under another comes out from under it. */
  place: (page: string, to: { workspace: string } | { project: string }) => call<Handed>('POST', `/pages/${at(page)}/place`, to),
  /** Says something in it, under the reply it answers (`parent`, the number that one was said at) or the topic itself. */
  reply: (topic: string, body: string, parent: number | null) => call<{ seq: number }>('POST', `/pages/${at(topic)}/replies`, { body, parent }),
  /**
   * Saves what its page says as the page saves itself while it is written: `fields` (its body, summary, title), `base`
   * what the page began from of each document it saves, and the page's `sitting` (`topicsaving.ts`). Where a document
   * was changed elsewhere meanwhile, what it was put together as is the topic handed back; where both changed the same
   * lines differently nothing is written, and `conflicts` hands back each such document to choose between.
   */
  save: (topic: string, body: Saving) => call<Saved>('PATCH', `/pages/${at(topic)}`, body),
  /** The same as the page goes (the window closed, the tab hidden): sent so that it is not dropped with the page. */
  saveLeaving: (topic: string, body: Saving) => call<Saved>('PATCH', `/pages/${at(topic)}`, body, { keepalive: true }),
  /** Joins a document of it written by several at once, as the page `client`: the room's text, version and steps since, and who is here (`topiclive.tsx`). */
  join: (topic: string, field: string, client: string) => call<Joined & { here: unknown[] }>('POST', `/pages/${at(topic)}/live`, { field, client }),
  /** Steps of a document of it, at the version the page has. */
  steps: (topic: string, body: { field: string; room: string; client: string; version: number; steps: unknown[]; took_out?: string[] }) => call<Sent>('POST', `/pages/${at(topic)}/live/steps`, body),
  /** Where the page is in it, or that it went (`keepalive`, as it goes): who is here. */
  here: (topic: string, body: Record<string, unknown>, keepalive = false) => call<{ here: unknown[] }>('POST', `/pages/${at(topic)}/live/here`, body, { keepalive }),
  /** Marks the reply said at `reply` as what answered it, or, with nothing, opens it again. */
  answer: (topic: string, reply: number | null) => call<Handed>('POST', `/pages/${at(topic)}/answer`, { reply }),
  /** Asks one of the page's project's agents for a visual of it, or for one of its visuals again (`again`, with the changes `asked`): the visual, being made. */
  visualise: (topic: string, body: Record<string, unknown>) => call<{ visual: Record<string, unknown>; project: string }>('POST', `/pages/${at(topic)}/visuals`, body),
  /** Takes one of a page's visuals away, its file into the Trash. */
  /** Visuals picked as a page of a project is written: whether, and how many at most a page (the row of its `page-visuals`); and that set. */
  written: (project: string) => call<{ on: boolean; most: number }>('GET', `/projects/${encodeURIComponent(project)}/visuals`),
  setWritten: (project: string, body: { on?: boolean; most?: number }) => call<{ on: boolean; most: number }>('PUT', `/projects/${encodeURIComponent(project)}/visuals`, body),
  /** Stops a visual being made, and its agent's turn with it. */
  stopVisual: (topic: string, visual: string) => call<Handed>('POST', `/pages/${at(topic)}/visuals/${encodeURIComponent(visual)}/stop`, {}),
  unvisualise: (topic: string, visual: string) => call<Handed>('DELETE', `/pages/${at(topic)}/visuals/${encodeURIComponent(visual)}`),
  /** A page's branches (card 1221, P7): the page (or a branch's page), and each branch by its id, name and title. */
  branches: (page: string) => call<{ page: Handed; branches: BranchLine[] }>('GET', `/pages/${at(page)}/branches`),
  /** Makes a branch of a page called `name`: a copy of the page, or of its branch `from` names. */
  branch: (page: string, name: string, from: string | null) => call<{ page: Handed; branch: Handed }>('POST', `/pages/${at(page)}/branches`, { name, from }),
  /** Makes a branch's text and settings the page's, as one revision naming it; the others sent to the Trash where asked. */
  choose: (page: string, branch: string, trashOthers: boolean) => call<{ page: Handed; changed: boolean; trashed: BranchLine[] }>('POST', `/pages/${at(page)}/choose`, { branch, trash_others: trashOthers }),
  /** Whoever asks follows it, or follows it no longer. */
  follow: (topic: string, follows: boolean) => call<Handed>('POST', `/pages/${at(topic)}/follow`, { follows }),
};

/** Every topic whoever is signed in may read, as the panel lists them. Empty until they are read. */
export const topics = signal<TopicLine[]>([]);

/** Whether they were read: until they are, an empty list says nothing of what there is. */
export const topicsRead = signal(false);

let asked = 0;
let reading: Promise<void> | null = null;

/**
 * Reads them, keeping only the reading asked for last; done once that one is
 * kept, so that whoever waits for a reading (a page moved, then its line
 * given the keyboard) finds what it read drawn, and not one asked for
 * meanwhile (by what the daemon said of the move) still on its way.
 */
export function readTopics(): Promise<void> {
  const mine = ++asked;
  reading = topicsApi.list().then(
    (read) => {
      if (mine !== asked) return reading ?? undefined;
      topics.value = read.map(lineOf);
      topicsRead.value = true;
    },
    () => {
      if (mine !== asked) return reading ?? undefined;
      // Said to be unread before it is emptied: an empty list that was read says every page is gone, and what is kept of
      // pages (the panel's folds, what was lately opened) would be let go of, by a reading the daemon did not answer or
      // one given up as the page was loaded again.
      topicsRead.value = false;
      topics.value = [];
    },
  );
  return reading;
}

/** Reads them where they were not read yet: what shows them asks this as it is first drawn, and asks nothing again for being drawn again. */
export function wantTopics(): void {
  if (!topicsRead.peek() && reading === null) void readTopics();
}

/** The topic a name means, among those read, reading them first where they were not: by its id, or its title whatever its capitals. */
export async function topicNamed(name: string): Promise<TopicLine | null> {
  if (!topicsRead.peek()) await readTopics();
  return named(topics.peek(), name);
}

/** Every topic, reading them first where they were not: what finds which page an address names. */
export async function topicsKnown(): Promise<TopicLine[]> {
  if (!topicsRead.peek()) await readTopics();
  return topics.peek();
}

/** What a topic is called, as the page read it last; nothing where it was not read. */
export function titleOf(id: string): string | null {
  return topics.value.find((topic) => topic.id === id)?.title ?? null;
}

/** Lets go of them, when nobody is signed in. */
export function forgetTopics(): void {
  asked++;
  reading = null;
  topicsRead.value = false;
  topics.value = [];
}

/** A reply, as its page's reading hands it. */
export type { Reply };

// Several are said at once (a topic made says it was created and revised): read once for them.
const changed = coalesce(() => void readTopics());
stream.on(['record.*', 'topic.*'], (event) => {
  if (reading === null) return;
  if (topicOfEvent(event)) changed();
});
// A library's pages are its files as they are (`shelf.ts`): read again as a file of a project changes, as the project's
// files are looked over, and as a library is declared. It is called by its project too, and is there as the project is:
// read again as one is renamed, taken away or given back; and as a library is removed into the Trash or given back.
stream.on(['project.file.changed', 'project.rescanned', 'project.renamed', 'project.removed', 'project.created', 'collection.ensured', 'collection.removed', 'collection.restored'], (event) => {
  if (reading === null) return;
  const data = (event.data ?? {}) as Record<string, unknown>;
  if (event.topic !== 'project.file.changed' || typeof data.path !== 'string' || data.path.endsWith('.md')) changed();
});
// What was said while the page could not hear was not heard.
stream.onStatus((up) => {
  if (up && reading !== null) changed();
});
