// The editor's layout blocks by their ids (card 1221): what the Design panel
// finds a block by in the document, whether the block is drawn or its text
// is shown (Edit as text), as the document changes under it by its own
// edits and by others' (live editing), since an id is the block's own text
// (`blockids.ts`) and never where it stands.
//
// Each block of code that holds layout blocks wears the ids its text says
// (`data-block-text`, the block's own first, those inside it after), so
// that a block shown as its text is found where it is, as a drawn one is
// by its `data-block` (`layoutdrawn.ts`); and the one chosen (`chosenblock.ts`)
// wears `data-chosen` there too. Both are decorations: nothing is written
// into the page by them, and what is saved is the text byte for byte.

import type { Node as Doc } from 'prosemirror-model';
import { Plugin, PluginKey } from 'prosemirror-state';
import type { EditorState, Transaction } from 'prosemirror-state';
import { Decoration, DecorationSet } from 'prosemirror-view';
import { newBlockId, withBlockId } from '../blockids.ts';
import { chosenBlock, NAME_ASKED } from '../chosenblock.ts';
import { laidBlocks } from '../laidblocks.ts';
import type { LaidBlock } from '../laidblocks.ts';
import { fenced, isLayoutLanguage } from '../layouts.ts';
import { TABS } from '../tabsblock.ts';
import { blockKeyed, sayChanged } from './blockkeyed.ts';
import { drawingAt } from './drawn.ts';
import { laidAt } from './laidview.ts';
import { serializer } from './markdown.ts';

/** A typed block's whole text, as it is written whole: what its ids and the blocks inside it are read from. */
const laidText = (node: Doc): string => serializer.serialize(node.type.schema.node('doc', null, [node]));

/** A layout block of the editor's document: as the page's text lists it, and where the block of code it is in begins. */
export type EditorBlock = LaidBlock & { pos: number };

/** The language of a block of code of the document, in small letters, where it says one. */
const langOf = (node: Doc): string | null => (node.type.name === 'code_block' && typeof node.attrs.params === 'string' ? (node.attrs.params.trim().split(/\s+/)[0] ?? '').toLowerCase() || null : null);

/** The layout blocks of the document, in the order they stand, as `laidBlocks` lists those of its text. */
export function editorBlocks(doc: Doc): EditorBlock[] {
  const found: EditorBlock[] = [];
  doc.descendants((node, pos) => {
    // A typed block (`laidview.ts`) is read as its text is, with those inside it.
    const typed = node.type.name === 'layout_block';
    if (node.type.name !== 'code_block' && !typed) return true;
    const lang = typed ? null : langOf(node);
    if (!typed && (lang === null || !(isLayoutLanguage(lang) || lang === TABS))) return false;
    const base = found.length;
    for (const block of laidBlocks(typed ? laidText(node) : fenced(lang!, node.textContent))) {
      const { again: _again, ...one } = block;
      const again = one.id !== null && found.some((other) => other.id === one.id);
      found.push({ ...one, in: one.in === null ? null : base + one.in, pos, ...(again ? { again: true as const } : {}) });
    }
    return false;
  });
  return found;
}

/** Where the block of code holding the block `id` begins: the first that says it. */
export function editorBlockAt(doc: Doc, id: string): number | null {
  return editorBlocks(doc).find((block) => block.id === id)?.pos ?? null;
}

/**
 * The id of the layout block of code at `pos`, and, where it says none, the change that gives it one (`id: <new>` as
 * its first line, an id no block of the page has): what the panel does to a block it chooses that has none.
 */
export function namedAt(state: EditorState, pos: number, random?: () => number): { id: string; tr: Transaction | null } | null {
  const node = state.doc.nodeAt(pos);
  // A typed block says its id among its keys, which the editor keeps on it: the line is put first there.
  // A tabs block typed in place (card 1486) is no layout block, and takes no id: its first is one inside it.
  if (node?.type.name === 'layout_block' && /^\s*tabs\b/i.test(String(node.attrs.params ?? ''))) return null;
  if (node?.type.name === 'layout_block') {
    const own = laidBlocks(laidText(node))[0];
    if (!own || own.wrong) return null;
    if (own.id !== null) return { id: own.id, tr: null };
    const id = newBlockId(editorBlocks(state.doc).flatMap((block) => (block.id === null ? [] : [block.id])), random);
    return { id, tr: state.tr.setNodeMarkup(pos, null, { ...node.attrs, keys: withBlockId(String(node.attrs.keys ?? ''), id) }) };
  }
  const lang = node ? langOf(node) : null;
  if (!node || lang === null || !isLayoutLanguage(lang)) return null;
  const own = laidBlocks(fenced(lang, node.textContent))[0];
  if (!own || own.wrong) return null;
  if (own.id !== null) return { id: own.id, tr: null };
  const id = newBlockId(
    editorBlocks(state.doc).flatMap((block) => (block.id === null ? [] : [block.id])),
    random,
  );
  const text = node.textContent;
  const said = withBlockId(text, id);
  return { id, tr: state.tr.insertText(said.slice(0, said.length - text.length), pos + 1) };
}

const key = new PluginKey<DecorationSet>('blocks by id');

/** The decorations: each block of code that holds layout blocks with the ids it says, and the one chosen marked. */
function marksOf(doc: Doc, chosen: string | null): DecorationSet {
  const marks: Decoration[] = [];
  const blocks = editorBlocks(doc);
  const chosenAt = chosen === null ? null : (blocks.find((block) => block.id === chosen)?.pos ?? null);
  for (const pos of new Set(blocks.map((block) => block.pos))) {
    const ids = blocks.filter((block) => block.pos === pos && block.id !== null && !block.again).map((block) => block.id!);
    const node = doc.nodeAt(pos)!;
    // A typed block wears its id where it is drawn (`laidview.ts`), as a drawn one does.
    if (node.type.name === 'layout_block') continue;
    if (ids.length === 0) continue;
    marks.push(Decoration.node(pos, pos + node.nodeSize, { 'data-block-text': ids.join(' '), ...(chosenAt === pos ? { 'data-chosen': '' } : {}) }));
  }
  return DecorationSet.create(doc, marks);
}

/** The plugin, for the page `page`: whose chosen block it marks where it is shown as its text. */
export function blocksById(page: string | null): Plugin<DecorationSet> {
  const chosenHere = () => (page !== null && chosenBlock.value?.page === page ? chosenBlock.value.id : null);
  return new Plugin<DecorationSet>({
    key,
    state: {
      init: (_config, state) => marksOf(state.doc, chosenHere()),
      apply: (tr, was, _old, state) => (tr.docChanged || tr.getMeta(key) ? marksOf(state.doc, chosenHere()) : was),
    },
    props: { decorations: (state) => key.getState(state) ?? null },
    view: (editor) => {
      // Chosen anew (by the panel), the marks are drawn again, recorded in no history.
      let first = true;
      const stop = chosenBlock.subscribe(() => {
        if (first) return void (first = false);
        if (!editor.isDestroyed) editor.dispatch(editor.state.tr.setMeta(key, true).setMeta('addToHistory', false));
      });
      // A block drawn here asked for its id by the Design panel (`askBlockNamed`): its own, or one written into its text,
      // a change of the page as any is, where the page may be written.
      const named = (event: Event) => {
        const target = event.target as Element | null;
        const host = target?.closest<HTMLElement>('.writer-drawn');
        const laid = target?.closest<HTMLElement>('.writer-laid');
        const at = host && editor.dom.contains(host) ? drawingAt(host) : laid && editor.dom.contains(laid) ? laidAt(laid) : undefined;
        if (at === undefined || !editor.editable) return;
        const found = namedAt(editor.state, at);
        if (!found) return;
        if (found.tr) editor.dispatch(found.tr);
        (event as CustomEvent<{ id: string | null }>).detail.id = found.id;
      };
      editor.dom.addEventListener(NAME_ASKED, named);
      // The Design panel's keys and blocks, made here as changes of the page (`blockkeyed.ts`).
      const unkey = blockKeyed(editor, page);
      return {
        update: (_view, was) => {
          if (!was.doc.eq(editor.state.doc)) sayChanged(page);
        },
        destroy: () => {
          stop();
          unkey();
          editor.dom.removeEventListener(NAME_ASKED, named);
        },
      };
    },
  });
}
