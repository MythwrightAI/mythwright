// The side panel's trees by keys alone, as the WAI-ARIA tree pattern has
// a tree: one line has the keyboard where the panel is tabbed into (a
// roving tabindex), each line says how deep it is (`aria-level`) and
// whether it is unfolded (`aria-expanded`, its toggle's where it has one), and the keys of the `tree`
// context (`commandspecs.ts`) move along the lines, fold and unfold them,
// open what one names, beside the page too. Letters that no key of the
// tree is bound to jump to the next line whose name they begin, and while
// a name is being typed every letter goes on with it, so `sh` finds shop
// though h folds. Where the keyboard goes is the pure part
// (`keymoves.ts`); this reads the lines from the page.
//
// The lines stay the buttons they are (a name opens its page, a toggle
// folds): every part of the client and every check finds them as buttons,
// and what a tree adds is said on them.

import { appliesAt, runCommand } from './commandlist.ts';
import { contextsAt } from './keyed.ts';
import { resolve, pressOf } from './commands.ts';
import { keymap, mac } from './keymapkept.ts';
import { treeFind, treeStep } from './keymoves.ts';
import type { TreeLine, TreeMove } from './keymoves.ts';
import { inPlace, named } from './inplace.ts';
import { openApart } from './address.ts';
import { dockTab, focused, openTab } from './store.ts';
import { tabKey } from './tab.ts';

/** A line of a tree: a thing's name, a part's heading, somebody of a channel. */
export const TREE_LINE = 'button.nav-item, button.section-fold, button.nav-who, .nav-who[role="button"]';

/**
 * The tree `element` is in, where it is a tree of the side panel, or one drawn on a page as the side panel draws its
 * own (`.page-tree`: a project's folder on its Repo page, `views/repotree.tsx`).
 */
const treeOf = (element: Element | null): HTMLElement | null => (element?.closest('.sidebar .nav, .page-tree') as HTMLElement | null) ?? null;

/** The line of a tree that `element` is, or is in: none outside one. */
export function lineAt(element: Element | null): HTMLElement | null {
  const line = element?.closest<HTMLElement>(TREE_LINE) ?? null;
  return line && treeOf(line) ? line : null;
}

/** The lines of a tree that show, in order. */
function linesOf(tree: HTMLElement): HTMLElement[] {
  return [...tree.querySelectorAll<HTMLElement>(TREE_LINE)].filter((one) => one.getClientRects().length > 0);
}

/** How deep a line is: the trees it hangs in, inside the panel's own. */
function levelOf(line: HTMLElement, tree: HTMLElement): number {
  let level = 1;
  for (let at = line.parentElement; at && at !== tree; at = at.parentElement) if (at.classList.contains('tree')) level++;
  return level;
}

/** What folds a line: its toggle beside it, or the line itself where it folds by its name. */
function toggleOf(line: HTMLElement): HTMLElement | null {
  const row = line.closest('.nav-row, .nav-line');
  const twist = row?.querySelector<HTMLElement>(':scope > button.nav-twist[aria-expanded]');
  if (twist && line.parentElement === row) return twist;
  return line.hasAttribute('aria-expanded') && !line.closest('.nav-who') ? line : null;
}

function openOf(line: HTMLElement): boolean | null {
  const toggle = toggleOf(line);
  return toggle ? toggle.getAttribute('aria-expanded') === 'true' : null;
}

/** The line of each tree that is tabbed into. */
const current = new WeakMap<HTMLElement, HTMLElement>();

/** Says on each line of `tree` how deep it is and whether it is unfolded, and leaves one line to be tabbed into. */
function tidy(tree: HTMLElement): void {
  const lines = linesOf(tree);
  let chosen = current.get(tree);
  if (!chosen || !chosen.isConnected || !lines.includes(chosen)) chosen = lines.find((one) => one.getAttribute('aria-current') === 'true') ?? lines[0];
  if (chosen) current.set(tree, chosen);
  for (const line of lines) {
    const tabbed = line === chosen ? '0' : '-1';
    if (line.getAttribute('tabindex') !== tabbed) line.setAttribute('tabindex', tabbed);
    const level = String(levelOf(line, tree));
    if (line.getAttribute('aria-level') !== level) line.setAttribute('aria-level', level);
    // A name beside its toggle leaves saying whether it is unfolded to the toggle, which says it already: said on both,
    // it is read out twice. The toggle is passed by Tab, the name going in and out of it by keys (`treeMoved`).
    const toggle = toggleOf(line);
    if (toggle && toggle !== line && toggle.getAttribute('tabindex') !== '-1') toggle.setAttribute('tabindex', '-1');
  }
}

/** Where a name is being typed in a tree, the presses typed, and until when what is typed next goes on with it. */
let typing: { tree: HTMLElement; typed: string; presses: string[]; until: number } | null = null;
const TYPED_FOR = 800;

/**
 * A key pressed on a line of a tree, heard before the keymap's (`keyed.ts`): whether it was a letter of a name being
 * typed, which goes to the next line whose name it begins. A letter no key of the tree is bound to begins a name; one
 * that begins keys of the tree (`g` of `g g`) begins one too, and the keys it begins still are those keys (`g g` is
 * the top); a letter bound by itself (j, l) begins none, and goes on with a name only while a name goes on with it
 * (`sho` then l unfolds Shop). Any key but a letter ends what was typed.
 */
export function treeTyped(event: KeyboardEvent, element: Element | null): boolean {
  if (event.ctrlKey || event.altKey || event.metaKey || event.key.length !== 1 || event.key === ' ') {
    if (event.key.length > 1 && !['Shift', 'Control', 'Alt', 'Meta'].includes(event.key)) typing = null;
    return false;
  }
  const line = lineAt(element);
  const tree = line && treeOf(line);
  const press = pressOf(event);
  if (!line || !tree || !press) return false;
  const here = contextsAt(line);
  const options = { mac, typing: false };
  const going = typing && typing.tree === tree && typing.until > event.timeStamp ? typing : null;
  // The keys a first letter began, whole: run as they are bound.
  if (going?.presses.length === 1) {
    const keys = resolve(keymap.value.bindings, [...going.presses, press], here, options).exact.find((one) => one.command && !one.native);
    if (keys?.command && runCommand(keys.command, { el: line, here })) {
      typing = null;
      return true;
    }
  }
  const bound = resolve(keymap.value.bindings, [press], here, options);
  // A key bound in the side panel that does nothing on a line of its tree (s, which saves an inbox line) is no key of it.
  const alone = bound.exact.some((one) => !one.command || appliesAt(one.command, line));
  if (!going && alone) return false;
  const typed = `${going ? going.typed : ''}${event.key}`;
  const lines = linesOf(tree);
  const found = treeFind(lines.map(asLine(tree)), lines.indexOf(line), typed);
  if (alone && found < 0) {
    typing = null;
    return false;
  }
  typing = { tree, typed, presses: [...(going?.presses ?? []), press], until: event.timeStamp + TYPED_FOR };
  if (found >= 0) lines[found]!.focus();
  return true;
}

const asLine =
  (tree: HTMLElement) =>
  (line: HTMLElement): TreeLine => ({ level: levelOf(line, tree), open: openOf(line), name: (line.querySelector('.truncate')?.textContent ?? line.textContent ?? '').trim() });

/** Keeps a tree of the side panel, or one on a page, as a tree is kept, until the function this hands back is called. */
export function keepTree(tree: HTMLElement): () => void {
  // Said as the lines change, before they are drawn: a line is never seen without its level.
  const seen = new MutationObserver(() => tidy(tree));
  seen.observe(tree, { childList: true, subtree: true, attributes: true, attributeFilter: ['aria-expanded', 'aria-current'] });
  const focusedIn = (event: FocusEvent) => {
    const line = lineAt(event.target instanceof Element ? event.target : null);
    if (!line || current.get(tree) === line) return;
    current.set(tree, line);
    tidy(tree);
  };
  tree.addEventListener('focusin', focusedIn);
  tidy(tree);
  return () => {
    seen.disconnect();
    tree.removeEventListener('focusin', focusedIn);
  };
}

/** The line of the side panel's tree that is tabbed into, to give the keyboard to where the panel is gone to by keys. */
export function treeHome(panel: Element): HTMLElement | null {
  const tree = panel.querySelector<HTMLElement>('.nav');
  if (!tree) return null;
  const kept = current.get(tree);
  if (kept?.isConnected && kept.getClientRects().length > 0) return kept;
  return linesOf(tree).find((one) => one.getAttribute('aria-current') === 'true') ?? linesOf(tree)[0] ?? null;
}

/** A move from the line `element` is on: whether there was one. */
export function treeMoved(element: Element | null, move: TreeMove): boolean {
  const line = lineAt(element);
  const tree = line && treeOf(line);
  if (!line || !tree) return false;
  const lines = linesOf(tree);
  const step = treeStep(lines.map(asLine(tree)), lines.indexOf(line), move);
  if (!step) return true;
  if ('focus' in step) lines[step.focus]!.focus();
  else if ('toggle' in step) toggleOf(lines[step.toggle]!)?.click();
  else lines[step.press]!.click();
  return true;
}

/** Opens what the line `element` is on names, beside the page: in a split of its own in the desktop window, in a tab of the browser's own in one. */
export function treeBeside(element: Element | null): boolean {
  const line = lineAt(element);
  const tab = named(line?.getAttribute('data-names'));
  if (!tab) return false;
  if (inPlace) {
    openApart(tab);
    return true;
  }
  const from = focused.peek();
  openTab(tab);
  dockTab(tabKey(tab), from, 'right');
  return true;
}

/** Opens the menu of the line `element` is on, as its ⋯ does: with the keyboard in it. */
export function treeMenu(element: Element | null): boolean {
  const line = lineAt(element);
  const row = line?.closest('.nav-row, .nav-line, .inbox-line');
  const more = row?.querySelector<HTMLElement>('.nav-acts .row-more, .row-more');
  if (more) {
    more.click();
    return true;
  }
  if (!line) return false;
  const box = line.getBoundingClientRect();
  return !line.dispatchEvent(new MouseEvent('contextmenu', { bubbles: true, cancelable: true, clientX: box.left + 12, clientY: box.bottom }));
}
