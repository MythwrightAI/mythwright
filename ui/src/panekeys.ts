// The keyboard between the panes of the frame: the rail, the side panel,
// each group's tabs and page, and the drawer. F6 and Shift and F6 go round
// them, Ctrl and W then h, j, k or l to the one that way, as Vim goes
// between its windows; `drawer.focus` goes to the drawer, and the drawer
// closed by Escape gives the keyboard back to the page. Which pane comes
// next is the pure part (`keymoves.ts`), from where each pane stands on
// the page; this finds them and gives one the keyboard: where it was in
// that pane last, or the pane's own place (the panel's line of its tree
// that is tabbed into, the tab showing, the button of the rail pressed,
// the page or the drawer themselves, which then wear the focus ring).

import { paneCycle, paneToward } from './keymoves.ts';
import type { PaneBox, PaneKind } from './keymoves.ts';
import { treeHome } from './treekeys.ts';

interface Pane {
  box: PaneBox;
  element: HTMLElement;
}

const shown = (element: Element | null): element is HTMLElement => element instanceof HTMLElement && element.getClientRects().length > 0 && getComputedStyle(element).visibility !== 'hidden';

/** The panes on the page now, each where it stands; a page under the drawer reaches only as far as the drawer. */
function panesNow(): Pane[] {
  const found: Pane[] = [];
  const add = (element: Element | null, kind: PaneKind, id: string) => {
    if (!shown(element)) return;
    const box = element.getBoundingClientRect();
    found.push({ element, box: { id, kind, left: box.left, top: box.top, right: box.right, bottom: box.bottom } });
  };
  add(document.querySelector('.shell > .rail'), 'rail', 'rail');
  add(document.querySelector('.shell > .sidebar'), 'side', 'side');
  for (const strip of document.querySelectorAll('.panes > .tabs')) add(strip, 'tabs', `tabs:${(strip as HTMLElement).dataset.group ?? ''}`);
  for (const view of document.querySelectorAll('.panes > .view')) add(view, 'page', `page:${(view as HTMLElement).dataset.group ?? ''}`);
  add(document.querySelector('.main > .drawer'), 'drawer', 'drawer');
  const drawer = found.find((one) => one.box.kind === 'drawer')?.box;
  if (drawer) for (const one of found) if ((one.box.kind === 'page' || one.box.kind === 'tabs') && one.box.right > drawer.left && one.box.left < drawer.left) one.box.right = drawer.left;
  return found;
}

/** The pane `element` is in, of those on the page. */
function paneAt(panes: Pane[], element: Element | null): Pane | null {
  if (!element) return null;
  return panes.find((one) => one.element.contains(element)) ?? null;
}

/** Where the keyboard was last in each pane, to give it back there. */
const lastIn = new Map<string, HTMLElement>();

/** The pane's own place: what has the keyboard where it is gone to and nothing in it had it before. */
function homeOf(pane: Pane): HTMLElement {
  const { element, box } = pane;
  const kept = lastIn.get(box.id);
  if (kept && kept.isConnected && element.contains(kept) && shown(kept) && kept !== element) return kept;
  if (box.kind === 'rail') return element.querySelector<HTMLElement>('.rail-button[aria-pressed="true"]') ?? element.querySelector<HTMLElement>('button') ?? element;
  if (box.kind === 'side') return treeHome(element) ?? element.querySelector<HTMLElement>('button, input, a[href]') ?? element;
  if (box.kind === 'tabs') return element.querySelector<HTMLElement>('.tab[aria-selected="true"]') ?? element.querySelector<HTMLElement>('.tab') ?? element;
  return element;
}

/** Gives a pane the keyboard; a pane given it whole (the page, the drawer) can have it while it does, and wears the ring. */
function focusPane(pane: Pane): void {
  const home = homeOf(pane);
  if (home === pane.element && !home.hasAttribute('tabindex')) {
    home.setAttribute('tabindex', '-1');
    // Only for as long as it has it: pressed with the pointer later, the page is not something that takes the keyboard.
    home.addEventListener('blur', () => home.removeAttribute('tabindex'), { once: true });
  }
  home.focus({ preventScroll: true });
}

/** Keeps where the keyboard is in each pane, until the function this hands back is called. */
export function followPanes(): () => void {
  const seen = (event: FocusEvent) => {
    const at = event.target instanceof HTMLElement ? event.target : null;
    const pane = paneAt(panesNow(), at);
    if (pane && at && at !== pane.element) lastIn.set(pane.box.id, at);
  };
  document.addEventListener('focusin', seen);
  return () => document.removeEventListener('focusin', seen);
}

/** To the pane that way from where the keyboard is: whether there was one. */
export function paneTo(way: 'h' | 'j' | 'k' | 'l', from: Element | null): boolean {
  const panes = panesNow();
  const here = paneAt(panes, from) ?? panes.find((one) => one.box.kind === 'page' && (one.element as HTMLElement).dataset.focused === 'true') ?? null;
  const to = here ? paneToward(panes.map((one) => one.box), here.box.id, way) : null;
  const pane = panes.find((one) => one.box.id === to);
  if (!pane) return false;
  focusPane(pane);
  return true;
}

/** Round the panes from where the keyboard is: F6 forward, Shift and F6 back. */
export function paneRound(step: 1 | -1, from: Element | null): boolean {
  const panes = panesNow();
  const to = paneCycle(
    panes.map((one) => one.box),
    paneAt(panes, from)?.box.id ?? null,
    step,
  );
  const pane = panes.find((one) => one.box.id === to);
  if (!pane) return false;
  focusPane(pane);
  return true;
}

/** Gives the pane of `kind` the keyboard (the page: the group whose tabs new things open in): whether there is one. */
export function paneFocus(kind: PaneKind): boolean {
  const panes = panesNow().filter((one) => one.box.kind === kind);
  const pane = panes.find((one) => one.element.dataset.focused === 'true') ?? panes[0];
  if (!pane) return false;
  focusPane(pane);
  return true;
}

/** Turns the tabs of what the drawer shows (its first row of tabs), where the keyboard is in it: whether it has any. */
export function drawerTabs(step: 1 | -1, from: Element | null): boolean {
  const drawer = from?.closest('.main > .drawer');
  const row = drawer?.querySelector('[role="tablist"]');
  const tabs = [...(row?.querySelectorAll<HTMLElement>('[role="tab"]') ?? [])].filter(shown);
  if (tabs.length === 0) return false;
  const at = tabs.findIndex((one) => one.getAttribute('aria-selected') === 'true');
  const next = tabs[(at + step + tabs.length) % tabs.length]!;
  next.click();
  next.focus();
  return true;
}
