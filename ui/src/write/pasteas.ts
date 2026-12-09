// An address pasted on a line of its own, as Notion has it (card 1217): a small menu at the caret, headed Paste as,
// offers it as a Mention (a chip among the words of the page's site and headline), a Bookmark (the card of what the
// page says of itself, `bookmarked.ts`), an Embed (the page itself in a frame, where it lets itself be framed,
// `views/embedblock.tsx`) or the URL it is. The arrows and Enter choose, as the pointer does; Escape, or any key that is
// not the menu's, leaves the URL. Choosing any but the URL asks the factory to fetch the page once (`askFor`): the same
// fetch and rules as a bookmark written; nothing is fetched as the page is viewed, nor as the menu is shown. Embed waits
// for that answer: a page that refuses frames is said to, and Bookmark offered instead.
//
// A line that is only a link in any of the four forms is turned into another from its block's menu (`handle.ts`,
// `turnLink`), and `/bookmark` asks for an address (`askAddress`). How each is written is plain Markdown: a paragraph
// that is only its link (a bookmark, `kernel::bookmarks::held`), `@[words](url)` (a mention, `markdown.ts`), a block of
// code of the language `embed` holding the address, and the address as words.

import type { Node as Doc } from 'prosemirror-model';
import { Plugin, PluginKey, Selection, TextSelection } from 'prosemirror-state';
import type { EditorState } from 'prosemirror-state';
import type { EditorView } from 'prosemirror-view';
import { siteOf } from '../siteof.ts';
import { bookmarkOfNode } from './bookmarknodes.ts';
import { schema } from './markdown.ts';
import { WAYS } from './linkways.ts';
import type { LinkAs } from './linkways.ts';

export { WAYS };
export type { LinkAs };

const { nodes, marks } = schema;

/** What the factory answered of a page asked for (`bookmarkskept.ts`). */
export interface Answered {
  kept: boolean;
  framed?: boolean;
  site?: string | null;
  why?: string;
}

/** What asks the factory to fetch a page chosen, once, for the page being written. */
export type Asking = (url: string) => Promise<Answered>;

/** Whether `text` is one address of a page on the web, and nothing else. */
export const isAddress = (text: string): boolean => /^https?:\/\/\S+$/i.test(text) && siteOf(text) !== null;

/** What an address is called until its page is fetched: itself, without its scheme or a last slash. */
export const wordsOf = (url: string): string => url.replace(/^https?:\/\//i, '').replace(/\/$/, '') || url;

/** The link a block is, in which form, where it is only one: an address alone, a bookmark, a mention alone, an embed. */
export function linkOf(node: Doc): { as: LinkAs; url: string } | null {
  if (node.type === nodes.code_block) {
    if (String(node.attrs.params ?? '').trim().split(/\s+/)[0] !== 'embed') return null;
    const url = node.textContent.trim();
    return isAddress(url) ? { as: 'embed', url } : null;
  }
  if (node.type !== nodes.paragraph) return null;
  const bookmark = bookmarkOfNode(node);
  if (bookmark) return { as: 'bookmark', url: bookmark.url };
  const words = node.textContent.trim();
  let mention: string | null = null;
  let others = false;
  node.forEach((child) => {
    if (child.type === nodes.link_mention) {
      if (mention !== null) others = true;
      mention = String(child.attrs.href);
    } else if (!child.isText || child.marks.length > 0 || (child.text ?? '').trim()) others = true;
  });
  if (mention !== null && !others) return { as: 'mention', url: mention };
  if (!others || mention !== null) return null;
  let marked = false;
  node.forEach((child) => (marked ||= child.marks.length > 0));
  return !marked && isAddress(words) ? { as: 'url', url: words } : null;
}

/** The block `as` makes of `url`. */
function blockOf(as: LinkAs, url: string): Doc {
  switch (as) {
    case 'bookmark':
      return nodes.paragraph.create(null, schema.text(wordsOf(url), [marks.link.create({ href: url })]));
    case 'mention':
      return nodes.paragraph.create(null, nodes.link_mention.create({ href: url, words: wordsOf(url) }));
    case 'embed':
      return nodes.code_block.create({ params: 'embed' }, schema.text(url));
    default:
      return nodes.paragraph.create(null, schema.text(url));
  }
}

/** The menu at a link: the four ways, a page being asked, what was said and what is offered instead, or an address asked for. */
type Shown = { at: number; url: string; is: 'ways' } | { at: number; url: string; is: 'asking' } | { at: number; url: string; is: 'said'; said: string; ways: LinkAs[] } | { at: number; url: ''; is: 'address'; said: string | null };

const key = new PluginKey<Shown | null>('paste as');

/** What a view's menu does, for its block's menu (`turnLink`) and the `/` menu (`askAddress`). */
interface Doing {
  make(at: number, as: LinkAs, url: string): void;
  address(at: number): void;
}
const doings = new WeakMap<EditorView, Doing>();

/** Turns the block at `index` of the document into the link it holds shown `as` (its block's menu, `handle.ts`). */
export function turnLink(view: EditorView, index: number, as: LinkAs): void {
  let at = 0;
  for (let one = 0; one < index; one++) at += view.state.doc.child(one).nodeSize;
  const link = linkOf(view.state.doc.child(index));
  if (link) doings.get(view)?.make(at, as, link.url);
}

/** Asks for an address on the empty line the caret is on, and makes it a bookmark (`/bookmark`). */
export function askAddress(view: EditorView): void {
  doings.get(view)?.address(view.state.selection.$from.before(1));
}

/** Whether the `/` menu offers Bookmark: where the editor has a page to ask for. */
export const asksAddresses = (view: EditorView): boolean => doings.has(view);

/** The block at `at`, where it is still the link to `url` (or, for an address asked for, an empty line). */
function blockAt(state: EditorState, at: number, url: string): Doc | null {
  if (at < 0 || at >= state.doc.content.size) return null;
  const node = state.doc.resolve(at).nodeAfter;
  if (!node) return null;
  if (url === '') return node.type === nodes.paragraph && node.content.size === 0 ? node : null;
  return linkOf(node)?.url === url ? node : null;
}

/** The menu offered as an address is pasted on an empty line, and the ways a link's block is turned. */
export function pasteAs(host: HTMLElement, asking: Asking): Plugin<Shown | null> {
  const box = document.createElement('div');
  box.className = 'paste-as';
  box.setAttribute('role', 'menu');
  box.setAttribute('aria-label', 'Paste as');
  box.hidden = true;
  host.append(box);
  let chosen = 0;
  let offered: LinkAs[] = [];
  let view: EditorView | null = null;

  const show = (shown: Shown | null) => view?.dispatch(view.state.tr.setMeta(key, shown).setMeta('addToHistory', false));

  /** Makes the block at `at` the link `as`, asking the factory for its page first where it is to be framed. */
  const make = (at: number, as: LinkAs, url: string) => {
    if (!view) return;
    if (as === 'embed') {
      show({ at, url, is: 'asking' });
      asking(url).then(
        (answer) => {
          // Put away meanwhile, or the line changed: nothing is made of it.
          const now = view && key.getState(view.state);
          if (!view || now?.is !== 'asking' || now.url !== url) return;
          if (!blockAt(view.state, now.at, url)) return show(null);
          if (answer.kept && answer.framed) return put(now.at, 'embed', url);
          const site = answer.site || siteOf(url) || url;
          const said = answer.kept ? `${site} does not let itself be shown in a frame elsewhere. Show it as a bookmark instead?` : `${answer.why ?? 'The factory could not fetch the page.'} It can be shown as a bookmark or as its address.`;
          show({ at: now.at, url, is: 'said', said, ways: ['bookmark', 'url'] });
        },
        (err: unknown) => {
          const now = view && key.getState(view.state);
          if (now?.is === 'asking' && now.url === url) show({ at: now.at, url, is: 'said', said: err instanceof Error ? err.message : String(err), ways: ['bookmark', 'url'] });
        },
      );
      return;
    }
    put(at, as, url);
    // Fetched once as it is chosen; what is drawn of it follows what the factory says it kept, or why it has nothing.
    if (as !== 'url') asking(url).catch(() => undefined);
  };

  /** Puts the block in place of the one at `at`, the caret after it: on a line of its own after a block, after a chip in its line. */
  const put = (at: number, as: LinkAs, url: string) => {
    const v = view;
    if (!v) return;
    const node = blockAt(v.state, at, url);
    if (!node) return show(null);
    const made = blockOf(as, url);
    let tr = v.state.tr.replaceWith(at, at + node.nodeSize, made).setMeta(key, null);
    const after = at + made.nodeSize;
    if (as === 'mention') tr = tr.setSelection(TextSelection.create(tr.doc, after - 1));
    else if (as === 'url') tr = tr.setSelection(TextSelection.create(tr.doc, after - 1));
    else {
      const next = tr.doc.resolve(after).nodeAfter;
      if (!(next?.type === nodes.paragraph && next.content.size === 0)) tr = tr.insert(after, nodes.paragraph.create());
      tr = tr.setSelection(Selection.near(tr.doc.resolve(after + 1)));
    }
    v.dispatch(tr.scrollIntoView());
    v.focus();
  };

  const choose = (as: LinkAs) => {
    const shown = view && key.getState(view.state);
    if (!shown || shown.is === 'address' || shown.is === 'asking') return;
    if (as === 'url') return show(null);
    make(shown.at, as, shown.url);
  };

  const mark = () => [...box.querySelectorAll<HTMLElement>('[role="menuitem"]')].forEach((item, nth) => item.classList.toggle('chosen', nth === chosen));

  const itemOf = (way: (typeof WAYS)[number], nth: number) => {
    const item = document.createElement('button');
    item.type = 'button';
    item.setAttribute('role', 'menuitem');
    item.innerHTML = '<strong></strong><span></span>';
    item.firstElementChild!.textContent = way.label;
    item.lastElementChild!.textContent = way.hint;
    item.addEventListener('mousemove', () => {
      if (chosen === nth) return;
      chosen = nth;
      mark();
    });
    // The press keeps the caret in the editor, and what it chose is done as it ends: done as it began, the page under the
    // pointer changes before the press ends, and the end of it lands on what was put there (a frame, a card).
    item.addEventListener('mousedown', (event) => event.preventDefault());
    item.addEventListener('click', (event) => {
      event.preventDefault();
      choose(way.as);
    });
    return item;
  };

  const draw = (state: EditorState, was: Shown | null) => {
    const shown = key.getState(state) ?? null;
    if (shown === was && !box.hidden === Boolean(shown)) return;
    box.hidden = shown === null;
    if (!shown) return;
    const head = document.createElement('div');
    head.className = 'paste-as-head';
    head.textContent = shown.is === 'address' ? 'Bookmark' : 'Paste as';
    const parts: HTMLElement[] = [head];
    offered = shown.is === 'ways' ? WAYS.map((way) => way.as) : shown.is === 'said' ? shown.ways : [];
    if (shown.is === 'asking') {
      const asked = document.createElement('p');
      asked.className = 'paste-as-said paste-as-asking faint';
      asked.textContent = 'Asking the page whether it may be shown here…';
      parts.push(asked);
    }
    if (shown.is === 'said' || (shown.is === 'address' && shown.said)) {
      const said = document.createElement('p');
      said.className = 'paste-as-said';
      said.textContent = shown.said;
      parts.push(said);
    }
    if (shown.is === 'address') {
      const input = document.createElement('input');
      input.type = 'url';
      input.setAttribute('aria-label', 'Address');
      input.placeholder = 'Paste or type an address, https://…';
      input.addEventListener('keydown', (event) => {
        if (event.key === 'Escape') {
          event.preventDefault();
          show(null);
          view?.focus();
        } else if (event.key === 'Enter') {
          event.preventDefault();
          const url = input.value.trim();
          const v = view;
          const at = key.getState(v!.state)?.at ?? -1;
          if (!v || !blockAt(v.state, at, '')) return show(null);
          if (!isAddress(url)) return show({ at, url: '', is: 'address', said: `“${url}” is no address of a page on the web: it begins http:// or https://.` });
          // The line holds the address first, and is then made the bookmark, as a paste of it would be.
          v.dispatch(v.state.tr.insertText(url, at + 1).setMeta(key, null));
          make(at, 'bookmark', url);
        }
      });
      parts.push(input);
      queueMicrotask(() => input.focus());
    }
    chosen = 0;
    parts.push(...offered.map((as, nth) => itemOf(WAYS.find((way) => way.as === as)!, nth)));
    box.replaceChildren(...parts);
    mark();
    place(shown);
  };

  /** At the caret, under the line, kept within the page across. */
  const place = (shown: Shown) => {
    const v = view;
    if (!v) return;
    const node = v.state.doc.resolve(shown.at).nodeAfter;
    const end = node ? shown.at + node.nodeSize - 1 : shown.at;
    const at = v.coordsAtPos(Math.max(0, Math.min(end, v.state.doc.content.size)));
    const within = host.getBoundingClientRect();
    const wide = box.offsetWidth;
    const left = Math.max(8, Math.min(at.left - within.left - 12, host.clientWidth - wide - 8));
    box.style.left = `${left}px`;
    box.style.top = `${at.bottom - within.top + host.scrollTop + 6}px`;
  };

  // A press anywhere else puts the menu away, the address left as it is.
  const away = (event: MouseEvent) => {
    if (!view || box.hidden || box.contains(event.target as Node)) return;
    show(null);
  };
  document.addEventListener('mousedown', away, true);

  return new Plugin<Shown | null>({
    key,
    state: {
      init: () => null,
      apply(tr, was) {
        const asked = tr.getMeta(key) as Shown | null | undefined;
        if (asked !== undefined) return asked;
        if (!was) return was;
        const at = tr.mapping.mapResult(was.at, 1);
        if (at.deleted) return null;
        // The caret gone from the line puts the menu away, unless an address is being typed for it.
        const { $from } = tr.selection;
        const node = tr.doc.resolve(at.pos).nodeAfter;
        if (was.is !== 'address' && was.is !== 'asking' && (!node || $from.pos < at.pos || $from.pos > at.pos + node.nodeSize)) return null;
        return at.pos === was.at ? was : { ...was, at: at.pos };
      },
    },
    view: (editor) => {
      view = editor;
      doings.set(editor, { make, address: (at) => show({ at, url: '', is: 'address', said: null }) });
      return {
        update: (now, before) => draw(now.state, key.getState(before) ?? null),
        destroy: () => {
          document.removeEventListener('mousedown', away, true);
          doings.delete(editor);
          box.remove();
          view = null;
        },
      };
    },
    props: {
      handlePaste(editor, event) {
        const text = event.clipboardData?.getData('text/plain').trim() ?? '';
        const { $from, empty } = editor.state.selection;
        if (!empty || !isAddress(text) || $from.depth !== 1 || $from.parent.type !== nodes.paragraph || $from.parent.content.size > 0) return false;
        const at = $from.before();
        editor.dispatch(editor.state.tr.insertText(text).setMeta(key, { at, url: text, is: 'ways' }).scrollIntoView());
        return true;
      },
      handleKeyDown(editor, event) {
        const shown = key.getState(editor.state);
        if (!shown || shown.is === 'address') return false;
        if (offered.length && (event.key === 'ArrowDown' || event.key === 'ArrowUp')) {
          chosen = (chosen + (event.key === 'ArrowDown' ? 1 : offered.length - 1)) % offered.length;
          mark();
          return true;
        }
        if (offered.length && (event.key === 'Enter' || event.key === 'Tab')) {
          choose(offered[chosen]!);
          return true;
        }
        if (event.key === 'Escape') {
          show(null);
          return true;
        }
        // Any other key leaves the address as it is, and does what it does.
        if (!['Shift', 'Control', 'Alt', 'Meta'].includes(event.key)) show(null);
        return false;
      },
    },
  });
}
