// The one head of whatever is at the right of the page (card 881; the owner, 2026-12-03: "the headings of these look
// different, I feel like they should look the same?"): the drawer, whatever it holds, and the Tools panel beside a
// table, a library, a board or the Pipelines page. The same height, the title in the same size and weight on the line
// of the page's own head beside it, and at its right end what it holds has to press, then the » that puts it away, in
// the same place in every one. A drawer beside the page it is of says no title, and has only its buttons.

import type { ComponentChildren } from 'preact';
import { classes } from '../util.ts';
import { signs } from './signs.tsx';

/** How it is put away: its button's class, name and tip, and what a press does. */
export interface Away {
  class: string;
  label: string;
  title: string;
  onPress: () => void;
}

/**
 * The head: `first` before the title (a way back), `title` (none for a drawer beside the page it is of), `acts` at its
 * right before the », and `away` the » itself; `class` what the head is called besides (`drawer-head`, `tools-head`).
 */
export function PanelHead({ class: called, first, title, titleClass, acts, away }: { class: string; first?: ComponentChildren; title: string | null; titleClass?: string; acts?: ComponentChildren; away?: Away | null }) {
  return (
    <div class={classes('panel-top', called)}>
      {first}
      {title === null ? <span class="grow" /> : <h2 class={classes('panel-top-title truncate', titleClass)}>{title}</h2>}
      {acts}
      {away && (
        // Put away to the right, the way it came.
        <button type="button" class={classes('ghost icon panel-top-away', away.class)} aria-label={away.label} title={away.title} onClick={away.onPress}>
          {signs.foldRight()}
        </button>
      )}
    </div>
  );
}
