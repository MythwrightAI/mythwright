// A forum's topic, as the page has it: what the daemon hands of
// one (`GET /api/pages`, `GET /api/pages/<id>`) read into plain values,
// and what the Topics panel and a topic's page work out from them. It
// holds nothing of the page, so that its cases can read it.
//
// A topic is a row of the factory's own table of topics (`@-topics-3`),
// known to people by its title, which is unique whatever its capitals
// (`titleKey`, the daemon's `kernel::topics::title_key`). It is a
// workspace's or a project's, as a channel is (`spaceOfTopic` in
// `workspaces.ts`), and, where it is tracked as a question, stands where
// its status says: open until it is answered or closed, or standing (kept
// up to date, never answered). A wiki's page or a thread that gathers what
// is known has no status at all.

import { settingsOf } from './pagesettings.ts';
import type { PageSettings } from './pagesettings.ts';
import { visualsOf } from './visuals.ts';
import type { Visual } from './visuals.ts';

/** Where a topic stands, in the order the daemon offers them. */
export const STATUSES = ['open', 'answered', 'closed', 'standing'] as const;
export type Status = (typeof STATUSES)[number];

/** A topic as the panel lists it: never its body, which only its page reads. */
export interface TopicLine {
  id: string;
  number: number;
  title: string;
  /** Where it stands: nothing for a page that is not tracked as a question, or whose discussion is off. */
  status: Status | null;
  /**
   * Whether it has a discussion (replies, an answer, a status, followers): `false` where it is switched off, and on
   * otherwise, as the daemon reads a page of a program from before (`kernel::topics::discussion_of`).
   */
  discussion?: boolean;
  /** The first line of its summary, which the panel's box finds it by; nothing where it has none. */
  summary: string | null;
  workspace: string | null;
  project: string | null;
  /** The page it is under, by its id; nothing for a wiki. */
  parent: string | null;
  /** What stands before its title: an emoji or an icon's name, as its `icon` field holds it (`pageicon.ts`); nothing for the plain page's. */
  icon: string | null;
  /** Where it stands among the pages beside it. */
  position: number;
  replies: number;
  /** When it was made, and when its row was last written. */
  created: number;
  updated: number;
  /**
   * What it is where it is a project library's page (`shelf.ts`): the library itself, a folder of it or one of its
   * documents; nothing for a page of a wiki of pages.
   */
  kind?: ShelfKind;
  /** The library it is of, by its name, and its file (or folder) from the top of its project, for a library's page. */
  library?: string;
  file?: string;
}

/** What a project library's page is: the library, a folder of it, or a document. */
export type ShelfKind = 'library' | 'folder' | 'document';

/** A topic whole, as its page reads it. */
export interface TopicWhole extends TopicLine {
  body: string;
  summaryWhole: string;
  /** The reply that answered it, by the number it was said at. */
  answer: number | null;
  followers: string[];
  createdBy: string | null;
  /** The wide picture across the top of its page, as its `cover` field holds it (`pagecover.ts`); nothing for none. */
  cover: string | null;
  /** How far down its cover's picture the band shows, 0 to 100; nothing for the middle. */
  coverPosition: number | null;
  /** The moving pictures agents made of it, in the order they were asked for (`visuals.ts`). */
  visuals: Visual[];
  /** How its page is drawn where a project's site shows it (`pagesettings.ts`). */
  page: PageSettings;
  /** Where it is a branch of a page (card 1221, P7): the page it is a concept of, by its id, and its name; nothing otherwise. */
  branch: { of: string; name: string } | null;
}

/** What the daemon hands of a topic, as it is handed (`topics::shown`). */
export interface Handed {
  id: string;
  number?: number;
  position?: number;
  data?: Record<string, unknown>;
  created?: number;
  created_by?: string | null;
  updated?: number;
  replies?: number;
}


const text = (value: unknown): string => (typeof value === 'string' ? value : '');
const placeOf = (value: unknown): string | null => (typeof value === 'string' && value !== '' ? value : null);

/** A status as the daemon says it, or none where it says nothing the page knows. */
export function statusOf(value: unknown): Status | null {
  return (STATUSES as readonly unknown[]).includes(value) ? (value as Status) : null;
}

/** Whether a reply may be marked as what answered a topic standing so: only one tracked as a question, as the daemon holds it. */
export function mayAnswer(status: Status | null): boolean {
  return status !== null;
}

/** A status offered at a topic's head: what it is called, what is written, whether it is the one it has, and why it cannot be chosen where it cannot. */
export interface StatusChoice {
  label: string;
  value: Status | null;
  chosen: boolean;
  closed?: string;
}

/** The statuses a topic's head offers, in the order the daemon offers them, then none (Not tracked). Answered is come to by marking a reply, unless it is so already. */
export function statusChoices(status: Status | null): StatusChoice[] {
  const named: Record<Status, string> = { open: 'Open', answered: 'Answered', closed: 'Closed', standing: 'Standing' };
  const choices: StatusChoice[] = STATUSES.map((value) => ({
    label: named[value],
    value,
    chosen: status === value,
    ...(value === 'answered' && status !== 'answered' ? { closed: 'A page is answered by Mark as the answer under one of its replies' } : {}),
  }));
  return [...choices, { label: 'Not tracked', value: null, chosen: status === null }];
}

/** The first line of a document that says anything, without the marks that make it a heading or an item. */
export function firstLine(markdown: string): string | null {
  for (const line of markdown.split('\n')) {
    const said = line.replace(/^\s*(#{1,6}\s+|[-*+]\s+|>\s*|\d+[.)]\s+)/, '').trim();
    if (said !== '') return said;
  }
  return null;
}

/** A topic as the panel lists it, from what the daemon handed. */
export function lineOf(handed: Handed): TopicLine {
  const data = handed.data ?? {};
  return {
    id: handed.id,
    number: handed.number ?? 0,
    title: text(data.title) || handed.id,
    status: statusOf(data.status),
    discussion: data.discussion !== false,
    summary: firstLine(text(data.summary)),
    workspace: placeOf(data.workspace),
    project: placeOf(data.project),
    replies: handed.replies ?? 0,
    created: handed.created ?? 0,
    updated: handed.updated ?? handed.created ?? 0,
    parent: placeOf(data.parent),
    icon: placeOf(data.icon),
    position: typeof handed.position === 'number' && Number.isFinite(handed.position) ? handed.position : (handed.number ?? 0),
    ...shelfOf(data),
  };
}

/** What a library's page says it is and where its file is, as the daemon hands it; nothing for a page of a wiki. */
function shelfOf(data: Record<string, unknown>): Pick<TopicLine, 'kind' | 'library' | 'file'> {
  const kind = data.kind;
  if (kind !== 'library' && kind !== 'folder' && kind !== 'document') return {};
  return { kind, library: text(data.library), file: text(data.file) };
}

/** A topic whole, from what its page read of it. */
export function wholeOf(handed: Handed): TopicWhole {
  const data = handed.data ?? {};
  const answer = Number(data.answer);
  return {
    ...lineOf(handed),
    body: text(data.body),
    summaryWhole: text(data.summary),
    answer: data.answer === null || data.answer === undefined || data.answer === '' || !Number.isFinite(answer) ? null : answer,
    followers: Array.isArray(data.followers) ? data.followers.filter((one): one is string => typeof one === 'string') : [],
    createdBy: handed.created_by ?? null,
    cover: placeOf(data.cover),
    coverPosition: typeof data.cover_position === 'number' && Number.isFinite(data.cover_position) ? data.cover_position : null,
    visuals: visualsOf(data.visuals),
    page: settingsOf(data),
    branch: typeof data.branch_of === 'string' && data.branch_of !== '' ? { of: data.branch_of, name: text(data.branch) } : null,
  };
}

/** A title as it is told from another, as the daemon tells them: its words with the spaces between folded and no capitals. */
export function titleKey(title: string): string {
  return title.split(/\s+/).filter(Boolean).join(' ').toLowerCase();
}

/** Whether what names a topic is its id, and not its title: what the factory's table numbers its rows by. */
export function isTopicId(named: string): boolean {
  return /^@-topics-[0-9]+$/.test(named);
}

/** Whether a record's id is a library's document's, which is a page as a topic is: its library's id, `:`, and where it is (`shop-docs:guides:install`). */
export function isDocumentId(named: string): boolean {
  return /^[^:@\s]+:[^\s]+$/.test(named);
}

/** The topic a name means, of those listed: by its id, or by its title whatever its capitals; nothing where none, or several, are. */
export function named(lines: readonly TopicLine[], name: string): TopicLine | null {
  if (isTopicId(name)) return lines.find((line) => line.id === name) ?? null;
  const key = titleKey(name);
  // A library's page is named by its file's address, never by its title (`shelf.ts`).
  const called = lines.filter((line) => line.kind === undefined && titleKey(line.title) === key);
  return called.length === 1 ? called[0]! : null;
}

/** What a status is said as beside a topic's title in a list, faintly: nothing for one that is open, the usual way a question stands, nor for one with none. */
export function statusSaid(status: Status | null): string | null {
  return status === 'open' ? null : status;
}

/** Where a topic is, said faintly beside it: the project it is of, by its name; nothing for a workspace's own, which is the workspace showing. */
export function whereSaid(line: Pick<TopicLine, 'project'>, projects: readonly { id: string; name: string }[]): string | null {
  if (!line.project) return null;
  return projects.find((project) => project.id === line.project)?.name ?? line.project;
}

/** Whether an event is of the topics' table or of a topic, and of which: so that what follows topics reads them again, and a topic's page itself. */
export function topicOfEvent(event: { topic: string; data?: unknown }): { topic: string | null } | null {
  const data = (event.data ?? {}) as Record<string, unknown>;
  // What pages writing it together say to one another (steps, who is here) changes nothing kept of it.
  if (event.topic.startsWith('topic.live.')) return null;
  if (event.topic.startsWith('topic.') || event.topic.startsWith('comment.')) return { topic: typeof data.record === 'string' ? data.record : null };
  if (!event.topic.startsWith('record.')) return null;
  const id = typeof data.id === 'string' ? data.id : null;
  if (data.collection === 'topics' && data.project === '@') return { topic: id };
  // What is said on a record carries its id alone, which a topic's begins with the place and table it is of; a
  // library's document's says where it is after a `:` (`shop-docs:guides:install`), and is a page too.
  if (id && (isTopicId(id) || id.includes(':'))) return { topic: id };
  return null;
}

/** What a title would come to as a topic is made, and why it would be refused, as the daemon refuses it (`kernel::topics::titled`). */
export function titled(typed: string): { title: string; refused: string | null } {
  const title = typed.split(/\s+/).filter(Boolean).join(' ');
  if (title === '') return { title, refused: 'A page is called something: write its title.' };
  if ([...title].length > 200) return { title, refused: "A page's title is 200 characters at most." };
  return { title, refused: null };
}

/** What a topic's page draws of it, and what its head offers to add. */
export interface PartsShown {
  /**
   * Whether it is an article, its replies in its drawer's Comments beside
   * it; a topic that is not is a thread, its replies drawn on the page.
   */
  article: boolean;
  /** Whether its summary is drawn: where it says something, or is being written. */
  summary: boolean;
  /** Whether a thread draws its post, over its replies: a tracked question's, where it says something or is being written. */
  post: boolean;
  /** What the head offers whoever may change it: a summary where it has none, an article where it is a thread that may be one, a post where it is a question that has none. */
  addSummary: boolean;
  writeArticle: boolean;
  writePost: boolean;
}

/**
 * What a topic's page draws, from the topic alone and what this reader
 * pressed on it, with nothing stored. A page whose discussion is off is an
 * article whatever it says. A question that is tracked (open,
 * answered or closed) is talked out, so it is a thread whatever its post
 * says, its post drawn over its replies where it says something. Any other
 * is an article where its post says something or it is a page under
 * another (a wiki's page is an article, written or not), or where whoever
 * may change it pressed Write an article; else a thread. A summary is drawn
 * where it says something, or where whoever may change it pressed Add
 * summary. Each part not drawn is offered to whoever may change it, and
 * never to anybody else: Write an article on a thread that may be one, Add
 * post on a question.
 */
export function partsOf(
  topic: Pick<TopicWhole, 'body' | 'summaryWhole' | 'parent'> & { status?: Status | null; discussion?: boolean },
  how: { mayChange: boolean; writing: boolean; summing: boolean },
): PartsShown {
  const question = topic.status === 'open' || topic.status === 'answered' || topic.status === 'closed';
  const says = topic.body.trim() !== '';
  const writing = how.mayChange && how.writing;
  // A page whose discussion is off has no thread to be: it is its article alone.
  const quiet = topic.discussion === false;
  const article = quiet || (!question && (says || topic.parent !== null || writing));
  const post = question && (says || writing);
  const summary = topic.summaryWhole.trim() !== '' || (how.mayChange && how.summing);
  return {
    article,
    summary,
    post,
    addSummary: how.mayChange && !summary,
    writeArticle: how.mayChange && !question && !article && !quiet,
    writePost: how.mayChange && question && !post,
  };
}
