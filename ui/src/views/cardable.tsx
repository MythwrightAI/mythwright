// The one way a plain table of the client becomes cards where its room is narrow (card 942, `cardable.ts`): the table is
// drawn inside `Cardable`, whose box is the container its width is asked of, and `at` says below which width it is
// cards: the width its columns need. Each cell is told its column's head as the table is drawn and as its rows change.
// The data tables with views (the grid, `views/table*.tsx`) are not drawn so: they keep their own phone layout.

import type { ComponentChildren } from 'preact';
import { useLayoutEffect, useRef } from 'preact/hooks';
import { labelled } from '../cardable.ts';
import { classes } from '../util.ts';

/** Below which width of its own room a table is cards: what its columns need, about. */
export type CardsAt = 480 | 640 | 820;

export function Cardable({ at = 640, class: own, children }: { at?: CardsAt; class?: string; children: ComponentChildren }) {
  const box = useRef<HTMLDivElement>(null);
  useLayoutEffect(() => {
    const here = box.current;
    if (!here) return;
    const label = () => here.querySelectorAll<HTMLTableElement>(':scope > table').forEach(labelled);
    label();
    // Its rows come and go as what it shows is read again: each is told its heads as it comes.
    const watch = new MutationObserver(label);
    watch.observe(here, { childList: true, subtree: true });
    return () => watch.disconnect();
  }, []);
  return (
    <div ref={box} class={classes('cardable', `cards-${at}`, own)}>
      {children}
    </div>
  );
}
