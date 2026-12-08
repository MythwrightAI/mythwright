// The last place of each workspace, in a browser.
//
// In a browser one thing shows at a time and there are no sets of tabs
// (`inplace.ts`), but switching the workspace still switches what is
// shown, as it does in the desktop window and as Notion does: what showed
// is the workspace left's last place, and what shows is the last place of
// the one switched to, or its start where it has none (card 1136: the
// owner switched from #general of one workspace to another, and #general
// went on showing beside the other's channels). A place is of the
// workspace it was shown in, not of what it is of, as a tab is of the set
// it was opened in (`tabskept.ts`). They are whoever is looking's, kept in
// this browser under who is signed in (`tabsof.ts`); here is what is worked
// out, with nothing of the page in it.

import { isGone, setOf } from './tabskept.ts';
import type { Known } from './tabskept.ts';
import { tabKey } from './tab.ts';
import type { Tab } from './tab.ts';

/** The last place of each workspace, by the workspace's id. */
export type Places = Record<string, Tab>;

/** What a browser kept, read: a place that is no tab, or of a kind there is no longer, is left out, and one that became another page's is that page. */
export function placesOf(saved: string | null | undefined): Places {
  let read: unknown;
  try {
    read = saved ? JSON.parse(saved) : null;
  } catch {
    return {};
  }
  if (!read || typeof read !== 'object' || Array.isArray(read)) return {};
  const places: Places = {};
  for (const [id, one] of Object.entries(read)) {
    const tab = setOf({ tabs: [one] })?.tabs[0];
    if (tab) places[id] = tab;
  }
  return places;
}

/** The places without those of workspaces that are gone. */
const those = (places: Places, there: string[]): Places => Object.fromEntries(Object.entries(places).filter(([id]) => there.includes(id)));

/**
 * The panel has come to be of workspace `to`, with `showing` shown as the
 * last place of `from` (none where it was of no workspace so far): what
 * is kept from then, and what to show, or nothing where what shows stays.
 *
 * What shows is kept as `from`'s place while that workspace is there, and
 * `to`'s place is shown: the start where it has none, or where what it was
 * is gone (`isGone`). Where the panel was of none so far, or of `to`
 * already, what shows stays, and is `to`'s from now. The places of
 * workspaces that were taken away are forgotten.
 */
export function placeTo(places: Places, showing: Tab | undefined, from: string | null, to: string, there: string[], known: Known): { places: Places; show: Tab | null } {
  const kept = those(places, there);
  if (from === null || from === to) return { places: showing ? { ...kept, [to]: showing } : kept, show: null };
  if (showing && there.includes(from)) kept[from] = showing;
  const was = kept[to];
  const show: Tab = was && !isGone(was, known) ? was : { kind: 'home' };
  return { places: { ...kept, [to]: show }, show: showing && tabKey(showing) === tabKey(show) ? null : show };
}

/** The places without any that is `key`, whose thing whoever asks knows to be gone: the same places where none was. */
export function forgotPlace(places: Places, key: string): Places {
  const left = Object.entries(places).filter(([, tab]) => tabKey(tab) !== key);
  return left.length === Object.keys(places).length ? places : Object.fromEntries(left);
}
