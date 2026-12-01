// The edits the Prototype tab of the inspector makes of a node's
// interactions (`designprototype.ts`): each a plain change of the screen's
// file, made through the editor's `apply` and undone with the rest. A node
// inside an instance is given its interactions as an override of it.

import type { Written } from './designedit.ts';
import { pathTo, withNode } from './designedit.ts';
import { innerOf, isInner, withOverride } from './designinstance.ts';
import type { Interaction } from './designprototype.ts';
import { takes } from './designprototype.ts';
import type { Json } from './designvalues.ts';
import { isMapping } from './designvalues.ts';

/** The interactions a node of `screen` says, by what the canvas selects it as: its own, or its override's inside an instance. */
export function interactionsAt(screen: Written, id: string): Interaction[] {
  if (isInner(id)) {
    const { owner, path } = innerOf(id);
    const instance = pathTo(screen.root, owner)?.at(-1);
    const overrides = isMapping(instance?.props) && isMapping(instance.props.overrides) ? instance.props.overrides : {};
    const change = overrides[path];
    return isMapping(change) && Array.isArray(change.interactions) ? (change.interactions as unknown as Interaction[]) : [];
  }
  const node = pathTo(screen.root, id)?.at(-1);
  return node && Array.isArray(node.interactions) ? (node.interactions as unknown as Interaction[]) : [];
}

/** `screen` with the interactions of the node `id` made `list`: taken away where it is empty. */
export function withInteractions(screen: Written, id: string, list: Interaction[]): Written {
  const said = list as unknown as Json;
  if (isInner(id))
    return withOverride(screen, id, (override) => {
      const { interactions: _was, ...rest } = override;
      return list.length ? { ...rest, interactions: said } : rest;
    });
  return withNode(screen, id, (node) => {
    const { interactions: _was, ...rest } = node;
    return list.length ? { ...rest, interactions: said } : rest;
  });
}

/** An interaction changed as a field of the tab changes it: what the new trigger or action does not take taken away, what it needs given. */
export function changed(was: Interaction, key: keyof Interaction, value: Json | undefined, first: { screen: string | null; node: string | null; variant: string | null }): Interaction {
  const next = { ...was, [key]: value } as unknown as Record<string, Json | undefined>;
  if (value === undefined || value === '') delete next[key];
  if (key === 'on') {
    if (next.on !== 'after') delete next.delay;
    if (next.on !== 'key') delete next.key;
    if (next.on === 'after' && next.delay === undefined) next.delay = 800;
    if (next.on === 'key' && next.key === undefined) next.key = 'Escape';
  }
  if (key === 'do') {
    const own = takes(String(next.do));
    for (const one of ['to', 'variant', 'url', 'position', 'backdrop', 'closeOutside', 'transition']) if (!own.includes(one)) delete next[one];
    if (own.includes('to') && next.to === undefined) {
      const to = next.do === 'scroll' ? first.node : first.screen;
      if (to !== null) next.to = to;
    }
    if (next.do === 'swap' && next.variant === undefined && first.variant !== null) next.variant = first.variant;
    if (next.do === 'link' && next.url === undefined) next.url = 'https://example.com';
    if (own.includes('transition') && next.transition === undefined && next.do !== 'close' && next.do !== 'back') next.transition = { type: 'dissolve' };
  }
  return next as unknown as Interaction;
}
