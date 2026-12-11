// What a table's lines open in its place, with a way back (card 799).
//
// A table's blueprint and its runs, its Analytics, the Activity and
// Measurements of its project, and the Pipelines page of a pipeline that
// fills it (its Fed by, card 805) are about the table: opened from it (the
// Tools panel's Details, how its rows get here, its head's Analytics) they
// are shown where it was, in the same tab, under a path back to it
// (`Build-times › insights › Run`, `Build times › Pipelines › Run`), and
// what is opened from them that is of the same kinds (a run of the
// blueprint, an instance in Activity, a pipeline's round) goes on along the
// path. What a relation names (a card, a row) opens in the table's place
// too, at its Details, without a path back (card 1096, `relation.tsx`).
// Anything else (another table, a page, a channel) opens as it always did.
//
// What is shown so says what it was shown in the place of (`from`, `tab.ts`),
// which is part of the key it is known by and of its address
// (`/run/r-9?from=/shop/build-times&from=/instance/in-4`): a reload, or a
// tab the window puts back, shows the same thing under the same path. The
// table is kept by its own key as it was left, as a tab away is
// (`returned.ts`, `toolsKept`): its view, filter, search, page, where it was
// scrolled and the Tools panel open at its part. A part of the path, or Alt
// and the left arrow, brings it back so.
//
// In the desktop window the thing takes the table's place among the tabs
// (`openTab` with `instead`), and the way back puts the table back in its
// place; closing the tab lets go of all of them. In a browser, where one
// thing shows at a time, it is shown in place as anything is, with an entry
// of the browser's history; the way back to what it was opened from is the
// browser's own Back where the history came from there, so that its history
// stays as it was, and the browser's Back goes back as the path does.
//
// With Ctrl or ⌘ held, or by the middle button, a line opens the thing in a
// tab of its own instead, as itself (`bare`): in the window a tab, in a
// browser a tab of the browser's (`data-names`, `address.ts`).

import { Fragment } from 'preact';
import { useLayoutEffect } from 'preact/hooks';
import { openApart } from '../address.ts';
import { nameOf } from '../behaving.ts';
import { tableCalled } from '../called.ts';
import { inPlace, named, names, opensApart } from '../inplace.ts';
import { runsKnown } from '../runread.ts';
import { active, collections, drawer, letGoOf, narrowTo, openTab, projectName, tabs } from '../store.ts';
import { bare, fromOf, placed, tabKey, trailOf } from '../tab.ts';
import type { Tab } from '../tab.ts';
import type { Hint } from '../store.ts';
import { goesBack } from '../toolsback.ts';
import { pressedIn } from './backline.tsx';
import { whatIs } from './running.tsx';
import { headWord } from './thingwas.tsx';

/** The press being dispatched now, for the keys held with it. */
let press: MouseEvent | null = null;
if (typeof window !== 'undefined') {
  const heard = (event: MouseEvent) => void (press = event);
  window.addEventListener('click', heard, true);
  window.addEventListener('auxclick', heard, true);
}
const pressNow = (): MouseEvent | null => (press && press.eventPhase !== Event.NONE ? press : null);

/** The open tab of a key. */
const openOf = (key: string | null | undefined): Tab | undefined => (key ? tabs.value.find((one) => tabKey(one) === key) : undefined);

/** Whether things are shown in a tab's place from it: a table, a library and a board, and what was shown in the place of one. */
const hosts = (tab: Tab): boolean => tab.kind === 'table' || tab.kind === 'library' || tab.kind === 'board' || fromOf(tab) !== undefined;

/**
 * Opens a thing from what was pressed: in the place of the page the press was on, where that is a table or something
 * shown in one's place, and as it always opened anywhere else (the side panel, search, the palette, a page of its own).
 * With Ctrl or ⌘ held, or by the middle button, in a tab of its own. `within` is the page, by its key, that what was
 * pressed outside every page is of: a drawer opened from it (a pipeline's Runs). `hint` is where on it it opens: a
 * card on its board (`item`), as a relation's item is opened (card 1096).
 */
export function placeFrom(tab: Tab, within?: string | null, hint?: Hint): void {
  const pressed = pressNow();
  if (pressed && opensApart(pressed)) return apart(tab, hint);
  const host = openOf(pressedIn('.view')?.getAttribute('data-tab') ?? within);
  if (!host || !hosts(host)) return openTab(tab, hint);
  const shown = placed(bare(tab), host);
  if (inPlace) openTab(shown, hint);
  else openTab(shown, hint, tabKey(host));
}

/** Opens a thing as itself in a tab of its own: the window's, or the browser's. */
function apart(tab: Tab, hint?: Hint): void {
  if (inPlace) openApart(bare(tab));
  else openTab(bare(tab), hint);
}

/**
 * What a line that opens a thing in a table's place says it opens, for a press that opens it apart (`data-names`); and
 * for Activity and Measurements, the project the line narrows them to (`data-narrowed`), which the tab of its own is
 * narrowed to too, its address saying so (`?project=`, `address.ts`).
 */
export const placing = (tab: Tab, narrowed?: string) => ({ 'data-names': names(bare(tab)), 'data-placed': '', 'data-narrowed': narrowed });

/**
 * Goes back from what shows to `to`, one of what it was shown in the place of. In the window `to` takes its place again,
 * as it was left, and what was between is let go of; in a browser it is the browser's own Back where the history came
 * from `to` a step before, and else `to` is opened in place as anything is.
 */
export function backTo(now: Tab, to: Tab): void {
  const key = tabKey(to);
  if (inPlace) {
    const came = (history.state as { came?: unknown } | null)?.came;
    if (fromOf(now) && tabKey(fromOf(now)!) === key && came === key) return history.back();
    return openTab(to);
  }
  const trail = trailOf(now).map(tabKey);
  openTab(to, undefined, tabKey(now));
  for (const one of trail.slice(trail.indexOf(key) + 1)) if (!openOf(one)) letGoOf(one);
}

/** What a part of the path is called: a table as people call it, a blueprint by its name, a run by what it is of. */
function wordOf(tab: Tab, before: Tab | undefined): string {
  switch (tab.kind) {
    case 'table':
    case 'library':
    case 'mockups': {
      // As people call it, as the side panel does: never its name as the daemon keeps it (card 928).
      const table = (collections.value[tab.project] ?? []).find((one) => one.name === tab.name);
      return tableCalled(table ?? { name: tab.name });
    }
    case 'board':
      return headWord(tab.project, 'board', 'Board');
    case 'instance': {
      const what = whatIs(tab.id);
      // Called by what it does (Build times) where it is read so, else by its blueprint.
      return what && what !== 'gone' ? (what.name ?? nameOf(what.blueprint)) : tab.id;
    }
    case 'run': {
      // Under its blueprint it is a run of it; on its own, said with what it is of.
      const of = runsKnown.value[tab.id];
      return before?.kind === 'instance' || before?.kind === 'pipelines' || !of ? 'Run' : `${nameOf(of)} run`;
    }
    case 'analytics':
      return 'Analytics';
    case 'activity':
      return 'Activity';
    case 'metrics':
      return 'Measurements';
    case 'pipelines':
      return headWord(tab.project, 'pipelines', 'Pipelines');
    default:
      return tab.kind;
  }
}

/**
 * The path over what is shown in a table's place: its project, the table and each thing shown in its place, each pressed to go back
 * to it, what shows last. The part before the last is the way back (`sametab-back`), which the palette's Back presses.
 */
export function Trail({ tab }: { tab: Tab }) {
  const trail = trailOf(tab);
  // The project it is of first (card 928): what is shown in a table's place is always of a project's thing.
  const root = trail[0];
  const project = root && 'project' in root && typeof root.project === 'string' ? root.project : null;
  return (
    <nav class="sametab-trail" aria-label="Where this was opened from">
      {project && (
        <>
          <button type="button" class="ghost sametab-crumb sametab-project" title={`Open ${projectName(project)}`} onClick={() => openTab({ kind: 'project', id: project })}>
            <span class="truncate">{projectName(project)}</span>
          </button>
          <span class="sametab-sep" aria-hidden="true">
            ›
          </span>
        </>
      )}
      {trail.map((one, at) => {
        const word = wordOf(one, trail[at - 1]);
        const last = at === trail.length - 1;
        return (
          <Fragment key={tabKey(one)}>
            {at > 0 && (
              <span class="sametab-sep" aria-hidden="true">
                ›
              </span>
            )}
            {last ? (
              <span class="sametab-here truncate" aria-current="page">
                {word}
              </span>
            ) : (
              <button
                type="button"
                class={at === trail.length - 2 ? 'ghost sametab-crumb sametab-back' : 'ghost sametab-crumb'}
                title={at === trail.length - 2 ? `Back to ${word} (Alt+←)` : `Back to ${word}`}
                {...placing(one)}
                onClick={(event) => (opensApart(event) ? apart(one) : backTo(tab, one))}
              >
                <span class="truncate">{word}</span>
              </button>
            )}
          </Fragment>
        );
      })}
      <WithinKeys tab={tab} />
    </nav>
  );
}

/** Whether a key pressed here is being typed into something. */
const typing = (target: EventTarget | null): boolean => target instanceof HTMLElement && (target.isContentEditable || ['INPUT', 'TEXTAREA', 'SELECT'].includes(target.tagName));

/**
 * Alt and the left arrow go back a step, where nothing else goes back first: not while the drawer is open or the keyboard
 * is in a panel with a way back of its own. In a browser that is its own Back where the history came from there
 * (`backTo`), as the keys would have been.
 */
function WithinKeys({ tab }: { tab: Tab }) {
  const key = tabKey(tab);
  // Heard as soon as the path is drawn: an effect run after the paint missed the keys pressed as the path came.
  useLayoutEffect(() => {
    const onKey = (event: KeyboardEvent) => {
      if (event.defaultPrevented || !goesBack(event, typing(event.target)) || active.peek() !== key || drawer.peek() !== null) return;
      if (document.activeElement?.closest('.context, .table-tools, .drawer')) return;
      const from = fromOf(tab);
      if (!from) return;
      event.preventDefault();
      backTo(tab, from);
    };
    window.addEventListener('keydown', onKey);
    return () => window.removeEventListener('keydown', onKey);
  }, [key]);
  return null;
}

// In the window the middle button over a line that opens a thing in a table's place opens it in a tab of its own, as
// Ctrl and a press do; in a browser `address.ts` opens it in a tab of the browser's.
if (typeof window !== 'undefined' && !inPlace)
  window.addEventListener(
    'auxclick',
    (event) => {
      if (event.button !== 1) return;
      const line = (event.target as Element | null)?.closest?.('[data-placed]');
      const tab = named(line?.getAttribute('data-names'));
      if (!tab) return;
      event.preventDefault();
      const narrowed = line?.getAttribute('data-narrowed');
      if (narrowed) narrowTo(narrowed);
      openTab(tab);
    },
    true,
  );
