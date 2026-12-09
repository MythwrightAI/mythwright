// Which page's action row the drawer's head holds (card 1218; the owner, 2026-12-09: "I want the drawer to still pop out
// and cover that top line but make the page a different background colour ... just make it so the setting/formatting
// buttons apply to the drawer page"). Every drawer beside a page rises to the top of the workbench, under the row of
// tabs, over the page's own top row on its side, on a ground of its own (`drawer.css`). A page's own drawer (its
// Details, opened by its gear) covers that page's action row (Source, Aa, its link, its pin, its gear), so the row is
// carried into the drawer's head, the same element by a portal (`drawerband.ts`), and does there what it did; a
// drawer of anything else (a link beside its page, a document or a row peeked at) has the buttons of what it shows in
// its head, and the page under it keeps its own row in what is left in sight. Card 995 had the drawer begin under the
// page's row and card 1013 the row carried over it in a band of its own: both gave way to this.
//
// Decided again as the workbench is resized, a drawer is opened or handed something else, or another
// page is shown. On a phone, where the drawer has the screen, nothing is carried.

import { effect } from '@preact/signals';
import { bandEnd, bandOf, carriesRow, MARK, rowMiddle } from './drawerband.ts';
import { phone } from './phone.ts';
import { drawer } from './store.ts';
import { pageOfDrawer } from './views/pagetop.tsx';

/** The page showing at the workbench's right edge: of those not away, the one that reaches furthest right. */
function atEdge(panes: HTMLElement): HTMLElement | null {
  let found: HTMLElement | null = null;
  let right = -Infinity;
  for (const view of panes.querySelectorAll<HTMLElement>('.view:not([data-away])')) {
    const box = view.getBoundingClientRect();
    if (box.width > 0 && box.right > right + 0.5) [found, right] = [view, box.right];
  }
  return found;
}

/** Keeps which page's action row the drawer's head holds while the workbench is drawn; says how to stop. */
export function drawerTop(panes: HTMLElement | null): (() => void) | undefined {
  const main = panes?.parentElement;
  if (!panes || !main) return;
  // Decided at the next frame, before it is drawn, however many things changed in it.
  let frame = 0;
  const soon = () => {
    if (frame === 0)
      frame = requestAnimationFrame(() => {
        frame = 0;
        decide();
      });
  };
  const decide = () => {
    const now = drawer.peek();
    const drawn = main.querySelector<HTMLElement>(':scope > .drawer');
    const page = now && drawn ? atEdge(panes) : null;
    const holds = page && carriesRow(pageOfDrawer(now) !== null, phone.peek()) ? page : null;
    if (bandOf.peek() !== holds) bandOf.value = holds;
    // The row in the head where it stood in its page, so that its gear and Aa hold still as the drawer opens and closes
    // (card 1166): its middle on the row's line, its end as far from the window's edge.
    const mark = holds?.querySelector<HTMLElement>(`.${MARK}`);
    const row = mark?.parentElement;
    if (drawn && holds && mark && row) {
      main.style.setProperty('--row-middle', `${rowMiddle(drawn.getBoundingClientRect().top, mark.getBoundingClientRect())}px`);
      main.style.setProperty('--band-end', `${bandEnd(holds.getBoundingClientRect(), row.getBoundingClientRect(), parseFloat(getComputedStyle(row).paddingRight) || 0)}px`);
    } else {
      main.style.removeProperty('--row-middle');
      main.style.removeProperty('--band-end');
    }
  };
  const sized = new ResizeObserver(soon);
  sized.observe(panes);
  // A drawer opened, another tab shown.
  const changed = new MutationObserver(soon);
  changed.observe(main, { childList: true });
  changed.observe(panes, { subtree: true, childList: true, attributes: true, attributeFilter: ['data-away'] });
  // The drawer handed something else: one element for as long as it is open.
  const handed = effect(() => {
    void drawer.value;
    soon();
  });
  decide();
  return () => {
    bandOf.value = null;
    sized.disconnect();
    changed.disconnect();
    handed();
    cancelAnimationFrame(frame);
  };
}
