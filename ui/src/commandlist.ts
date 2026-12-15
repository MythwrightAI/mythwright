// What each of the client's commands does (`commandspecs.ts` lists them),
// run on what has the keyboard: `On`, the element it was in as the key was
// pressed or the palette opened, and the contexts that applied there. A
// command's run says whether it did anything; where it did not, the key
// goes on to whatever else hears it. Every key the frame answered before
// is one of these now (`keyed.ts` hears them), and every button that does
// what a command does may run it by its id (`runCommand`).

import { signal } from '@preact/signals';
import { api } from './api.ts';
import { elevation } from './elevate.ts';
import { answerOf } from './answering.ts';
import { changed } from './appearance.ts';
import { codeOn } from './coderun.ts';
import { actOn, actOnPlayer, CANVAS_COMMANDS, PLAYER_COMMANDS } from './canvascommands.ts';
import type { AppearanceSetting } from './appearance.ts';
import { appearance, keepAppearance } from './appearancekept.ts';
import type { CommandSpec, Context } from './commands.ts';
import { COMMANDS } from './commandspecs.ts';
import type { Tool } from './format.ts';
import { readsInbox } from './inboxed.ts';
import { readsRuns } from './blueprintlist.ts';
import { keepVim, vimOn } from './keymapkept.ts';
import { groups } from './panes.ts';
import { RAIL, tabAfter } from './shortcuts.ts';
import { showSettings } from './settingsshown.ts';
import { active, closeTab, dockTab, drawer, focused, foldContext, foldSide, layout, me, openTab, paletteOpen, select, shortcutsOpen, showSide, side, tabs } from './store.ts';
import { lastShown } from './sidepanel.ts';
import { askSeek } from './seekasked.ts';
import { foldRail } from './railshown.ts';
import { tabKey } from './tab.ts';
import { newTab } from './blanktab.ts';
import { spaceOf, spaceSpecs } from './spacecommands.ts';
import { workspaces } from './spaces.ts';
import { askSpace, offersSpace, switchTo } from './views/chosen.tsx';
import { askTools } from './tabletools.ts';
import { turnFoldAt } from './threadfoldkept.ts';
import { vimNormal } from './vimkeys.ts';
import { actOnSim, SIM_COMMANDS } from './simcommands.ts';
import { actOnChart, CHART_COMMANDS } from './chartcommands.ts';
import { actOnGraph, GRAPH_COMMANDS } from './graphcommands.ts';
import { goStop } from './simframes.ts';
import { openLinkAt } from './linksopen.ts';
import { drawerTabs, paneFocus, paneRound, paneTo } from './panekeys.ts';
import { treeBeside, treeMenu, treeMoved } from './treekeys.ts';
import { inboxLineAt, inboxLineSaved, messageAct, messageMoved } from './messagekeys.ts';
import { inPlace } from './inplace.ts';
import { gridEdit, gridMoved, gridOpen, gridTab } from './gridkeys.ts';
import { projectInFront, visualsSettingInFront } from './views/visualsetting.tsx';
import { runModeInFront } from './views/runmode.tsx';
import { offersSecrets, openSecrets } from './views/projectsecrets.tsx';
import { boardGive, boardMove, boardMoved, boardPick, boardSearch, boardUnpick } from './views/boardkeys.tsx';
import { askProperties, propertiesOffered } from './propsasked.ts';
import { askDesign, designOffered } from './pagedesign.ts';
import { SHOWN_VIEW } from './away.ts';
import { meterOn, turnMeter } from './meter.ts';


/** What a command is run on: the element that had the keyboard, and the contexts that applied there. */
export interface On {
  el: Element | null;
  here: ReadonlySet<Context>;
}

export interface Command extends CommandSpec {
  /** Does it to what has the keyboard: whether it did anything. */
  run(on: On): boolean;
  /** Whether it is offered at all to whoever is signed in (the inbox, to whoever has one). */
  offered?(): boolean;
  /** The key that ran it goes on to whatever else hears it, as Escape goes on to close a dialog too. */
  lets?: boolean;
  /**
   * Whether it applies on `el`, for a command bound in a wide context that does something only on some of what is in it
   * (s saves an inbox line, and is no key of the side panel's tree): where it does not, its keys are left to others.
   */
  appliesAt?(el: Element | null): boolean;
}

/** The palette of commands, open on what had the keyboard as it was asked for; `null` while it is closed. */
export const commandsOpen = signal<On | null>(null);

/** Shows the tab of the pane that has the keyboard beside the others of its group: whether there were others to show it beside. */
export function splitTab(): boolean {
  const pane = groups(layout.value).find((entry) => entry.id === focused.value);
  if (inPlace || !me.value || !pane?.active || pane.tabs.length < 2) return false;
  dockTab(pane.active, pane.id, 'right');
  return true;
}

/** Through the tabs of the pane that has the keyboard, and round again. */
export function turnTabs(step: 1 | -1): boolean {
  const pane = groups(layout.value).find((entry) => entry.id === focused.value);
  const next = pane && tabAfter(pane.tabs, pane.active ?? '', step);
  if (me.value && next) select(next);
  return true;
}

/** Closes the tab the pane that has the keyboard shows, asking first where it holds unsaved changes (`closeTab`). */
export function closeShown(): boolean {
  const pane = groups(layout.value).find((entry) => entry.id === focused.value);
  if (!me.value || !pane?.active) return false;
  closeTab(pane.active);
  return true;
}

/** What scrolls the page in the pane that has the keyboard: the tallest thing in it that scrolls up and down. */
function pageScroller(): HTMLElement | null {
  const pane = document.querySelector<HTMLElement>('.view[data-focused="true"]') ?? document.querySelector<HTMLElement>(SHOWN_VIEW);
  if (!pane) return null;
  let best: HTMLElement | null = null;
  for (const one of [pane, ...pane.querySelectorAll<HTMLElement>('*')]) {
    if (one.scrollHeight <= one.clientHeight + 1) continue;
    const scrolls = /(auto|scroll)/.test(getComputedStyle(one).overflowY);
    if (scrolls && (!best || one.clientHeight > best.clientHeight)) best = one;
  }
  return best;
}

/** Down or up the page in the pane that has the keyboard, by a few lines, wherever the keyboard is. */
function movePage(step: 1 | -1): boolean {
  const page = !paletteOpen.value && !shortcutsOpen.value && !commandsOpen.value ? pageScroller() : null;
  if (!page) return false;
  page.scrollBy({ top: step * 3 * (parseFloat(getComputedStyle(page).lineHeight) || 20) });
  return true;
}

/** To the top or the foot of the page in the pane that has the keyboard. */
function pageEnd(foot: boolean): boolean {
  const page = !paletteOpen.value && !shortcutsOpen.value && !commandsOpen.value ? pageScroller() : null;
  if (!page) return false;
  page.scrollTo({ top: foot ? page.scrollHeight : 0 });
  return true;
}

/** The box a message is written in: of the channel in the pane that has the keyboard, or the one there is. */
function composer(): boolean {
  const box =
    document.querySelector<HTMLTextAreaElement>('.view[data-focused="true"] textarea[aria-label="Message"]') ??
    (document.querySelectorAll(`${SHOWN_VIEW} textarea[aria-label="Message"]`).length === 1 ? document.querySelector<HTMLTextAreaElement>(`${SHOWN_VIEW} textarea[aria-label="Message"]`) : null);
  if (!box) return false;
  box.focus();
  return true;
}

/** Shows a view of the rail in the side panel, and leaves it shown if it already was: a key that sometimes hid it would have to be looked at. */
const sideShown = (view: (typeof RAIL)[number]) => () => {
  if (view === 'inbox' && !readsInbox()) return false;
  showSide(view, false);
  return true;
};

/**
 * Puts the keyboard in the box of the side panel shown, showing the panel first where it is folded away; the box takes
 * it as it is drawn (`seekasked.ts`). The Extensions panel has no box: there the key goes on to whatever else hears it.
 */
function seekSide(): boolean {
  const shown = lastShown();
  if (shown === 'extensions') return false;
  if (!side.peek()) showSide(shown, false);
  askSeek();
  return true;
}

/** A tool used on the box the keyboard is in, given it back first where the palette had it. */
const tooled = (tool: Tool) => (on: On) => {
  const box = answerOf(on.el);
  if (!box?.tool) return false;
  box.focus?.();
  return box.tool(tool);
};

/** Where the keyboard goes back to from a row of tools gone to by keys: the box it was in. */
const toolsFrom = new WeakMap<Element, HTMLElement>();

/** The row of tools nearest the box `el` is in, with the keyboard on its first; Escape there gives it back to the box. */
function toolsOf(el: Element | null): boolean {
  if (!(el instanceof HTMLElement)) return false;
  const tried = new Set<HTMLElement>();
  // The nearest that takes the keyboard: a bar over words chosen is there, hidden, while none are.
  for (let at = el.parentElement; at; at = at.parentElement) {
    for (const bar of at.querySelectorAll<HTMLElement>('[role="toolbar"]')) {
      if (tried.has(bar)) continue;
      tried.add(bar);
      bar.querySelector<HTMLElement>('button:not(:disabled)')?.focus();
      if (!bar.contains(document.activeElement)) continue;
      if (!toolsFrom.has(bar))
        bar.addEventListener('keydown', (event) => {
          if (event.key !== 'Escape' || !toolsFrom.get(bar)?.isConnected) return;
          event.preventDefault();
          event.stopPropagation();
          toolsFrom.get(bar)!.focus();
        });
      toolsFrom.set(bar, el);
      return true;
    }
  }
  return false;
}

/** The button of the place the keyboard is in, found by `selector`, pressed: where the place is the page, the pane that has the keyboard. */
function pressIn(on: On, selector: string): boolean {
  const place = on.el?.closest('.drawer, .view, .sidebar') ?? document.querySelector('.view[data-focused="true"]') ?? document;
  const button = place.querySelector<HTMLElement>(selector);
  button?.click();
  return Boolean(button);
}

/**
 * Turns a page of the view the keyboard is on (or the one in front), where it is read a page at a time: of the board's
 * column or the table's band the keyboard is in, else its first pager (`views/pagedrows.tsx`). Whether it has pages.
 */
function pageTurned(on: On, way: 'next' | 'prev'): boolean {
  const place = on.el?.closest('.drawer, .view') ?? document.querySelector('.view[data-focused="true"]') ?? document;
  const band = on.el?.closest<HTMLElement>('tr[data-band]')?.dataset.band;
  const pager =
    on.el?.closest('.column')?.querySelector<HTMLElement>('[data-pager]') ??
    (band ? place.querySelector<HTMLElement>(`[data-pager="${CSS.escape(band)}"]`) : null) ??
    place.querySelector<HTMLElement>('[data-pager]');
  pager?.querySelector<HTMLButtonElement>(way === 'next' ? '.pager-next' : '.pager-prev')?.click();
  return pager !== null && pager !== undefined;
}

/** The key of a tab whose page has a Tools panel with Settings (a board, a table, a library), where `key` is one. */
function paneled(key: string | null | undefined): string | null {
  const tab = key ? tabs.value.find((one) => tabKey(one) === key) : undefined;
  return tab && (tab.kind === 'board' || tab.kind === 'table' || tab.kind === 'library') ? key! : null;
}

/** Opens the Tools panel beside the page the keyboard is on (or the one in front) at its Settings: whether there was one. */
function settingsShown(on: On): boolean {
  const view = on.el?.closest<HTMLElement>('.view') ?? document.querySelector<HTMLElement>('.view[data-focused="true"]');
  const key = paneled(view?.dataset.tab ?? active.value);
  if (key === null) return false;
  askTools(key, '');
  return true;
}

const colour = (word: string) => () => {
  void keepAppearance(changed(appearance.peek(), 'colour' as AppearanceSetting, word));
  return true;
};

const RUNS: Record<string, Pick<Command, 'run' | 'offered' | 'lets' | 'appliesAt'>> = {
  // Asked for again while it is open, it closes, as Ctrl and K closes the search.
  'palette.show': { run: (on) => ((commandsOpen.value = commandsOpen.value ? null : on), true) },
  'search.everything': { run: () => ((paletteOpen.value = !paletteOpen.value), true) },
  'search.open': { run: () => ((paletteOpen.value = true), true) },
  'search.side': { run: () => (showSide('search', false), true) },
  'side.seek': { run: () => seekSide() },
  'side.fold': { run: () => (foldSide(), true) },
  'secrets.open': { run: () => openSecrets(false), offered: offersSecrets },
  'secrets.add': { run: () => openSecrets(true), offered: offersSecrets },
  'rail.fold': { run: () => (foldRail(), true) },
  'meter.toggle': { run: () => (turnMeter(!meterOn.peek()), true) },
  'tools.fold': { run: () => (foldContext(), true) },
  'side.channels': { run: sideShown('channels') },
  'side.resources': { run: sideShown('resources') },
  'side.inbox': { run: sideShown('inbox'), offered: readsInbox },
  'side.packages': { run: sideShown('extensions') },
  'side.topics': { run: sideShown('topics') },
  'graph.open': { run: () => (openTab({ kind: 'graph' }), true) },
  'blueprints.open': {
    run: () => {
      const project = projectInFront();
      return project !== null && (openTab({ kind: 'blueprints', project }), true);
    },
    offered: () => projectInFront() !== null && readsRuns(me.value?.principal.scopes ?? []),
  },
  // In a browser, the start page in a tab of the browser's own, the browser's tabs being the tabs there.
  'tab.new': { run: () => Boolean(me.value) && newTab() },
  // The one start page (not a new tab), brought back where it was closed; in a browser, shown in place at `/`.
  'start.open': { run: () => Boolean(me.value) && (openTab({ kind: 'home' }), true) },
  // The menu of workspaces at the side panel's foot, as pressing it opens it; each workspace is a command of its own too.
  'workspace.choose': { run: () => askSpace() },
  // In the desktop window only, as Split: in a browser the browser's tabs are the tabs, and its own keys go through them (card 1255).
  'tab.next': { run: () => turnTabs(1), offered: () => !inPlace },
  'tab.prev': { run: () => turnTabs(-1), offered: () => !inPlace },
  'tab.close': { run: () => closeShown(), offered: () => !inPlace },
  // In the desktop window only: in a browser the browser's tabs are the tabs, and nothing is split.
  'tab.split': { run: splitTab, offered: () => !inPlace },
  'page.down': { run: () => movePage(1) },
  'page.up': { run: () => movePage(-1) },
  'page.top': { run: () => pageEnd(false) },
  'page.foot': { run: () => pageEnd(true) },
  'shortcuts.show': { run: () => ((shortcutsOpen.value = !shortcutsOpen.value), true) },
  'drawer.close': {
    run: (on) => {
      if (!drawer.value || paletteOpen.value || shortcutsOpen.value || commandsOpen.value) return false;
      // A dialog over the drawer (`Modal`: a file's viewer opened from its Attachments) is what Escape closes there, and
      // only that: the drawer under it stays.
      if (on.el?.closest('.scrim')) return false;
      drawer.value = null;
      // Closed from inside it, the keyboard goes back to the page it lay over, and not to nowhere.
      if (on.el?.closest('.main > .drawer')) requestAnimationFrame(() => paneFocus('page'));
      return true;
    },
    lets: true,
  },
  'format.tools': { run: (on) => toolsOf(on.el) },
  'pane.left': { run: (on) => paneTo('h', on.el) },
  'pane.down': { run: (on) => paneTo('j', on.el) },
  'pane.up': { run: (on) => paneTo('k', on.el) },
  'pane.right': { run: (on) => paneTo('l', on.el) },
  'pane.next': { run: (on) => paneRound(1, on.el) },
  'pane.prev': { run: (on) => paneRound(-1, on.el) },
  'pane.page': { run: () => paneFocus('page') },
  'drawer.focus': { run: () => paneFocus('drawer') },
  'drawer.tab-next': { run: (on) => drawerTabs(1, on.el) },
  'drawer.tab-prev': { run: (on) => drawerTabs(-1, on.el) },
  'tree.down': { run: (on) => treeMoved(on.el, 'down') },
  'tree.up': { run: (on) => treeMoved(on.el, 'up') },
  'tree.open': { run: (on) => treeMoved(on.el, 'open') },
  'tree.fold': { run: (on) => treeMoved(on.el, 'fold') },
  'tree.press': { run: (on) => (on.el instanceof HTMLElement ? (on.el.click(), true) : false) },
  'tree.beside': { run: (on) => treeBeside(on.el) },
  'tree.top': { run: (on) => treeMoved(on.el, 'top') },
  'tree.end': { run: (on) => treeMoved(on.el, 'end') },
  'tree.menu': { run: (on) => treeMenu(on.el) },
  'message.down': { run: (on) => messageMoved(on.el, 'down') },
  'message.up': { run: (on) => messageMoved(on.el, 'up') },
  'message.top': { run: (on) => messageMoved(on.el, 'top') },
  'message.end': { run: (on) => messageMoved(on.el, 'end') },
  'message.thread': { run: (on) => messageAct(on.el, 'thread') },
  'message.save': { run: (on) => messageAct(on.el, 'save') },
  'inbox.save': { run: (on) => inboxLineSaved(on.el), appliesAt: inboxLineAt },
  'message.pin': { run: (on) => messageAct(on.el, 'pin') },
  'board.down': { run: (on) => boardMoved(on.el, 'down') },
  'board.up': { run: (on) => boardMoved(on.el, 'up') },
  'board.left': { run: (on) => boardMoved(on.el, 'left') },
  'board.right': { run: (on) => boardMoved(on.el, 'right') },
  'board.top': { run: (on) => boardMoved(on.el, 'top') },
  'board.end': { run: (on) => boardMoved(on.el, 'end') },
  'board.move': { run: (on) => boardMove(on.el) },
  'board.give': { run: (on) => boardGive(on.el) },
  'board.pick': { run: (on) => boardPick(on.el) },
  'board.unpick': { run: (on) => boardUnpick(on.el) },
  'board.search': { run: (on) => boardSearch(on.el) },
  'table.down': { run: (on) => gridMoved(on.el, 'down') },
  'table.up': { run: (on) => gridMoved(on.el, 'up') },
  'table.left': { run: (on) => gridMoved(on.el, 'left') },
  'table.right': { run: (on) => gridMoved(on.el, 'right') },
  'table.next': { run: (on) => gridTab(on.el, 1) },
  'table.prev': { run: (on) => gridTab(on.el, -1) },
  'table.edit': { run: (on) => gridEdit(on.el) },
  'table.open': { run: (on) => gridOpen(on.el) },
  // A panel's or the drawer's way back, and else the path over what is shown in a table's place (`views/sametab.tsx`).
  'tools.back': { run: (on) => pressIn(on, '.tools-back') || pressIn(on, '.sametab-back') },
  'tools.settings': { run: (on) => settingsShown(on), offered: () => paneled(active.value) !== null },
  'page.properties': { run: (on) => askProperties(on.el), offered: propertiesOffered },
  'page.design': { run: (on) => askDesign(on.el), offered: designOffered },
  'view.filter': { run: (on) => pressIn(on, '.view-filter-open'), offered: () => paneled(active.value) !== null },
  'view.sort': { run: (on) => pressIn(on, '.view-sort-open'), offered: () => paneled(active.value) !== null },
  'view.page-next': { run: (on) => pageTurned(on, 'next'), offered: () => paneled(active.value) !== null },
  'view.page-prev': { run: (on) => pageTurned(on, 'prev'), offered: () => paneled(active.value) !== null },
  'settings.open': { run: () => (openTab({ kind: 'settings' }), true) },
  'settings.keys': {
    run: () => (showSettings('hotkeys'), true),
  },
  'system.version': { run: () => (showSettings('version'), true) },
  // Offered only while elevated (`views/elevated.tsx`).
  'elevation.end': {
    run: () => (void elevation.end().then(() => api.me()).then((read) => (me.value = read)), true),
    offered: () => !!me.value?.elevation && me.value.elevation.until > Date.now(),
  },
  'visuals.picked': { run: visualsSettingInFront, offered: () => projectInFront() !== null },
  'project.mode': { run: runModeInFront, offered: () => projectInFront() !== null },
  'colour.light': { run: colour('light') },
  'colour.dark': { run: colour('dark') },
  'colour.automatic': { run: colour('automatic') },
  'composer.focus': { run: composer },
  'code.run': { run: (on) => runBlockAt(on.el), offered: () => codeOn.value !== null },
  'vim.toggle': { run: () => (void keepVim(!vimOn.peek()), true) },
  'vim.normal': { run: (on) => vimNormal(on.el) },
  'card.new': { run: (on) => pressIn(on, '.board-act') },
  'card.open': {
    run: (on) => {
      const card = on.el?.closest<HTMLElement>('[data-card]');
      card?.click();
      return Boolean(card);
    },
  },
  'format.bold': { run: tooled('bold') },
  'format.italic': { run: tooled('italic') },
  'format.underline': { run: tooled('underline') },
  'format.strike': { run: tooled('strike') },
  'format.code': { run: tooled('code') },
  'format.link': { run: tooled('link') },
  'format.numbers': { run: tooled('numbers') },
  'format.bullets': { run: tooled('bullets') },
  'format.todo': { run: tooled('todo') },
  'format.quote': { run: tooled('quote') },
  'format.block': { run: tooled('block') },
  'format.text': { run: tooled('text') },
  'format.h1': { run: tooled('h1') },
  'format.h2': { run: tooled('h2') },
  'format.h3': { run: tooled('h3') },
  'comment.add': {
    run: (on) => {
      const box = answerOf(on.el);
      if (!box?.comment) return false;
      box.focus?.();
      return box.comment();
    },
  },
  'topic.visualise': {
    run: (on) => {
      const box = answerOf(on.el);
      if (!box?.visualise) return false;
      box.focus?.();
      return box.visualise();
    },
  },
  'block.text': {
    run: (on) => {
      const box = answerOf(on.el);
      if (!box?.drawn) return false;
      box.focus?.();
      return box.drawn();
    },
  },
  'comment.fold': { run: (on) => turnFoldAt(on.el) },
  // Each done by the canvas the keyboard is in, by its name.
  ...Object.fromEntries(CANVAS_COMMANDS.map((command) => [command.id, { run: (on: On) => actOn(on.el, command.id) }])),
  // Each done by the player the keyboard is in.
  ...Object.fromEntries(PLAYER_COMMANDS.map((command) => [command.id, { run: (on: On) => actOnPlayer(on.el, command.id) }])),
  'link.beside': { run: (on) => openLinkAt(on.el, 'beside') },
  'link.browser': { run: (on) => openLinkAt(on.el, 'browser') },
  'visual.next': { run: (on) => goStop(on.el, 1) },
  'visual.prev': { run: (on) => goStop(on.el, -1) },
  // Each told to the frame the keyboard is on; Escape with no stop to go back to goes to the page.
  ...Object.fromEntries(SIM_COMMANDS.map((command) => [command.id, { run: (on: On) => actOnSim(on.el, command.id) || (command.id === 'visual.leave' && Boolean(on.el?.closest('.visual-stage')) && paneFocus('page')) }])),
  // Each done by the graph the keyboard is on.
  // Zooming in, out and back are a chart's too, where the keyboard is on one (`chartcommands.ts`).
  ...Object.fromEntries(GRAPH_COMMANDS.map((command) => [command.id, { run: (on: On) => actOnGraph(on.el, command.id) || actOnChart(on.el, command.id) }])),
  ...Object.fromEntries(CHART_COMMANDS.map((command) => [command.id, { run: (on: On) => actOnChart(on.el, command.id) }])),
};

/** Presses Run under the block of code the cursor is in, in the editor that has the keyboard: whether there was one. */
function runBlockAt(el: Element | null): boolean {
  const anchor = document.getSelection()?.anchorNode ?? null;
  const at = anchor instanceof Element ? anchor : (anchor?.parentElement ?? null);
  const block = at?.closest('pre');
  if (!block || !el?.contains(block)) return false;
  const button = block.nextElementSibling?.querySelector<HTMLButtonElement>('.code-run-button');
  if (!button || button.disabled) return false;
  button.click();
  return true;
}

/** Every command of the client, as it is run. */
export const CLIENT_COMMANDS: Command[] = COMMANDS.map((spec) => ({ ...spec, ...(RUNS[spec.id] ?? { run: () => false }) }));
const byId = new Map(CLIENT_COMMANDS.map((command) => [command.id, command]));

/** The commands made of what there is as the page has it, beside the client's list: one for each workspace (`spacecommands.ts`). */
export function madeCommands(): Command[] {
  return spaceSpecs(workspaces.value).map((spec) => {
    const id = spaceOf(spec.id)!;
    return { ...spec, run: () => switchTo(id), offered: () => offersSpace(id) };
  });
}

/** A command by its id: the client's, one made of what there is, or one a package will add. */
export const commandOf = (id: string): Command | undefined => byId.get(id) ?? (spaceOf(id) !== null ? madeCommands().find((one) => one.id === id) : undefined);

/** Whether the command `id` applies on `el`: one that says nothing of where applies wherever its context does. */
export function appliesAt(id: string, el: Element | null): boolean {
  return commandOf(id)?.appliesAt?.(el) ?? true;
}

/** Runs a command on `on`: whether it did anything. Nobody signed in runs any. */
export function runCommand(id: string, on: On): boolean {
  const command = commandOf(id);
  if (!command || !me.value || command.offered?.() === false) return false;
  return command.run(on);
}
