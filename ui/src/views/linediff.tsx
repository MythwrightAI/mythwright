// Two texts drawn as a code review draws a change: a line a row, each line's
// number in the older text and in the newer, − and + in a gutter, lines taken
// out on red and put in on green, the words that changed in a line marked
// deeper, kept lines dimmed, and long runs of them folded behind a press that
// says how many. Its look is the Git page's change of a file (`gitpage.css`),
// made from two texts rather than from git's own patch; the arithmetic is
// `linediff.ts`. Lines wrap inside the box, which scrolls sideways itself
// before the page ever would.
//
// Wherever the client compares an older text with a newer (a page's History,
// a record's Earlier text, an ask, a design's files, a saved request's
// answers, a block of code written in the language `diff`), it is drawn
// here: a text of more than one line as lines (`byLines` says which), a
// value of one line with its words marked inline (`Pieces`), and the two whole side by
// side a press away (`TextSides`).

import { useMemo, useState } from 'preact/hooks';
import type { ComponentChildren } from 'preact';
import { foldSaid, folded, isHead, isLong, laidOut, linesDiff, patchLines } from '../linediff.ts';
import type { DiffLine, Fold, PatchHead } from '../linediff.ts';
import type { Piece } from '../worddiff.ts';
import { Pills } from '../ui.tsx';

const MARK = { same: '', removed: '−', added: '+' } as const;
const SAID = { same: '', removed: 'removed: ', added: 'added: ' } as const;

/** What changed from `older` to `newer`, line by line; `label` names it for whoever cannot see the colours. */
export function LineDiff({ older, newer, label }: { older: string; newer: string; label: string }) {
  const lines = useMemo(() => linesDiff(older, newer), [older, newer]);
  const shown = useMemo(() => folded(lines), [lines]);
  return <Rows lines={lines} shown={shown} label={label} />;
}

/** A unified diff as it is written (a block of code in the language `diff`), drawn as `LineDiff` draws a change, with its heads. */
export function PatchDiff({ text, label }: { text: string; label: string }) {
  const lines = useMemo(() => patchLines(text), [text]);
  return <Rows lines={lines.filter((line): line is DiffLine => !isHead(line))} shown={lines} label={label} />;
}

function Rows({ lines, shown, label }: { lines: DiffLine[]; shown: (DiffLine | Fold | PatchHead)[]; label: string }) {
  const [opened, setOpened] = useState<number[]>([]);
  const digits = String(Math.max(1, ...lines.map((line) => Math.max(line.older ?? 0, line.newer ?? 0)))).length;
  return (
    <div class="line-diff" role="table" aria-label={label} style={{ '--digits': digits }}>
      {shown.map((one, at) => {
        if (isHead(one)) {
          return (
            <div key={`head-${at}`} role="row" class={`line-diff-head line-diff-${one.kind}`}>
              <span role="cell" class="line-diff-head-text">
                {one.text}
              </span>
            </div>
          );
        }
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
        {line.pieces.every((piece) => piece.text === '') && '​'}
      </span>
    </div>
  );
}

/** What changed in a value of one line: the words added and removed marked inline, and said as such to whoever hears the page. */
export function Pieces({ pieces }: { pieces: Piece[] }) {
  return (
    <div class="topic-diff">
      {pieces.map((piece, at) =>
        piece.kind === 'same' ? (
          piece.text
        ) : piece.kind === 'added' ? (
          <ins key={at} class="topic-diff-added">
            <span class="topic-diff-said">added: </span>
            {piece.text}
          </ins>
        ) : (
          <del key={at} class="topic-diff-removed">
            <span class="topic-diff-said">removed: </span>
            {piece.text}
          </del>
        ),
      )}
    </div>
  );
}

/** Whether a change of `older` to `newer` is drawn line by line: either is more than one line. */
export const byLines = (older: string, newer: string): boolean => isLong(older) || isLong(newer);

/** The two texts whole, the older first, each under what it is called; beside each other where there is room, one above the other where there is not. */
export function TextSides({ older, newer, called }: { older: string; newer: string; called: [string, string] }) {
  return (
    <div class="text-sides">
      {[older, newer].map((text, at) => (
        <figure key={at} class="text-side" data-side={at === 0 ? 'older' : 'newer'}>
          <figcaption class="faint text-side-called">{called[at]}</figcaption>
          <pre class="text-side-text">{text || <span class="faint">Nothing</span>}</pre>
        </figure>
      ))}
    </div>
  );
}

/** How a change is shown: as what changed, or as the two whole side by side. */
export type DiffView = 'changes' | 'sides';

/** The press between what changed and the two side by side, as each place that compares texts offers it. */
export function DiffViewPills({ value, onChange, sides = 'Side by side', children }: { value: DiffView; onChange: (view: DiffView) => void; sides?: string; children?: ComponentChildren }) {
  return (
    <div class="diff-view">
      {children}
      <Pills
        value={value}
        options={[
          ['changes', 'Changes'],
          ['sides', sides],
        ]}
        onChange={onChange}
      />
    </div>
  );
}

/** A block of code in the language `diff` (as a three-way merge's card writes one): drawn as a change, its code whole with its Copy a press away. */
export function CodeDiff({ text, code }: { text: string; code: ComponentChildren }) {
  const [view, setView] = useState<'changes' | 'code'>('changes');
  return (
    <div class="code-diff">
      {/* While its text is written, the text is in sight already: nothing to press for. */}
      <div class="diff-view" hidden={code === null}>
        <Pills
          value={view}
          options={[
            ['changes', 'Changes'],
            ['code', 'Code'],
          ]}
          onChange={setView}
        />
      </div>
      {view === 'changes' || code === null ? <PatchDiff text={text} label="A change, line by line" /> : code}
    </div>
  );
}

/** A file's change as its lines, JSON laid out a key a line (`laidOut`), where Changes is chosen; otherwise what `children` draws of it beside each other (a design's two pictures). */
export function FileChange({ view, older, newer, label, children }: { view: DiffView; older: string | null; newer: string | null; label: string; children: ComponentChildren }) {
  if (view !== 'changes') return <>{children}</>;
  return <LineDiff older={laidOut(older ?? '')} newer={laidOut(newer ?? '')} label={label} />;
}
