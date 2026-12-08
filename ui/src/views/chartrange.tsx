// A chart's x and y ranges typed (card 1060; the owner, 2026-12-07, on a zoomed chart's "Zoomed: Y 5 to 4,703 · Date
// Nov 28 to Dec 4": "can we make it so you input an x and y range for the zoom/focus?"). The line that says what a panel
// is zoomed to or held to is pressed to open this: a from and a to of each axis, each an input of its axis's kind (a
// date and time along a time, a number along a number, a place of a row along words; a log axis takes only what is
// above nothing), each first saying what is drawn now. A box left empty is that end of all of it. Enter zooms there,
// Escape leaves it as it was, and a range that is no range is said in a sentence and nothing zoomed.

import { useEffect, useRef, useState } from 'preact/hooks';
import { endWritten, rangeTyped } from '../chartlevel.ts';
import type { EndKind } from '../chartlevel.ts';
import type { Range } from '../chartzoom.ts';

/** One axis as the range is typed for it: what it is called, its kind, what is drawn now, all it reaches, and the places' words along words. */
export interface Ranged {
  name: string;
  kind: EndKind;
  now: Range;
  all: Range;
  labels?: string[];
}

export function ChartRange({ x, y, onZoom, onClose }: { x: Ranged; y: Ranged; onZoom: (x: Range | null, y: Range | null) => void; onClose: () => void }) {
  const first = (axis: Ranged) => ({ from: endWritten(axis.now.lo, axis.kind), to: endWritten(axis.now.hi, axis.kind) });
  const [typed, setTyped] = useState({ x: first(x), y: first(y) });
  const [wrong, setWrong] = useState<string | null>(null);
  const box = useRef<HTMLDivElement>(null);
  useEffect(() => box.current?.querySelector<HTMLElement>('input, select')?.focus(), []);
  const zoom = () => {
    const [nx, ny] = [rangeTyped(x.name, typed.x, x.kind, x.all), rangeTyped(y.name, typed.y, y.kind, y.all)];
    const said = [nx, ny].find((one) => typeof one === 'string');
    if (typeof said === 'string') return setWrong(said);
    onZoom(nx as Range | null, ny as Range | null);
  };
  const end = (axis: 'x' | 'y', which: 'from' | 'to') => {
    const of = axis === 'x' ? x : y;
    const value = typed[axis][which];
    const set = (next: string) => {
      setTyped((was) => ({ ...was, [axis]: { ...was[axis], [which]: next } }));
      setWrong(null);
    };
    const label = `${of.name} ${which}`;
    if (of.kind === 'words') {
      return (
        <select aria-label={label} value={value} onChange={(event) => set(event.currentTarget.value)}>
          <option value="">{which === 'from' ? 'The first' : 'The last'}</option>
          {(of.labels ?? []).map((words, at) => (
            <option key={at} value={String(at)}>
              {words}
            </option>
          ))}
        </select>
      );
    }
    return <input type={of.kind === 'time' ? 'datetime-local' : 'number'} aria-label={label} value={value} min={of.kind === 'log' ? '0' : undefined} step="any" placeholder={which === 'from' ? 'The least' : 'The most'} onInput={(event) => set(event.currentTarget.value)} />;
  };
  return (
    <div
      ref={box}
      class="chart-ranged"
      role="group"
      aria-label="Zoom to a range"
      onKeyDown={(event) => {
        if (event.key === 'Escape') {
          event.stopPropagation();
          onClose();
        } else if (event.key === 'Enter') {
          event.preventDefault();
          zoom();
        }
      }}
    >
      {(['x', 'y'] as const).map((axis) => (
        <span key={axis} class="chart-ranged-axis">
          <span class="chart-ranged-name">{(axis === 'x' ? x : y).name}</span>
          {end(axis, 'from')}
          <span class="faint">to</span>
          {end(axis, 'to')}
        </span>
      ))}
      <button type="button" class="chart-ranged-zoom" onClick={zoom}>
        Zoom
      </button>
      <button type="button" class="ghost" onClick={onClose}>
        Cancel
      </button>
      {wrong ? (
        <span class="chart-ranged-wrong" role="alert">
          {wrong}
        </span>
      ) : (
        <span class="faint chart-ranged-hint">An empty box is that end of it all.</span>
      )}
    </div>
  );
}
