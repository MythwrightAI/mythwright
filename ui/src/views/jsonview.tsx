// A value read as JSON shown two ways (card 973): Raw, its text as it was
// always shown, and Tree, drawn as the side panel draws its trees, with
// the same lines from each branch to what is in it and the same box with
// a plus or a minus (`nav-twist`, `.tree`), each object and list a branch
// with its count, the first two levels unfolded. A switch above it says
// which; it is the reader's, kept in this browser under who is signed in,
// as what they lately opened is, and every value shown so follows it.
// Copy gives the JSON whichever is shown.
//
// The tree is worked by the keys the side panel's trees are
// (`treekeys.ts`, a `.page-tree`): the arrows and j and k along the lines,
// Right or l unfolds or goes in, Left or h folds or goes up, a letter goes
// to a key. A run's step shows what it gave and what it received so
// (`stepout.tsx`, `run.tsx`); any other value read as JSON may.

import { effect, signal } from '@preact/signals';
import type { ComponentChildren } from 'preact';
import { useLayoutEffect, useRef, useState } from 'preact/hooks';
import { copyWord } from '../codeblocks.ts';
import type { Copied } from '../codeblocks.ts';
import { copyOf, countSays, FIRST, hasTree, isOpen, linesIn, moreSays, shownOf, turnedWith } from '../jsontree.ts';
import type { JsonLine, Shown } from '../jsontree.ts';
import { me } from '../store.ts';
import { keepTree } from '../treekeys.ts';
import { Twist } from '../ui.tsx';
import { classes } from '../util.ts';
import { onClipboard } from './codeblock.tsx';
import { WithRunning } from './running.tsx';

const SAVED_SHOWN = 'client.values-shown';

/** How values are shown to whoever is signed in here: Raw until they choose Tree. */
export const valuesShown = signal<Shown>('raw');
effect(() => {
  const actor = me.value?.actor;
  let saved: string | null = null;
  try {
    saved = actor && typeof localStorage !== 'undefined' ? localStorage.getItem(`${SAVED_SHOWN}:${actor}`) : null;
  } catch {
    /* not kept */
  }
  valuesShown.value = shownOf(saved);
});

/** Shows values `way` from now on, here and wherever else this page shows one. */
function showValues(way: Shown): void {
  valuesShown.value = way;
  const actor = me.peek()?.actor;
  try {
    if (actor) localStorage.setItem(`${SAVED_SHOWN}:${actor}`, way);
  } catch {
    /* kept for this page only */
  }
}

/** How long Copy says what it did before it says Copy again: nothing waits on it, a check reads `data-copied`. */
const SAYS_FOR = 1600;

/**
 * `value` shown Raw (`raw`, its text as it was always shown, in a code box of `rawClass`) or as a tree, with the switch
 * between them and Copy above it, after `head` where it has one. A value with no tree (a string, a number, nothing in
 * it) is shown Raw with no switch.
 */
export function JsonView({ value, raw, label, rawClass, head }: { value: unknown; raw: string; label: string; rawClass?: string; head?: ComponentChildren }) {
  const branched = hasTree(value);
  const tree = branched && valuesShown.value === 'tree';
  return (
    <div class="json-view" data-shown={tree ? 'tree' : 'raw'}>
      <div class="jv-bar">
        {head}
        {branched && (
          <div class="pills jv-ways" role="radiogroup" aria-label={`How ${label} is shown`}>
            <button type="button" role="radio" aria-checked={!tree} onClick={() => showValues('raw')}>
              Raw
            </button>
            <button type="button" role="radio" aria-checked={tree} onClick={() => showValues('tree')}>
              Tree
            </button>
          </div>
        )}
        <CopyJson value={value} label={label} />
      </div>
      {tree ? (
        <JsonTree value={value} label={label} />
      ) : (
        <pre class={classes('code-box', rawClass)} aria-label={label}>
          <WithRunning text={raw} />
        </pre>
      )}
    </div>
  );
}

/** Copy, which puts the value's JSON on the clipboard and says for a moment that it did, or could not. */
function CopyJson({ value, label }: { value: unknown; label: string }) {
  const [copied, setCopied] = useState<Copied>('idle');
  const press = () =>
    void onClipboard(copyOf(value)).then(
      () => setCopied('copied'),
      () => setCopied('failed'),
    );
  useLayoutEffect(() => {
    if (copied === 'idle') return;
    const back = setTimeout(() => setCopied('idle'), SAYS_FOR);
    return () => clearTimeout(back);
  }, [copied]);
  return (
    <button type="button" class="ghost jv-copy" data-copied={copied} aria-label={`Copy ${label} as JSON`} title="Copy it as JSON, whichever way it is shown" onClick={press}>
      {copyWord(copied)}
    </button>
  );
}

/** The tree of `value`: its lines, with what the reader folded or unfolded from how it starts. */
export function JsonTree({ value, label }: { value: unknown; label: string }) {
  const [turned, setTurned] = useState<ReadonlySet<string>>(new Set());
  const tree = useRef<HTMLDivElement>(null);
  // Kept as the side panel's tree is, for keys alone: one line tabbed into, each saying how deep it is.
  useLayoutEffect(() => (tree.current ? keepTree(tree.current) : undefined), []);
  const turn = (path: string) => setTurned((was) => turnedWith(was, path));
  return (
    <div ref={tree} class="page-tree jv-tree" aria-label={label}>
      <Lines lines={linesIn(value)} turned={turned} turn={turn} />
    </div>
  );
}

interface LinesProps {
  lines: JsonLine[];
  turned: ReadonlySet<string>;
  turn: (path: string) => void;
}

/** The lines of one branch: the first `FIRST` of them, and a line that draws more where it holds more. */
function Lines({ lines, turned, turn }: LinesProps) {
  const [drawn, setDrawn] = useState(FIRST);
  const left = lines.length - drawn;
  return (
    <>
      {lines.slice(0, drawn).map((line) => (line.kind === 'branch' ? <Branch key={line.path} line={line} turned={turned} turn={turn} /> : <Leaf key={line.path} line={line} />))}
      {left > 0 && (
        <div class="nav-row nav-line marked inner jv-line">
          <span class="nav-twist" aria-hidden="true" />
          <button type="button" class="nav-item jv-more" onClick={() => setDrawn((was) => was + FIRST)}>
            <span class="truncate">{moreSays(left)}</span>
          </button>
        </div>
      )}
    </>
  );
}

/** An object or a list: its toggle, its key and its count, and what is in it while unfolded, one step in. */
function Branch({ line, turned, turn }: { line: Extract<JsonLine, { kind: 'branch' }>; turned: ReadonlySet<string>; turn: (path: string) => void }) {
  const open = isOpen(line.path, line.depth, turned);
  const empty = line.count === 0;
  return (
    <div class="jv-entry" data-path={line.path}>
      <div class="nav-row nav-line marked inner jv-line jv-branch">
        {empty ? (
          <span class="nav-twist" aria-hidden="true" />
        ) : (
          <button type="button" class="nav-twist" aria-label={open ? `Fold ${line.key}` : `Unfold ${line.key}`} aria-expanded={open} onClick={() => turn(line.path)}>
            <Twist open={open} />
          </button>
        )}
        <button type="button" class="nav-item" aria-expanded={empty ? undefined : open} onClick={() => !empty && turn(line.path)}>
          <span class="truncate">
            <span class="jv-key">{line.key}</span> <span class="jv-count">{countSays(line)}</span>
          </span>
        </button>
      </div>
      {open && !empty && (
        <div class="tree">
          <Lines lines={linesIn(line.value, line.path, line.depth + 1)} turned={turned} turn={turn} />
        </div>
      )}
    </div>
  );
}

/** A value that is no object or list: its key and its value on one line, the value clipped by the line and whole on hover. */
function Leaf({ line }: { line: Extract<JsonLine, { kind: 'leaf' }> }) {
  return (
    <div class="nav-row nav-line marked inner jv-line jv-leaf" data-path={line.path}>
      <span class="nav-twist" aria-hidden="true" />
      <button type="button" class="nav-item" title={line.whole}>
        <span class="truncate">
          <span class="jv-key">{line.key}</span>
          <span class="jv-colon">: </span>
          <span class={classes('jv-value', `jv-${line.type}`)}>
            <WithRunning text={line.says} plain />
          </span>
        </span>
      </button>
    </div>
  );
}
