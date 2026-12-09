// Where an open drawer's top is, beside the page (card 995; the owner, 2026-12-05: "make the drawer's top to be
// aligned below where the right hand action bars are located, then those actions are also in view"): just under the
// action row of the page at the workbench's right edge (a table's or a board's `.head-acts`: when it was edited,
// Follow, its link, its pin, its gear; a document's or a page's top row, `.page-top`), so that row is never under it;
// and where that page has none, at the page's own top, under the row of tabs. Said as `--drawer-top` on the main
// area (`drawer.css`), and said again as the workbench or the page's head is resized, the drawer is opened, another
// page is shown or the page's head is drawn. Where the drawer lies over the page (too narrow for both, or `cramped`)
// the variable is not read: it lies under the row as it always did.

import { bandOf, bandSlot, MARK } from './drawerband.ts';

/** How far under the action row the drawer begins. */
const UNDER = 8;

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

/**
 * Where the drawer's top is, from the main area's top: under the edge page's action row, or at that page's top where it
 * has none or that row is scrolled out of sight above it.
 */
export function topOf(main: { top: number }, page: { top: number } | null, acts: { bottom: number } | null): number | null {
  if (!page) return null;
  return Math.round(Math.max(acts ? acts.bottom + UNDER : page.top, page.top) - main.top);
}

/**
 * How much room the band keeps at its right (card 1166): as much as the action row had at its right in its page, from
 * the page's right edge to where the row's buttons end, its padding and the page's scrollbar, so that carried over the
 * drawer they end where they ended in the page and the gear stays under the pointer that pressed it.
 */
export function bandEnd(page: { right: number }, row: { right: number }, padding: number): number {
  return Math.max(0, page.right - (row.right - padding));
}

/** Keeps `--drawer-top` on the workbench's main area while it is drawn; says how to stop. */
export function drawerTop(panes: HTMLElement | null): (() => void) | undefined {
  const main = panes?.parentElement;
  if (!panes || !main) return;
  let head: Element | null = null;
  // Measured at the next frame, before it is drawn, however many things changed in it.
  let frame = 0;
  const soon = () => {
    if (frame === 0)
      frame = requestAnimationFrame(() => {
        frame = 0;
        measure();
      });
  };
  const sized = new ResizeObserver(soon);
  let slotWatched: HTMLElement | null = null;
  // The mark of the page whose row is over the drawer, kept as wide as the row reaches left past the drawer's edge, and
  // as tall as the row (card 1166): the page's head keeps the height it had with the row in it, so that the line the
  // row stood on, which the band is laid on, is where it was, and nothing under the head moves.
  let spaced: HTMLElement | null = null;
  const space = (mark: HTMLElement | null, width: number, height = 0) => {
    if (spaced && spaced !== mark) {
      spaced.style.removeProperty('width');
      spaced.style.removeProperty('height');
    }
    spaced = mark;
    if (!mark) return;
    if (width <= 0) mark.style.removeProperty('width');
    else if (mark.style.width !== `${width}px`) mark.style.width = `${width}px`;
    if (height <= 0) mark.style.removeProperty('height');
    else if (mark.style.height !== `${height}px`) mark.style.height = `${height}px`;
  };
  const measure = () => {
    const drawn = main.querySelector<HTMLElement>(':scope > .drawer');
    if (!drawn) {
      if (bandOf.peek()) bandOf.value = null;
      space(null, 0);
      return;
    }
    const page = atEdge(panes);
    // The band over the drawer holds the edge page's action row while the drawer is beside that page, its left edge at
    // the page's right; not where it lies over the page (too narrow for both, or a split's narrow right group).
    // Read as the style sheet decides it (`drawer.css`: the room the workbench gives the drawer), not from where the
    // drawer is drawn, which it is not while it slides in.
    // (Its text as written: `0px` where the drawer lies over the page or none is open, else the room it takes.)
    const room = getComputedStyle(panes).getPropertyValue('--drawer-room').trim();
    const beside = page !== null && room !== '' && room !== '0px';
    const holds = beside ? page : null;
    if (bandOf.peek() !== holds) {
      bandOf.value = holds;
      space(null, 0);
      // The row moves at the next drawing: measured again then, as the band may come back at the size it had.
      soon();
      return;
    }
    const slot = bandSlot.peek();
    if (slot !== slotWatched) {
      if (slotWatched) sized.unobserve(slotWatched);
      if (slot) sized.observe(slot);
      slotWatched = slot;
    }
    // While the band is to hold the row and it has not come yet (it is drawn a frame after), nothing is said: the row
    // coming resizes the band, which measures again; said from the page meanwhile, the drawer's top was left stale.
    if (holds && (!slot || slot.childElementCount === 0) && holds.querySelector(`.${MARK}`)) return;
    if (holds && slot && slot.childElementCount > 0) {
      // On the line the row stood on in its page (where it left its mark), never above the page's top.
      const box = holds.getBoundingClientRect();
      const marked = holds.querySelector<HTMLElement>(`.${MARK}`);
      const mark = marked?.getBoundingClientRect();
      // A row wider than the drawer reaches left over the page, on one line (`drawer.css`): the page keeps that much of
      // its head free where the row stood, so that nothing of it lies under the row.
      const tall = slot.offsetHeight;
      space(marked, Math.ceil(box.right - slot.getBoundingClientRect().left), tall);
      // Its buttons end where they ended in the page: the row's padding and the page's scrollbar kept at the band's right.
      const row = marked?.parentElement;
      if (row) main.style.setProperty('--band-end', `${bandEnd(box, row.getBoundingClientRect(), parseFloat(getComputedStyle(row).paddingRight) || 0)}px`);
      const middle = Math.max(mark ? (mark.top + mark.bottom) / 2 : box.top, box.top + tall / 2);
      const top = Math.round(middle - tall / 2 - main.getBoundingClientRect().top);
      main.style.setProperty('--band-top', `${top}px`);
      main.style.setProperty('--drawer-top', `${top + tall + UNDER}px`);
      return;
    }
    const acts = page?.querySelector('.view-head .head-acts, .page-top') ?? null;
    // Its head is watched, which an action row moving onto a line of its own or back makes taller or shorter.
    const now = acts?.closest('.view-head, .page-top') ?? null;
    if (now !== head) {
      if (head) sized.unobserve(head);
      if (now) sized.observe(now);
      head = now;
    }
    const top = topOf(main.getBoundingClientRect(), page?.getBoundingClientRect() ?? null, acts?.getBoundingClientRect() ?? null);
    // Kept as it was where nothing is found and once the drawer is put away, so that what goes out leaves from where it was.
    if (top !== null) main.style.setProperty('--drawer-top', `${top}px`);
  };
  sized.observe(panes);
  // A drawer opened, another tab shown, or a page's head drawn once what it says is read.
  const changed = new MutationObserver(soon);
  changed.observe(main, { childList: true });
  changed.observe(panes, { subtree: true, childList: true, attributes: true, attributeFilter: ['data-away'] });
  measure();
  return () => {
    bandOf.value = null;
    space(null, 0);
    sized.disconnect();
    changed.disconnect();
    cancelAnimationFrame(frame);
  };
}
