// A view of a table laid out as a graph (`views/rowgraph.tsx`): its rows
// as things and what they say of each other as links. A link is what a
// row already says: a field that names records (`record`, `records`), of
// its own table (a card that waits on cards) or of another (a record that
// names a document); a row of its own table the view does not show is
// drawn by none, and what another table holds is drawn beside the rows
// once, as the thing it is, linked to each row that names it. A list that
// is no table names its own (`@sources`, `@tables` of a project's
// pipelines, `pipelinerows.ts`), and is drawn the same way.
//
// Where the view gathers its rows by a field, each is drawn in the colour
// of the first thing it is gathered under; what is beside the rows is in
// a colour of its table's. There are four colours of things (`KIND_INK`),
// and a fifth group is drawn in the first's again: the legend says which.
//
// It comes to what the workspace's graph is drawn of (`graph.ts`'s
// `Read`), so that one stage draws both (`views/graphstage.tsx`). These
// are functions of plain values, with their cases in `rowgraph.test.ts`.

import { KINDS } from './graph.ts';
import type { GraphEdge, GraphNode, Kind, Read } from './graph.ts';
import { idsOf, knownBy } from './table.ts';
import type { Field, Named, Row } from './table.ts';

/** What a row is drawn as, in turn, where the rows are gathered: the first group first. */
const ROW_KINDS: readonly Kind[] = ['record', 'card', 'document', 'topic'];
/** What a thing beside the rows is drawn as, by its table, in turn. */
const BESIDE_KINDS: readonly Kind[] = ['topic', 'document', 'card', 'record'];

/** One line of the legend: a colour and what is drawn in it, and how many. */
export interface Legend {
  kind: Kind;
  words: string;
  count: number;
}

/** What a table's rows come to as a graph: what the stage draws, what each thing drawn is, and its legend. */
export interface RowGraph {
  read: Read;
  /** Of each thing drawn by its id: a row of the table, or what another table holds (`of`, by its id there). */
  things: Map<string, { row: Row } | { of: string; id: string }>;
  legend: Legend[];
}

/** The id a thing of another table is drawn by: never a row's. */
export function besideId(of: string, id: string): string {
  return `~${of}:${id}`;
}

export interface Asked {
  /** The table the rows are of: a field naming its records names rows. */
  table: string;
  rows: Row[];
  fields: Field[];
  named: Named;
  /** What the rows are gathered by, where the view gathers them, and what each thing it holds is called. */
  group?: Field;
  say?: (field: string, thing: string) => string;
  /** What another table is called, as its things are told apart in the legend. */
  called?: (of: string) => string;
  /** What one row is called by: else what its table says it is known by. */
  title?: (row: Row) => string;
  /** What a row is called where its rows are not gathered: `Rows`. */
  rowsCalled?: string;
}

/** The things the rows are gathered under, in order: a choice's in the order it offers them, else as they come. */
function groupsOf(rows: Row[], group: Field): string[] {
  const seen = new Set<string>();
  for (const row of rows) for (const one of idsOf(row.data[group.name])) seen.add(one);
  if (group.kind !== 'choice') return [...seen];
  return [...group.of.filter((one) => seen.has(one)), ...[...seen].filter((one) => !group.of.includes(one))];
}

/** A table's rows as a graph: each row a thing, what its relations name linked to it. */
export function rowGraph(asked: Asked): RowGraph {
  const { table, rows, fields, named, group } = asked;
  const say = asked.say ?? ((_: string, thing: string) => thing);
  const title = asked.title ?? ((row: Row) => knownBy(row, fields));
  const things: RowGraph['things'] = new Map();
  const nodes: GraphNode[] = [];
  const edges: GraphEdge[] = [];
  const legend: Legend[] = [];
  const groups = group ? groupsOf(rows, group) : [];
  const kindOfGroup = (at: number) => ROW_KINDS[at % ROW_KINDS.length]!;
  if (group) {
    groups.forEach((one, at) => legend.push({ kind: kindOfGroup(at), words: say(group.name, one), count: 0 }));
    if (rows.some((row) => idsOf(row.data[group.name]).length === 0)) legend.push({ kind: kindOfGroup(groups.length), words: `No ${group.name}`, count: 0 });
  } else legend.push({ kind: ROW_KINDS[0]!, words: asked.rowsCalled ?? 'Rows', count: 0 });
  const counted = (words: string) => {
    const line = legend.find((one) => one.words === words);
    if (line) line.count += 1;
  };
  for (const row of rows) {
    let kind = ROW_KINDS[0]!;
    if (group) {
      const first = idsOf(row.data[group.name])[0];
      const at = first === undefined ? groups.length : groups.indexOf(first);
      kind = kindOfGroup(at);
      counted(first === undefined ? `No ${group.name}` : say(group.name, first));
    } else legend[0]!.count += 1;
    things.set(row.id, { row });
    nodes.push({ id: row.id, kind, title: title(row), project: null, links_in: 0, links_out: 0 });
  }
  const tables: string[] = [];
  // Two rows are linked once: a field and its reverse (what a card waits on, what it blocks) say the one link twice.
  const pairs = new Set<string>();
  const linked = (one: string, other: string) => {
    const pair = one < other ? `${one}\n${other}` : `${other}\n${one}`;
    if (pairs.has(pair)) return true;
    pairs.add(pair);
    return false;
  };
  const linking = fields.filter((field) => field.kind === 'record' || field.kind === 'records');
  for (const row of rows) {
    for (const field of linking) {
      const of = field.of[0] ?? '';
      for (const id of idsOf(row.data[field.name])) {
        if (of === table) {
          if (things.has(id) && id !== row.id && !linked(row.id, id)) edges.push({ from: row.id, to: id, via: field.name });
          continue;
        }
        const there = named[of]?.rows.find((one) => one.id === id);
        if (!there) continue;
        const at = besideId(of, id);
        if (!things.has(at)) {
          if (!tables.includes(of)) {
            tables.push(of);
            legend.push({ kind: BESIDE_KINDS[(tables.length - 1) % BESIDE_KINDS.length]!, words: asked.called?.(of) ?? of, count: 0 });
          }
          const kind = BESIDE_KINDS[tables.indexOf(of) % BESIDE_KINDS.length]!;
          things.set(at, { of, id });
          nodes.push({ id: at, kind, title: knownBy(there, named[of]!.fields), project: null, links_in: 0, links_out: 0 });
          counted(asked.called?.(of) ?? of);
        }
        edges.push({ from: row.id, to: at, via: field.name });
      }
    }
  }
  return { read: { workspace: table, nodes, edges }, things, legend: legend.filter((one) => one.count > 0) };
}

/** Every kind a row graph is drawn in: all of them, as the stage is handed what to draw (`drawnOf`). */
export const ALL_KINDS = KINDS;
