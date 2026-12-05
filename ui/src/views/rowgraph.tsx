// A view of a table laid out as a graph (`rowgraph.ts`): the rows the view
// shows, filtered and searched as it is, each a thing, and what each names
// (a relation to its own table or another) a line to it, drawn on the one
// stage every graph of the client has (`graphstage.tsx`). Gathered by a
// field, each row is in its group's colour, which the legend over the
// stage says. Dragged to move it, the wheel or a pinch to zoom, Fit, + and
// − beside the legend; a row pressed opens as a row of the table does
// (`onOpen`), and a thing of another table opens as its relation's link
// does (`onBeside`, else `openNamed`). The keyboard goes from thing to
// thing by the arrows, and Enter opens the one chosen.

import { many } from '../util.ts';
import { useEffect, useMemo, useRef } from 'preact/hooks';
import { drawnOf } from '../graph.ts';
import { phone } from '../phone.ts';
import { ALL_KINDS, rowGraph } from '../rowgraph.ts';
import type { Field, Named, Row } from '../table.ts';
import { GraphStage } from './graphstage.tsx';
import type { StageHandle } from './graphstage.tsx';
import { openNamed } from './relation.tsx';
import { useKept } from './returned.tsx';
import { signs } from './signs.tsx';

export interface RowGraphProps {
  /** Which table, and where what the reader does in its view is kept. */
  of: { project: string; name: string };
  at: string;
  rows: Row[];
  fields: Field[];
  named?: Named;
  /** The field the view gathers its rows by, where it does, and what each thing it holds is called. */
  group?: Field;
  say?: (field: string, thing: string) => string;
  /** What one row is called: `pipeline`. */
  what: string;
  onOpen: (row: Row) => void;
  /** What a thing of another table opens as, where it is no table the client opens (a list's own). */
  onBeside?: (of: string, id: string) => void;
  /** What another table is called, in the legend. */
  called?: (of: string) => string;
  /** The row marked as the one asked for, by its id. */
  current?: string | null;
}

export function RowGraph({ of, at, rows, fields, named, group, say, what, onOpen, onBeside, called, current }: RowGraphProps) {
  const others = named ?? {};
  const made = useMemo(
    () => rowGraph({ table: of.name, rows, fields, named: others, group, say, called, rowsCalled: `${what[0]!.toUpperCase()}${many(what).slice(1)}` }),
    [of.name, rows, fields, named, group, what],
  );
  const drawn = useMemo(() => drawnOf(made.read, ALL_KINDS, ''), [made]);
  const [chosen, setChosen] = useKept<string | null>(`rowgraph.chosen.${at}`, current ?? null);
  const stage = useRef<StageHandle>(null);
  // The row somebody asked to see is the one chosen, each time it is asked.
  useEffect(() => {
    if (current) setChosen(current);
  }, [current]);
  const open = (i: number) => {
    const thing = made.things.get(drawn.nodes[i]!.id);
    if (!thing) return;
    if ('row' in thing) onOpen(thing.row);
    else if (onBeside) onBeside(thing.of, thing.id);
    else openNamed(of.project, thing.of, thing.id, others[thing.of]?.rows);
  };
  const choice = chosen === null ? null : (drawn.nodes[drawn.index.get(chosen) ?? -1] ?? null);
  const links = drawn.edges.length;
  return (
    <div class="rowgraph">
      <div class="rowgraph-bar">
        <ul class="rowgraph-legend" aria-label="What each colour is">
          {made.legend.map((line) => (
            <li key={`${line.kind} ${line.words}`} data-kind={line.kind}>
              <span class="graph-dot" data-kind={line.kind} />
              <span class="truncate">{line.words}</span>
              <span class="faint">{line.count}</span>
            </li>
          ))}
        </ul>
        <span class="grow" />
        <div class="rowgraph-acts" role="group" aria-label="Zoom">
          <button type="button" class="ghost icon" title="Zoom out" aria-label="Zoom out" onClick={() => stage.current?.act('graph.zoom-out')}>
            −
          </button>
          <button type="button" class="ghost icon" title="Zoom in" aria-label="Zoom in" onClick={() => stage.current?.act('graph.zoom-in')}>
            +
          </button>
          <button type="button" class="ghost" title="Show the whole graph" onClick={() => stage.current?.act('graph.fit')}>
            Fit
          </button>
        </div>
      </div>
      <GraphStage
        handle={stage}
        class="rowgraph-stage"
        drawn={drawn}
        dims={2}
        kept={`rowgraph.${at}`}
        chosenId={chosen}
        setChosenId={setChosen}
        onInfo={open}
        onCommand={(id, which) => (id === 'graph.page' && which !== null ? (open(which), true) : false)}
        label={`Graph of ${rows.length} ${rows.length === 1 ? what : many(what)}: ${drawn.nodes.length} things, ${links} links. Arrows go from thing to thing, Enter opens it.`}
        of={`${of.project}:${of.name}`}
        read
      >
        {drawn.nodes.length === 0 && (
          <div class="graph-said">
            <p>{`No ${what} is shown with this view's filter and search.`}</p>
          </div>
        )}
        <p class="graph-status" aria-live="polite">
          {choice ? (
            <>
              <span class="graph-dot" data-kind={choice.kind} />
              <strong class="truncate">{choice.title}</strong>
              <span class="faint">
                {choice.links_in + choice.links_out} {choice.links_in + choice.links_out === 1 ? 'link' : 'links'}
              </span>
            </>
          ) : (
            <span class="faint">{phone.value ? 'Drag to move · pinch to zoom' : `Drag to move · scroll to zoom · press a ${what} to open it`}</span>
          )}
        </p>
        <span class="graph-mark faint" aria-hidden="true">
          {signs.graph(14)}
        </span>
      </GraphStage>
    </div>
  );
}
