// A workspace's tree in the side panel (card 865, G3; `crates/resources/src/tree.rs`): how its projects, its
// own pages and channels, folders of its own and links to any resource are arranged, above each group's outline. It is
// read once for each workspace as the workspaces are read, whichever is shown, so that choosing one asks the daemon
// nothing that says which is looked at (`tabbed.mjs`), and again as `workspace.arranged` (or a group or channel coming
// or going) says it changed; a tree nobody
// arranged (`nth` 0) is drawn as the panel always was. Each change is one operation, made against the implied nodes
// the tree drew at its top (`seen`), as the daemon asks. What is drawn of a tree is one table of cases with the
// daemon's (`treecases.json`, `drawn`).

import { effect, signal } from '@preact/signals';
import { call } from './api.ts';
import { gathered } from './gathered.ts';
import { stream } from './events.ts';
import { workspaces } from './spaces.ts';
import type { Tab } from './tab.ts';

/** One node of a tree as it is handed out: a thing by its key, or a folder of the tree's own. */
export type TreeNode = { thing: string } | { folder: string; name: string; items: TreeNode[] };

/** A tree as whoever reads it may see it, the implied nodes in place, and its links to what is gone for good. */
export interface Read {
  workspace: string;
  nth: number;
  items: TreeNode[];
  gone: string[];
}

/** Each workspace's tree, as last read. */
export const trees = signal<Record<string, Read>>({});

/** What the panel draws of a tree: its nodes that are there now, and the implied ones it does not name after them at the top. */
export function drawn(items: TreeNode[], implied: string[]): TreeNode[] {
  const named = new Set<string>();
  const walk = (all: TreeNode[]) => all.forEach((node) => ('thing' in node ? named.add(node.thing) : walk(node.items)));
  walk(items);
  const there = (all: TreeNode[]): TreeNode[] =>
    all.flatMap((node): TreeNode[] => {
      if ('folder' in node) return [{ folder: node.folder, name: node.name, items: there(node.items) }];
      return node.thing.startsWith('link:') || implied.includes(node.thing) ? [node] : [];
    });
  return [...there(items), ...implied.filter((key) => !named.has(key)).map((thing) => ({ thing }))];
}

/** The implied nodes a tree drew at its top, which an operation is made against. */
export function topOf(read: Read): string[] {
  return read.items.flatMap((node) => ('thing' in node && !node.thing.startsWith('link:') ? [node.thing] : []));
}

/** The trees asked for and not yet come, and those refused, which are not asked again as the workspaces are. */
const asking = new Set<string>();
const refused = new Set<string>();

/** Reads `workspace`'s tree again. */
export async function readTree(workspace: string): Promise<void> {
  asking.add(workspace);
  try {
    const read = await gathered<Read>(`/workspaces/${encodeURIComponent(workspace)}/tree`);
    if (workspaces.peek().some((one) => one.id === workspace)) trees.value = { ...trees.value, [workspace]: read };
  } finally {
    asking.delete(workspace);
  }
}

/** One operation of `workspace`'s tree, made against what was drawn at its top; the tree as it came to. */
export async function arrange(workspace: string, op: Record<string, unknown>): Promise<Read & { done?: { folder?: string } }> {
  const seen = trees.value[workspace] ? topOf(trees.value[workspace]!) : [];
  const read = await call<Read & { done?: { folder?: string } }>('POST', `/workspaces/${encodeURIComponent(workspace)}/tree`, { ...op, seen });
  trees.value = { ...trees.value, [workspace]: read };
  return read;
}

/** Puts a link to `address` at the top of `workspace`'s tree, read first where it was not. */
export async function linkHere(workspace: string, address: string): Promise<void> {
  if (!trees.peek()[workspace]) await readTree(workspace);
  await arrange(workspace, { op: 'link', address });
}

/** The address of what a tab shows, where it is a resource a tree may link to. */
export function addressOfTab(tab: Tab): string | null {
  switch (tab.kind) {
    case 'table':
    case 'library':
      return `${tab.kind}:${tab.project}/${tab.name}`;
    case 'board':
      return `table:${tab.project}/board`;
    case 'channel':
      return `channel:${tab.id}`;
    case 'topic':
      return `page:${tab.id}`;
    case 'project':
      return `project:${tab.id}`;
    default:
      return null;
  }
}

// Each workspace's tree as the workspaces are read, and none of one gone (or of anybody, signed out).
if (typeof window !== 'undefined') {
  effect(() => {
    const ids = workspaces.value.map((one) => one.id);
    const had = trees.peek();
    const left = Object.fromEntries(Object.entries(had).filter(([id]) => ids.includes(id)));
    if (Object.keys(left).length !== Object.keys(had).length) trees.value = left;
    if (ids.length === 0) refused.clear();
    for (const id of ids) if (!had[id] && !asking.has(id) && !refused.has(id)) void readTree(id).catch(() => refused.add(id));
  });
}

// What may have changed a tree, or what it implies: each read is read again. An archived channel, a conversation as any,
// is drawn in no tree, and is back where it stood once given back (card 1456; `crates/resources/src/arranged.rs`).
if (typeof window !== 'undefined') {
  stream.on(['workspace.arranged', 'project.placed', 'project.created', 'project.removed', 'channel.placed', 'channel.removed', 'channel.archived', 'channel.unarchived', 'workspace.removed'], (event) => {
    const asked = event.data?.workspace as string | undefined;
    for (const workspace of Object.keys(trees.peek())) if (!asked || asked === workspace || event.topic !== 'workspace.arranged') void readTree(workspace).catch(() => undefined);
  });
}
