// Where an open drawer's top is, beside the page (card 995; the owner, 2026-12-05: "make the drawer's top to be
// aligned below where the right hand action bars are located, then those actions are also in view"): just under the
// action row of the page at the workbench's right edge (a table's or a board's `.head-acts`: when it was edited,
// Follow, its link, its pin, its gear; a document's or a page's top row, `.page-top`), so that row is never under it;
// and where that page has none, at the page's own top, under the row of tabs. Said as `--drawer-top` on the main
// area (`drawer.css`), and said again as the workbench or the page's head is resized, the drawer is opened, another
// page is shown or the page's head is drawn. Where the drawer lies over the page (too narrow for both, or `cramped`)
// the variable is not read: it lies under the row as it always did.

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
  const measure = () => {
    if (!main.querySelector(':scope > .drawer')) return;
    const page = atEdge(panes);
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
    sized.disconnect();
    changed.disconnect();
    cancelAnimationFrame(frame);
  };
}
