// A run's steps as a graph (card 930; the owner, 2026-12-04, beside a CI service's run summary): each step a node, laid out
// left to right in the order they can run, with an edge from each step to what it needs, and the steps that ran side
// by side stacked in one column. Drawn by `views/rungraph.tsx`; functions of plain values, with their cases
// (`rungraph.test.ts`).
//
// It is made of what the run records. The steps are its process's steps as laid out (`boxesOf` in `laidout.ts`), each
// lit by how the run came to it, a step that stands for many (`row-`, each row a step of its own) one node of them all,
// and one the run never came to drawn as not run: beside the step that ran in its place where one did (the way it did
// not take: `had`, where the row was new, beside `row`), else after what it follows. A behaviour decides one step at a time and
// says no needs, so where its graph says none (`needs`), a step needs the column before it, and the columns are the
// run's own: a step that began before the steps of the column before it had all ended ran beside them, and stands in
// that column; one that began after begins the next. A step with nothing laid out for it is drawn where it began.

import type { Box, Lit } from './laidout.ts';
import type { Step } from './gave.ts';

/** One node: a step as laid out, the run's steps it stands for, where it stands, and what it did and for how long. */
export interface Node {
  key: string;
  says: string;
  lit: Lit;
  /** The run's steps it stands for, in the order they began: none where the run never came to it. */
  steps: Step[];
  /** The action its first step did, as the blueprint decided it. */
  action: string | null;
  /** How long it took, from the first of its steps beginning to the last ending (to `now` while one runs); none where it never ran. */
  took: number | null;
  column: number;
  row: number;
  extra: boolean;
}

export interface Edge {
  from: string;
  to: string;
}

export interface RunGraph {
  nodes: Node[];
  edges: Edge[];
  columns: number;
  /** The most nodes any column holds. */
  rows: number;
}

/** When a node's steps began and ended (`now` for one that runs): none for one that never ran. */
function spanOf(steps: Step[], now: number): { began: number; ended: number } | null {
  if (steps.length === 0) return null;
  return { began: Math.min(...steps.map((one) => one.started)), ended: Math.max(...steps.map((one) => one.finished ?? now)) };
}

/** Whether a box stands for a step of `key`: itself, or one of a fan of steps whose keys begin with its own. */
const standsFor = (box: string, key: string): boolean => (box.endsWith('-') ? key.startsWith(box) : key === box);

/**
 * The boxes a view of a run's steps shows (card 975): those it shows a line of, by its own key or a step it stands for;
 * every one where `shown` is none, as where the view leaves nothing out.
 */
export function shownBoxes(boxes: Box[], shown: ReadonlySet<string> | null): Box[] {
  if (!shown) return boxes;
  return boxes.filter((box) => [...shown].some((key) => standsFor(box.key, key)));
}

/**
 * The graph of a run: `boxes` its process's steps as laid out and lit by it, `steps` the run's own, `needs` what its
 * graph says each step needs (empty where it says nothing, as a behaviour's does), `now` for what still runs.
 */
export function runGraphOf(boxes: Box[], steps: Step[], needs: Edge[], now: number): RunGraph {
  const nodes: Node[] = boxes.map((box) => {
    const mine = steps.filter((one) => standsFor(box.key, one.step)).sort((a, b) => a.started - b.started);
    const span = spanOf(mine, now);
    return { key: box.key, says: box.says, lit: box.lit, steps: mine, action: mine[0]?.decided?.do ?? null, took: span ? span.ended - span.began : null, column: 0, row: 0, extra: box.extra };
  });
  const keys = new Set(nodes.map((one) => one.key));
  const said = needs.filter((one) => keys.has(one.from) && keys.has(one.to) && one.from !== one.to);
  if (said.length > 0) {
    // What its graph says: each step one column past the furthest it needs, in the order they are laid out.
    const at = new Map<string, number>();
    for (let pass = 0; pass < nodes.length; pass += 1)
      for (const node of nodes) at.set(node.key, Math.max(0, ...said.filter((one) => one.to === node.key).map((one) => (at.get(one.from) ?? 0) + 1)));
    for (const node of nodes) node.column = at.get(node.key) ?? 0;
  } else {
    // The run's own columns: one that began before the column before it had ended ran beside it. What never ran waits
    // for the next step that did, and stands beside it; with none after it, each is a column of its own.
    let column = -1;
    let ended = -Infinity;
    let pending: Node[] = [];
    for (const node of nodes) {
      const span = spanOf(node.steps, now);
      if (!span) {
        pending.push(node);
        continue;
      }
      if (column >= 0 && span.began < ended && pending.length === 0) ended = Math.max(ended, span.ended);
      else {
        column += 1;
        ended = span.ended;
      }
      node.column = column;
      for (const one of pending) one.column = column;
      pending = [];
    }
    for (const one of pending) one.column = ++column;
  }
  const columns = nodes.reduce((most, one) => Math.max(most, one.column + 1), 0);
  const counts = new Array<number>(columns).fill(0);
  // In a column, what ran first, then what never ran beside it.
  for (const node of [...nodes.filter((one) => one.steps.length > 0), ...nodes.filter((one) => one.steps.length === 0)]) node.row = counts[node.column]!++;
  const edges: Edge[] =
    said.length > 0
      ? said.map(({ from, to }) => ({ from, to }))
      : nodes.flatMap((to) => nodes.filter((from) => from.column === to.column - 1).map((from) => ({ from: from.key, to: to.key })));
  return { nodes, edges, columns, rows: Math.max(0, ...counts) };
}

/** A node's place on the canvas, its top left, in the canvas's own units: columns left to right, a column's nodes one under another about its middle. */
export const NODE = { width: 190, height: 60, across: 52, down: 16 } as const;

export function placeOf(node: Pick<Node, 'column' | 'row'>, inColumn: number, rows: number): { x: number; y: number } {
  const tall = rows * NODE.height + (rows - 1) * NODE.down;
  const mine = inColumn * NODE.height + (inColumn - 1) * NODE.down;
  return { x: node.column * (NODE.width + NODE.across), y: (tall - mine) / 2 + node.row * (NODE.height + NODE.down) };
}

/** How big the graph is drawn, in the canvas's own units. */
export function extentOf(graph: Pick<RunGraph, 'columns' | 'rows'>): { width: number; height: number } {
  return { width: Math.max(0, graph.columns * NODE.width + (graph.columns - 1) * NODE.across), height: Math.max(0, graph.rows * NODE.height + (graph.rows - 1) * NODE.down) };
}

/** How the canvas is moved and scaled: a point of the graph at `x`, `y` is drawn at `x * k + dx`, `y * k + dy`. */
export interface Seen {
  k: number;
  dx: number;
  dy: number;
}

/** The view that fits a graph `extent` in a canvas `room` with `pad` about it: never larger than its own size, never smaller than `least`. */
export function fitted(extent: { width: number; height: number }, room: { width: number; height: number }, pad = 32, least = 0.2): Seen {
  if (extent.width <= 0 || extent.height <= 0) return { k: 1, dx: pad, dy: pad };
  const k = Math.max(least, Math.min(1, (room.width - 2 * pad) / extent.width, (room.height - 2 * pad) / extent.height));
  return { k, dx: (room.width - extent.width * k) / 2, dy: (room.height - extent.height * k) / 2 };
}

/** The view zoomed by `by` about the point `at` of the canvas, held between `least` and `most`. */
export function zoomed(seen: Seen, by: number, at: { x: number; y: number }, least = 0.2, most = 3): Seen {
  const k = Math.max(least, Math.min(most, seen.k * by));
  const scale = k / seen.k;
  return { k, dx: at.x - (at.x - seen.dx) * scale, dy: at.y - (at.y - seen.dy) * scale };
}

/** What a node is called where it stands for several steps: its key, and how many. */
export const calledOf = (node: Pick<Node, 'key' | 'says' | 'steps'>): string => {
  const name = node.says || node.key.replace(/-$/, '');
  return node.steps.length > 1 ? `${name} (${node.steps.length})` : name;
};
