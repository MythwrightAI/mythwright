// What is left of the keys the client answered before every action was a
// command (`commands.ts`): how a key is written for whoever reads it, the
// views of the rail by their number, and the turn through the tabs.

/** A key as it is written on the keyboard in front of whoever is reading. */
export function shown(key: string, mac: boolean): string {
  if (key === 'Mod') return mac ? '⌘' : 'Ctrl';
  if (mac && key === 'Alt') return '⌥';
  return key;
}

/** The keys that open the search of everything, as the rail's Search says them: `Ctrl K · Ctrl Shift F`. */
export function searchKeys(mac: boolean): string {
  return `${shown('Mod', mac)} K · ${shown('Mod', mac)} Shift F`;
}

/**
 * The views on the rail, by their number: Alt and a view's number shows
 * it (`commandspecs.ts`). The numbers are what they were before Topics had a place of its own,
 * which is given the next; so they are not the order of the
 * rail, where Topics is just after the channels.
 */
export const RAIL = ['channels', 'resources', 'inbox', 'extensions', 'topics'] as const;

/** The tab after the one showing, or the one before it, going round at the ends. `null` where there is no other. */
export function tabAfter(tabs: string[], showing: string, step: 1 | -1): string | null {
  if (tabs.length < 2) return null;
  const at = tabs.indexOf(showing);
  // With none of them showing, the first going forward and the last going back.
  if (at === -1) return step === 1 ? tabs[0]! : tabs.at(-1)!;
  return tabs[(at + step + tabs.length) % tabs.length]!;
}
