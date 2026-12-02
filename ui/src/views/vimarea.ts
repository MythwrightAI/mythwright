// The composer as Vim works on it: its box of text as lines
// (`vimbuffer.ts`), each change written as though it were typed
// (`formatting.tsx`'s `write`), so that the browser undoes it as it undoes
// what was typed, and Enter left to the box, which sends.

import { TextBuffer } from '../vimbuffer.ts';
import type { TextStore } from '../vimbuffer.ts';
import { vimBox } from '../vimkeys.ts';
import { write } from './formatting.tsx';

/** Says that the box of text `area` is one Vim works in, until the function this hands back is called. */
export function vimArea(area: HTMLTextAreaElement): () => void {
  const store: TextStore = {
    read: () => {
      const backward = area.selectionDirection === 'backward';
      return { text: area.value, anchor: backward ? area.selectionEnd : area.selectionStart, head: backward ? area.selectionStart : area.selectionEnd };
    },
    write: (text, at) => write(area, { text, from: at, to: at }),
    select: (anchor, head) => area.setSelectionRange(Math.min(anchor, head), Math.max(anchor, head), head < anchor ? 'backward' : 'forward'),
    // The browser's own, which takes back what was written as typed.
    undo: () => void document.execCommand('undo'),
    redo: () => void document.execCommand('redo'),
  };
  return vimBox(area, new TextBuffer(store, { ownEnter: true }));
}
