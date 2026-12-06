// A run's steps as a CI service's run summary shows a workflow's (card 930): beside each other, the steps as a list (each its
// mark of how it stands, its name and how long it took, one that stands for many grouped under it) and the main room a
// canvas with each step a node (its mark, name, action and time) and an edge from each to what it needs, laid out left
// to right in the order they can run (`rungraph.ts`). The canvas is moved by a drag and by the wheel, zoomed with Ctrl
// (or ⌘) and the wheel or its corner's buttons, and fits the graph as it opens and as steps are added while nobody has
// moved it. A node pressed, or its line, is chosen in both and opened (`onOpen`: the step in the drawer, as a box of the
// row over a run opened it). The list goes by the arrows and j and k, Enter opening a step. A failed step is in the
// colour of what is wrong, what never ran is drawn dashed and faint, and a skipped step faint.
//
// It is drawn from the run as the page read it, which follows the daemon's events: nothing here asks on a timer.

import { useEffect, useLayoutEffect, useMemo, useRef, useState } from 'preact/hooks';
import type { Run } from '../api.ts';
import { boxesOf, litSaid } from '../laidout.ts';
import type { Lit } from '../laidout.ts';
import { calledOf, extentOf, fitted, NODE, placeOf, runGraphOf, shownBoxes, zoomed } from '../rungraph.ts';
import type { Edge, Node, Seen } from '../rungraph.ts';
import { classes, duration } from '../util.ts';
import { useLaidOut } from './processpage.tsx';

/** A step's mark of how it stands, as the row of boxes and the list draw it. */
function LitMark({ lit }: { lit: Lit }) {
  return <span class={classes('run-lit', `lit-${lit.replace(' ', '-')}`)} role="img" aria-label={litSaid(lit)} />;
}

/** How long a node took, in words: nothing where it never ran. */
const tookSaid = (node: Node): string => (node.took === null ? '' : duration(node.took));

/**
 * The steps of `run` (of the process `instance`) as a list beside a canvas; `needs` what its graph says each needs;
 * `only` the keys of the steps a view shows, where it leaves some out.
 */
export function RunGraph({ run, instance, needs, now, onOpen, only = null }: { run: Run; instance: string; needs: Edge[]; now: number; onOpen: (step: string) => void; only?: ReadonlySet<string> | null }) {
  const laid = useLaidOut(instance);
  const graph = useMemo(() => runGraphOf(shownBoxes(boxesOf(laid, run), only), run.steps ?? [], needs, now), [laid, run, needs, now, only && [...only].join('\n')]);
  const [chosen, setChosen] = useState<string | null>(null);
  const list = useRef<HTMLOListElement>(null);
  const open = (node: Node) => {
    setChosen(node.key);
    const first = node.steps[0];
    if (first) onOpen(first.step);
  };
  // The arrows and j and k go along the list, choosing as they go; Enter opens what is chosen, as a press does.
  const keyed = (event: KeyboardEvent) => {
    const step = event.key === 'ArrowDown' || event.key === 'j' ? 1 : event.key === 'ArrowUp' || event.key === 'k' ? -1 : 0;
    if (step === 0 || event.ctrlKey || event.metaKey || event.altKey) return;
    event.preventDefault();
    const at = Math.max(0, graph.nodes.findIndex((one) => one.key === chosen));
    const next = graph.nodes[Math.min(graph.nodes.length - 1, Math.max(0, chosen === null ? 0 : at + step))];
    if (!next) return;
    setChosen(next.key);
    list.current?.querySelector<HTMLElement>(`[data-node="${CSS.escape(next.key)}"]`)?.focus();
  };
  if (graph.nodes.length === 0) return <p class="faint run-graph-none">It has no steps yet.</p>;
  // As tall as its tallest column needs, within bounds: one row of steps leaves no empty room over and under it.
  const tall = Math.min(560, Math.max(300, 140 + graph.rows * (NODE.height + NODE.down)));
  return (
    <div class="run-graph" data-run={run.id} style={{ '--graph-tall': `${tall}px` }}>
      <ol class="run-list" ref={list} aria-label="Its steps" onKeyDown={keyed}>
        {graph.nodes.map((node) => (
          <li key={node.key} class={classes('run-list-item', `lit-${node.lit.replace(' ', '-')}`)}>
            <button type="button" class={classes('ghost run-list-line', node.key === chosen && 'chosen')} data-node={node.key} aria-current={node.key === chosen || undefined} disabled={node.steps.length === 0} title={`${calledOf(node)}: ${litSaid(node.lit)}`} onClick={() => open(node)}>
              <LitMark lit={node.lit} />
              <span class="truncate run-list-name">{calledOf(node)}</span>
              <span class="faint run-list-took">{tookSaid(node)}</span>
            </button>
            {/* A step that stands for many: each of them under it, as a CI service lists a matrix's jobs. */}
            {node.steps.length > 1 && (
              <ol class="run-list-many">
                {node.steps.map((one) => (
                  <li key={one.step}>
                    <button type="button" class="ghost run-list-line inner" data-step={one.step} onClick={() => (setChosen(node.key), onOpen(one.step))}>
                      <LitMark lit={one.status} />
                      <span class="truncate">{one.step}</span>
                      <span class="faint run-list-took">{duration((one.finished ?? now) - one.started)}</span>
                    </button>
                  </li>
                ))}
              </ol>
            )}
          </li>
        ))}
      </ol>
      <Canvas graph={graph} chosen={chosen} onNode={open} />
    </div>
  );
}

/** The graph drawn on a canvas that pans and zooms, fitted as it opens. */
function Canvas({ graph, chosen, onNode }: { graph: ReturnType<typeof runGraphOf>; chosen: string | null; onNode: (node: Node) => void }) {
  const room = useRef<HTMLDivElement>(null);
  const [seen, setSeen] = useState<Seen | null>(null);
  // Moved by somebody, it is left where they put it; until then it fits what is drawn, as steps are added.
  const moved = useRef(false);
  const extent = extentOf(graph);
  const fit = () => {
    const box = room.current?.getBoundingClientRect();
    // Never so small that a node cannot be read: past that, what does not fit is panned to.
    if (box && box.width > 0) setSeen(fitted(extent, { width: box.width, height: box.height }, 28, 0.5));
  };
  useLayoutEffect(() => {
    if (!moved.current) fit();
  }, [graph.columns, graph.rows]);
  useEffect(() => {
    const here = room.current;
    if (!here || typeof ResizeObserver === 'undefined') return;
    const sized = new ResizeObserver(() => !moved.current && fit());
    sized.observe(here);
    return () => sized.disconnect();
  }, [graph.columns, graph.rows]);
  // The wheel pans; with Ctrl or ⌘ it zooms about the pointer. Listened for as not passive, so the page does not scroll.
  useEffect(() => {
    const here = room.current;
    if (!here) return;
    const wheel = (event: WheelEvent) => {
      event.preventDefault();
      moved.current = true;
      const box = here.getBoundingClientRect();
      setSeen((was) => {
        const now = was ?? { k: 1, dx: 0, dy: 0 };
        if (event.ctrlKey || event.metaKey) return zoomed(now, Math.exp(-event.deltaY / 300), { x: event.clientX - box.left, y: event.clientY - box.top });
        return { ...now, dx: now.dx - event.deltaX, dy: now.dy - event.deltaY };
      });
    };
    here.addEventListener('wheel', wheel, { passive: false });
    return () => here.removeEventListener('wheel', wheel);
  }, []);
  // A drag on the canvas, not on a node, pans it.
  const dragging = useRef<{ x: number; y: number; from: Seen } | null>(null);
  const down = (event: PointerEvent) => {
    // Not on a node, nor on the corner's tools, whose press the canvas holding the pointer would take from them.
    if ((event.target as Element).closest('.run-node, .run-canvas-tools') || event.button !== 0 || !seen) return;
    dragging.current = { x: event.clientX, y: event.clientY, from: seen };
    (event.currentTarget as Element).setPointerCapture(event.pointerId);
  };
  const move = (event: PointerEvent) => {
    const was = dragging.current;
    if (!was) return;
    moved.current = true;
    setSeen({ ...was.from, dx: was.from.dx + event.clientX - was.x, dy: was.from.dy + event.clientY - was.y });
  };
  const up = () => (dragging.current = null);
  const zoomBy = (by: number) => {
    const box = room.current?.getBoundingClientRect();
    if (!box || !seen) return;
    moved.current = true;
    setSeen(zoomed(seen, by, { x: box.width / 2, y: box.height / 2 }));
  };
  const inColumn = (column: number) => graph.nodes.filter((one) => one.column === column).length;
  const places = new Map(graph.nodes.map((node) => [node.key, placeOf(node, inColumn(node.column), graph.rows)]));
  return (
    <div class="run-canvas" ref={room} onPointerDown={down} onPointerMove={move} onPointerUp={up} onPointerCancel={up} data-fitted={moved.current ? undefined : ''}>
      {seen && (
        <svg class="run-canvas-drawn" aria-label="Its steps as a graph" role="group">
          <g transform={`translate(${seen.dx} ${seen.dy}) scale(${seen.k})`}>
            {graph.edges.map((edge) => {
              const from = places.get(edge.from);
              const to = places.get(edge.to);
              if (!from || !to) return null;
              const [x1, y1, x2, y2] = [from.x + NODE.width, from.y + NODE.height / 2, to.x, to.y + NODE.height / 2];
              const bend = (x2 - x1) / 2;
              const never = graph.nodes.find((one) => one.key === edge.to)?.lit === 'not run';
              return <path key={`${edge.from}>${edge.to}`} class={classes('run-edge', never && 'never')} data-from={edge.from} data-to={edge.to} d={`M ${x1} ${y1} C ${x1 + bend} ${y1}, ${x2 - bend} ${y2}, ${x2} ${y2}`} />;
            })}
            {graph.nodes.map((node) => {
              const at = places.get(node.key)!;
              return (
                <g
                  key={node.key}
                  class={classes('run-node', `lit-${node.lit.replace(' ', '-')}`, node.key === chosen && 'chosen')}
                  data-node={node.key}
                  data-lit={node.lit}
                  transform={`translate(${at.x} ${at.y})`}
                  role="button"
                  aria-label={`${calledOf(node)}: ${litSaid(node.lit)}`}
                  onClick={() => node.steps.length > 0 && onNode(node)}
                >
                  <rect class="run-node-box" width={NODE.width} height={NODE.height} rx={8} />
                  <circle class="run-node-mark" cx={18} cy={22} r={6} />
                  <text class="run-node-name" x={32} y={26}>
                    {clip(calledOf(node), 19)}
                  </text>
                  <text class="run-node-action" x={14} y={46}>
                    {clip(node.action ?? (node.lit === 'not run' ? 'not run' : ''), 16)}
                  </text>
                  <text class="run-node-took" x={NODE.width - 12} y={46} text-anchor="end">
                    {tookSaid(node)}
                  </text>
                </g>
              );
            })}
          </g>
        </svg>
      )}
      <div class="run-canvas-tools">
        <button type="button" class="ghost icon" aria-label="Zoom in" title="Zoom in" onClick={() => zoomBy(1.25)}>
          +
        </button>
        <button type="button" class="ghost icon" aria-label="Zoom out" title="Zoom out" onClick={() => zoomBy(0.8)}>
          −
        </button>
        <button
          type="button"
          class="ghost run-canvas-fit"
          title="Fit the graph in the canvas"
          onClick={() => {
            moved.current = false;
            fit();
          }}
        >
          Fit
        </button>
      </div>
    </div>
  );
}

/** Words cut to `most` letters with an ellipsis, for a node's fixed room. */
const clip = (text: string, most: number): string => ([...text].length > most ? `${[...text].slice(0, most - 1).join('')}…` : text);
