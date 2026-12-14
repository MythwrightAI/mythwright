// What waits elsewhere than where whoever is signed in is looking, and the
// lists that show it, as plain values: the workspaces other than the one
// the side panel is of where something waits unread in a channel (each a
// line at the head of the inbox, which shows it: card 1307 moved them from
// the notifications' panel, which is gone), where a list dropped down under
// a button goes (the marks' menu, `views/marked.tsx`), and where the
// keyboard goes in a list.

/** A workspace other than the one the side panel is of, with how many wait unread in its channels. */
export interface Elsewhere {
  id: string;
  name: string;
  unread: number;
}

/** What a line of a workspace where something waits says. */
export const elsewhereSays = (where: Elsewhere): string => `${where.unread} unread in ${where.unread === 1 ? 'a channel' : 'channels'} of ${where.name}`;

/** The workspaces other than `showing` where anything waits unread in a channel, the most first, then by name. */
export function elsewhereOf(all: { id: string; name: string }[], showing: string | null, unreadIn: (id: string) => number): Elsewhere[] {
  return all
    .filter((one) => one.id !== showing)
    .map((one) => ({ id: one.id, name: one.name, unread: unreadIn(one.id) }))
    .filter((one) => one.unread > 0)
    .sort((a, b) => b.unread - a.unread || a.name.localeCompare(b.name));
}

/** Where the keyboard goes among `count` lines from line `at` (-1: none has it) for a key: none, for a key that moves nothing. */
export function stepTo(count: number, at: number, key: string): number | null {
  if (count <= 0) return null;
  switch (key) {
    case 'ArrowDown':
      return at < 0 ? 0 : Math.min(count - 1, at + 1);
    case 'ArrowUp':
      return at < 0 ? count - 1 : Math.max(0, at - 1);
    case 'Home':
      return 0;
    case 'End':
      return count - 1;
    default:
      return null;
  }
}

/** Between the list and the window's sides, and between it and its button. */
const GUTTER = 8;
const GAP = 4;
/** How wide the list is where there is room. */
export const LOG_WIDTH = 380;
/** How tall the list is at most, however tall the window: a short list it scrolls, not a wall down the page. */
export const LOG_TALLEST = 520;

/**
 * Where a list dropped down is put, from its button's box and the window's
 * size: under the button, its right edge at the button's, as wide as it is
 * where there is room and else the window's width less a gutter on each
 * side, and no taller than the room under it. It is never past either side.
 */
export function placed(button: { left: number; right: number; bottom: number }, width: number, height: number): { left: number; top: number; width: number; maxHeight: number } {
  const wide = Math.min(LOG_WIDTH, width - 2 * GUTTER);
  const right = Math.min(width - GUTTER, Math.max(button.right, GUTTER + wide));
  const left = Math.max(GUTTER, right - wide);
  const top = button.bottom + GAP;
  return { left, top, width: wide, maxHeight: Math.max(120, Math.min(LOG_TALLEST, height - top - GUTTER)) };
}
