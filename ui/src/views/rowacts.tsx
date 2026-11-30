// The buttons at the end of a side panel's row (its ⋯ and +, or an inbox
// line's ×), as Notion's sidebar has them: a row keeps no room for them,
// so its name is whole as far as the panel's width allows; where the row
// is pointed at or has the keyboard they show at its end, over the name,
// on a short fade from the row's own ground (`rowacts.css`), so the name
// runs out under them rather than stopping at an edge. Under a finger,
// which points at nothing, they stand in the row's own room, always shown.
//
// Every row of every panel that has buttons draws them in one of these,
// so that one rule says how they show.

import type { ComponentChildren } from 'preact';
import { classes } from '../util.ts';

export function RowActs({ children, class: also }: { children: ComponentChildren; class?: string }) {
  return <span class={classes('nav-acts', also)}>{children}</span>;
}
