// Where each question's block of a page stands, and a page's words read with its answers (card 1237, card 1290): what
// of `decide.ts` reads a whole page, by the editor's parser. It came out of `decide.ts` (card 1321) so that what draws a
// page's words fetches the parser only where a page has a question or a tabs block (`placedsoon.ts`), and the editor
// has it with its own code (`write/prosemirror.ts`): it was in the client's first script.

import type { Node as Doc } from 'prosemirror-model';
import { blockOf, DRAWN, isDecide } from './decide.ts';
import type { Decide } from './decide.ts';
import { parsed } from './write/markdown.ts';

/** `id`, or `id-2`, `id-3`… where the page has a block of it already. */
function unique(id: string, taken: Set<string>): string {
  if (!taken.has(id)) return id;
  for (let nth = 2; ; nth += 1) if (!taken.has(`${id}-${nth}`)) return `${id}-${nth}`;
}

/**
 * Every question's block of a document, in the order they stand, each with where it is. Its question is the words of
 * the block of text just above it; a block of code or a rule there leaves it none. A block in a tab of a tabs block
 * (card 1275) is the page's as any other, read in its tab: it is where its tabs block is, `within` it the how manyth
 * of its blocks it is; tabs inside a tab are no tabs, and nothing in them is read. A tabs block typed in place (card
 * 1486, a `layout_block` of tabs) holds its blocks in its tabs, each where it stands too (`at`); one that is a block of
 * code is read from its text.
 */
export function decidesIn(doc: Doc, most?: number): { pos: number; block: Decide; within?: number; at?: number }[] {
  const found: { pos: number; block: Decide; within?: number; at?: number }[] = [];
  const taken = new Set<string>();
  let above = '';
  // `offset` is where the node walked stands in `doc`, for a tabs block typed in place: its blocks' own places.
  const walk = (node: Doc, tabs: number | null, offset: number | null) =>
    node.descendants((child, pos) => {
      if (child.type.name === 'layout_block' && isTabsParams(child.attrs.params)) {
        if (tabs !== null) return false;
        above = '';
        walk(child, pos, pos + 1);
        above = '';
        return false;
      }
      // A tab typed in place begins at its heading, which is the words above its first block, as it is in its text.
      if (child.type.name === 'layout_part' && tabs !== null) {
        above = wordsOf(parsed(String(child.attrs.tab ?? '')).textContent);
        return true;
      }
      if (child.type.name === 'code_block') {
        if (isDecide(child.attrs.params)) {
          const block = blockOf(child.textContent, above, most);
          block.id = unique(block.id, taken);
          taken.add(block.id);
          const at = tabs === null ? pos : offset === null ? undefined : offset + pos;
          found.push(tabs === null ? { pos, block, at: pos } : { pos: tabs, block, within: found.filter((one) => one.pos === tabs && one.within !== undefined).length, ...(at === undefined ? {} : { at }) });
        } else if (tabs === null && isTabsParams(child.attrs.params)) {
          above = '';
          walk(parsed(child.textContent), pos, null);
        }
        above = '';
        return false;
      }
      if (child.isTextblock) {
        above = wordsOf(child.textContent);
        return false;
      }
      if (child.isLeaf) above = '';
      return true;
    });
  walk(doc, null, null);
  return found;
}

/** A block's words, one space between each. */
const wordsOf = (text: string): string => text.split(/\s+/).filter((word) => word.length > 0).join(' ');

/** Whether a block of code is a tabs block, by the first word after its fence (`tabsblock.ts`). */
const isTabsParams = (params: unknown): boolean => typeof params === 'string' && (params.trim().split(/\s+/)[0] ?? '').toLowerCase() === 'tabs';

/**
 * The text a tabs block at `pos` of `doc` is drawn from in the editor: each of its question's blocks, in the order
 * they stand, as `drawnText` has it (read in its page, its question and its id), so that a question in a tab is
 * answered there as any other. A block it cannot be sure of, as one in a quotation, leaves the text as it is.
 */
export function tabsDrawnText(doc: Doc, pos: number, text: string): string {
  const placed = decidesIn(doc).filter((one) => one.pos === pos && one.within !== undefined);
  if (placed.length === 0) return text;
  const lines = text.split('\n');
  const at: [number, number][] = [];
  for (let line = 0; line < lines.length; line += 1) {
    const open = /^ {0,3}(`{3,}|~{3,})(.*)$/.exec(lines[line]!);
    if (!open) continue;
    const mark = open[1]!;
    let end = line + 1;
    while (end < lines.length && !new RegExp(`^ {0,3}${mark[0] === '`' ? '`' : '~'}{${mark.length},}\\s*$`).test(lines[end]!)) end += 1;
    if (isDecide(open[2]!.trim())) at.push([line, end]);
    line = end;
  }
  if (at.length !== placed.length) return text;
  for (let nth = at.length - 1; nth >= 0; nth -= 1) {
    const [from, to] = at[nth]!;
    lines.splice(from + 1, to - from - 1, JSON.stringify({ [DRAWN]: placed[nth]!.block }));
  }
  return lines.join('\n');
}

/** The block at `pos` of `doc`, as `decidesIn` reads it (one in a tab typed in place too): what the editor draws it from (`DRAWN`). */
export function drawnText(doc: Doc, pos: number, text: string): string {
  const block = decidesIn(doc).find((one) => one.at === pos)?.block ?? blockOf(text, '');
  return JSON.stringify({ [DRAWN]: block });
}

/**
 * A page's words as they are read, not written (card 1290): each question's block of it read in its page, as the
 * editor draws it (`drawnText`, and `tabsDrawnText` for a tabs block's), so that whoever only reads the page sees its
 * answers and the comments and replies under each question. Its fences of `decide` and `tabs` are matched in order
 * with the blocks of code of the page that say so; where they cannot be (one in a quotation), it is left as written
 * and the blocks are drawn from their words alone, as before.
 */
export function readPlaced(markdown: string): string {
  if (!/(`{3,}|~{3,})\s*(decide|tabs)/i.test(markdown)) return markdown;
  const doc = parsed(markdown);
  // A tabs block typed in place (card 1486) is read from its lines, as one of code is from its text.
  const blocks: { pos: number; tabs: boolean; text: string | null }[] = [];
  doc.descendants((child, pos) => {
    if (child.type.name === 'layout_block' && isTabsParams(child.attrs.params)) {
      blocks.push({ pos, tabs: true, text: null });
      return false;
    }
    if (child.type.name !== 'code_block') return true;
    if (isDecide(child.attrs.params) || isTabsParams(child.attrs.params)) blocks.push({ pos, tabs: isTabsParams(child.attrs.params), text: child.textContent });
    return false;
  });
  const lines = markdown.split('\n');
  const at: { from: number; to: number; inset: string }[] = [];
  for (let line = 0; line < lines.length; line += 1) {
    const open = /^(\s*)(`{3,}|~{3,})(.*)$/.exec(lines[line]!);
    if (!open) continue;
    const mark = open[2]!;
    if (mark[0] === '`' && open[3]!.includes('`')) continue;
    let end = line + 1;
    while (end < lines.length && !new RegExp(`^\\s*${mark[0] === '`' ? '`' : '~'}{${mark.length},}\\s*$`).test(lines[end]!)) end += 1;
    const info = open[3]!.trim();
    if (isDecide(info) || isTabsParams(info)) at.push({ from: line, to: end, inset: open[1]! });
    line = end;
  }
  if (at.length !== blocks.length) return markdown;
  for (let nth = at.length - 1; nth >= 0; nth -= 1) {
    const { from, to, inset } = at[nth]!;
    const block = blocks[nth]!;
    const text = block.text ?? lines.slice(from + 1, to).map((one) => one.slice(inset.length)).join('\n');
    const placed = block.tabs ? tabsDrawnText(doc, block.pos, text) : drawnText(doc, block.pos, text);
    if (placed === text) continue;
    // A tabs block keeps its lines, its questions read in it; a question's block is one line of what it is read as.
    lines.splice(from + 1, to - from - 1, ...placed.split('\n').map((one) => (one ? `${inset}${one}` : one)));
  }
  return lines.join('\n');
}
