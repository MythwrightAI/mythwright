// What each of the client's commands does (`commandspecs.ts` lists them),
// run on what has the keyboard: `On`, the element it was in as the key was
// pressed or the palette opened, and the contexts that applied there. A
// command's run says whether it did anything; where it did not, the key
// goes on to whatever else hears it. Every key the frame answered before
// is one of these now (`keyed.ts` hears them), and every button that does
// what a command does may run it by its id (`runCommand`).

import { signal } from '@preact/signals';
import { answerOf } from './answering.ts';
import { changed } from './appearance.ts';
import { actOn, actOnPlayer, CANVAS_COMMANDS, PLAYER_COMMANDS } from './canvascommands.ts';
import type { AppearanceSetting } from './appearance.ts';
import { appearance, keepAppearance } from './appearancekept.ts';
import type { CommandSpec, Context } from './commands.ts';
import { COMMANDS } from './commandspecs.ts';
import type { Tool } from './format.ts';
import { readsInbox } from './inboxed.ts';
import { keepVim, vimOn } from './keymapkept.ts';
import { groups } from './panes.ts';
import { RAIL, tabAfter } from './shortcuts.ts';
import { drawer, focused, foldSide, layout, me, openTab, paletteOpen, select, settingsPart, shortcutsOpen, showSide } from './store.ts';
import { vimNormal } from './vimkeys.ts';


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
}

/** The palette of commands, open on what had the keyboard as it was asked for; `null` while it is closed. */
export const commandsOpen = signal<On | null>(null);

/** Through the tabs of the pane that has the keyboard, and round again. */
export function turnTabs(step: 1 | -1): boolean {
  const pane = groups(layout.value).find((entry) => entry.id === focused.value);
  const next = pane && tabAfter(pane.tabs, pane.active ?? '', step);
  if (me.value && next) select(next);
  return true;
}

/** What scrolls the page in the pane that has the keyboard: the tallest thing in it that scrolls up and down. */
function pageScroller(): HTMLElement | null {
  const pane = document.querySelector<HTMLElement>('.view[data-focused="true"]') ?? document.querySelector<HTMLElement>('.view');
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
    (document.querySelectorAll('.view textarea[aria-label="Message"]').length === 1 ? document.querySelector<HTMLTextAreaElement>('.view textarea[aria-label="Message"]') : null);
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

/** A tool used on the box the keyboard is in, given it back first where the palette had it. */
const tooled = (tool: Tool) => (on: On) => {
  const box = answerOf(on.el);
  if (!box?.tool) return false;
  box.focus?.();
  return box.tool(tool);
};

/** The button of the place the keyboard is in, found by `selector`, pressed: where the place is the page, the pane that has the keyboard. */
function pressIn(on: On, selector: string): boolean {
  const place = on.el?.closest('.drawer, .view, .sidebar') ?? document.querySelector('.view[data-focused="true"]') ?? document;
  const button = place.querySelector<HTMLElement>(selector);
  button?.click();
  return Boolean(button);
}

const colour = (word: string) => () => {
  void keepAppearance(changed(appearance.peek(), 'colour' as AppearanceSetting, word));
  return true;
};

const RUNS: Record<string, Pick<Command, 'run' | 'offered' | 'lets'>> = {
  // Asked for again while it is open, it closes, as Ctrl and K closes the search.
  'palette.show': { run: (on) => ((commandsOpen.value = commandsOpen.value ? null : on), true) },
  'search.everything': { run: () => ((paletteOpen.value = !paletteOpen.value), true) },
  'search.open': { run: () => ((paletteOpen.value = true), true) },
  'search.side': { run: () => (showSide('search', false), true) },
  'side.fold': { run: () => (foldSide(), true) },
  'side.channels': { run: sideShown('channels') },
  'side.resources': { run: sideShown('resources') },
  'side.inbox': { run: sideShown('inbox'), offered: readsInbox },
  'side.packages': { run: sideShown('extensions') },
  'side.topics': { run: sideShown('topics') },
  'tab.next': { run: () => turnTabs(1) },
  'tab.prev': { run: () => turnTabs(-1) },
  'page.down': { run: () => movePage(1) },
  'page.up': { run: () => movePage(-1) },
  'page.top': { run: () => pageEnd(false) },
  'page.foot': { run: () => pageEnd(true) },
  'shortcuts.show': { run: () => ((shortcutsOpen.value = !shortcutsOpen.value), true) },
  'drawer.close': {
    run: () => {
      if (!drawer.value || paletteOpen.value || shortcutsOpen.value || commandsOpen.value) return false;
      drawer.value = null;
      return true;
    },
    lets: true,
  },
  'tools.back': { run: (on) => pressIn(on, '.tools-back') },
  'settings.open': { run: () => (openTab({ kind: 'settings' }), true) },
  'settings.keys': {
    run: () => {
      openTab({ kind: 'settings' });
      settingsPart.value = 'keys';
      return true;
    },
  },
  'colour.light': { run: colour('light') },
  'colour.dark': { run: colour('dark') },
  'colour.automatic': { run: colour('automatic') },
  'composer.focus': { run: composer },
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
  // Each done by the canvas the keyboard is in, by its name.
  ...Object.fromEntries(CANVAS_COMMANDS.map((command) => [command.id, { run: (on: On) => actOn(on.el, command.id) }])),
  // Each done by the player the keyboard is in.
  ...Object.fromEntries(PLAYER_COMMANDS.map((command) => [command.id, { run: (on: On) => actOnPlayer(on.el, command.id) }])),
};

/** Every command of the client, as it is run. */
export const CLIENT_COMMANDS: Command[] = COMMANDS.map((spec) => ({ ...spec, ...(RUNS[spec.id] ?? { run: () => false }) }));
const byId = new Map(CLIENT_COMMANDS.map((command) => [command.id, command]));

/** A command by its id: the client's, or one a package will add. */
export const commandOf = (id: string): Command | undefined => byId.get(id);

/** Runs a command on `on`: whether it did anything. Nobody signed in runs any. */
export function runCommand(id: string, on: On): boolean {
  const command = byId.get(id);
  if (!command || !me.value || command.offered?.() === false) return false;
  return command.run(on);
}
