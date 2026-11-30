// What a view's tab offers in its menu (`views/layouts.tsx`, opened by the
// right button, a long press under a finger, or the keyboard's menu key):
// the lines in their order, what a copy of a view is called, and which keys
// open it.
//
// Holds nothing of the page, so that its test can read it.

/** What a view's menu does, line by line. */
export type ViewAct = 'rename' | 'duplicate' | 'share' | 'link' | 'settings' | 'remove';

/**
 * The lines of a view's menu, in order: Share with everyone only where the
 * view is the reader's own and they may change the table (`share`), and
 * Remove only where it is not the table's last view, which a table always keeps.
 */
export function viewActs(views: number, share = false): ViewAct[] {
  return ['rename', 'duplicate', ...(share ? (['share'] as const) : []), 'link', 'settings', ...(views > 1 ? (['remove'] as const) : [])];
}

/** What each line of a view's menu says. */
export const VIEW_SAYS: Record<ViewAct, string> = {
  rename: 'Rename',
  duplicate: 'Duplicate',
  share: 'Share with everyone',
  link: 'Copy link',
  settings: 'Settings',
  remove: 'Remove',
};

/** What a copy of the view `name` is called: its name and "copy", with a number where that is taken already (in any case). */
export function copyName(name: string, taken: string[]): string {
  const has = (one: string) => taken.some((each) => each.toLowerCase() === one.toLowerCase());
  for (let nth = 1; ; nth++) {
    const next = nth === 1 ? `${name} copy` : `${name} copy ${nth}`;
    if (!has(next)) return next;
  }
}

/** Whether a key pressed on a view's tab opens its menu: the keyboard's menu key, or Shift and F10. */
export function opensMenu(event: { key: string; shiftKey: boolean; ctrlKey?: boolean; altKey?: boolean; metaKey?: boolean }): boolean {
  if (event.ctrlKey || event.altKey || event.metaKey) return false;
  return event.key === 'ContextMenu' || (event.key === 'F10' && event.shiftKey);
}

/**
 * What a name written in a view's tab comes to: the name kept (trimmed),
 * or nothing where nothing changes (empty, or as it was) or where another
 * of the table's views (`others`, not this one) is called that already, in
 * any case.
 */
export function renamedTo(typed: string, was: string, others: string[]): string | null {
  const next = typed.trim();
  if (next === '' || next === was) return null;
  return others.some((one) => one.toLowerCase() === next.toLowerCase()) ? null : next;
}

/** How long a finger rests on a view's tab before its menu opens, in milliseconds. */
export const LONG_PRESS = 500;
