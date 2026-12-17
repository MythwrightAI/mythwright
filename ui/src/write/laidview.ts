// A typed layout block in the editor (card 1221, `laidread.ts`): drawn as
// the page draws it (`layoutdrawn.ts`: a section on its colour, columns side
// by side, cards in a grid, with the same classes, so that a page drawn as a
// web page and its previews draw it so here too), with its words typed in
// place, live with others as any words of the page are. Its keys are not
// shown: the Design panel changes them. A tabs block is drawn as its row of
// tabs over its tabs' words, one tab shown (`tabsview.ts`, card 1486).
//
// What typing in place cannot show (a key, a line of its own between two
// columns, a block that should be one no more) is changed with Edit as
// text, at its top right as a drawn block's is (`drawn.ts`), and in the menu
// of its grip; a tabs block has it in that menu alone, its tabs being changed
// where they stand (`tabsrow.ts`, card 1529). It shows its text, as it is
// written, in a box of its own, with Done and Cancel. Done changes the
// block to what the box says, as one change of the page (so undone, saved
// and sent to others as one), and only where it says something else;
// what no longer reads as a typed block is drawn as a drawn block is.

import type { Node } from 'prosemirror-model';
import type { EditorView, NodeView } from 'prosemirror-view';
import { namedOf } from '../blockids.ts';
import { chosenBlock } from '../chosenblock.ts';
import { laidBlocks } from '../laidblocks.ts';
import type { Styled } from '../blockstyles.ts';
import { fenced, headOf } from '../layouts.ts';
import { fenceFor, langOf } from '../laidframe.ts';
import { keysWorn, tokenVariable } from '../layoutdrawn.ts';
import { layoutWritten, parted } from './laidwrite.ts';
import { tabPanel, tabsDrawn } from './tabsview.ts';
import { parsed, partWritten } from './markdown.ts';

/** Where each typed block drawn begins in its editor now, by the element it is drawn as (`.laid`). */
const placed = new WeakMap<Element, () => number | undefined>();

/** What shows each typed block's text, by the element it is drawn as. */
const texts = new WeakMap<Element, () => void>();

/** What shows the text of the typed block drawn as `dom`, to change it; nothing where it is none. */
export const laidText = (dom: unknown): (() => void) | null => (dom instanceof Element ? (texts.get(dom) ?? null) : null);

/** Where the typed block drawn at `laid` (or anything in it) begins in its editor; nothing for none. */
export function laidAt(inside: Element): number | undefined {
  const laid = inside.closest('.writer-laid');
  return laid ? placed.get(laid)?.() : undefined;
}

/** What a typed block holds, as Edit as text shows it: its keys, then its parts and the lines between them, as written whole. */
export function textInside(node: Node): string {
  const whole = layoutWritten(node, (part) => partWritten(part, parted(node)));
  return whole.slice(whole.indexOf('\n') + 1, whole.lastIndexOf('\n'));
}

/** The class each part is drawn with, as the page draws a part of its block (`layoutdrawn.ts`). */
const PART_CLASS: Record<string, string> = { section: 'laid-section-inner', columns: 'laid-column', cards: 'laid-card' };

/** A part of a typed block: drawn as a column, a card or a section's inside is. */
export function laidPartView(node: Node, view: EditorView, getPos: () => number | undefined): NodeView {
  const dom = document.createElement('div');
  let lang = 'columns';
  try {
    const at = getPos();
    if (at !== undefined) lang = langOf(String(view.state.doc.resolve(at).parent.attrs.params ?? ''));
  } catch {
    // Drawn where its block is not yet known: as a column.
  }
  // A tab of a tabs block (card 1486): a panel of its row, shown or hidden by it (`tabsview.ts`).
  if (lang === 'tabs') return tabPanel(node);
  dom.className = PART_CLASS[lang] ?? 'laid-column';
  return { dom, contentDOM: dom };
}

/**
 * A typed block: what it holds drawn where it is typed in, and its Edit as text, which shows what `written` says the
 * block at a place is written as in the page's text (else as it would be written whole).
 */
export function laidBlockView(first: Node, view: EditorView, getPos: () => number | undefined, written?: (pos: number) => string | null, page: string | null = null): NodeView {
  let node = first;
  const lang = langOf(String(node.attrs.params ?? ''));
  const dom = document.createElement('div');
  dom.className = 'writer-laid';
  // A tabs block (card 1486) is its row of tabs over its tabs' words (`tabsview.ts`).
  const tabs = lang === 'tabs' ? tabsDrawn(node, view, getPos, page) : null;
  if (tabs) dom.classList.add('writer-tabs');
  const body = tabs?.block ?? document.createElement(lang === 'section' ? 'section' : 'div');
  const edit = document.createElement('button');
  edit.type = 'button';
  edit.className = 'writer-drawn-edit writer-laid-edit';
  edit.contentEditable = 'false';
  edit.textContent = 'Edit as text';
  edit.title = "Show the block's text to change it: its keys, and the lines between its parts";
  if (tabs) dom.append(body);
  else dom.append(edit, body);
  placed.set(dom, getPos);
  let panel: HTMLElement | null = null;
  // Shown as its text, the text wears the ids it says, and is outlined where the panel chose one of them, as a drawn
  // block's text is (`blockmarked.ts`); drawn, the block wears its own (`data-block`), outlined by the page.
  let ids: string[] = [];
  const outline = () => {
    const chosen = chosenBlock.value;
    panel?.toggleAttribute('data-chosen', chosen !== null && page !== null && chosen.page === page && ids.includes(chosen.id));
  };
  const stop = chosenBlock.subscribe(outline);

  // The custom properties its keys set, as the page draws them (`layoutdrawn.ts`): taken off again as its keys change.
  let worn: string[] = [];
  const mark = () => {
    if (tabs) return tabs.draw(node);
    body.className = `laid laid-${lang}`;
    body.dataset.layout = lang;
    const keys = String(node.attrs.keys ?? '');
    const named = namedOf(keys);
    const id = 'wrong' in named ? null : named.id;
    if (id) body.dataset.block = id;
    else delete body.dataset.block;
    if (lang === 'columns') body.dataset.count = String(node.childCount);
    const read = headOf(lang as Styled, 'wrong' in named ? keys : named.rest).keys;
    const background = read.find((one) => one.key === 'background' && one.wrong === undefined)?.value;
    if (background) body.dataset.background = background;
    else delete body.dataset.background;
    const marks = keysWorn(read, tokenVariable);
    if (marks['data-keys']) body.dataset.keys = marks['data-keys'];
    else delete body.dataset.keys;
    for (const prop of worn) body.style.removeProperty(prop);
    worn = Object.keys(marks.style ?? {});
    for (const [prop, value] of Object.entries(marks.style ?? {})) body.style.setProperty(prop, value);
    edit.hidden = !view.editable;
  };

  const shut = (refocus: boolean) => {
    panel?.remove();
    panel = null;
    dom.classList.remove('as-text');
    if (refocus) view.focus();
  };

  const open = () => {
    if (panel || !view.editable) return;
    const at = getPos();
    const kept = at === undefined ? null : (written?.(at) ?? null);
    const was = kept !== null && kept.includes('\n') ? kept.slice(kept.indexOf('\n') + 1, kept.lastIndexOf('\n')) : textInside(node);
    const box = document.createElement('div');
    box.className = 'writer-laid-text';
    box.contentEditable = 'false';
    const area = document.createElement('textarea');
    area.className = 'writer-laid-area';
    area.value = was;
    area.textContent = was;
    area.rows = Math.min(24, was.split('\n').length + 1);
    area.spellcheck = false;
    area.setAttribute('aria-label', lang === 'tabs' ? "The tabs' text" : `The ${lang}'s text`);
    const done = document.createElement('button');
    done.type = 'button';
    done.className = 'writer-drawn-done';
    done.textContent = 'Done';
    const cancel = document.createElement('button');
    cancel.type = 'button';
    cancel.className = 'writer-drawn-done';
    cancel.textContent = 'Cancel';
    const row = document.createElement('div');
    row.className = 'writer-laid-text-row';
    const said = document.createElement('span');
    said.className = 'faint';
    said.textContent = 'Its text, as it is written in the page';
    row.append(said, cancel, done);
    box.append(row, area);
    const apply = () => {
      const now = area.value;
      const at = getPos();
      const here = at === undefined ? null : view.state.doc.nodeAt(at);
      shut(true);
      if (now === was || at === undefined || !here) return;
      const fence = fenceFor(String(here.attrs.fence || '```'), now);
      const made = parsed(`${fence}${String(here.attrs.params ?? '')}\n${now}\n${fence}\n`).content;
      view.dispatch(view.state.tr.replaceWith(at, at + here.nodeSize, made).scrollIntoView());
    };
    done.addEventListener('click', apply);
    cancel.addEventListener('click', () => shut(true));
    area.addEventListener('keydown', (event) => {
      if (event.key === 'Escape') {
        event.preventDefault();
        event.stopPropagation();
        shut(true);
      } else if (event.key === 'Enter' && (event.ctrlKey || event.metaKey)) {
        event.preventDefault();
        apply();
      }
    });
    panel = box;
    ids = laidBlocks(fenced(lang, was)).flatMap((block) => (block.id === null || block.again ? [] : [block.id]));
    if (ids.length) box.dataset.blockText = ids.join(' ');
    outline();
    dom.classList.add('as-text');
    dom.append(box);
    area.focus();
  };
  texts.set(dom, open);
  edit.addEventListener('mousedown', (event) => event.preventDefault());
  edit.addEventListener('click', (event) => {
    event.preventDefault();
    open();
  });
  mark();

  return {
    dom,
    contentDOM: tabs?.panels ?? body,
    update(next) {
      if (next.type !== node.type || langOf(String(next.attrs.params ?? '')) !== lang) return false;
      node = next;
      mark();
      return true;
    },
    // Its own buttons and text box are its own; a mark put on it by the panel (`data-chosen`) changes nothing written.
    stopEvent: (event) => edit.contains(event.target as globalThis.Node) || (panel?.contains(event.target as globalThis.Node) ?? false) || (tabs?.top.contains(event.target as globalThis.Node) ?? false),
    ignoreMutation: (mutation) => {
      const target = mutation.target as globalThis.Node;
      if (edit.contains(target) || panel?.contains(target) || tabs?.top.contains(target)) return true;
      // The row's block holds its row and the tabs' words: only the words are the editor's.
      if (tabs && target === body) return mutation.type !== 'selection';
      // Its own element holds its button, its text box and what it holds: only what it holds is the editor's.
      if (target === dom && mutation.type !== 'selection') return true;
      return mutation.type === 'attributes' && target === body;
    },
    destroy: () => {
      stop();
      tabs?.destroy();
      shut(false);
    },
  };
}
