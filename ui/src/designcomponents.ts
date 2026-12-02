// What the visual editor does to components and their instances
// (`docs/working/design.md`, *Components and instances*), each a command
// of the canvas: an instance detached into plain nodes, its overrides
// reset, its main component shown, a selection made a component of its
// own with an instance left in its place; and going into an instance and
// out of it again. Each edit is the frame's file changed through the
// editor's `apply`, checked, drawn, saved and undone with the rest; the
// edits themselves are plain values (`designinstance.ts`).

import type { Signal } from '@preact/signals';
import { api, ApiError } from './api.ts';
import type { Written } from './designedit.ts';
import { pathTo } from './designedit.ts';
import { componentName, detached, innerNode, innerOf, instanceIn, isInner, madeComponent, reset, resolve } from './designinstance.ts';
import { COMPONENTS, unused } from './designlib.ts';
import type { Component } from './designtree.ts';
import type { Json } from './designvalues.ts';
import { isMapping } from './designvalues.ts';
import { toast } from './store.ts';
import type { EditHost, Selected } from './views/designedit.tsx';

export { isInner };

type Raw = Record<string, Json>;

/** A node of `screen` by what the canvas selects it as: its own id, or its instance's and its path inside. */
export function nodeAt(screen: Written, id: string, components: ReadonlyMap<string, Component>): Raw | null {
  if (isInner(id)) return innerNode(screen, id, components)?.node ?? null;
  return pathTo(screen.root, id)?.at(-1) ?? null;
}

/** What the editor hands a command of components. */
export interface Acting {
  now: Selected | null;
  tree: Written | null;
  host: EditHost;
  apply: (screen: string, change: (was: Written) => Written, select?: string[]) => string | null;
  select: (selected: Selected | null) => void;
  refused: Signal<string | null>;
}

/** Says what was refused where the inspector and a toast say it. */
function say(acting: Acting, wrong: string): true {
  acting.refused.value = wrong;
  toast(wrong, true);
  return true;
}

/** Does a command of components and instances: whether `id` is one, done. */
export function componentAct(id: string, acting: Acting): boolean {
  const { now, tree, host } = acting;
  const one = now?.nodes.length === 1 ? now.nodes[0]! : null;
  const components = host.components();
  // What the command is about: the instance selected, or the one what is selected is inside.
  const owner = one && tree ? (isInner(one) ? innerOf(one).owner : one) : null;
  const instance = owner && tree ? instanceIn(tree, owner) : null;
  switch (id) {
    case 'design.select-child': {
      if (!now || !tree || !one) return false;
      const node = isInner(one) ? innerNode(tree, one, components)?.node : instance;
      if (!node || (!isInner(one) && node.kind !== 'instance')) return false;
      // Inside an instance's node, its first child; inside an instance, the first node its component draws.
      const drawn = node.kind === 'instance' ? resolve(node, components).root : node;
      const first = Array.isArray(drawn?.children) ? drawn.children.find(isMapping) : undefined;
      if (!first) return true;
      const base = node.kind === 'instance' ? one : one.split('/').slice(0, -1).join('/');
      acting.select({ screen: now.screen, nodes: [`${base}/${String(first.id)}`] });
      return true;
    }
    case 'design.select-parent':
      if (!now || !one || !isInner(one)) return false;
      acting.select({ screen: now.screen, nodes: [innerOf(one).owner] });
      return true;
    case 'design.detach': {
      if (!now || !tree || !owner || !instance) return say(acting, 'Select an instance to detach it into plain nodes.');
      const made = detached(tree, owner, components);
      if ('wrong' in made) return say(acting, made.wrong);
      acting.apply(now.screen, () => made.screen, [owner]);
      return true;
    }
    case 'design.reset-overrides':
      if (!now || !owner || !instance) return say(acting, 'Select an instance to reset what it overrides.');
      acting.apply(now.screen, (was) => reset(was, owner), [owner]);
      return true;
    case 'design.go-to-main': {
      if (!tree || !one || !instance) return say(acting, 'Select an instance to go to its main component.');
      // An instance inside an instance has a main component of its own.
      const inner = isInner(one) ? innerNode(tree, one, components)?.node : null;
      const of = inner?.kind === 'instance' ? inner : instance;
      host.goToMain(String((of.props as Raw | undefined)?.component ?? ''));
      return true;
    }
    case 'design.create-component': {
      if (!now || !tree || !now.nodes.length) return say(acting, 'Select the nodes to make a component of.');
      if (now.nodes.some(isInner)) return say(acting, 'What is inside an instance is its component\'s: select the instance, or nodes of the frame\'s own.');
      const first = pathTo(tree.root, now.nodes[0]!)?.at(-1);
      const said = typeof first?.name === 'string' ? first.name : String(first?.id ?? 'component');
      const stem = componentName(said);
      const name = components.has(stem) ? unused(stem, [...components.keys()]) : stem;
      const title = said.trim() || name;
      const made = madeComponent(tree, now.nodes, name, title);
      if ('wrong' in made) return say(acting, made.wrong);
      void (async () => {
        try {
          // The component is written first, so that the instance left in its place is never of nothing.
          await api.newFile(host.project, `${COMPONENTS}${name}.json`, `${JSON.stringify(made.component, null, 2)}\n`);
        } catch (error) {
          say(acting, error instanceof ApiError ? error.message : String(error));
          return;
        }
        acting.apply(now.screen, () => made.screen, [made.instance]);
        host.placeComponent(name);
        toast(`Made the component ${title}, with an instance of it in its place.`);
      })();
      return true;
    }
  }
  return false;
}
