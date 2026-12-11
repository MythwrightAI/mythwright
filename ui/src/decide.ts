// A page's questions answered where they are written (card 1237): a `decide`
// block of a page, as the daemon reads it (`kernel::topics::decide`), held to
// the same cases (`decidecases.json`): its choices, split by `|` or one a
// line, two to four; `name:`, `asks:` and `who:`; the question it stands
// under, which is the text of the block just above it as the page reads it;
// and the id it is known by, its name or its question written small, made
// unique on the page by `-2`, `-3` in the order the blocks stand.
//
// What is answered is kept beside the page by the daemon and read here
// (`decided.ts`); nothing of it is ever written into the page.

import type { Node as Doc } from 'prosemirror-model';
import { parsed } from './write/markdown.ts';

export const DECIDE = 'decide';
export const FEWEST = 2;
export const MOST = 4;
export const LONGEST_CHOICE = 80;
export const LONGEST_NAME = 40;
export const LONGEST_COMMENT = 2000;
export const ID_WORDS = 8;
export const WHO = ['people', 'agents', 'anyone'] as const;

/** A `decide` block as it is written. */
export interface Decide {
  id: string;
  question: string;
  choices: string[];
  asks: string[];
  who: string;
  /** Why it cannot be answered as it is written, where it cannot. */
  wrong: string | null;
}

/** Whether `name` may name a block: letters, digits, `-` and `_`. */
export const nameOk = (name: string): boolean => name.length > 0 && name.length <= LONGEST_NAME && /^[A-Za-z0-9_-]+$/.test(name);

/** The id a question gives a block: its first words of letters and digits, small, joined by `-`; `decide` for none. */
export function slug(question: string): string {
  const words = question
    .split(/[^\p{L}\p{N}]+/u)
    .filter((word) => word.length > 0)
    .slice(0, ID_WORDS)
    .map((word) => word.toLowerCase());
  return words.length ? words.join('-') : DECIDE;
}

/** A block read from its text, under `question`: its id as its own name or question says it, before it is made unique on its page. */
export function blockOf(text: string, question: string): Decide {
  const choices: string[] = [];
  const asks: string[] = [];
  let who: string | null = null;
  let name: string | null = null;
  let wrong: string | null = null;
  for (const line of text.split('\n').map((one) => one.trim()).filter((one) => one.length > 0)) {
    // A key of the block's own, before its first colon: what is no key is words of its choices.
    const keyed = /^([^:]*):(.*)$/.exec(line);
    const key = keyed ? keyed[1]!.trim() : null;
    const value = keyed ? keyed[2]!.trim() : '';
    if (key === 'name') name = value;
    else if (key === 'asks') asks.push(...value.split(',').map((one) => one.trim()).filter((one) => one.length > 0));
    else if (key === 'who') who = value;
    else choices.push(...line.split('|').map((one) => one.trim()).filter((one) => one.length > 0));
  }
  const said = who ?? WHO[0];
  if (!(WHO as readonly string[]).includes(said)) wrong = `\`who: ${said}\` is none of ${WHO.join(', ')}`;
  if (choices.length < FEWEST || choices.length > MOST) wrong = `a \`decide\` block offers ${FEWEST} to ${MOST} choices, split by \`|\`; this one offers ${choices.length}`;
  const long = choices.find((one) => [...one].length > LONGEST_CHOICE);
  if (long) wrong = `a choice is ${LONGEST_CHOICE} characters at most; \`${long}\` is longer`;
  return { id: name !== null && nameOk(name) ? name : slug(question), question, choices, asks, who: said, wrong };
}

/** Whether a block of code says it is a question's block, by the first word after its fence. */
export const isDecide = (params: unknown): boolean => typeof params === 'string' && (params.trim().split(/\s+/)[0] ?? '').toLowerCase() === DECIDE;

/** `id`, or `id-2`, `id-3`… where the page has a block of it already. */
function unique(id: string, taken: Set<string>): string {
  if (!taken.has(id)) return id;
  for (let nth = 2; ; nth += 1) if (!taken.has(`${id}-${nth}`)) return `${id}-${nth}`;
}

/**
 * Every question's block of a document, in the order they stand, each with where it is. Its question is the words of
 * the block of text just above it; a block of code or a rule there leaves it none. A block in a tab of a tabs block
 * (card 1275) is the page's as any other, read in its tab: it is where its tabs block is, `within` it the how manyth
 * of its blocks it is; tabs inside a tab are no tabs, and nothing in them is read.
 */
export function decidesIn(doc: Doc): { pos: number; block: Decide; within?: number }[] {
  const found: { pos: number; block: Decide; within?: number }[] = [];
  const taken = new Set<string>();
  let above = '';
  const walk = (node: Doc, tabs: number | null) =>
    node.descendants((child, pos) => {
      if (child.type.name === 'code_block') {
        if (isDecide(child.attrs.params)) {
          const block = blockOf(child.textContent, above);
          block.id = unique(block.id, taken);
          taken.add(block.id);
          found.push(tabs === null ? { pos, block } : { pos: tabs, block, within: found.filter((one) => one.pos === tabs && one.within !== undefined).length });
        } else if (tabs === null && isTabsParams(child.attrs.params)) {
          above = '';
          walk(parsed(child.textContent), pos);
        }
        above = '';
        return false;
      }
      if (child.isTextblock) {
        above = child.textContent.split(/\s+/).filter((word) => word.length > 0).join(' ');
        return false;
      }
      if (child.isLeaf) above = '';
      return true;
    });
  walk(doc, null);
  return found;
}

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

/** The block at `pos` of `doc`, as `decidesIn` reads it: what the editor draws it from (`DRAWN`). */
export function drawnText(doc: Doc, pos: number, text: string): string {
  const block = decidesIn(doc).find((one) => one.pos === pos && one.within === undefined)?.block ?? blockOf(text, '');
  return JSON.stringify({ [DRAWN]: block });
}

/** What a block drawn by the editor carries, beside its words: the block read in its page. */
const DRAWN = 'decide';

/** A block as a drawing is handed it: read in its page by the editor, or its words alone where nothing says more (a message's). */
export function drawnOf(text: string): { block: Decide; placed: boolean } {
  if (text.startsWith(`{"${DRAWN}":`)) {
    try {
      const read = JSON.parse(text) as Record<string, Decide>;
      if (read[DRAWN]) return { block: read[DRAWN], placed: true };
    } catch {
      // Words that only look so are the block's own.
    }
  }
  return { block: blockOf(text, ''), placed: false };
}

/** The words a new block is put in with, from the `/` menu. */
export const STARTER = 'Yes | No';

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
  const blocks: { pos: number; tabs: boolean; text: string }[] = [];
  doc.descendants((child, pos) => {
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
    const placed = block.tabs ? tabsDrawnText(doc, block.pos, block.text) : drawnText(doc, block.pos, block.text);
    if (placed === block.text) continue;
    // A tabs block keeps its lines, its questions read in it; a question's block is one line of what it is read as.
    lines.splice(from + 1, to - from - 1, ...placed.split('\n').map((one) => (one ? `${inset}${one}` : one)));
  }
  return lines.join('\n');
}
