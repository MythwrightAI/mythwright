// Auto-layout first on the canvas (card 910, C10), as the canvas's commands: a node placed freely where it is drawn,
// or put back in flow; the selection wrapped in a frame that lays it out, or a frame's children put in its place; a
// row stacked at a narrower breakpoint. Each is a command of the canvas (`canvascommands.ts`), so the palette and
// System › Hotkeys have it; each is one edit, through the editor's `apply`, undone as one. What each writes is a
// plain value (`designauto.ts`).

import type { Acting } from './designcomponents.ts';
import { isInner } from './designcomponents.ts';
import { across, gapOf, inFlow, placedFreely, styledAt, thereOf, unwrapped, wrapped } from './designauto.ts';
import { breakpointsOf, styleAt } from './designbreakpoints.ts';
import { pathTo } from './designedit.ts';
import { nodeElement } from './designrender.ts';
import { breakpointOfKey } from './designscreen.ts';
import type { Style } from './designtree.ts';
import { isMapping } from './designvalues.ts';
import { toast } from './store.ts';

function say(acting: Acting, wrong: string): true {
  acting.refused.value = wrong;
  toast(wrong, true);
  return true;
}

/** Does a command of auto layout: whether `id` is one, done. */
export function autoAct(id: string, acting: Acting): boolean {
  const { now, tree, host } = acting;
  const list = breakpointsOf(host.tokens());
  const there = now ? thereOf(list, breakpointOfKey(now.screen)) : null;
  const one = now?.nodes.length === 1 && !isInner(now.nodes[0]!) ? now.nodes[0]! : null;
  const element = (node: string) => {
    const doc = now ? host.frameOf(now.screen)?.contentDocument : null;
    return doc ? (nodeElement(doc, node) as HTMLElement | null) : null;
  };
  switch (id) {
    case 'design.place-freely': {
      if (!now || !tree || !one || one === String((tree.root as Record<string, unknown>).id)) return say(acting, 'Select a node inside a frame to place it freely.');
      const drawn = element(one);
      // Where it is drawn, from the edge of what it is placed against once it is placed freely: nothing drawn moves.
      const edges = drawn ? { left: drawn.offsetLeft, top: drawn.offsetTop } : { left: 0, top: 0 };
      acting.apply(now.screen, (was) => placedFreely(was, one, there, edges), [one]);
      return true;
    }
    case 'design.place-in-flow': {
      if (!now || !tree || !one) return say(acting, 'Select a node placed freely to put it back in flow.');
      acting.apply(now.screen, (was) => inFlow(was, one, list, there), [one]);
      return true;
    }
    case 'design.wrap': {
      if (!now || !tree) return say(acting, 'Select one or more nodes of a frame to wrap them in auto layout.');
      const nodes = now.nodes.filter((node) => !isInner(node));
      const boxes = nodes.map((node) => element(node)?.getBoundingClientRect()).filter((box): box is DOMRect => !!box);
      const row = across(boxes);
      const made = wrapped(tree, nodes, row, gapOf(boxes, row));
      if ('wrong' in made) return say(acting, made.wrong);
      acting.apply(now.screen, () => made.screen, [made.id]);
      return true;
    }
    case 'design.unwrap': {
      if (!now || !tree || !one) return say(acting, 'Select a frame inside another to remove its auto layout.');
      const made = unwrapped(tree, one);
      if ('wrong' in made) return say(acting, made.wrong);
      acting.apply(now.screen, () => made.screen);
      return true;
    }
    case 'design.stack-here': {
      if (!now || !tree || !one || !there) return say(acting, "Stack here is for a row selected in a narrower breakpoint's frame.");
      const node = pathTo(tree.root, one)?.at(-1);
      const style = styleAt((isMapping(node?.style) ? node.style : {}) as Style, (isMapping(node?.at) ? node.at : {}) as Record<string, Style>, list, there);
      if (style.display !== 'flex' || String(style['flex-direction'] ?? 'row').startsWith('column')) return say(acting, 'Stack here stacks a row: select a frame that lays its children out across.');
      acting.apply(now.screen, (was) => styledAt(was, one, there, 'flex-direction', 'column'), [one]);
      return true;
    }
  }
  return false;
}
