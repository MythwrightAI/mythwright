// A page's sub-pages as blocks of its body (card 905, B1), as plain text: which paragraph of a body is a sub-page's
// block, a block put in and taken out, and which blocks an edit took out. The daemon reads them the same,
// case for case (`kernel::topics::held`, `heldcases.json`).
//
// A block is a paragraph at the top level of the body that is nothing but a link to a page (`[words](topic:<id>)`)
// whose page is a sub-page of this one; the first such paragraph for a page counts, and a later one, or one inside a
// list, a quote or a fenced block (columns, a section), is a link. A block is drawn by its page's title as it is now,
// whatever its words say.

import { pageAddress, pageLinkOf } from './pagelinks.ts';

/** One sub-page's block: its page, and where its paragraph is in the body (its line, without the line's end). */
export interface Held {
  page: string;
  start: number;
  end: number;
}

/** The mark and length of the fence a line opens or closes, where it is one: three or more of one mark. */
function fenceOf(line: string): [string, number] | null {
  const mark = line[0];
  if (mark !== '`' && mark !== '~') return null;
  let long = 0;
  while (line[long] === mark) long++;
  return long >= 3 ? [mark, long] : null;
}

/** The page a line links to, where the line is nothing but one link to a page (not to one of its replies), its id read as any link's is (`pageLinkOf`). */
function linkedAlone(line: string): string | null {
  const found = /^\[[^\][]*\]\((topic:[^)]*)\)$/.exec(line);
  const link = found ? pageLinkOf(found[1]!) : null;
  return link && link.reply === null ? link.topic : null;
}

/** The blocks of `body`, in the order they stand, of the pages `sub` says are sub-pages of it. */
export function held(body: string, sub: (page: string) => boolean): Held[] {
  const found: Held[] = [];
  const lines = body.match(/[^\n]*\n|[^\n]+$/g) ?? [];
  let fenced: [string, number] | null = null;
  let at = 0;
  lines.forEach((line, nth) => {
    const start = at;
    at += line.length;
    const text = line.replace(/[\r\n]+$/, '');
    const trimmed = text.trimStart();
    if (fenced) {
      const closing = fenceOf(trimmed);
      if (closing && closing[0] === fenced[0] && closing[1] >= fenced[1]) fenced = null;
      return;
    }
    const opening = fenceOf(trimmed);
    if (opening) {
      fenced = opening;
      return;
    }
    const blank = (other: string | undefined) => other === undefined || other.trim() === '';
    const alone = blank(lines[nth - 1]) && blank(lines[nth + 1]);
    if (!alone || /^[ \t]/.test(text)) return;
    const page = linkedAlone(text);
    if (page !== null && sub(page) && !found.some((one) => one.page === page)) found.push({ page, start, end: start + text.length });
  });
  return found;
}

/** The paragraph a block of `page` called `title` is written as. */
export function blockOf(page: string, title: string): string {
  const words = title.replace(/[[\]]/g, ' ').trim();
  return `[${words || 'Untitled'}](${pageAddress(page)})`;
}

/** `body` with the block of `page` taken out, and the blank line it stood with. */
export function without(body: string, page: string, sub: (page: string) => boolean): string {
  const one = held(body, sub).find((block) => block.page === page);
  if (!one) return body;
  let end = one.end;
  for (let twice = 0; twice < 2; twice++) {
    if (body.startsWith('\r\n', end)) end += 2;
    else if (body.startsWith('\n', end)) end += 1;
    if (!/^[\r\n]/.test(body.slice(end))) break;
  }
  let text = body.slice(0, one.start) + body.slice(end);
  if (body.slice(end).trim() === '') {
    text = text.replace(/[\r\n]+$/, '');
    if (text) text += '\n';
  }
  return text;
}

/** `body` with `paragraph` put before the block of `before`, else after its last block, else at its end. */
export function withBlock(body: string, paragraph: string, before: string | null, sub: (page: string) => boolean): string {
  const blocks = held(body, sub);
  const at = before === null ? undefined : blocks.find((one) => one.page === before);
  if (at) return `${body.slice(0, at.start)}${paragraph}\n\n${body.slice(at.start)}`;
  const last = blocks[blocks.length - 1];
  if (last) return `${body.slice(0, last.end)}\n\n${paragraph}${body.slice(last.end)}`;
  return atEnd(body, paragraph);
}

/** `body` with `paragraph` at its end, a paragraph of its own. */
export function atEnd(body: string, paragraph: string): string {
  const kept = body.replace(/[\n\r \t]+$/, '');
  return kept ? `${kept}\n\n${paragraph}\n` : `${paragraph}\n`;
}

/** The sub-pages whose blocks `before` had and `after` has not: what an edit took out. */
export function tookOut(before: string, after: string, sub: (page: string) => boolean): string[] {
  const now = new Set(held(after, sub).map((one) => one.page));
  return held(before, sub)
    .map((one) => one.page)
    .filter((page) => !now.has(page));
}
