// A JSON value drawn folded: each object and list a line that opens and
// closes by its arrow, what is near the top open and what is deep or long
// folded as it begins (`treeOf` in `tryroute.ts`).

import { useState } from 'preact/hooks';
import { treeOf } from '../tryroute.ts';
import type { Node } from '../tryroute.ts';
import { Twist } from '../ui.tsx';

export function JsonFold({ value }: { value: unknown }) {
  const tree = treeOf(value);
  // What was turned from how it began, by where it is: a new answer begins again.
  const [turned, setTurned] = useState<Set<string>>(new Set());
  const turn = (at: string) => {
    const next = new Set(turned);
    if (next.has(at)) next.delete(at);
    else next.add(at);
    setTurned(next);
  };
  return (
    <div class="json-fold" role="tree" aria-label="The answer, folded">
      <Line node={tree} turned={turned} turn={turn} last />
    </div>
  );
}

function Line({ node, turned, turn, last }: { node: Node; turned: Set<string>; turn: (at: string) => void; last: boolean }) {
  const key = node.key !== undefined && !/^\d+$/.test(node.key) ? <span class="json-key">{JSON.stringify(node.key)}: </span> : null;
  const comma = last ? '' : ',';
  if (!node.children) {
    return (
      <div class="json-line" role="treeitem">
        {key}
        <span class={`json-${node.kind}`}>{node.said}</span>
        {comma}
      </div>
    );
  }
  const open = !node.folded !== turned.has(node.at);
  const [begin, end] = node.kind === 'array' ? ['[', ']'] : ['{', '}'];
  const empty = node.children.length === 0;
  return (
    <div class="json-branch" role="treeitem" aria-expanded={empty ? undefined : open}>
      <div class="json-line">
        {empty ? (
          <span class="json-turn" />
        ) : (
          <button type="button" class="ghost json-turn" aria-label={`${open ? 'Fold' : 'Unfold'} ${node.at}`} aria-expanded={open} onClick={() => turn(node.at)}>
            <Twist open={open} />
          </button>
        )}
        {key}
        {begin}
        {!open && !empty && (
          <button type="button" class="ghost json-said" onClick={() => turn(node.at)}>
            …{end} <span class="faint">{node.said}</span>
          </button>
        )}
        {(empty || !open) && (empty ? `${end}${comma}` : comma)}
      </div>
      {open && !empty && (
        <div class="json-in" role="group">
          {node.children.map((child, index) => (
            <Line key={child.at} node={child} turned={turned} turn={turn} last={index === node.children!.length - 1} />
          ))}
        </div>
      )}
      {open && !empty && (
        <div class="json-line json-end">
          {end}
          {comma}
        </div>
      )}
    </div>
  );
}
