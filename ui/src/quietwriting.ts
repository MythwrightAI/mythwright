// Writing quiets the frame (card 925; the owner, 2026-12-04: "in notion, if you focus and start typing, the top tab
// row disappears (fades away) can we do something like that too? as well as the chat rail?").
//
// Typing in a long-form writer (a page's or a document's, or a file's opened as a page: `LONG_FORM`) fades the rows of
// tabs away over a moment, and the rail with them where the side panel is put away (beside an open side panel the rail
// stays, as the panel does: card 1115); the pointer moved, Escape, or the keyboard leaving the writer brings them back
// at once. Only typing does it: reading and scrolling never do. They keep their room while they are away, so nothing
// under them moves: had the page grown into it, the column would move and its lines wrap anew under the caret as it
// came and went, which reads as the page jumping; Notion keeps the room of what it fades too.
//
// Only the tabs and the rail go, the rail only where the side panel is put away: a dialog, a menu, the drawer and a toast are none of them, and with a dialog or a
// menu open nothing fades (`OVER`). The reader's Appearance says whether it happens at all (`writing`: `fades`, or
// `stays`). What is faded is marked on the page (`data-quiet` on its root) and drawn by `quietwriting.css`, which fades
// nothing where the system asks for less motion: they are then hidden and shown at once.
//
// `stirred` is what each thing that happens comes to, with its cases (`quietwriting.test.ts`); `followWriting` hears
// them on the page.

import { effect } from '@preact/signals';
import { appearance } from './appearancekept.ts';

/** Where somebody writes at length: the writer of a page or a document, and the code editor of a file opened as a page. */
export const LONG_FORM = '.writer.page [contenteditable="true"], .panes > .view .cm-content[contenteditable="true"]';
/** What, while it is open, keeps everything in sight: a dialog, a menu, a picker. */
export const OVER = '.scrim, [role="menu"], [role="dialog"], [role="alertdialog"]';

/**
 * Whether any of what `OVER` found is open. One kept on the page while it is hidden, itself or within something hidden
 * (the Paste as menu waits beside every page's writer so, card 1217; a view not shown), keeps nothing in sight: counted,
 * a page with such a menu would never go quiet. Read by the attribute, so a key typed asks for no layout.
 */
export const overOpen = (found: Iterable<{ closest(selector: string): unknown }>): boolean => {
  for (const one of found) if (one.closest('[hidden]') === null) return true;
  return false;
};
/** How far the pointer is moved, from where it was as they went, before they come back: not a hand resting on it. */
export const STIRRED = 4;

export interface Point {
  x: number;
  y: number;
}

/** Whether the frame is quiet, where the pointer was as it went quiet (null until it is seen), and where it was last seen. */
export interface Quiet {
  quiet: boolean;
  from: Point | null;
  pointer: Point | null;
}

export const AWAKE: Quiet = { quiet: false, from: null, pointer: null };

/** What happens that may quiet the frame or wake it. */
export type Stir =
  /** Something typed: in a long-form writer or not, the reader's setting fading or not, a dialog or a menu open or not. */
  | { kind: 'typed'; writer: boolean; fades: boolean; over: boolean }
  /** The pointer moved, to here. */
  | { kind: 'moved'; x: number; y: number }
  /** The pointer pressed, Escape pressed, the keyboard gone from the writer, or the setting made `stays`. */
  | { kind: 'woken' };

/** What the frame is after `stir`. */
export function stirred(was: Quiet, stir: Stir): Quiet {
  switch (stir.kind) {
    case 'typed':
      if (was.quiet || !stir.writer || !stir.fades || stir.over) return was;
      return { ...was, quiet: true, from: was.pointer };
    case 'moved': {
      const pointer = { x: stir.x, y: stir.y };
      if (!was.quiet) return { ...was, pointer };
      if (was.from === null) return { ...was, pointer, from: pointer };
      const far = Math.hypot(pointer.x - was.from.x, pointer.y - was.from.y) >= STIRRED;
      return far ? { quiet: false, from: null, pointer } : { ...was, pointer };
    }
    case 'woken':
      return was.quiet ? { ...was, quiet: false, from: null } : was;
  }
}

/** Hears on the page what quiets the frame and what wakes it, and marks the page's root while it is quiet. */
export function followWriting(): () => void {
  const root = document.documentElement;
  let now = AWAKE;
  const go = (stir: Stir) => {
    const next = stirred(now, stir);
    if (next.quiet !== now.quiet) {
      if (next.quiet) root.dataset.quiet = '';
      else delete root.dataset.quiet;
    }
    now = next;
  };
  const inWriter = (at: EventTarget | null) => at instanceof Element && at.closest(LONG_FORM) !== null;
  // Whether a dialog or a menu is open is looked for only where it can matter: it is a search of the whole page, and was
  // made at every key typed anywhere, a long channel's worth in its composer (card 1277).
  const typed = (event: Event) => {
    const writer = inWriter(event.target);
    const fades = appearance.peek().writing === 'fades';
    go({ kind: 'typed', writer, fades, over: !now.quiet && writer && fades && overOpen(document.querySelectorAll(OVER)) });
  };
  const moved = (event: PointerEvent) => go({ kind: 'moved', x: event.clientX, y: event.clientY });
  const woken = () => go({ kind: 'woken' });
  const keyed = (event: KeyboardEvent) => event.key === 'Escape' && woken();
  // The keyboard gone elsewhere, or from the window: whatever has it now is no writer.
  const left = (event: FocusEvent) => !inWriter(event.type === 'focusin' ? event.target : event.relatedTarget) && woken();
  document.addEventListener('input', typed, true);
  window.addEventListener('pointermove', moved, true);
  window.addEventListener('pointerdown', woken, true);
  window.addEventListener('keydown', keyed, true);
  document.addEventListener('focusin', left, true);
  document.addEventListener('focusout', left, true);
  // Kept as `stays` while it is quiet (from another page of the same person), it is woken.
  const kept = effect(() => {
    if (appearance.value.writing !== 'fades') woken();
  });
  return () => {
    document.removeEventListener('input', typed, true);
    window.removeEventListener('pointermove', moved, true);
    window.removeEventListener('pointerdown', woken, true);
    window.removeEventListener('keydown', keyed, true);
    document.removeEventListener('focusin', left, true);
    document.removeEventListener('focusout', left, true);
    kept();
    delete root.dataset.quiet;
  };
}
