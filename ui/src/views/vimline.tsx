// Vim mode's status line: the mode of the box that has the keyboard, and
// what is typed of a command or a search (`vimkeys.ts`'s `vimShown`). It
// stands over the top of a short box (the composer), so that it never
// covers what is being written, and at the foot of the window beside a
// long one (a page), where the cursor may be anywhere; it takes no presses.

import { vimShown } from '../vimkeys.ts';

const HIGH = 26;

export function VimLine() {
  const shown = vimShown.value;
  if (!shown) return null;
  const { box } = shown;
  const short = box.height < window.innerHeight / 2 && box.top > HIGH + 8;
  const left = Math.max(8, Math.min(box.left, window.innerWidth - 160));
  const place = short ? { top: `${box.top - HIGH - 4}px`, left: `${left}px` } : { bottom: '8px', left: `${left}px` };
  return (
    <div class="vim-line" role="status" aria-label="Vim mode" style={place}>
      <span class="vim-mode" data-mode={shown.mode}>
        {shown.mode}
      </span>
      {shown.keys && <span class="vim-keys">{shown.keys}</span>}
    </div>
  );
}
