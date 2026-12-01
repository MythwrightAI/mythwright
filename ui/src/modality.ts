// Whether what was last done on the page was done by keys or by a pointer:
// a menu opened by keys takes the keyboard into it, a cell left by Escape
// gives it back to the cell, and neither takes it from wherever the pointer
// put it. Heard before anything on the page hears a key or a press.

let keys = false;

if (typeof window !== 'undefined') {
  window.addEventListener('keydown', () => (keys = true), true);
  window.addEventListener('pointerdown', () => (keys = false), true);
}

/** Whether the last thing done on the page was a key pressed. */
export const byKeys = (): boolean => keys;
