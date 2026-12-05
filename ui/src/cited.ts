// Sources, as plain values: footnotes in what is written, and the numbers
// they are drawn with. Nothing of the page is in it, so that its cases can
// read it; `views/cited.tsx` draws a marker and its source, and `ui.tsx`
// and `views/articleend.tsx` the list of them.
//
// A source is written as Markdown footnotes are, and stays text:
//
//   Chytrid fungus killed whole species of frogs.[^1]
//
//   [^1]: Ada Lovelace, *Notes*, Taylor, 1843. https://example.org/notes (checked 2026-11-25)
//
// A marker is any label in `[^…]`; a source is a line of its own that
// begins with one and a colon. Each is drawn with a number, in the order
// it is first used, whatever its label says; a source that nothing uses
// comes after those that are used, in the order it was written. An address
// in a source is a link, opened only when it is pressed: nothing is fetched.

import type { Block, Span } from './prose.ts';

/** One source as it is drawn: its number, its label, what it says (nothing where it is used and not written), and how many times it is used. */
export interface Note {
  n: number;
  label: string;
  text: string | null;
  spans: Span[] | null;
  uses: number;
}

/** The sources of a text, in the order they are numbered, and each by its label. */
export interface Notes {
  list: Note[];
  byLabel: Map<string, Note>;
}

/** The labels of the markers in some spans, in the order they are written. */
function citesIn(spans: Span[], found: string[]): void {
  for (const span of spans) {
    if (span.is === 'cite') found.push(span.label);
    else if ('inside' in span) citesIn(span.inside, found);
  }
}

/** The spans of a block, wherever it keeps them. */
function spansOf(block: Block): Span[][] {
  if (block.is === 'list') return block.items.map((item) => item.spans);
  if (block.is === 'table') return [...block.head, ...block.rows.flat()];
  if ('spans' in block && block.is !== 'note') return [block.spans];
  return [];
}

/** The labels of the markers in blocks, in the order they are written: a source's own are none (`prose.ts` reads them as words). */
export function usedIn(blocks: Block[]): string[] {
  const used: string[] = [];
  blocks.forEach((block) => spansOf(block).forEach((spans) => citesIn(spans, used)));
  return used;
}

/** Sources numbered from the labels used, in the order they are used, and the sources written, in the order they are written. */
function numbered(used: string[], sources: Extract<Block, { is: 'note' }>[]): Notes {
  const written = new Map<string, Extract<Block, { is: 'note' }>>();
  for (const block of sources) if (!written.has(block.label)) written.set(block.label, block);
  const byLabel = new Map<string, Note>();
  const add = (label: string) => {
    const one = byLabel.get(label);
    if (one) return void one.uses++;
    const source = written.get(label);
    byLabel.set(label, { n: byLabel.size + 1, label, text: source?.text ?? null, spans: source?.spans ?? null, uses: 1 });
  };
  used.forEach(add);
  for (const label of written.keys()) {
    if (byLabel.has(label)) continue;
    add(label);
    byLabel.get(label)!.uses = 0;
  }
  return { list: [...byLabel.values()], byLabel };
}

/** The sources of a text read into blocks, numbered: in the order first used, then those used nowhere. */
export function notesOf(blocks: Block[]): Notes {
  return numbered(usedIn(blocks), blocks.filter((block): block is Extract<Block, { is: 'note' }> => block.is === 'note'));
}

/**
 * What of a page numbers its sources, in the order it is written, where it is not held as one text: a marker (`cite`),
 * the words of a part that may hold markers, read as a text of its own (`words`: a table the editor keeps as its text),
 * and a source, read as the line it is written as (`source`).
 */
export type Piece = { is: 'cite'; label: string } | { is: 'words'; blocks: Block[] } | { is: 'source'; note: Extract<Block, { is: 'note' }> };

/**
 * The sources of a page held in pieces, numbered as they are where the page is read as one text (`notesOf`): so that a
 * table drawn in the editor apart from the page around it has the page's numbers and sources, and not its own.
 */
export function notesOfPieces(pieces: Piece[]): Notes {
  const used: string[] = [];
  const sources: Extract<Block, { is: 'note' }>[] = [];
  for (const piece of pieces) {
    if (piece.is === 'cite') used.push(piece.label);
    else if (piece.is === 'words') used.push(...usedIn(piece.blocks));
    else sources.push(piece.note);
  }
  return numbered(used, sources);
}

/** What is said of a marker whose source is not written. */
export const NOT_WRITTEN = 'No source is written for it yet.';

/** The marks that take a reader back to each place a source is used: one arrow, or a letter for each. */
export const backMarks = (uses: number): string[] => (uses <= 1 ? ['↑'] : Array.from({ length: uses }, (_, at) => String.fromCharCode(97 + (at % 26))));
