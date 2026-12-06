// Settings: the section somebody asked for (`/settings/secrets`, the palette's Open secrets, the workspace's menu),
// said apart from the tab as the page about the program's is (`aboutshown.ts`), so that the page shows each asking's
// section once and a tab shown again asks for nothing; and the section it shows, which the address bar says.

import { signal } from '@preact/signals';
import { openTab } from './store.ts';

/** The section asked for, by its address word, and which asking it was. */
export const settingsAsked = signal<{ at: string; asked: number } | null>(null);

/** Opens Settings at a section, by its word (`secrets`, `keys`); with nothing, as it stands. */
export function showSettings(at = ''): void {
  if (at) settingsAsked.value = { at, asked: (settingsAsked.peek()?.asked ?? 0) + 1 };
  openTab({ kind: 'settings' });
}

/** The section Settings shows now, by its word, as the address bar says it. */
export const settingsShowing = signal<string | null>(null);

/** Says which section the page shows, as it is chosen. */
export function sayShowing(at: string): void {
  if (settingsShowing.peek() !== at) settingsShowing.value = at;
}
