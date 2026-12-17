// A typed layout block (`laidread.ts`) written back as text: its fence and
// language, its keys, its parts with the lines between them, and its
// closing fence. Written with the frame of the text it was read from
// (`was`) where there is one, so that only its words change; and with a
// fence long enough for what it now holds, which is the fence it had
// wherever that still is (`fenceFor`).

import type { Node } from 'prosemirror-model';
import { fenceFor, langOf } from '../laidframe.ts';
import type { Frame } from '../laidframe.ts';

/** Whether a typed block is a tabs block (card 1486), whose parts are its tabs. */
export const isTabsBlock = (node: Node): boolean => langOf(String(node.attrs.params ?? '')) === 'tabs';

/** Whether a part holds nothing but empty lines, as a tab with nothing in it yet does. */
const emptyPart = (part: Node): boolean => {
  let empty = true;
  part.forEach((block) => (empty &&= block.type.name === 'paragraph' && block.content.size === 0));
  return empty;
};

/** How many empty lines end `lines`. */
const trailing = (lines: readonly string[]): number => {
  let count = 0;
  while (count < lines.length && lines[lines.length - 1 - count]!.trim() === '') count += 1;
  return count;
};

/**
 * A tabs block's lines: each tab's heading line, then its words. A tab read from the text ends with the empty lines it
 * ended with; one new, or with no text it was read from, ends with one where another tab follows, and a tab with
 * nothing in it is its heading alone.
 */
function tabsLines(node: Node, partText: (part: Node, nth: number) => string, was?: Frame | null): string[] {
  const lines: string[] = [];
  node.forEach((part, _offset, nth) => {
    lines.push(String(part.attrs.tab || '## Tab'));
    const before = was?.parts[nth];
    const body = emptyPart(part) ? [] : partText(part, nth).split('\n');
    body.length -= trailing(body);
    lines.push(...body);
    const ends = before ? trailing(before) : nth < node.childCount - 1 ? 1 : 0;
    for (let line = 0; line < ends; line += 1) lines.push('');
  });
  return lines;
}

/** The text of a typed layout block, each part written by `partText` (its place among the parts, from 0). */
export function layoutWritten(node: Node, partText: (part: Node, nth: number) => string, was?: Frame | null): string {
  const keys = String(node.attrs.keys ?? '');
  const lines: string[] = keys === '' ? [] : keys.split('\n');
  if (isTabsBlock(node)) lines.push(...tabsLines(node, partText, was));
  else
    node.forEach((part, _offset, nth) => {
      if (nth > 0) lines.push(was?.seps[nth - 1] ?? '---');
      lines.push(...partText(part, nth).split('\n'));
    });
  const inner = lines.join('\n');
  const had = String(node.attrs.fence || '```');
  const fence = fenceFor(had, inner);
  const params = String(node.attrs.params ?? '');
  // The lines that open and close it as they were written, where it is fenced as it was.
  const open = was && was.fence === fence && was.params === params ? was.open : fence + params;
  const close = was && was.fence === fence ? was.close : fence;
  return `${open}\n${inner}\n${close}`;
}

/** Whether a typed block's parts are parted by lines `---` (columns and cards), so that a rule in one is written another way; a section's and a tabs block's are not. */
export const parted = (node: Node): boolean => !/^\s*(section|tabs)\b/i.test(String(node.attrs.params ?? ''));
