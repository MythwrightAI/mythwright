// Who hears a key: the keymap (`keymapkept.ts`), in the contexts that apply
// where the keyboard is (`contextsAt`).
//
// Two listeners on the window. The first hears a key before anything on
// the page does: keys bound by the person or a package, which come before
// whatever else would answer them, a box's own keys included; presses one
// after another (`g g`), the first of which is held until the next comes or
// a second passes; and a box's own keys the person unbound or bound to
// something else, which the box is then not told. The second hears it after
// everything on the page did, as the frame heard its keys before there were
// commands: the client's own keys, so that what answers a key nearer to
// where it was pressed answers it first, as it did. Of the client's keys
// a box answers itself (`native`), nothing is run, unless the box did not
// answer it and the binding says to (`orRun`): then the command is run on
// it, as Ctrl and E makes code in a message, which answers Ctrl, Shift
// and C itself.
//
// With Vim mode on (`vimkeys.ts`), the first listener hears keys bound in
// Vim's contexts whoever bound them, and then tells Vim the key, before
// the client's own and the box's: so Escape that takes a box out of Insert
// mode closes nothing over the page, and only Escape that Vim leaves does.

import { commandOf, runCommand } from './commandlist.ts';
import type { On } from './commandlist.ts';
import { pressOf, resolve, VIM_CONTEXTS } from './commands.ts';
import type { Binding, Context, Pressed } from './commands.ts';
import { keymap, mac } from './keymapkept.ts';
import { me } from './store.ts';
import { lineAt, treeTyped } from './treekeys.ts';
import { vimContexts, vimTakes } from './vimkeys.ts';
import { SHOWN_VIEW } from './away.ts';


/** Whether something is being typed in `element`. */
export const typingIn = (element: EventTarget | null): boolean => element instanceof HTMLElement && (element.isContentEditable || ['INPUT', 'TEXTAREA', 'SELECT'].includes(element.tagName));

/** Whether `element` is a box something is written in at length: a box of text, a document, a file's text. */
function writtenIn(element: Element): boolean {
  return element.tagName === 'TEXTAREA' || (element instanceof HTMLElement && element.isContentEditable) || element.closest('.cm-editor') !== null;
}

/** Whether words are chosen in the box `element`. */
function chosenIn(element: Element): boolean {
  if (element instanceof HTMLTextAreaElement) return element.selectionStart !== element.selectionEnd;
  const chosen = window.getSelection();
  return Boolean(chosen && !chosen.isCollapsed && chosen.anchorNode && element.contains(chosen.anchorNode));
}

/** The pane the keyboard is in, or that has it: what a board or a table is looked for in. */
function paneOf(element: Element | null): Element | null {
  return element?.closest('.view') ?? document.querySelector('.view[data-focused="true"]') ?? (document.querySelectorAll(SHOWN_VIEW).length === 1 ? document.querySelector(SHOWN_VIEW) : null);
}

/**
 * The boards and the tables in a pane, as the browser keeps them: counted again only once something in the pane changed.
 * Looked for afresh at every key, they were a search of every element of the pane each time, twice a key, a long
 * channel's every message as it was typed in (card 1277).
 */
const inPanes = new WeakMap<Element, { boards: HTMLCollection; tables: HTMLCollection }>();
function holding(pane: Element): { boards: HTMLCollection; tables: HTMLCollection } {
  let found = inPanes.get(pane);
  if (!found) inPanes.set(pane, (found = { boards: pane.getElementsByClassName('board'), tables: pane.getElementsByClassName('table-main') }));
  return found;
}

/** The contexts that apply where `element` has the keyboard (nothing, or the page itself: the page). */
export function contextsAt(element: Element | null): Set<Context> {
  const here = new Set<Context>(['anywhere']);
  const at = element && element !== document.body && element !== document.documentElement ? element : null;
  if (at?.closest('.sidebar')) {
    here.add('side');
    if (lineAt(at)) here.add('tree');
  }
  // What lies over the page (a dialog, a menu, a list of options) answers its own keys: none of the page's are heard in it.
  else if (!at?.closest('.scrim, .row-menu, [role="menu"], [role="listbox"], [role="dialog"]')) {
    here.add('page');
    const pane = at?.closest('.drawer') ? null : paneOf(at);
    if (pane && holding(pane).boards.length > 0) here.add('board');
    if (pane && holding(pane).tables.length > 0) here.add('table');
    // A design canvas's keys are its own where the keyboard is on it; a box in it (a field of its inspector) and a button
    // (a layer, a tab) answer their own keys.
    // A prototype being played is the player's, in the canvas or not: the canvas's keys are not heard over it.
    if (at?.closest('.player')) {
      if (!typingIn(at) && !at.closest('select, input, textarea')) here.add('player');
    } else if (at?.closest('.canvas') && !typingIn(at) && !at.closest('button, a, summary, [role="tab"]')) here.add('canvas');
    // A visual or a simulation being played, on the drawer's stage or drawn among a page's words: its keys are the
    // `visual` context's where the keyboard is on it, and not on a button or a box of it, which answer their own.
    if (at?.closest('.visual-stage, .live-among') && !at.closest('button, a, input, select, textarea, summary, [role="separator"]')) here.add('visual');
    // A workspace's graph, where the keyboard is on its stage (`views/graph.tsx`), or a chart, where it is on its plot
    // (`views/charted.tsx`): its box and buttons answer their own keys.
    if (at?.closest('.graph-stage, .chart-plot') && !at.closest('button, a, input, select, textarea, summary')) here.add('graph');
    if (at?.closest('[data-card]')) here.add('card');
    // A message of a channel or a thread, where the keyboard is on it or on one of its actions (`messagekeys.ts`): a link or
    // a box in it answers its own keys.
    if (at?.closest('.messages > .message[data-id]') && !at.closest('a, input, select, textarea, summary, [contenteditable="true"]')) here.add('message');
    // A tree drawn on a page as the side panel draws its own (a project's folder on its Repo page) is worked by its keys.
    if (lineAt(at)) here.add('tree');
    if (at?.closest('.main > .drawer')) here.add('drawer');
  }
  if (at && writtenIn(at)) {
    here.add('editor');
    if (chosenIn(at)) here.add('selection');
  }
  // In a menu, Vim's page keys are not heard: j and k go through its lines (`rowmenu.tsx`), and do not move the page under it.
  const inMenu = Boolean(at?.closest('.row-menu, [role="menu"]'));
  for (const vim of vimContexts(at, typingIn(at))) if (vim !== 'vim' || !inMenu) here.add(vim);
  return here;
}

/** What has the keyboard now, and the contexts that apply there. */
export function onNow(): On {
  const el = document.activeElement;
  return { el, here: contextsAt(el) };
}

/** The presses waited on: the first of keys that go on, until the next comes or a second passes. */
let waiting: { typed: string[]; then: Binding | null; on: On; timer: ReturnType<typeof setTimeout>; held: Pressed[] } | null = null;
/** What takes the next key whole, whatever it is bound to (a board's column, after `m`): whether it took it. */
let nextKey: ((event: KeyboardEvent) => boolean) | null = null;

/** Has `take` hear the next key pressed before anything else does; what it does not take goes on as any key does. */
export function takeNextKey(take: (event: KeyboardEvent) => boolean): void {
  nextKey = take;
}

/** Key presses the first listener did something with, which the second leaves alone. */
const done = new WeakSet<Event>();

function stop(event: KeyboardEvent): void {
  event.preventDefault();
  event.stopPropagation();
  done.add(event);
}

/** Runs the first of `bindings` that does anything; whether one did. */
function runFirst(bindings: Binding[], on: On): Binding | null {
  for (const binding of bindings) if (binding.command && runCommand(binding.command, on)) return binding;
  return null;
}

/** Whether a key is pressed where it is taken whole by what has the keyboard (keys being bound in Settings): no command hears it. */
const takenWhole = (event: KeyboardEvent) => event.target instanceof Element && event.target.closest('[data-takes-keys]') !== null;

function before(event: KeyboardEvent): void {
  if (!me.value || event.isComposing || takenWhole(event)) return;
  const press = pressOf(event);
  if (!press) return;
  if (nextKey) {
    const take = nextKey;
    nextKey = null;
    if (take(event)) return stop(event);
  }
  const el = event.target instanceof Element ? event.target : document.activeElement;
  // A name being typed on a line of a tree: its letters are the name's (`treekeys.ts`).
  if (!waiting && treeTyped(event, el)) return stop(event);
  const on: On = { el, here: contextsAt(el) };
  const options = { mac, typing: typingIn(event.target) };
  const { bindings, unbound } = keymap.value;
  if (waiting) {
    clearTimeout(waiting.timer);
    const went = resolve(bindings, [...waiting.typed, press], waiting.on.here, options);
    const was = waiting;
    waiting = null;
    if (went.exact.length > 0 || went.longer) return goOn(event, [...was.typed, press], went, was.on, [...was.held, event]);
    // What was waited for came to nothing: what the first press was bound to by itself, and this press heard afresh.
    cameToNothing(was);
  }
  const found = resolve(bindings, [press], on.here, options);
  if (found.longer) return goOn(event, [press], found, on, [event]);
  const best = found.exact[0];
  // Keys bound in Vim's contexts, the client's too, come before Vim and the box.
  if (best && (best.layer !== 'client' || VIM_CONTEXTS.has(best.context))) {
    if (runFirst(found.exact.filter((one) => (one.layer !== 'client' || VIM_CONTEXTS.has(one.context)) && !one.native), on)) return stop(event);
  }
  if (vimTakes(el, event)) return stop(event);
  if (best && best.layer !== 'client') return;
  // A box's own keys, unbound or given to something else by a later layer where they would be heard: the box is not told.
  if (!best && unbound.some((one) => one.native && on.here.has(one.context) && resolve([one], [press], on.here, options).exact.length > 0)) stop(event);
}

/**
 * Presses waited on that came to nothing: what the first was bound to by itself runs; where nothing was and they were
 * pressed in a box Vim works in, Vim is told them, as though nothing had waited (`g g`, where somebody bound `g t`).
 */
function cameToNothing(was: NonNullable<typeof waiting>): void {
  if (was.then) runFirst([was.then], was.on);
  else for (const event of was.held) vimTakes(was.on.el, event);
}

/** Presses that are keys of their own, or the beginning of longer ones: run, or waited on. */
function goOn(event: KeyboardEvent, typed: string[], found: ReturnType<typeof resolve>, on: On, held: Pressed[]): void {
  const then = found.exact.find((one) => !one.native) ?? null;
  if (found.longer) {
    stop(event);
    const timer = setTimeout(() => {
      const was = waiting;
      waiting = null;
      if (was) cameToNothing(was);
    }, 1000);
    // What is kept of a press is what it was, not the event, which the browser may reuse.
    const kept = held.map(({ key, code, ctrlKey, metaKey, shiftKey, altKey }) => ({ key, code, ctrlKey, metaKey, shiftKey, altKey }));
    waiting = { typed, then, on, timer, held: kept };
    return;
  }
  if (typed.length > 1 || (then && then.layer !== 'client')) {
    stop(event);
    runFirst(found.exact.filter((one) => !one.native), on);
  }
}

function after(event: KeyboardEvent): void {
  if (done.has(event) || !me.value || event.isComposing || takenWhole(event)) return;
  const press = pressOf(event);
  if (!press) return;
  const el = event.target instanceof Element ? event.target : document.activeElement;
  const on: On = { el, here: contextsAt(el) };
  const found = resolve(keymap.value.bindings, [press], on.here, { mac, typing: typingIn(event.target) });
  for (const binding of found.exact) {
    if (binding.layer !== 'client' || !binding.command) continue;
    if (binding.native) {
      // Answered where it was pressed, or left to be: the command is run only where the box did not answer it and the binding says to.
      if (event.defaultPrevented || !binding.orRun) return;
      if (runCommand(binding.command, on)) event.preventDefault();
      return;
    }
    if (runCommand(binding.command, on)) {
      if (!commandOf(binding.command)?.lets) event.preventDefault();
      return;
    }
  }
}

/** Has the keymap hear every key pressed on the page, until the function this hands back is called. */
export function hearKeys(): () => void {
  window.addEventListener('keydown', before, true);
  window.addEventListener('keydown', after);
  return () => {
    window.removeEventListener('keydown', before, true);
    window.removeEventListener('keydown', after);
  };
}
