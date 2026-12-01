// A workspace's graph as the page has it: its wikis' pages, its projects'
// documents, cards and records, and what links them, read from the daemon
// once (`GET /api/workspaces/{id}/graph`) and again whenever something it
// holds may have changed (`touches`), never on a timer.
//
// What is drawn of it (`drawnOf`), what each thing is drawn as, which is
// beside which, which one the arrows go to (`toward`), what its drawer
// says of it and where its page is are worked out here, of plain values,
// with their cases (`graph.test.ts`). Where each thing stands is
// `graphlayout.ts`; the page is `views/graph.tsx`.

import { call } from './api.ts';
import type { FleetEvent } from './api.ts';
import type { Paged } from './drawerpage.ts';

export type Kind = 'topic' | 'document' | 'card' | 'record';
export const KINDS: readonly Kind[] = ['topic', 'document', 'card', 'record'];
/** What the things of each kind are called, together and one by one. */
export const KIND_CALLED: Record<Kind, { many: string; one: string }> = {
  topic: { many: 'Pages', one: 'Page' },
  document: { many: 'Documents', one: 'Document' },
  card: { many: 'Cards', one: 'Card' },
  record: { many: 'Records', one: 'Record' },
};
/** The theme's colour each kind is drawn in, by its token: the quiet ones a theme has for kinds of thing, never its accent. */
export const KIND_INK: Record<Kind, string> = { topic: 'info', document: 'ok', card: 'card', record: 'agent' };

/** A thing of the graph, as the daemon hands it. */
export interface GraphNode {
  id: string;
  kind: Kind;
  title: string;
  /** Its project; nothing for a page that is its workspace's own. */
  project: string | null;
  /** The table it is a record of: `board`, a library's name. */
  table?: string;
  /** Of a document, where its file is in its project. */
  path?: string;
  links_in: number;
  links_out: number;
}

/** What links one thing to another: `link` for what a page or a document says, else the field that names it. */
export interface GraphEdge {
  from: string;
  to: string;
  via: string;
}

/** A workspace's graph as it was read. */
export interface Read {
  workspace: string;
  nodes: GraphNode[];
  edges: GraphEdge[];
}

const at = (text: string) => encodeURIComponent(text);

export const graphApi = {
  /** The workspace's graph, of one project of it where one is said. */
  read: (workspace: string, project: string | null) =>
    call<Read>('GET', `/workspaces/${at(workspace)}/graph${project ? `?project=${at(project)}` : ''}`),
};

/** What is drawn: the things, the edges among them, each thing's place among them, and who links to it and whom it links to, each once. */
export interface Drawn {
  nodes: GraphNode[];
  edges: GraphEdge[];
  index: Map<string, number>;
  ins: number[][];
  outs: number[][];
}

/** Whether a thing's title holds what was sought, whatever its capitals. */
export function holds(node: Pick<GraphNode, 'title' | 'id'>, sought: string): boolean {
  const words = sought.trim().toLowerCase();
  return words === '' || node.title.toLowerCase().includes(words) || node.id.toLowerCase() === words;
}

/**
 * What is drawn of what was read: the things of the kinds shown whose title
 * holds what was sought, in the order read, the edges between two of them,
 * and each thing's links counted among those.
 */
export function drawnOf(read: Read | null, kinds: readonly Kind[], sought: string): Drawn {
  const nodes = (read?.nodes ?? []).filter((node) => kinds.includes(node.kind) && holds(node, sought));
  const index = new Map(nodes.map((node, i) => [node.id, i]));
  const edges = (read?.edges ?? []).filter((edge) => index.has(edge.from) && index.has(edge.to) && edge.from !== edge.to);
  const ins = nodes.map(() => new Set<number>());
  const outs = nodes.map(() => new Set<number>());
  for (const edge of edges) {
    const from = index.get(edge.from)!;
    const to = index.get(edge.to)!;
    outs[from]!.add(to);
    ins[to]!.add(from);
  }
  const counted = nodes.map((node, i) => ({ ...node, links_in: ins[i]!.size, links_out: outs[i]!.size }));
  return { nodes: counted, edges, index, ins: ins.map((one) => [...one]), outs: outs.map((one) => [...one]) };
}

/** The things beside the one at `i`: those it links to and those that link to it. */
export function besideOf(drawn: Drawn, i: number): Set<number> {
  return new Set([...(drawn.ins[i] ?? []), ...(drawn.outs[i] ?? [])]);
}

/** How large a thing is drawn, in the units it is laid out in: larger for more links, never past a size. */
export function radiusOf(node: Pick<GraphNode, 'links_in' | 'links_out'>): number {
  return Math.min(16, 3.5 + 1.8 * Math.sqrt(node.links_in + node.links_out));
}

/** The things whose names are drawn though nobody points at them: the most linked, as many as `most`, each with a link at least. */
export function namedAlways(drawn: Drawn, most: number): Set<number> {
  const linked = drawn.nodes.map((node, i) => [node.links_in + node.links_out, i] as const).filter(([links]) => links >= 3);
  linked.sort((a, b) => b[0] - a[0] || a[1] - b[1]);
  return new Set(linked.slice(0, most).map(([, i]) => i));
}

export type Way = 'left' | 'right' | 'up' | 'down';
const WAYS: Record<Way, [number, number]> = { left: [-1, 0], right: [1, 0], up: [0, -1], down: [0, 1] };

/**
 * Which thing the arrow `way` goes to from the one at `from`, by where each is
 * seen (`seen`, on the screen: down is a larger y): of those beside it, the
 * one nearest that way (within sixty degrees of it, the nearer and the
 * straighter the better); where none is beside it that way, of every other.
 * Nothing where nothing is that way.
 */
export function toward(drawn: Drawn, from: number, way: Way, seen: (i: number) => [number, number]): number | null {
  const [wx, wy] = WAYS[way];
  const [fx, fy] = seen(from);
  const best = (among: Iterable<number>) => {
    let found: number | null = null;
    let score = Infinity;
    for (const i of among) {
      if (i === from) continue;
      const [x, y] = seen(i);
      const dx = x - fx;
      const dy = y - fy;
      const far = Math.hypot(dx, dy);
      if (far < 1e-6) continue;
      const along = (dx * wx + dy * wy) / far;
      if (along < 0.5) continue;
      const scored = far * (2 - along);
      if (scored < score) {
        score = scored;
        found = i;
      }
    }
    return found;
  };
  return best(besideOf(drawn, from)) ?? best(drawn.nodes.keys());
}

/** A line as it reads: a link or a picture by its words, and no marks of emphasis or code. */
function wordsOf(line: string): string {
  return line
    .replace(/!?\[([^\]]*)\]\([^)]*\)/g, '$1')
    .replace(/(\*\*|__|`)/g, '')
    .replace(/(^|\s)[*_]([^*_\s][^*_]*)[*_](?=\s|$|[.,;:!?])/g, '$1$2');
}

/** The lines a thing's drawer begins with: its summary, or the first of what it says, a few lines and no more. */
export function summaryOf(kind: Kind, data: Record<string, unknown>, title: string): string {
  const text = (name: string) => (typeof data[name] === 'string' ? (data[name] as string) : '');
  const first = (['summary', 'body', 'description', 'notes'] as const).map(text).find((one) => one.trim() !== '');
  const said = first ?? (kind === 'record' ? Object.entries(data).find(([name, value]) => name !== 'title' && typeof value === 'string' && value.trim().length > 20 && value !== title)?.[1] : undefined);
  if (typeof said !== 'string') return '';
  const lines = said
    .split('\n')
    .map((line) => wordsOf(line.replace(/^\s{0,3}(#{1,6}\s+|[-*+]\s+|>\s?)/, '')).trim())
    .filter((line) => line !== '' && !/^(```|~~~|---)/.test(line));
  // A document begins with its title as a heading, which the drawer says already.
  if (lines[0] === title) lines.shift();
  const kept = lines.slice(0, 3).join(' ');
  return kept.length > 280 ? `${kept.slice(0, 279).trimEnd()}…` : kept;
}

/** Where a thing's page is: a page of a wiki, a card on its board, a row over its table, a document as its file. */
export function pagedOf(node: GraphNode): Paged | null {
  if (node.kind === 'topic') return { tab: { kind: 'topic', id: node.id } };
  if (!node.project) return null;
  if (node.kind === 'card') return { tab: { kind: 'board', project: node.project }, card: node.id };
  if (node.kind === 'document' && node.path) return { tab: { kind: 'file', project: node.project, path: node.path } };
  if (node.kind === 'record' && node.table) return { tab: { kind: 'table', project: node.project, name: node.table }, row: node.id };
  return null;
}

/** What links them, in words: a link written, or the field that names it (`part_of` is `part of`). */
export function viaSaid(via: string): string {
  return via === 'link' ? 'links' : via.replace(/_/g, ' ');
}

/**
 * Whether something said may change the graph of a workspace whose
 * projects are `projects`: a page (whatever its place: which workspace a
 * page is of is the daemon's to say), a card or a record of one of them, a
 * document of one written, a table declared, or where a project is.
 */
export function touches(event: Pick<FleetEvent, 'topic' | 'data'>, projects: readonly string[]): boolean {
  const { topic, data } = event;
  const project = typeof data?.project === 'string' ? data.project : null;
  if (topic.startsWith('topic.')) return true;
  if (topic.startsWith('workspace.') || topic === 'project.placed' || topic === 'project.removed') return true;
  // What is said of a card or a record that changes nothing of what it is called or names (a move, a comment) is not heard.
  if (WRITTEN.test(topic) || topic.startsWith('collection.')) return project === '@' || (project !== null && projects.includes(project));
  if (topic === 'project.file.changed') return project !== null && projects.includes(project) && typeof data?.path === 'string' && data.path.endsWith('.md');
  return false;
}

const WRITTEN = /^(record|board\.item)\.(created|updated|removed)$/;

/** The events `touches` is asked of. */
export const FOLLOWED = ['topic.*', 'record.*', 'board.item.*', 'collection.*', 'workspace.*', 'project.placed', 'project.removed', 'project.file.changed'];
