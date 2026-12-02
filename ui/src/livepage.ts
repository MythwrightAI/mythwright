// A project's pages, run live: what the page that shows one, and the frame
// a document or a topic draws one in, need worked out, with nothing of the
// page in it. Which link names a page, how tall a page drawn among words
// is, and which events may have changed what one is made of.
//
// A page is an `.html` file of a project, served by the daemon through a
// way in with what it uses from anywhere in the project
// (`crates/served/src/pages.rs`), held apart from the client.

import { fileFrom } from './brought.ts';
import type { Span } from './prose.ts';
import { isPage, tabAt } from './tab.ts';

export { isPage } from './tab.ts';

/** A page of a project, and how tall it was asked to be drawn where a link says (`?h=`). */
export interface Named {
  project: string;
  path: string;
  height: number | null;
}

/** Where a link is written: the project its words are of and the document they are, where they are either. */
export interface WrittenIn {
  project: string | null;
  document: string | null;
}

/** How tall a page drawn among words is, unless its link or its reader says. */
export const EMBED_HEIGHT = 640;
/** The least and the most a page drawn among words is made, in pixels. */
export const LEAST = 160;
export const MOST = 4000;

/** How long before a page's way in runs out it asks for a new one, at the most: five minutes. */
export const RENEW_BEFORE = 5 * 60 * 1000;

/**
 * How long a page shown under a way in that has `left` milliseconds to go
 * waits before it asks for a new one: before it runs out, by five minutes
 * or a quarter of what is left, whichever is less, so that the way the
 * daemon gives is a new one and not the same (it gives the same while more
 * than half is left). Asked again at once where it has run out; never where
 * the daemon said nothing of when it does.
 */
export function renewIn(left: number): number | null {
  if (!Number.isFinite(left)) return null;
  if (left <= 0) return 0;
  return Math.round(left - Math.min(RENEW_BEFORE, left / 4));
}

/** A height held to what a page among words may be. */
export function heldHeight(height: number): number {
  return Math.round(Math.min(MOST, Math.max(LEAST, height)));
}

/** How tall a link asks its page to be drawn (`?h=480`); nothing where it does not say, or says nothing that is a height. */
export function heightOf(href: string): number | null {
  const query = /\?([^#]*)/.exec(href)?.[1];
  if (!query) return null;
  for (const pair of query.split('&')) {
    const [name, value] = pair.split('=');
    if (name === 'h' && value && /^[0-9]{2,4}$/.test(value)) return heldHeight(Number(value));
  }
  return null;
}

/**
 * The page a link names, where it names one: an address of this factory
 * that is a project's `.html` file (`/shop/repo/web/index.html`), a page
 * run (`/shop/run/web/index.html`) or its own served address
 * (`/pages/shop/web/index.html`), whole with this factory's origin or
 * not; or, in the words of a project, a path from where they are written
 * (from the document's folder, or the top of the project). Nothing for a
 * link to anything else.
 */
export function pageOfLink(href: string, written: WrittenIn, origin: string): Named | null {
  const said = href.trim().replace(/^<(.*)>$/, '$1');
  if (said === '' || said.startsWith('#')) return null;
  const height = heightOf(said);
  const scheme = /^[a-z][a-z0-9+.-]*:/i.test(said);
  if (!scheme && !said.startsWith('/')) {
    if (!written.project) return null;
    const path = fileFrom(written.document ?? '', said);
    return path && isPage(path) ? { project: written.project, path, height } : null;
  }
  let to: URL;
  try {
    to = new URL(said, origin);
  } catch {
    return null;
  }
  if (to.origin !== new URL(origin).origin) return null;
  let parts: string[];
  try {
    parts = to.pathname.slice(1).split('/').map(decodeURIComponent);
  } catch {
    return null;
  }
  if (parts[0] === 'pages' && parts[1] && parts[1] !== 'in' && parts.length > 2) {
    const path = parts.slice(2).join('/');
    return isPage(path) ? { project: parts[1], path, height } : null;
  }
  const asked = tabAt(to.pathname);
  if (!asked || !('tab' in asked)) return null;
  const { tab } = asked;
  return (tab.kind === 'file' || tab.kind === 'livepage') && isPage(tab.path) ? { project: tab.project, path: tab.path, height } : null;
}

/** Where a page is opened by itself, outside the client, for whoever is signed in there. */
export function servedAt(project: string, path: string): string {
  return `/pages/${encodeURIComponent(project)}/${path.split('/').map(encodeURIComponent).join('/')}`;
}

/** The kinds of file a page is made of: one of them changed, a page of its project is drawn again. */
const MADE_OF = /\.(html?|m?js|css|json|svg|png|jpe?g|gif|webp|avif|ico|woff2?|ttf|otf|wasm|csv|txt|xml|glb|gltf|mp3|wav|mp4|webm)$/i;

/** Folders whose files no page is served from (`kernel::walked::IGNORED_DIRS`), nor anything hidden. */
const NEVER = new Set(['.git', '.lanes', 'target', 'node_modules', 'dist', 'build', '.data', '.run', '.logs', '.venv', '__pycache__']);

/**
 * Whether an event says a file a page of `project` may be made of changed:
 * a page is drawn again then, and not for a document written beside it or
 * anything no page is served.
 */
export function redraws(event: { topic: string; data?: Record<string, unknown> }, project: string): boolean {
  const data = event.data ?? {};
  if (data.project !== project) return false;
  if (event.topic === 'project.rescanned') return true;
  if (event.topic !== 'project.file.changed') return false;
  const path = typeof data.path === 'string' ? data.path : '';
  const parts = path.split('/');
  if (parts.some((part) => part.startsWith('.') || NEVER.has(part.toLowerCase()))) return false;
  return MADE_OF.test(path);
}

/** The events after which a page may look otherwise. */
export const CHANGES = ['project.file.changed', 'project.rescanned'];

/** Where how tall a reader made a page among words is kept, in this browser: by the page and where it is drawn. */
export function keptAs(project: string, path: string, where: string): string {
  return `client.embed:${where}:${project}:${path}`;
}

/** Words read as they are written, or a page drawn where a line of them was nothing but a link to it. */
export type Piece = { words: Span[] } | { page: Named };

/**
 * Words with each line of them that is nothing but a link to a page taken
 * out of them, as that page, and the words around it each kept as they
 * were written, less the blank lines that stood between them and the page.
 * Words with no such line are one piece, as they were.
 */
export function linesOf(spans: Span[], pageOf: (href: string) => Named | null): Piece[] {
  const lines: Span[][] = [[]];
  for (const span of spans) {
    if (span.is !== 'text') {
      lines.at(-1)!.push(span);
      continue;
    }
    span.text.split('\n').forEach((part, at) => {
      if (at > 0) lines.push([]);
      if (part) lines.at(-1)!.push({ is: 'text', text: part });
    });
  }
  const pieces: Piece[] = [];
  let words: Span[][] = [];
  const done = () => {
    while (words.length && words[0]!.every(blank)) words.shift();
    while (words.length && words.at(-1)!.every(blank)) words.pop();
    if (words.length) pieces.push({ words: words.flatMap((line, at) => (at > 0 ? [{ is: 'text', text: '\n' } as Span, ...line] : line)) });
    words = [];
  };
  for (const line of lines) {
    const said = line.filter((span) => !blank(span));
    const page = said.length === 1 && said[0]!.is === 'link' ? pageOf(said[0]!.to) : null;
    if (page) {
      done();
      pieces.push({ page });
    } else words.push(line);
  }
  if (!pieces.some((piece) => 'page' in piece)) return [{ words: spans }];
  done();
  return pieces;
}

const blank = (span: Span) => span.is === 'text' && !span.text.trim();
