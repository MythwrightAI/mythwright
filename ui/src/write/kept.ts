// A box of Markdown written in as a document is (a card's details, a long
// field of a row), and what it is written back as: the text it was given,
// with only the blocks that were changed written again.
//
// What is kept is Markdown, read and written by people, agents and `mw`
// as text. The editor reads it into blocks and writes blocks back; written
// whole, that would lay out again every block nobody touched (a list
// begun with `*`, a line wrapped by hand, a character marked as meant).
// So the text is cut where its blocks begin and end, and a block that is
// still as it was read is written back as the very text it was read from,
// with what stood between it and the next. A block that was changed, or
// is new, is written as `markdown.ts` writes one. Opened and left, or
// changed and changed back, the text is what it was, byte for byte.
//
// A line ended inside a paragraph is kept as the end of a line, as the
// box of text before it showed it, not joined to the next as a page
// joins them.
//
// A document of a library and a topic's article are kept the same way, read
// and written as documents are (`keptDoc`): a save writes again only the
// blocks somebody changed.
//
// Nothing of the page is in it (`kept.test.ts`).

import type MarkdownIt from 'markdown-it';
import type StateCore from 'markdown-it/lib/rules_core/state_core.mjs';
import { MarkdownParser, defaultMarkdownSerializer } from 'prosemirror-markdown';
import type { MarkdownSerializerState } from 'prosemirror-markdown';
import type { Node } from 'prosemirror-model';
import { Reader, Sparing, blocksWritten, footnotes, marked, parser, partWritten, schema, serializer, untrailed, written as writtenDoc } from './markdown.ts';
import { frameOf } from '../laidframe.ts';
import { layoutWritten, parted } from './laidwrite.ts';

/** A line ended inside a paragraph is a line's end in its text, not a space. */
function lineEnds(md: MarkdownIt): void {
  md.core.ruler.push('line_ends', (state: StateCore) => {
    for (const token of state.tokens) {
      for (const child of token.children ?? []) {
        if (child.type !== 'softbreak') continue;
        child.type = 'text';
        child.content = '\n';
      }
    }
  });
}

const lined = new MarkdownParser(schema, new Reader('commonmark', { html: false }).use(footnotes).use(marked).use(lineEnds), parser.tokens);

/** What the library's writer keeps of where it is, which it does not offer by name. */
type Writing = MarkdownSerializerState & { inAutolink?: boolean; atBlockStart: boolean };

// Each line of a paragraph begins as a block would: what would be read as
// a list or a heading there is marked as meant, as at a paragraph's start.
const boxWriter = new Sparing(
  {
    ...serializer.nodes,
    text(state, node) {
      const writing = state as Writing;
      const escape = !writing.inAutolink;
      node.text!.split('\n').forEach((line, at) => {
        if (at > 0) {
          state.text('\n', false);
          writing.atBlockStart = true;
        }
        state.text(line, escape);
      });
    },
  },
  { ...defaultMarkdownSerializer.marks, ...serializer.marks },
);

/** Which kind of block each block that markdown-it reads at the top is read into. */
const BLOCK_OF: Record<string, string> = {
  paragraph_open: 'paragraph',
  heading_open: 'heading',
  bullet_list_open: 'bullet_list',
  ordered_list_open: 'ordered_list',
  blockquote_open: 'blockquote',
  code_block: 'code_block',
  fence: 'code_block',
  layout_block_open: 'layout_block',
  hr: 'horizontal_rule',
  footnote_def_open: 'footnote_def',
  pipe_table: 'pipe_table',
};

/** A block as it was read: what it is, and the text it was read from. */
interface Piece {
  node: Node;
  text: string;
  /** Whether what follows it can be written after its text as it stands: not a block of code left open to the end. */
  closed: boolean;
}

/** A text cut into its blocks: what is before the first, each block and what stands after it, and what is after the last. */
interface Pieces {
  lead: string;
  blocks: Piece[];
  /** What stands between each block and the next: the end of its line, empty lines, a link's definition. */
  gaps: string[];
  tail: string;
}

const blank = (line: string) => line.trim() === '';
/** Whether what stands between two blocks has an empty line in it, which is what keeps any two blocks apart. */
const apart = (gap: string) => /\n[ \t]*\r?\n/.test(gap);

/** `markdown` cut where the blocks of `doc`, which was read from it, begin and end; nothing where the two do not agree. */
function piecesOf(markdown: string, doc: Node, read: MarkdownParser): Pieces | null {
  const tops = read.tokenizer.parse(markdown, {}).filter((token) => token.level === 0 && token.nesting !== -1 && token.map);
  if (tops.length === 0 || tops.length !== doc.childCount) return null;
  const starts = [0];
  for (let at = 0; at < markdown.length; at++) if (markdown[at] === '\n') starts.push(at + 1);
  const line = (nth: number) => markdown.slice(starts[nth], nth + 1 < starts.length ? starts[nth + 1]! - 1 : markdown.length).replace(/\r$/, '');
  const lineEnd = (nth: number) => starts[nth]! + line(nth).length;
  const blocks: Piece[] = [];
  const ranges: [number, number][] = [];
  for (const [nth, token] of tops.entries()) {
    const node = doc.child(nth);
    if (BLOCK_OF[token.type] !== node.type.name) return null;
    const [first, end] = token.map!;
    let last = Math.min(end, starts.length) - 1;
    while (last > first && blank(line(last))) last--;
    const from = starts[first]!;
    const to = lineEnd(last);
    if (ranges.length > 0 && from < ranges.at(-1)![1]) return null;
    ranges.push([from, to]);
    const fenced = token.type === 'fence' && last > first && /^\s*(`{3,}|~{3,})\s*$/.test(line(last));
    blocks.push({ node, text: markdown.slice(from, to), closed: token.type !== 'fence' || fenced });
  }
  return {
    lead: markdown.slice(0, ranges[0]![0]),
    blocks,
    gaps: ranges.slice(1).map(([from], nth) => markdown.slice(ranges[nth]![1], from)),
    tail: markdown.slice(ranges.at(-1)![1]),
  };
}

/** Which of `was` each of `now` is, by the longest run of blocks the two have in common in order; -1 for one changed or new. */
function matched(now: Node[], was: Piece[]): number[] {
  // A block of code left open is the same only where it is still last: anything after it would be read into it.
  const same = (i: number, j: number) => now[i]!.eq(was[j]!.node) && (was[j]!.closed || (i === now.length - 1 && j === was.length - 1));
  const longest: number[][] = Array.from({ length: now.length + 1 }, () => new Array<number>(was.length + 1).fill(0));
  for (let i = now.length - 1; i >= 0; i--) {
    for (let j = was.length - 1; j >= 0; j--) {
      longest[i]![j] = same(i, j) ? longest[i + 1]![j + 1]! + 1 : Math.max(longest[i + 1]![j]!, longest[i]![j + 1]!);
    }
  }
  const found = new Array<number>(now.length).fill(-1);
  for (let i = 0, j = 0; i < now.length && j < was.length; ) {
    if (same(i, j) && longest[i]![j] === longest[i + 1]![j + 1]! + 1) found[i++] = j++;
    else if (longest[i + 1]![j]! >= longest[i]![j + 1]!) i++;
    else j++;
  }
  return found;
}

/** Blocks written as Markdown, as the box writes them. */
const writtenAll = (blocks: Node[]): string => boxWriter.serialize(schema.node('doc', null, blocks));

/** A text and the document it is read as, and what writes a document changed from it back as text. */
export interface Kept {
  doc: Node;
  written(doc: Node): string;
}

/**
 * What keeps a text read by `read`: blocks changed or new written by `writeAll`, and the whole by `whole` where the
 * text's blocks cannot be found again.
 */
function keptBy(read: MarkdownParser, writeAll: (blocks: Node[]) => string, whole: (blocks: Node[], markdown: string) => string, blanks = false): (markdown: string) => Kept {
  return (markdown) => keeping(markdown, read, writeAll, whole, blanks);
}

/** A box's text, as a box reads and writes it (a line ended inside a paragraph kept as one). */
export const kept = keptBy(lined, writtenAll, (blocks, markdown) => writtenAll(blocks) + (/\n\s*$/.test(markdown) ? '\n' : ''));

/** A document's text, as the block editor reads and writes a document (`markdown.ts`). */
export const keptDoc = keptBy(
  parser,
  (blocks) => serializer.serialize(schema.node('doc', null, blocks)),
  (blocks) => writtenDoc(schema.node('doc', null, blocks)),
  true,
);

function keeping(markdown: string, read: MarkdownParser, writeAll: (blocks: Node[]) => string, whole: (blocks: Node[], markdown: string) => string, blanks: boolean): Kept {
  const doc = read.parse(markdown) ?? schema.node('doc', null, [schema.node('paragraph')]);
  const pieces = piecesOf(markdown, doc, read);
  const written = (now: Node): string => {
    // In a box an empty line in the editor is nothing in the text: an empty paragraph is not Markdown. A document keeps
    // each it has but those at its very end (`BLANK` in `markdown.ts`, card 927).
    const all: Node[] = [];
    now.forEach((block) => all.push(block));
    const blocks = blanks ? untrailed(all) : all.filter((block) => block.type !== schema.nodes.paragraph || block.content.size > 0);
    if (blocks.length === 0) return '';
    if (!pieces) return whole(blocks, markdown);
    const found = matched(blocks, pieces.blocks);
    let out = pieces.lead;
    // The block of the text written last, where it was one as it stood; whether anything is written yet.
    let before: number | null = null;
    let any = false;
    const used = new Set<number>();
    const gapAfter = (nth: number | null, next: number | null): string => {
      if (!any) return '';
      if (nth !== null && next === nth + 1) {
        used.add(nth);
        return pieces.gaps[nth]!;
      }
      // Beside something written again: what stood there, where it kept two blocks apart and is not written already.
      for (const one of [nth, next === null ? null : next - 1]) {
        if (one === null || one < 0 || one >= pieces.gaps.length || used.has(one) || !apart(pieces.gaps[one]!)) continue;
        used.add(one);
        return pieces.gaps[one]!;
      }
      return '\n\n';
    };
    for (let at = 0; at < blocks.length; ) {
      const was = found[at]!;
      if (was >= 0) {
        out += gapAfter(before, was) + pieces.blocks[was]!.text;
        before = was;
        at++;
      } else {
        let end = at;
        while (end < blocks.length && found[end] === -1) end++;
        const next = end < blocks.length ? found[end]! : null;
        const run = blocks.slice(at, end);
        // In place of as many blocks of the text, of the same kinds in the same order: what stood round those keeps
        // these apart from what is beside them as it did (a list straight under the words it follows).
        const from = before === null ? 0 : before + 1;
        const replaced = pieces.blocks.slice(from, next ?? pieces.blocks.length);
        const same = replaced.length === run.length && run.every((block, nth) => block.type === replaced[nth]!.node.type);
        if (same && any && before !== null) {
          used.add(before);
          out += pieces.gaps[before]!;
        } else out += gapAfter(before, null);
        // Blocks of the same kinds are kept apart from one another by what stood between those they stand in place of.
        out += runWritten(run, same ? replaced : laidPaired(run, replaced), writeAll, same ? pieces.gaps.slice(from, from + run.length - 1) : null);
        any = true;
        before = null;
        if (next !== null) {
          if (same) {
            used.add(next - 1);
            out += pieces.gaps[next - 1]!;
          } else out += gapAfter(null, next);
          out += pieces.blocks[next]!.text;
          before = next;
          end++;
        }
        at = end;
        continue;
      }
      any = true;
    }
    return out + pieces.tail;
  };
  return { doc, written };
}

/**
 * The blocks of the text each typed layout block of `run` stands in place of, where it does: those of `was`, in the order
 * they stand, where the two have as many.
 */
function laidPaired(run: Node[], was: Piece[]): (Piece | undefined)[] {
  const laid = (node: Node) => node.type === schema.nodes.layout_block;
  const olds = was.filter((piece) => laid(piece.node));
  if (olds.length !== run.filter(laid).length) return [];
  let nth = 0;
  return run.map((node) => (laid(node) ? olds[nth++] : undefined));
}

/**
 * Blocks changed or new written as text: a typed layout block that stands in place of one of the text (`olds`) with that
 * one's frame and only its changed words written again (`laidKept`), and the rest as `writeAll` writes them.
 */
function runWritten(run: Node[], olds: (Piece | undefined)[], writeAll: (blocks: Node[]) => string, gaps: string[] | null): string {
  if (gaps) return run.map((node, nth) => (nth > 0 ? gaps[nth - 1]! : '') + (laidAgain(node, olds[nth]) ?? writeAll([node]))).join('');
  const out: string[] = [];
  let plain: Node[] = [];
  const flush = () => {
    if (plain.length) out.push(writeAll(plain));
    plain = [];
  };
  run.forEach((node, nth) => {
    const again = laidAgain(node, olds[nth]);
    if (again === null) plain.push(node);
    else {
      flush();
      out.push(again);
    }
  });
  flush();
  return out.join('\n\n');
}

/** A typed layout block standing in place of one of the text, written with that one's frame (`laidKept`); nothing for any other. */
const laidAgain = (node: Node, old: Piece | undefined): string | null => (old && node.type === schema.nodes.layout_block && old.node.type === schema.nodes.layout_block ? laidKept(node, old.text) : null);

/** A typed layout block changed from the one written as `text`: written with that one's frame, each part kept as `keptPart` keeps it. */
function laidKept(node: Node, text: string): string | null {
  const frame = frameOf(text);
  if (!frame) return null;
  const splits = parted(node);
  return layoutWritten(
    node,
    (part, nth) => {
      const was = frame.parts[nth];
      if (!was) return partWritten(part, splits);
      const blocks: Node[] = [];
      part.forEach((block) => blocks.push(block));
      // A part left with an empty line alone keeps it (`partWritten`), where keeping its text would write nothing.
      if (untrailed(blocks).length === 0) return partWritten(part, splits);
      return keptPart(was.join('\n'), splits).written(schema.node('doc', null, blocks));
    },
    frame,
  );
}

/** What keeps each part's text, by the text: made once for a part typed in key after key. */
const parts = new Map<string, Kept>();

/** A part of a typed layout block, kept as a document's text is: only its changed blocks written again (`blocksWritten`). */
function keptPart(text: string, splits: boolean): Kept {
  const key = `${splits ? 1 : 0}${text}`;
  const had = parts.get(key);
  if (had) return had;
  if (parts.size > 200) parts.clear();
  const writeAll = (blocks: Node[]) => blocksWritten(blocks, splits);
  const made = keeping(text, parser, writeAll, writeAll, true);
  parts.set(key, made);
  return made;
}

/** The text of the `nth` block at the top of a document's text (`text`, as the editor writes it), as written there; nothing where it has none. */
export function blockTextAt(text: string, nth: number): string | null {
  const tops = parser.tokenizer.parse(text, {}).filter((token) => token.level === 0 && token.nesting !== -1 && token.map);
  const map = tops[nth]?.map;
  if (!map) return null;
  const lines = text.split('\n').slice(map[0], map[1]);
  while (lines.length > 1 && lines.at(-1)!.trim() === '') lines.pop();
  return lines.join('\n');
}
