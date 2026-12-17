// A topic drawn as a page of a project's site: its article as the client
// draws it, by the same renderer (`prosedrawn.ts`), into HTML as text.
//
// The daemon draws a site (`design::publish`, the live preview and the
// folder written out), so this is run there: built with what it uses into
// one script (`crates/design/drawn/topic.js`, written by the client's build
// and held to it by `topicsite.test.ts`), and called by the daemon's
// JavaScript engine (`modules::warm`) with the topic and what its page
// knows (`Asked`). What it draws holds no script: a page of a project run
// among the words is a frame of its own (`sandbox`, never the page's
// origin), which may run what it likes, as it does in the client.
//
// What a site draws its own way, beside the client: a link to a page of the
// topics leads to where that page is on the site, or is its words where it
// is not there; a picture is the topic's attachment as the site holds it;
// a source's marker leads to the source in the References; a block of code
// is its text. The page says which pictures and pages it drew, for the
// daemon to put beside it.

import { boxOf, boxedOf, isBoxLanguage } from './boxes.ts';
import { notesOf } from './cited.ts';
import type { Note, Notes } from './cited.ts';
import type { Named } from './livepage.ts';
import { EMBED_HEIGHT, pageOfLink } from './livepage.ts';
import { attachmentOf } from './pictures.ts';
import { modelOf, NO_PROJECT } from './modelblock.ts';
import type { Picture } from './pictures.ts';
import { read } from './prose.ts';
import type { StyleLibrary } from './blockstyles.ts';
import type { Embed, TreeNode } from './layoutdrawn.ts';
import { infoBoxDrawn, noteDrawn, proseDrawn, seriesDrawn, tableDrawn } from './prosedrawn.ts';
import type { BoxLines, Maker, Own } from './prosedrawn.ts';
import { lookMarks } from './pagelook.ts';
import type { Look } from './pagelook.ts';

/** What the daemon hands: the topic, and what its page on the site knows. */
export interface Asked {
  id: string;
  title: string;
  body: string;
  summary?: string;
  /** The project the topic is a page of, whose files a relative link of its words names. */
  project?: string | null;
  /** Where each page of the topics that is on the site is, by its id, from this page. */
  links?: Record<string, string>;
  /** Where each picture attached to the topic is, by the attachment's id, from this page. */
  pictures?: Record<string, string>;
  /** Where the pages of projects run among the words are, from this page: `<frames><project>/<path>`. */
  frames?: string;
  /**
   * Where its file is, from the top of its project, where it is a library's document (card 735): a picture written by
   * where it is from there (`install/shed.png`, kept beside the file) is that file of its project, shown as a page run
   * among the words is, from `frames`.
   */
  document?: string | null;
  /** The pages directly under it on the site, each its title and where it is. */
  pages?: { title: string; href: string }[];
  /** What leads from this page to the top of the site (`../`), where a button's route is written from. */
  root?: string;
  /** Its cover, where the site draws one: a picture where it is on the site, or one of the gallery's; and how far down a picture the band shows. */
  cover?: { picture: string } | { gradient: string } | { colour: string } | null;
  coverPosition?: number | null;
  /** How its page shows its cover (its page settings' `hero`): a band over the words, the title over it, or none. */
  hero?: 'band' | 'title' | 'none';
  /** Its project's design library, as its blocks' keys are held to it: each token's type by its path, and its widths, narrowest first. */
  library?: { tokens: Record<string, string>; breakpoints: string[] } | null;
  /** Its colour scheme, typeface and text size, each a token the library has (`pagelook.ts`), as the factory draws them. */
  look?: Look | null;
}

/** The library the page's blocks' keys are held to, where the daemon handed one. */
function libraryOf(asked: Asked): StyleLibrary | null {
  const library = asked.library;
  return library ? { kindOf: (path) => library.tokens[path] ?? null, breakpoints: library.breakpoints } : null;
}

/** What it comes to: the article's HTML, the pictures it shows by their attachments' ids, and the pages of projects it runs. */
export interface Drawn {
  html: string;
  pictures: string[];
  frames: { project: string; path: string }[];
  /** The models its model blocks draw, each a file of a project, written beside the site under `assets/_files/` (card 910, C8). */
  models: { project: string; path: string }[];
  /** Its cover as the page's hero, drawn apart for the template to put across the page (its slot `hero`); nothing where it has none. */
  hero: string;
  /** Each component and form of its layout blocks, drawn by the site's renderer into the element of its id (`data-embed`). */
  embeds: { id: string; is: Embed['is']; node: TreeNode }[];
  /** Each layout block that cannot be read, said in a sentence. */
  wrong: string[];
}

/** The address a link to the factory is read against: none of a page's links is ever of it on a site. */
const ORIGIN = 'http://factory.invalid';

export const escapeText = (text: string): string => text.replace(/&/g, '&amp;').replace(/</g, '&lt;').replace(/>/g, '&gt;');
export const escapeAttr = (text: string): string => escapeText(text).replace(/"/g, '&quot;');

/** The elements that hold nothing and have no end. */
const EMPTY = new Set(['img', 'br', 'hr', 'input', 'meta', 'link']);

/** A style said as Preact takes it, as a declaration: `marginLeft: 20` is `margin-left: 20px`. */
function styleOf(style: unknown): string {
  if (typeof style === 'string') return style;
  if (!style || typeof style !== 'object') return '';
  return Object.entries(style as Record<string, unknown>)
    .filter(([, value]) => value !== undefined && value !== null && value !== '')
    .map(([name, value]) => `${name.replace(/[A-Z]/g, (big) => `-${big.toLowerCase()}`)}: ${typeof value === 'number' ? `${value}px` : String(value)}`)
    .join('; ');
}

/** HTML as text: what a site's page is made of. */
export const HTML: Maker<string> = {
  el(tag, attrs, kids = []) {
    let marks = '';
    for (const [name, value] of Object.entries(attrs ?? {})) {
      if (name === 'key' || name === 'ref' || value === undefined || value === null || value === false) continue;
      const called = name === 'tabIndex' ? 'tabindex' : name;
      const said = name === 'style' ? styleOf(value) : value === true ? '' : String(value);
      if (name === 'style' && said === '') continue;
      marks += value === true ? ` ${called}` : ` ${called}="${escapeAttr(said)}"`;
    }
    return EMPTY.has(tag) ? `<${tag}${marks}>` : `<${tag}${marks}>${kids.join('')}</${tag}>`;
  },
  text: escapeText,
  all: (kids) => kids.join(''),
};

/** `URL` where the engine has none (the daemon's has not): enough of it for an address of the factory read against `ORIGIN`. */
function urlShim(): void {
  if (typeof (globalThis as { URL?: unknown }).URL !== 'undefined') return;
  class Address {
    origin: string;
    pathname: string;
    constructor(href: string, base?: string) {
      const whole = /^([a-z][a-z0-9+.-]*:\/\/[^/?#]*)([^?#]*)/i.exec(href);
      const from = /^([a-z][a-z0-9+.-]*:\/\/[^/?#]*)/i.exec(base ?? '');
      if (whole) [this.origin, this.pathname] = [whole[1]!.toLowerCase(), whole[2] || '/'];
      else if (/^[a-z][a-z0-9+.-]*:/i.test(href) || !from) throw new TypeError(`${href} is no address`);
      else [this.origin, this.pathname] = [from[1]!.toLowerCase(), (href.startsWith('/') ? href : `/${href}`).replace(/[?#].*$/, '')];
    }
  }
  (globalThis as { URL?: unknown }).URL = Address;
}

/** A picture as the site draws it, from where the site keeps it (`src`). */
function drawnPicture(shown: Picture, src: string, figure: boolean): string {
  const img = HTML.el('img', { class: 'picture-drawn', src, alt: shown.caption, loading: 'lazy' });
  if (!figure) return HTML.el('span', { class: 'prose-picture drawn-picture' }, [img]);
  const place = shown.place ?? 'across';
  const kids = [img];
  if (shown.caption) kids.push(HTML.el('figcaption', null, [escapeText(shown.caption)]));
  return HTML.el('figure', { class: `prose-figure place-${place} drawn-picture`, 'data-place': place }, kids);
}

/**
 * The file of its project a picture of a library's document is, where it is written by where it is from the document
 * (`install/shed.png`, `../pictures/kiln.jpg`): from the top of the project, or nothing for one written any other way
 * (an attachment, an address somewhere else, one from the top of a site) or that goes above the project.
 */
export function besideOf(asked: Pick<Asked, 'document'>, to: string): string | null {
  if (!asked.document || !to || /^[a-z][a-z0-9+.-]*:/i.test(to) || to.startsWith('/') || to.startsWith('#')) return null;
  const parts = asked.document.split('/').slice(0, -1);
  for (const part of to.split(/[?#]/)[0]!.split('/')) {
    if (part === '' || part === '.') continue;
    if (part === '..') {
      if (parts.length === 0) return null;
      parts.pop();
    } else parts.push(decodeURIComponent(part));
  }
  return parts.length ? parts.join('/') : null;
}

/**
 * A model block on a site (card 910, C8): a frame of the program's own viewer (`_app/model/`, from the site's top
 * as `root` leads there), its file said after the `#`, written beside the site under `assets/_files/<project>/`.
 * The page around it holds no script, as around every frame.
 */
function modelDrawn(asked: Asked, drawn: Drawn, text: string, codeBox: (text: string, lang?: string) => string): string {
  const read = modelOf(text);
  if ('wrong' in read) {
    drawn.wrong.push(`A \`model\` block of “${asked.title}” is drawn as its code: ${read.wrong}`);
    return codeBox(text, 'model');
  }
  if (!asked.project) return HTML.el('p', { class: 'model-block-said' }, [escapeText(NO_PROJECT)]);
  const project = asked.project;
  if (!drawn.models.some((one) => one.project === project && one.path === read.file)) drawn.models.push({ project, path: read.file });
  // Written by hand, not with `URLSearchParams`, which the daemon's engine has not.
  const said = `file=${encodeURIComponent(`${project}/${read.file}`)}&alt=${encodeURIComponent(read.alt)}`;
  const src = `${asked.root ?? ''}_app/model/index.html#${said}`;
  const frame = HTML.el('iframe', { class: 'model-frame', title: read.alt || read.file, sandbox: 'allow-scripts', src, loading: 'lazy', style: { height: read.height } });
  return HTML.el('figure', { class: 'model-block', 'data-model': `${project}:${read.file}` }, [frame]);
}

/** What a site draws its own way, for the page `asked` is of; what it drew is gathered in `drawn`. */
function ownOf(asked: Asked, drawn: Drawn): Own<string> {
  const pictures = asked.pictures ?? {};
  const picture = (shown: Picture, figure: boolean): string => {
    const beside = besideOf(asked, shown.to);
    if (beside && asked.project) {
      if (!drawn.frames.some((one) => one.project === asked.project && one.path === beside)) drawn.frames.push({ project: asked.project, path: beside });
      const src = `${asked.frames ?? ''}${encodeURIComponent(asked.project)}/${beside.split('/').map(encodeURIComponent).join('/')}`;
      return drawnPicture(shown, src, figure);
    }
    const id = attachmentOf(shown.to);
    const src = id === null ? undefined : pictures[id];
    if (src === undefined || id === null) {
      // What is not one of the topic's pictures is never fetched: an address somewhere else is a link with its caption.
      const elsewhere = /^https?:\/\//.test(shown.to);
      const words = escapeText(shown.caption || shown.to);
      const inner = elsewhere ? HTML.el('a', { class: 'picture-elsewhere', href: shown.to, rel: 'noopener noreferrer' }, [words]) : HTML.el('span', { class: 'prose-picture-written' }, [words]);
      return figure ? HTML.el('figure', { class: 'prose-figure place-across drawn-link', 'data-place': 'across' }, [inner]) : inner;
    }
    if (!drawn.pictures.includes(id)) drawn.pictures.push(id);
    return drawnPicture(shown, src, figure);
  };
  const lines: BoxLines<string> = {
    line: (text) => proseDrawn(text, { m: HTML, own: ownOf(asked, drawn) }),
    picture: (shown) => picture(shown, true),
  };
  const codeBox = (text: string, lang?: string) => HTML.el('div', { class: 'code-box code-block', 'data-lang': lang }, [HTML.el('pre', { class: 'code-block-text' }, [escapeText(text)])]);
  return {
    words: (text) => [escapeText(text)],
    code: (text) => [HTML.el('code', null, [escapeText(text)])],
    // An address of the factory's own is nothing on a site: its words stand alone.
    href: (to) => (to.startsWith('/') ? null : { href: to, rel: 'noopener noreferrer' }),
    page: (span, inside) => {
      const to = asked.links?.[span.topic];
      return to === undefined ? inside : [HTML.el('a', { class: 'page-link', href: to, 'data-topic': span.topic }, inside)];
    },
    // A project's library is no page of a site: its words stand alone.
    libraryLink: (_span, inside) => inside,
    cite: (note, _source) => [HTML.el('sup', { class: 'cite', 'data-cite': note.label }, [HTML.el('a', { class: 'cite-mark', href: `#source-${note.n}`, 'aria-label': `Source ${note.n}` }, [String(note.n)])])],
    picture,
    codeBlock: (text, lang) => {
      if (lang === 'model') return modelDrawn(asked, drawn, text, codeBox);
      if (isBoxLanguage(lang)) {
        const found = boxOf(lang, text);
        if ('wrong' in found) return codeBox(text, lang);
        const box = found.box;
        const inner = box.is === 'infobox' ? infoBoxDrawn(box, HTML, lines) : box.is === 'series' ? seriesDrawn(box, asked.id, HTML, lines) : noteDrawn(box, false, HTML, lines);
        return HTML.el('div', { class: 'box-inline', 'data-lang': lang }, [inner]);
      }
      return codeBox(text, lang);
    },
    table: (block, cells) => tableDrawn(block, HTML, cells),
    among: (page: Named) => {
      if (!drawn.frames.some((one) => one.project === page.project && one.path === page.path)) drawn.frames.push({ project: page.project, path: page.path });
      const src = `${asked.frames ?? ''}${encodeURIComponent(page.project)}/${page.path.split('/').map(encodeURIComponent).join('/')}`;
      // A place of its own: it runs what it holds, and reaches nothing of the page around it.
      const frame = HTML.el('iframe', { class: 'live-frame', title: `${page.path} running`, sandbox: 'allow-scripts allow-forms allow-modals', src, loading: 'lazy', style: { height: page.height ?? EMBED_HEIGHT } });
      return HTML.el('div', { class: 'live-among', 'data-page': `${page.project}:${page.path}` }, [frame]);
    },
    notes: (noted, said) => notesDrawn(noted, said),
    // A token is the variable the site's sheet gives it (`site.css`), as every node of a design names one.
    variable: (path) => `--${path.replace(/\./g, '-')}`,
    library: libraryOf(asked),
    askew: (lang, key) => void drawn.wrong.push(`A \`${lang}\` block of “${asked.title}” is drawn without its key ${key.key}: ${key.wrong}`),
    route: (to) => (to.startsWith('/') ? { href: routed(asked.root ?? '', to) } : { href: to, rel: 'noopener noreferrer' }),
    embed: (embed) => {
      const id = `embed-${drawn.embeds.length + 1}`;
      drawn.embeds.push({ id, ...embed });
      return HTML.el('div', { class: 'laid-embed', 'data-embed': id });
    },
    undrawn: (lang, text, wrong) => {
      drawn.wrong.push(`A \`${lang}\` block of “${asked.title}” is drawn as its code: ${wrong}`);
      return codeBox(text, lang);
    },
  };
}

/** Where a route of the site leads from a page `root` leads to its top from, as the site writes a link (`design::render::link`). */
export function routed(root: string, to: string): string {
  const rest = to.replace(/^\/+/, '');
  if (rest === '') return root || './';
  const last = rest.split('/').at(-1) ?? '';
  return `${root}${rest}${/[.?#]/.test(last) ? '' : '/'}`;
}

/** The topic's cover as its page's hero: a band, with the title over it where the page says so. */
function heroOf(asked: Asked): string {
  const cover = asked.cover;
  if (!cover || asked.hero === 'none') return '';
  const over = asked.hero === 'title';
  const at = Math.min(100, Math.max(0, asked.coverPosition ?? 50));
  const fill =
    'picture' in cover
      ? HTML.el('img', { class: 'page-hero-picture', src: cover.picture, alt: '', style: { objectPosition: `50% ${at}%` } })
      : HTML.el('div', { class: 'page-hero-fill', 'data-gradient': 'gradient' in cover ? cover.gradient : undefined, 'data-colour': 'colour' in cover ? cover.colour : undefined });
  const kids = [fill];
  if (over) kids.push(HTML.el('h1', { class: 'page-hero-title' }, [escapeText(asked.title)]));
  return HTML.el('div', { class: 'page-hero', 'data-hero': over ? 'title' : 'band' }, kids);
}

/** The sources of a text, numbered as its markers are, each where a marker leads. */
function notesDrawn(noted: Notes, said: (note: Note) => string[]): string {
  const items = noted.list.map((note) =>
    HTML.el('li', { value: note.n, id: `source-${note.n}`, 'data-note': note.label }, [HTML.el('span', { class: 'note-says' }, note.text !== null ? said(note) : [HTML.el('span', { class: 'faint' }, ['No source is written for it yet.'])])]),
  );
  return HTML.el('ol', { class: 'prose-notes', 'aria-label': 'Sources' }, items);
}

/**
 * The topic's article, as the client's article is (`views/topicarticle.tsx`):
 * its note over all, its title, its summary, its post with its boxes drawn
 * apart (at the side, and a series placed at its end after it), its
 * References, and the pages under it.
 */
export function drawTopic(asked: Asked): Drawn {
  urlShim();
  const drawn: Drawn = { html: '', pictures: [], frames: [], models: [], hero: heroOf(asked), embeds: [], wrong: [] };
  const own = ownOf(asked, drawn);
  const lines: BoxLines<string> = { line: (text) => proseDrawn(text, { m: HTML, own }), picture: (shown) => own.picture(shown, true) };
  const pageOf = (href: string) => pageOfLink(href, { project: asked.project ?? null, document: null }, ORIGIN);
  const blocks = read(asked.body);
  const boxed = boxedOf(blocks);
  // A title over its cover is the page's one heading, said there and not again.
  const titled = drawn.hero !== '' && asked.hero === 'title';
  const main: string[] = titled ? [] : [HTML.el('header', { class: 'topic-head' }, [HTML.el('h1', { class: 'topic-title' }, [escapeText(asked.title)])])];
  if (asked.summary?.trim()) main.push(HTML.el('div', { class: 'topic-summary', 'data-part': 'summary' }, [proseDrawn(asked.summary, { m: HTML, own, pageOf })]));
  if (asked.body.trim()) main.push(HTML.el('section', { class: 'topic-post', 'aria-label': 'Article' }, [proseDrawn(asked.body, { m: HTML, own, apart: true, notes: 'apart', pageOf })]));
  if (boxed.end.length > 0) main.push(HTML.el('section', { class: 'topic-boxes-end', 'aria-label': 'Series', 'data-part': 'series' }, boxed.end.map((box) => seriesDrawn(box, asked.id, HTML, lines))));
  // Its sources, numbered as the post's markers are: of its blocks as they are written, boxes and all.
  const noted = notesOf(blocks);
  if (noted.list.length > 0) {
    const said = (note: Note): string[] => [proseDrawn(note.text ?? '', { m: HTML, own, notes: 'apart' })];
    main.push(HTML.el('section', { class: 'topic-references', 'aria-label': 'References', 'data-part': 'references' }, [HTML.el('h2', { class: 'topic-part-label' }, ['References']), notesDrawn(noted, said)]));
  }
  const pages = asked.pages ?? [];
  if (pages.length > 0) {
    const listed = pages.map((page) => HTML.el('li', null, [HTML.el('a', { class: 'topic-pages-line', href: page.href }, [HTML.el('span', { class: 'topic-pages-title' }, [escapeText(page.title)])])]));
    main.push(HTML.el('section', { class: 'topic-pages', 'aria-label': 'Pages in it' }, [HTML.el('h2', { class: 'topic-part-label' }, ['Pages in it']), HTML.el('ul', { class: 'topic-pages-list' }, listed)]));
  }
  const parts: string[] = [];
  if (boxed.head) parts.push(HTML.el('section', { class: 'topic-head-note', 'aria-label': 'Note', 'data-part': 'note' }, [noteDrawn(boxed.head, true, HTML, lines)]));
  parts.push(HTML.el('div', { class: 'topic-article-main topic-parts' }, main));
  if (boxed.side.length > 0) parts.push(HTML.el('aside', { class: 'topic-article-boxes', 'data-part': 'boxes' }, boxed.side.map((box) => (box.is === 'infobox' ? infoBoxDrawn(box, HTML, lines) : seriesDrawn(box, asked.id, HTML, lines)))));
  // Its look worn as the factory wears it, its tokens the site's variables.
  const look = lookMarks(asked.look ?? {}, (path) => `--${path.replace(/\./g, '-')}`);
  drawn.html = HTML.el('article', { class: 'topic-article', 'data-topic': asked.id, ...look }, parts);
  return drawn;
}
