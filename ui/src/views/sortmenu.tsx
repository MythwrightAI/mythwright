// What a view's records are sorted by, changed as Notion changes it: a line
// for each column it is sorted by, in turn, each with which way and a way
// to take it away; another added below; their order changed by dragging a
// line's handle, or by the up and down arrows on it. Drawn wherever it is
// asked for: the dropdown under a view's Sort (`viewtune.tsx`), and a line
// of a panel. Nothing is kept here but a line being carried.

import { useRef, useState } from 'preact/hooks';
import { heading } from '../table.ts';
import type { Field, Sort } from '../table.ts';
import { classes } from '../util.ts';
import { movedTo } from '../viewfilter.ts';
import { signs } from './signs.tsx';

/** A handle that carries a line: dragged up and down, or moved by the arrows while it has the keyboard. */
function Handle({ name, at, count, onMove, onCarry }: { name: string; at: number; count: number; onMove: (to: number) => void; onCarry: (event: PointerEvent) => void }) {
  return (
    <button
      type="button"
      class="ghost icon tune-grip"
      data-grip={at}
      aria-label={`Move the sort by ${name}: up and down arrows`}
      title="Drag, or press the up and down arrows, to sort by this before or after the others"
      onPointerDown={onCarry}
      onKeyDown={(event) => {
        const to = event.key === 'ArrowUp' ? at - 1 : event.key === 'ArrowDown' ? at + 1 : null;
        if (to === null) return;
        event.preventDefault();
        if (to >= 0 && to < count) onMove(to);
      }}
    >
      <svg width="12" height="14" viewBox="0 0 12 14" aria-hidden="true">
        {[3, 7, 11].flatMap((y) => [<circle key={`a${y}`} cx="4" cy={y} r="1.2" fill="currentColor" />, <circle key={`b${y}`} cx="8" cy={y} r="1.2" fill="currentColor" />])}
      </svg>
    </button>
  );
}

interface Props {
  /** Every column the view can be sorted by. */
  fields: Field[];
  sorts: Sort[];
  onChange: (next: Sort[]) => void;
  /** Why no second sort is offered, where one is not (a table too large to be sorted by more than one column at a time). */
  single?: string;
}

/** The lines of what a view is sorted by, in turn. */
export function SortEditor({ fields, sorts, onChange, single }: Props) {
  const lines = useRef<HTMLDivElement>(null);
  const [carried, setCarried] = useState<{ from: number; to: number } | null>(null);
  const unused = fields.filter((field) => !sorts.some((one) => one.field === field.name));
  const called = (name: string) => heading(fields.find((field) => field.name === name) ?? { name });
  /** Moves a line and gives its handle the keyboard where it now is. */
  const move = (from: number, to: number) => {
    onChange(movedTo(sorts, from, to));
    requestAnimationFrame(() => lines.current?.querySelector<HTMLElement>(`[data-grip="${to}"]`)?.focus());
  };
  /** Carries a line by its handle: where it lands is the line the pointer is over, and it is moved there as it is let go. */
  const carry = (from: number) => (event: PointerEvent) => {
    if (event.button !== 0) return;
    event.preventDefault();
    const boxes = [...(lines.current?.querySelectorAll<HTMLElement>('.tune-sort') ?? [])].map((one) => one.getBoundingClientRect());
    const landing = (y: number) => {
      const over = boxes.findIndex((box) => y < box.top + box.height / 2);
      return over < 0 ? boxes.length - 1 : over;
    };
    let to = from;
    setCarried({ from, to });
    const moved = (next: PointerEvent) => {
      to = landing(next.clientY);
      setCarried({ from, to });
    };
    const done = (end: Event) => {
      window.removeEventListener('pointermove', moved);
      window.removeEventListener('pointerup', done);
      window.removeEventListener('pointercancel', done);
      setCarried(null);
      if (end.type === 'pointerup' && to !== from) onChange(movedTo(sorts, from, to));
    };
    window.addEventListener('pointermove', moved);
    window.addEventListener('pointerup', done);
    window.addEventListener('pointercancel', done);
  };
  const shown = carried ? movedTo(sorts, carried.from, carried.to) : sorts;
  return (
    <div class="tune-sorts">
      <div ref={lines} class="tune-sort-lines" role="list" aria-label="Sorted by, in turn">
        {shown.map((one, at) => {
          const name = called(one.field);
          const choices = fields.filter((field) => field.name === one.field || !sorts.some((other) => other.field === field.name));
          return (
            <div key={one.field} role="listitem" class={classes('tune-sort', carried?.to === at && 'carried')}>
              {shown.length > 1 ? <Handle name={name} at={at} count={shown.length} onMove={(to) => move(at, to)} onCarry={carry(sorts.findIndex((each) => each.field === one.field))} /> : <span class="tune-grip-room" />}
              <select data-first={at === 0 ? '' : undefined} class="tune-value grow" aria-label={`Sorted by, ${at + 1} of ${shown.length}`} value={one.field} onChange={(event) => onChange(sorts.map((each, nth) => (nth === at ? { ...each, field: event.currentTarget.value } : each)))}>
                {choices.map((field) => (
                  <option key={field.name} value={field.name}>
                    {heading(field)}
                  </option>
                ))}
              </select>
              <select class="tune-value" aria-label={`Which way ${name} is sorted`} value={one.down ? 'down' : 'up'} onChange={(event) => onChange(sorts.map((each, nth) => (nth === at ? { ...each, down: event.currentTarget.value === 'down' } : each)))}>
                <option value="up">Ascending</option>
                <option value="down">Descending</option>
              </select>
              <button type="button" class="ghost icon tune-remove" aria-label={`Do not sort by ${name}`} title="Remove this sort" onClick={() => onChange(sorts.filter((_, nth) => nth !== at))}>
                {signs.cross()}
              </button>
            </div>
          );
        })}
      </div>
      <div class="tune-sort-acts">
        {unused.length > 0 && (
          <button type="button" class="ghost tune-add" disabled={sorts.length > 0 && single !== undefined} title={sorts.length > 0 && single ? single : 'Sort rows alike in those above by another column'} onClick={() => onChange([...sorts, { field: unused[0]!.name, down: false }])}>
            {signs.plus()}
            Add a sort
          </button>
        )}
        {sorts.length > 0 && (
          <button type="button" class="ghost tune-clear" title="Show the rows as they were added" onClick={() => onChange([])}>
            {signs.bin()}
            Delete sort
          </button>
        )}
      </div>
    </div>
  );
}
