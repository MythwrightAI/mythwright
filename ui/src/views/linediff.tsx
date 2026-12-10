// Two texts drawn as a code review draws a change: a line a row, each line's
// number in the older text and in the newer, − and + in a gutter, lines taken
// out on red and put in on green, the words that changed in a line marked
// deeper, kept lines dimmed, and long runs of them folded behind a press that
// says how many. Its look is the Git page's change of a file (`gitpage.css`),
// made from two texts rather than from git's own patch; the arithmetic is
// `linediff.ts`. Lines wrap inside the box, which scrolls sideways itself
// before the page ever would.

import { useMemo, useState } from 'preact/hooks';
import { foldSaid, folded, linesDiff } from '../linediff.ts';
import type { DiffLine } from '../linediff.ts';

const MARK = { same: '', removed: '−', added: '+' } as const;
const SAID = { same: '', removed: 'removed: ', added: 'added: ' } as const;

/** What changed from `older` to `newer`, line by line; `label` names it for whoever cannot see the colours. */
export function LineDiff({ older, newer, label }: { older: string; newer: string; label: string }) {
  const lines = useMemo(() => linesDiff(older, newer), [older, newer]);
  const shown = useMemo(() => folded(lines), [lines]);
  const [opened, setOpened] = useState<number[]>([]);
  const digits = String(Math.max(1, ...lines.map((line) => Math.max(line.older ?? 0, line.newer ?? 0)))).length;
  return (
    <div class="line-diff" role="table" aria-label={label} style={{ '--digits': digits }}>
      {shown.map((one) => {
        if (one.kind !== 'fold') return <Line key={keyOf(one)} line={one} />;
        const first = one.lines[0]!.older!;
        if (opened.includes(first)) return one.lines.map((line) => <Line key={keyOf(line)} line={line} />);
        return (
          <div key={`fold-${first}`} role="row" class="line-diff-folded">
            <span role="cell" class="line-diff-fold-cell">
              <button type="button" class="line-diff-fold" onClick={() => setOpened([...opened, first])}>
                {foldSaid(one)}
              </button>
            </span>
          </div>
        );
      })}
    </div>
  );
}

const keyOf = (line: DiffLine) => `${line.kind}-${line.older ?? ''}-${line.newer ?? ''}`;

function Line({ line }: { line: DiffLine }) {
  return (
    <div role="row" class={`line-diff-line line-diff-${line.kind}`} data-kind={line.kind}>
      <span class="line-diff-num" aria-hidden="true">
        {line.older ?? ''}
      </span>
      <span class="line-diff-num" aria-hidden="true">
        {line.newer ?? ''}
      </span>
      <span class="line-diff-mark" aria-hidden="true">
        {MARK[line.kind]}
      </span>
      <span role="cell" class="line-diff-text">
        {line.kind !== 'same' && <span class="line-diff-said">{SAID[line.kind]}</span>}
        {line.pieces.map((piece, at) =>
          piece.kind === 'same' ? (
            piece.text
          ) : piece.kind === 'added' ? (
            <ins key={at} class="line-diff-word">
              {piece.text}
            </ins>
          ) : (
            <del key={at} class="line-diff-word">
              {piece.text}
            </del>
          ),
        )}
        {/* An empty line is still a line's height, so that a blank line put in reads as one. */}
        {line.pieces.every((piece) => piece.text === '') && '\u200b'}
      </span>
    </div>
  );
}
