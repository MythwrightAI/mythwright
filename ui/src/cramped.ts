// Whether the page at the right edge of the workbench is too narrow to lie beside an open drawer (card 971's
// follow-up): a split whose right group would be left a strip, its row of tabs ending so near its start that Help and
// the bell covered its tabs. Where it is, the drawer lies over the page under the row (`drawer.css`), as it does where
// the whole workbench is too narrow for both.

/** The narrowest a page at the right edge is laid out beside an open drawer (`cramped`). */
const BESIDE = 360;

/**
 * Says on the workbench whether an open drawer would leave the narrowest group at its right edge, `share` of its width,
 * narrower than `BESIDE` (`data-cramped`, `drawer.css`), and says it again as the workbench, or the drawer, is
 * resized or the drawer opened or put away. What it judges by does not change with what it says: the workbench's width
 * is its own, and the drawer's is the main area's, whether it lies beside the page or over it.
 */
export function cramped(panes: HTMLElement | null, share: number) {
  const main = panes?.parentElement;
  if (!panes || !main || !Number.isFinite(share)) return;
  const sized = new ResizeObserver(() => judge());
  const judge = () => {
    const drawer = main.querySelector<HTMLElement>(':scope > .drawer');
    if (drawer) sized.observe(drawer);
    panes.toggleAttribute('data-cramped', drawer !== null && share * panes.clientWidth - drawer.offsetWidth < BESIDE);
  };
  sized.observe(panes);
  const opened = new MutationObserver(judge);
  opened.observe(main, { childList: true });
  judge();
  return () => {
    sized.disconnect();
    opened.disconnect();
  };
}
