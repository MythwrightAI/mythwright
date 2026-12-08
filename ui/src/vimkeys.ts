// Vim mode as the page hears it: built in, and off until the person turns it
// on (System › Hotkeys, kept with their account: `keymapkept.ts`'s `vimOn`).
//
// Each box Vim works in says so as it is made (`vimBox`): a page's editor
// (`write/vimmed.ts`) and the composer (`views/vimarea.ts`). The keymap
// (`keyed.ts`) asks here which of Vim's contexts apply where the keyboard
// is, so that a person's keys and a package's bound in them are heard
// before Vim's own (a key bound in `vim_visual` acts on the words Visual
// mode chose); then Vim is told the key, and takes it or leaves it. While
// a command is half typed (`d2`) or a search is, none of Vim's contexts
// apply and every key is Vim's, so that `dw` is never taken apart by a
// binding of `w`. The registers are the page's: what is yanked in one box
// is put in another.

import { effect, signal } from '@preact/signals';
import type { Context, Pressed } from './commands.ts';
import { vimOn } from './keymapkept.ts';
import { pending, press, registers, said, vimKeyOf, vimState } from './vim.ts';
import type { Buffer, Vim } from './vim.ts';

interface Boxed {
  element: Element;
  buffer: Buffer;
  vim: Vim;
}

const boxes = new Map<Element, Boxed>();
const held = registers();

/** What the status line shows: the mode of the box with the keyboard, what is typed of a command, and where the box is. */
export const vimShown = signal<{ mode: string; keys: string; box: DOMRect } | null>(null);

/** Says that `element` is a box Vim works in, as `buffer`, until the function this hands back is called. */
export function vimBox(element: Element, buffer: Buffer): () => void {
  const boxed = { element, buffer, vim: vimState() };
  boxes.set(element, boxed);
  return () => {
    if (boxes.get(element) !== boxed) return;
    boxes.delete(element);
    if (vimShown.peek() && !document.activeElement?.isConnected) vimShown.value = null;
  };
}

function boxedAt(element: Element | null): Boxed | null {
  for (let at = element; at; at = at.parentElement) {
    // What answers keys of its own inside a box (a page drawn among a page's words) is no part of the box Vim works in.
    if (at.hasAttribute('data-keys-apart')) return null;
    const found = boxes.get(at);
    if (found) return found;
  }
  return null;
}

/** Shows what Vim is in `boxed` on the status line. */
function show(boxed: Boxed | null): void {
  vimShown.value = boxed && vimOn.peek() ? { ...said(boxed.vim), box: boxed.element.getBoundingClientRect() } : null;
}

/** Vim's contexts that apply at `element`: `vim` outside a box written in, the box's mode in one; none while Vim is off. */
export function vimContexts(element: Element | null, typing: boolean): Context[] {
  if (!vimOn.value) return [];
  const boxed = boxedAt(element);
  if (!boxed) return typing ? [] : ['vim'];
  if (pending(boxed.vim)) return [];
  return [boxed.vim.mode === 'insert' ? 'vim_insert' : boxed.vim.mode === 'normal' ? 'vim_normal' : 'vim_visual'];
}

/** Tells Vim a key pressed at `element`, where it is a box Vim works in: whether Vim took it. */
export function vimTakes(element: Element | null, event: Pressed): boolean {
  if (!vimOn.peek()) return false;
  const boxed = boxedAt(element);
  const key = boxed && vimKeyOf(event);
  if (!boxed || !key) return false;
  const took = press(boxed.vim, key, boxed.buffer, held);
  show(boxed);
  return took;
}

/** Puts the box at `element` in Normal mode, as Escape would: whether it is one Vim works in. */
export function vimNormal(element: Element | null): boolean {
  const boxed = vimOn.peek() ? boxedAt(element) : null;
  if (!boxed || boxed.vim.mode === 'normal') return Boolean(boxed);
  press(boxed.vim, 'escape', boxed.buffer, held);
  show(boxed);
  return true;
}

if (typeof document !== 'undefined') {
  // The status line follows the keyboard from box to box, and goes where it leaves them.
  document.addEventListener('focusin', (event) => show(boxedAt(event.target as Element)));
  document.addEventListener('focusout', (event) => {
    if (!boxedAt(event.relatedTarget as Element | null)) vimShown.value = null;
  });
  // Turned on or off, each box draws its cursor as it now is.
  effect(() => {
    const on = vimOn.value;
    for (const boxed of boxes.values()) boxed.buffer.shown(boxed.vim.mode);
    show(on ? boxedAt(document.activeElement) : null);
  });
}
