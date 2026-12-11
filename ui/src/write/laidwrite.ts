// A typed layout block (`laidread.ts`) written back as text: its fence and
// language, its keys, its parts with the lines between them, and its
// closing fence. Written with the frame of the text it was read from
// (`was`) where there is one, so that only its words change; and with a
// fence long enough for what it now holds, which is the fence it had
// wherever that still is (`fenceFor`).

import type { Node } from 'prosemirror-model';
import { fenceFor } from '../laidframe.ts';
import type { Frame } from '../laidframe.ts';

/** The text of a typed layout block, each part written by `partText` (its place among the parts, from 0). */
export function layoutWritten(node: Node, partText: (part: Node, nth: number) => string, was?: Frame | null): string {
  const keys = String(node.attrs.keys ?? '');
  const lines: string[] = keys === '' ? [] : keys.split('\n');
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

/** Whether a typed block's parts are parted by lines `---` (columns and cards), so that a rule in one is written another way. */
export const parted = (node: Node): boolean => !/^\s*section\b/i.test(String(node.attrs.params ?? ''));
