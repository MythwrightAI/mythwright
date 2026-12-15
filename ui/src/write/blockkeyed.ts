// The Design panel's changes of a page's blocks, made in the page's editor
// (card 1221, the page builder's P5): a key of the chosen block's style set
// or taken out, and a block of the library put on the page. Each is a change
// of the page as typing is (saved, sent live to whoever else has it open,
// undone as one), made where the page is written, so that the panel never
// writes the page's text beside the editor.
//
// The panel asks by an event on the document naming the page
// (`askBlockKey`, `askBlockPut`); the editor of that page that may be
// written hears it (`blockKeyed`, from `blockmarked.ts`), and says it was
// done. A typed block (`laidview.ts`) keeps its keys on itself (`keys`),
// changed as its id is (`namedAt`); one that stays a block of code is
// changed in its text. Either way only the line of that key changes
// (`withKey`). What the editor holds now is said by `blockTextNow`, and each
// change of it by `editorChanged`, so that the panel shows what is so before
// the page is saved.

import type { Node as Doc } from 'prosemirror-model';
import { Selection } from 'prosemirror-state';
import type { EditorView } from 'prosemirror-view';
import { withKey } from '../blockstyles.ts';
import { laidBlocks } from '../laidblocks.ts';
import { fenced, isLayoutLanguage } from '../layouts.ts';
import { parsed, serializer } from './markdown.ts';

import { editorChanged, KEY_ASKED, PUT_ASKED, TEXT_ASKED } from './blockasked.ts';
import type { Asked } from './blockasked.ts';
// The asking is `blockasked.ts`'s, which the panel takes without the editor's code (card 1321); offered here as it was.
export { askBlockKey, askBlockPut, blockTextNow, editorChanged, KEY_ASKED, PUT_ASKED, TEXT_ASKED } from './blockasked.ts';

/** A block of code's language, in small letters. */
const langOf = (node: Doc): string => (typeof node.attrs.params === 'string' ? (node.attrs.params.trim().split(/\s+/)[0] ?? '').toLowerCase() : '');

/** A block's whole text as the page writes it. */
const wholeText = (node: Doc): string => (node.type.name === 'layout_block' ? serializer.serialize(node.type.schema.node('doc', null, [node])).replace(/\n$/, '') : fenced(langOf(node), node.textContent));

/** Where the block that says `id` as its own is in `doc`, a typed one or a block of code in a layout's language, the first that says it. */
export function blockNodeAt(doc: Doc, id: string): number | null {
  let found: number | null = null;
  doc.descendants((node, pos) => {
    if (found !== null) return false;
    const typed = node.type.name === 'layout_block';
    // A tabs block typed in place (card 1486) is no layout block: the blocks in its tabs are each their own.
    if (typed && langOf(node) === 'tabs') return true;
    if (!typed && !(node.type.name === 'code_block' && isLayoutLanguage(langOf(node)))) return true;
    if (laidBlocks(wholeText(node))[0]?.id === id) found = pos;
    return typed;
  });
  return found;
}

/** The block `id`'s whole text as the editor holds it now; nothing where it holds none. */
export function textIn(doc: Doc, id: string): string | null {
  const at = blockNodeAt(doc, id);
  return at === null ? null : wholeText(doc.nodeAt(at)!);
}

/** The change that has the block at `pos` say `value` for `key` (nothing: take it out); none where it says it already. */
export function keyChange(view: EditorView, pos: number, key: string, value: string | null) {
  const { state } = view;
  const node = state.doc.nodeAt(pos)!;
  if (node.type.name === 'layout_block') {
    const keys = String(node.attrs.keys ?? '');
    const now = withKey(keys, key, value);
    return now === keys ? null : state.tr.setNodeMarkup(pos, null, { ...node.attrs, keys: now });
  }
  const text = node.textContent;
  const now = withKey(text, key, value);
  return now === text ? null : state.tr.replaceWith(pos + 1, pos + node.nodeSize - 1, now === '' ? [] : state.schema.text(now));
}

/** Where what is put goes: after the block `after` where it is in the page, else after the block the caret is in at the page's top. */
function placeFor(view: EditorView, after: string | null): number {
  const { doc, selection } = view.state;
  const at = after === null ? null : blockNodeAt(doc, after);
  if (at !== null) {
    const $at = doc.resolve(at);
    // A block inside a typed one is put after the one at the page's top, so that what is put is the page's own.
    return $at.depth === 0 ? at + doc.nodeAt(at)!.nodeSize : $at.after(1);
  }
  return selection.$from.depth === 0 ? selection.from : selection.$from.after(1);
}

/** What the editor of `page` does when the panel asks it: from the plugin's view (`blockmarked.ts`); what takes it away again. */
export function blockKeyed(view: EditorView, page: string | null): () => void {
  const mine = (event: Event): Asked<unknown> | null => {
    const detail = (event as CustomEvent<Asked<unknown>>).detail;
    return page !== null && detail.page === page && !detail.done && !view.isDestroyed ? detail : null;
  };
  const keyed = (event: Event) => {
    const asked = mine(event) as (Asked<never> & { id: string; key: string; value: string | null }) | null;
    if (!asked || !view.editable) return;
    const at = blockNodeAt(view.state.doc, asked.id);
    if (at === null) return;
    const tr = keyChange(view, at, asked.key, asked.value);
    if (tr) view.dispatch(tr);
    asked.done = true;
  };
  const put = (event: Event) => {
    const asked = mine(event) as (Asked<never> & { text: string; after: string | null }) | null;
    if (!asked || !view.editable) return;
    const place = placeFor(view, asked.after);
    const made = parsed(asked.text).content;
    const tr = view.state.tr.insert(place, made);
    view.dispatch(tr.setSelection(Selection.near(tr.doc.resolve(Math.min(tr.doc.content.size, place + made.size)))).scrollIntoView());
    asked.done = true;
  };
  const text = (event: Event) => {
    const asked = mine(event) as Asked<string | null> & { id: string };
    if (!asked) return;
    asked.said = textIn(view.state.doc, asked.id);
    asked.done = asked.said !== null;
  };
  document.addEventListener(KEY_ASKED, keyed);
  document.addEventListener(PUT_ASKED, put);
  document.addEventListener(TEXT_ASKED, text);
  return () => {
    document.removeEventListener(KEY_ASKED, keyed);
    document.removeEventListener(PUT_ASKED, put);
    document.removeEventListener(TEXT_ASKED, text);
  };
}

/** Says the editor of `page` changed its words (the plugin's view, as each change is made). */
export function sayChanged(page: string | null): void {
  if (page !== null) editorChanged.value = { ...editorChanged.value, [page]: (editorChanged.value[page] ?? 0) + 1 };
}
