// What the project's designer (`std/design`, D6) is asked from the canvas,
// and what comes back to be reviewed: the request as the blueprint takes
// it, a card of the project's `designs` read, the frames a card is making,
// and what of each file it changed, by node, to be outlined in its
// before and after. Plain functions, each held to its cases
// (`designagent.test.ts`); what asks, marks and reviews is
// `views/designagent.tsx`.

import { componentOfKey } from './designscreen.ts';

/** The table the designer's cards are kept in, and the blueprint that keeps them. */
export const DESIGNS = 'designs';
export const BLUEPRINT = 'std/design';

/** A file the designer answered with: what it was when it was asked (none where it is new) and what it would be. */
export interface Held {
  path: string;
  before: string | null;
  after: string;
}

/** One card of `designs`, read. */
export interface Ask {
  id: string;
  title: string;
  words: string;
  kind: 'screens' | 'change';
  status: 'making' | 'review' | 'accepted' | 'rejected' | 'failed';
  stage: string;
  agent: string;
  selection: string[];
  screens: string[];
  files: Held[];
  why: string;
  said: string;
  changes: string;
  turns: number;
  askedAt: number;
}

const text = (value: unknown): string => (typeof value === 'string' ? value : '');
const words = (value: unknown): string[] => (Array.isArray(value) ? value.map(String) : []);
const STATUSES: Ask['status'][] = ['making', 'review', 'accepted', 'rejected', 'failed'];

/** The files a card holds, as it keeps them (JSON text): none where they do not read. */
export function heldOf(said: unknown): Held[] {
  try {
    const all = JSON.parse(text(said) || '[]') as unknown;
    if (!Array.isArray(all)) return [];
    return all.flatMap((one): Held[] => {
      const file = one as Record<string, unknown>;
      return typeof file.path === 'string' && typeof file.after === 'string'
        ? [{ path: file.path, before: typeof file.before === 'string' ? file.before : null, after: file.after }]
        : [];
    });
  } catch {
    return [];
  }
}

/** A row of `designs` as a card of the designer's. */
export function readAsk(row: { id: string; data: Record<string, unknown> }): Ask {
  const data = row.data;
  const status = STATUSES.find((one) => one === data.status) ?? 'making';
  return {
    id: row.id,
    title: text(data.title) || row.id,
    words: text(data.words),
    kind: data.kind === 'change' ? 'change' : 'screens',
    status,
    stage: text(data.stage),
    agent: text(data.agent),
    selection: words(data.selection),
    screens: words(data.screens),
    files: heldOf(data.files),
    why: text(data.why),
    said: text(data.said),
    changes: text(data.changes),
    turns: typeof data.turns === 'number' ? data.turns : 1,
    askedAt: typeof data.asked_at === 'number' ? data.asked_at : 0,
  };
}

/** The file a frame of the canvas shows: a screen's, or a main component's (`component:<name>`). */
export function fileOfFrame(frame: string): string {
  const component = componentOfKey(frame);
  return component !== null ? `design/components/${component}.json` : `design/screens/${frame}.json`;
}

/** The frame a file is shown in, where it is a screen's or a component's. */
export function frameOfFile(path: string): string | null {
  const screen = /^design\/screens\/([^/]+)\.json$/.exec(path);
  if (screen) return screen[1]!;
  const component = /^design\/components\/([^/]+)\.json$/.exec(path);
  return component ? `component:${component[1]}` : null;
}

/** A node selected on the canvas as the designer is told of it: `<file>#<path>`. */
export const picked = (frame: string, node: string): string => `${fileOfFrame(frame)}#${node}`;

/** What `std/design` is applied with for a request: new screens, or a change to the nodes selected. */
export function asking(words: string, selection: { screen: string; nodes: string[] } | null, at: number): Record<string, unknown> {
  const picks = selection ? selection.nodes.map((node) => picked(selection.screen, node)) : [];
  return { words: words.trim(), selection: picks, asked_at: at };
}

/** What `std/design` is applied with for a verdict on a card. */
export function verdict(ask: string, said: 'accept' | 'changes' | 'reject', words = ''): Record<string, unknown> {
  return said === 'changes' ? { ask, verdict: said, words: words.trim() } : { ask, verdict: said };
}

/**
 * The frames being made, each with the card making it: a card's frames
 * while it is being made (those of what was selected; a request for new
 * screens has none until it is answered, and is drawn as a frame of its
 * own). The first card to name a frame is the one shown.
 */
export function makingFrames(asks: readonly Ask[]): Map<string, Ask> {
  const out = new Map<string, Ask>();
  for (const ask of asks) {
    if (ask.status !== 'making') continue;
    for (const frame of ask.screens) if (!out.has(frame)) out.set(frame, ask);
  }
  return out;
}

/** The requests for new screens being made, which have no frame of their own yet. */
export const makingNew = (asks: readonly Ask[]): Ask[] => asks.filter((ask) => ask.status === 'making' && ask.screens.length === 0);

/** Where a card stands, in a few words: who has it and what is happening. */
export function standing(ask: Ask): string {
  const who = ask.agent || 'the designer';
  switch (ask.status) {
    case 'making':
      return `${who} is making it: ${ask.stage || 'asked'}${ask.turns > 1 ? ` (turn ${ask.turns})` : ''}`;
    case 'review':
      return `Made by ${who}, waiting for review`;
    case 'accepted':
      return 'Accepted';
    case 'rejected':
      return 'Rejected: nothing was written';
    case 'failed':
      return 'Failed';
  }
}

type Tree = Record<string, unknown>;
const childrenOf = (node: Tree): Tree[] => (Array.isArray(node.children) ? (node.children as Tree[]) : []);
/** What a node says but its children: what is changed when it is. */
const own = (node: Tree): string => JSON.stringify(Object.fromEntries(Object.entries(node).filter(([key]) => key !== 'children')));

function index(node: Tree, into: Map<string, Tree>): void {
  if (typeof node.id === 'string' && !into.has(node.id)) into.set(node.id, node);
  for (const child of childrenOf(node)) index(child, into);
}

/** The root of a screen's or a component's file: none where it does not read. */
function rootOf(file: string | null): Tree | null {
  if (file === null) return null;
  try {
    const value = JSON.parse(file) as Tree;
    return value && typeof value.root === 'object' && value.root !== null ? (value.root as Tree) : null;
  } catch {
    return null;
  }
}

/**
 * What of a file the designer changed, node by node, in the order they
 * come: in `after`, each node that is new or says something else than it
 * did (its children aside), or whose children are others or in another
 * order; in `before`, each node that is gone.
 */
export function changedNodes(before: string | null, after: string): { after: string[]; gone: string[] } {
  const was = new Map<string, Tree>();
  const now = new Map<string, Tree>();
  const old = rootOf(before);
  const made = rootOf(after);
  if (old) index(old, was);
  if (made) index(made, now);
  const ids = (node: Tree) => childrenOf(node).map((child) => String(child.id)).join('\u0000');
  const changed = [...now.entries()].filter(([id, node]) => {
    const one = was.get(id);
    return !one || own(one) !== own(node) || ids(one) !== ids(node);
  });
  return { after: changed.map(([id]) => id), gone: [...was.keys()].filter((id) => !now.has(id)) };
}

/** The rules that outline `nodes` where a screen's page draws them: its own nodes and its instances, never what is inside one. */
export function outlined(nodes: readonly string[], colour = '#f59e0b'): string {
  if (!nodes.length) return '';
  const quoted = (id: string) => id.replace(/["\\]/g, '\\$&');
  const selectors = nodes.flatMap((id) => [`[data-node="${quoted(id)}"]:not([data-of])`, `[data-instance="${quoted(id)}"]`]);
  return `<style data-changed>${selectors.join(', ')} { outline: 2px solid ${colour} !important; outline-offset: -2px; }</style>`;
}
