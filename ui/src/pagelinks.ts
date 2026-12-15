// Links between topics, as plain values: how a page names another (or one
// of its replies) in what is written, and how one is typed. Nothing of the
// page is in it, so that its cases can read it; `views/pagelink.tsx` draws
// a link, and the daemon reads the same form (`kernel::topics::linked`),
// case for case with `linkcases.json`.
//
// A link is a Markdown link whose address is the page's id:
//
//   [Chytrid fungus](topic:@-topics-49)          the page
//   [what Ada said](topic:@-topics-49#817039)    one of its replies
//   [Installing it](topic:shop-docs:guides:install)   a library's document
//
// An id is written as it is where each of its characters is an ASCII
// letter or digit or one of `@_.:-` (`PLAIN`), which is every id the
// factory makes; any other (a space or a bracket in a file named by hand)
// as its UTF-8 bytes, `%XX` each, so that nothing an id holds ends the link
// early, opens another or is read as its reply.
//
// so that it reads well as text, an agent can write it, it goes through
// the block editor as any link does, and neither a new title nor a move
// changes where it leads. The words are the writer's, as any link's are.
// Typing `[[` offers the pages by title, as `@` offers people, and the
// page chosen is written in this form with its title as the words.

import type { TopicLine } from './topicpage.ts';
import type { Tree } from './wikis.ts';
import { pathOf } from './wikis.ts';

/** How the address of a link to a topic begins. */
export const PAGE_LINK = 'topic:';

/** Where a link to a topic leads: the page by its id, and one of its replies by the number it was said at. */
export interface PageLink {
  topic: string;
  reply: number | null;
}

/** The characters besides ASCII's letters and digits an id is written with as they are in a link (`kernel::topics::PLAIN`). */
export const PLAIN = '@_.:-';

const plain = (c: string): boolean => /^[A-Za-z0-9]$/.test(c) || PLAIN.includes(c);

/** An id as a link writes it, its `%XX` escapes read: null where it holds another character, an escape is not one, or its bytes are not UTF-8. */
function unescaped(written: string): string | null {
  if (!/^(?:[A-Za-z0-9@_.:-]|%[0-9A-Fa-f]{2})+$/.test(written)) return null;
  try {
    return decodeURIComponent(written);
  } catch {
    return null;
  }
}

/** Where an address leads, where it is a link to a topic: `topic:`, an id written in `PLAIN` characters and `%XX` escapes, and `#` and a number for a reply. */
export function pageLinkOf(to: string): PageLink | null {
  if (!to.startsWith(PAGE_LINK)) return null;
  const found = /^([^#]+)(?:#(\d+))?$/.exec(to.slice(PAGE_LINK.length));
  const topic = found ? unescaped(found[1]!) : null;
  if (!found || topic === null) return null;
  return { topic, reply: found[2] === undefined ? null : Number(found[2]) };
}

/** The address of a link to a page, or to one of its replies: its id with each character that is not `PLAIN` written as its `%XX` bytes. */
export function pageAddress(topic: string, reply: number | null = null): string {
  let id = '';
  for (const c of topic) id += plain(c) ? c : [...new TextEncoder().encode(c)].map((byte) => `%${byte.toString(16).toUpperCase().padStart(2, '0')}`).join('');
  return `${PAGE_LINK}${id}${reply === null ? '' : `#${reply}`}`;
}

// ---- Links to a project's library (card 1474) ---------------------------------------------------
//
//   [Knowledge library](library:systems-design)    the project's library, by the project's id
//   [Its guides](library:shop/guides)               one of several, by its name
//
// A project keeps its id as it is renamed or its folder moved, so neither changes where the link leads.
// `library:<project>` is its one library, of several the one called `docs`, else the first by name; the
// daemon reads it the same (`kernel::topics::libraries`), case for case with `librarylinkcases.json`.

/** How the address of a link to a project's library begins. */
export const LIBRARY_LINK = 'library:';

/** Where a link to a library leads: its project, and the library's name where it says one. */
export interface LibraryLink {
  project: string;
  name: string | null;
}

const SLUG = /^[A-Za-z0-9-]+$/;

/** Where an address leads, where it is a link to a library: `library:`, a project's id, and `/` and a name where it says one. */
export function libraryLinkOf(to: string): LibraryLink | null {
  if (!to.startsWith(LIBRARY_LINK)) return null;
  const rest = to.slice(LIBRARY_LINK.length);
  const at = rest.indexOf('/');
  const project = at < 0 ? rest : rest.slice(0, at);
  const name = at < 0 ? null : rest.slice(at + 1);
  if (!SLUG.test(project) || (name !== null && !SLUG.test(name))) return null;
  return { project, name };
}

/** Which of a project's libraries (by name) a link naming the project alone leads to: its one, `docs` of several, or the first by name. */
export function libraryChosen(names: readonly string[]): string | null {
  if (names.length === 0) return null;
  if (names.length === 1) return names[0]!;
  if (names.includes('docs')) return 'docs';
  return [...names].sort((a, b) => (a < b ? -1 : a > b ? 1 : 0))[0]!;
}

/** The address a link to `name` of `project` is written with, `names` its project's libraries: the project alone where that leads to it. */
export function libraryAddress(project: string, name: string, names: readonly string[]): string {
  return libraryChosen(names) === name ? `${LIBRARY_LINK}${project}` : `${LIBRARY_LINK}${project}/${name}`;
}

type Shelved = { id: string; kind?: TopicLine['kind']; project?: string | null; library?: string };

/** The names of a project's libraries among the pages read. */
const librariesOf = (lines: readonly Shelved[], project: string): string[] => lines.flatMap((line) => (line.kind === 'library' && line.project === project && line.library ? [line.library] : []));

/** The library's page a link leads to, among the pages read: nothing where it is none the reader may read. */
export function libraryLineOf<T extends Shelved>(lines: readonly T[], link: LibraryLink): T | null {
  const name = link.name ?? libraryChosen(librariesOf(lines, link.project));
  return lines.find((line) => line.kind === 'library' && line.project === link.project && line.library === name) ?? null;
}

/** The address a link to a page is written with: a library's by its project (`library:shop`), any other page's by its id. */
export function linkAddressOf(page: Shelved, lines: readonly Shelved[]): string {
  if (page.kind === 'library' && page.project && page.library) return libraryAddress(page.project, page.library, librariesOf(lines, page.project));
  return pageAddress(page.id);
}

/** What is drawn in place of a link to a library the reader cannot open: it was removed, or it is not theirs to read. */
export const CANNOT_OPEN_LIBRARY = 'a library you cannot open';
export const CANNOT_OPEN_LIBRARY_WHY = 'A link to a library you cannot open: it was removed, or it is not yours to read.';

/**
 * A title as the words of a link: on one line, and with no brackets, which
 * would end the words early (a `]` written `\]` is kept by the editor, but
 * not read as one by every reader of the text).
 */
export const linkWords = (title: string): string => title.replace(/\[/g, '(').replace(/\]/g, ')').replace(/\s+/g, ' ').trim() || 'a page';

/** A link to a page as it is written, its title the words. */
export const writtenLink = (title: string, topic: string, reply: number | null = null): string => `[${linkWords(title)}](${pageAddress(topic, reply)})`;

/** What is drawn in place of a link to a page the reader cannot open: it was removed, or it is not theirs to read. Never its title. */
export const CANNOT_OPEN = 'a page you cannot open';
export const CANNOT_OPEN_WHY = 'A link to a page you cannot open: it was removed, or it is not yours to read.';

/** The `[[` being typed before the caret, where one is: where its `[[` begins and what was typed after it. */
export function pageTyping(text: string, caret: number): { from: number; typed: string } | null {
  const found = /\[\[([^[\]\n]{0,60})$/.exec(text.slice(0, caret));
  return found ? { from: caret - found[0].length, typed: found[1]! } : null;
}

/** The text with the `[[` being typed made a link to `page`, and where the caret then is: after it. */
export function completePage(text: string, caret: number, from: number, page: { id: string; title: string; kind?: TopicLine['kind']; project?: string | null; library?: string }, lines: readonly Shelved[] = []): { text: string; caret: number } {
  // What closed it, typed before it was chosen, goes with it.
  const rest = text.slice(caret).replace(/^\]\]/, '');
  const put = `[${linkWords(page.title)}](${linkAddressOf(page, lines)})`;
  return { text: text.slice(0, from) + put + rest, caret: from + put.length };
}

/** A page offered as `[[` is typed: it, and the wiki it is in where it is under one. */
export interface Offered {
  page: TopicLine;
  wiki: string | null;
}

/** How many pages are offered at once. */
export const MOST_OFFERED = 8;

/**
 * The pages whose title starts with what was typed, then those whose
 * title holds it, whatever their capitals; the page being written is not
 * offered. Each with the title of the wiki it is in, where it is under one.
 */
export function pagesOffered(lines: readonly TopicLine[], tree: Tree, typed: string, except: string | null = null): Offered[] {
  const wanted = typed.trim().toLowerCase();
  const all = lines.filter((line) => line.id !== except);
  const starts = all.filter((line) => line.title.toLowerCase().startsWith(wanted));
  const holds = all.filter((line) => !starts.includes(line) && line.title.toLowerCase().includes(wanted));
  return [...starts, ...holds].slice(0, MOST_OFFERED).map((page) => {
    const wiki = pathOf(tree, page.id)[0];
    return { page, wiki: wiki && wiki !== page.id ? (lines.find((line) => line.id === wiki)?.title ?? null) : null };
  });
}
