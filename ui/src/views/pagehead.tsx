// What stands at the right of a page's head, the same on every page of a
// thing: when it was last changed, what it is shared by, an address that
// opens it, its pin, and a gear that opens what else can be done with it.
//
// A page says what it is (`tab`) and hands the rest. Its address and its
// pin are that thing's and nothing is handed for them: the pin is the one
// the side panel lists under Pinned (`latelykept.ts`), so pinned here it
// is there at once, and the other way round. When it was changed, what it
// is shared by and the lines of its menu are the page's to say, and each
// is drawn only where something is behind it: a page with nothing to
// share has no Share, and no line of the menu is there that does nothing.
//
// It goes at the end of the head's first line, after what gives way, and
// ends that line: what the page had in its head before (its views, what
// adds a record) is on the line after it, at the right as it always was,
// so that what those open still opens toward the page and not off its
// left edge. A page with nothing after it says so (`last`).
//
// The gear is the one thing a head has to press for what else can be done
// with its page, so what a page once had a button of its own for is a line
// of the gear's menu (`more`: the tables that sit beside a gallery of
// mockups). A page with a panel beside it (a table, a library, a board)
// has no gear: what else is done with it is that panel's Details
// (`tabledetails.tsx`), and its head ends in the panel's button (`tool`).

import { createPortal } from 'preact';
import type { ComponentChildren } from 'preact';
import { useEffect, useRef, useState } from 'preact/hooks';
import { linkTo } from '../address.ts';
import { api } from '../api.ts';
import { edited as editedOf, lastOf, newest, saidOf } from '../edited.ts';
import type { Edited, Last } from '../edited.ts';
import { isPinned } from '../lately.ts';
import { lately, pinThing } from '../latelykept.ts';
import { attempt, collections, me, narrowTo, openTab, projects, toast } from '../store.ts';
import { datesOf, newestOf, pinNewestLabel } from '../newest.ts';
import { held } from '../chosen.ts';
import { covers } from '../holds.ts';
import { addressOfTab, linkHere } from '../tree.ts';
import type { Tab } from '../tab.ts';
import { useEvents } from '../ui.tsx';
import { offer, offeredBy, putAway } from './grouped.tsx';
import type { Offered, Said } from './grouped.tsx';
import { kindSign, signs } from './signs.tsx';
import type { Drawn } from '../linemarks.ts';
import { FollowButton } from './followbutton.tsx';
import { pinLines } from './pinto.tsx';
import { followableOf } from '../following.ts';
import { analysedOf } from '../analytics.ts';
import { placeFrom, placing } from './sametab.tsx';
import { MARK, useBanded } from '../drawerband.ts';

/** How wide what the gear and Share open is. */
const WIDE = 252;

/** Puts some words where they can be pasted from, and says so; or says that it could not. */
export async function copy(text: string, done: string): Promise<void> {
  try {
    await navigator.clipboard.writeText(text);
    toast(done);
  } catch {
    // A page that is not served from this device or over a sealed link is given no clipboard: the words are said, to be copied by hand.
    toast(`It could not be copied here: ${text}`, true);
  }
}

/** The project a thing is of, where it is of one. */
function projectOf(tab: Tab): string | null {
  if (tab.kind === 'project') return tab.id;
  return 'project' in tab && tab.project ? tab.project : null;
}

/**
 * When a table was last changed and by whom, as far as its page knows
 * (`edited.ts`): from its rows as the page read them and from when the
 * table itself was last written; who, from the last line of its newest
 * record's history, read once, and after that from each line as it is
 * said to have been written. Nothing until the rows are read.
 */
export function useEdited(project: string, name: string, own: number | undefined, rows: { id: string; updated: number }[] | null): Edited | null {
  const [read, setRead] = useState<Last | null>(null);
  const [heard, setHeard] = useState<Last | null>(null);
  const top = rows ? newest(rows) : null;
  const known = top !== null;
  useEffect(() => {
    setRead(null);
    setHeard(null);
    if (!top) return;
    let stale = false;
    // Whoever may not read its history is told nothing of who: when is still said.
    void api.history(top.id).then(
      (lines) => !stale && setRead(lastOf(lines)),
      () => {},
    );
    return () => {
      stale = true;
    };
  }, [project, name, known]);
  useEvents(
    ['collection.history'],
    (event) => {
      if (event.data?.project === project && event.data?.name === name && typeof event.data?.who === 'string') setHeard({ who: event.data.who, ts: event.ts });
    },
    [project, name],
  );
  return rows === null ? null : editedOf([own, top?.updated], [read, heard]);
}

/**
 * Tells whatever is open over the page (a column's menu, a view's layout)
 * what a press outside it would tell it. Asked before something else is
 * opened over the page by a key or by a line of a menu: it would otherwise
 * lie beside the other, and one Escape would be for both.
 */
export function pressOutside(): void {
  document.dispatchEvent(new Event('pointerdown', { bubbles: true }));
}

/** The lines of a menu: what is pressed, and what is only said. */
export type Lines = (Offered | Said)[];

/** Something a menu says that may be longer than a line: read whole, on as many lines as it takes. */
/**
 * What a page's head is called and what stands beside it (how many it
 * holds, where it is, whether it is trusted, how it is shown): one thing
 * on the head's first line, whose words stand on the title's baseline,
 * centred on the line as what is at its right (`PageActs`) is. Left as
 * the head's own items each was centred on the line by its box, and words
 * smaller than the title sat higher than it.
 */
export function Titled({ children }: { children: ComponentChildren }) {
  return <div class="head-title">{children}</div>;
}

export const note = (words: string, apart = false): Said => ({ said: <span class="menu-note">{words}</span>, apart });

/**
 * A tool of the page that opens a panel beside it (a table's layout, filter, sort and details): drawn just after the
 * gear where there is one, the last of the head's row, pressed while the panel is
 * open, with a count beside its drawing where it says one.
 */
export interface Tool {
  /** What it is called for whoever hears it read out. */
  label: string;
  title: string;
  mark: ComponentChildren;
  count?: number;
  pressed: boolean;
  onPress: () => void;
}

/** A mark of the client's own that stands for a kind of thing wherever it is listed, as a line's drawing. */
export const glyph = (mark: Drawn) => <span class="glyph">{kindSign(mark, 14)}</span>;

interface Props {
  /** What the page is of: its address and its pin are that thing's. */
  tab: Tab;
  /** When it was last changed and by whom, where the page knows; and what that leaves out, said to whoever points at it. */
  edited?: Edited | null;
  blind?: string;
  /** Something of it said in quiet words beside that, with more for whoever points at it: that a table is kept private. */
  quiet?: { words: string; more: string } | null;
  /** What it is shared by, where there is anything: the lines Share opens, as things stand when it is pressed. */
  share?: () => Lines | Promise<Lines>;
  /** The page's own lines of the gear's menu. */
  menu?: () => Lines;
  /** What the page once had buttons of its own for, after every line that opens something else: under what the menu had, and over when it was changed. */
  more?: () => Lines;
  /** Nothing of the head comes after it on a line it would share: no line is begun for buttons that are not there. */
  last?: boolean;
  /** A panel the page opens beside itself, by a button just after the gear, at the end of the head's row. */
  tool?: Tool;
  /**
   * The gear's menu holds the page's own lines alone: no Copy link (its link is the button beside it) and no Activity
   * or Measurements of its project; with none of its own there is no gear (a page whose panel has its Details).
   */
  own?: boolean;
}

/**
 * Opens the menu `items` under the button `from`, its right edge at the button's, or puts it away where it is the one
 * open: what a head's Share and gear open.
 */
export async function opensMenu(from: HTMLButtonElement | null, label: string, items: () => Lines | Promise<Lines>): Promise<void> {
  if (!from) return;
  if (offeredBy(from)) return putAway();
  // Whatever else is open over the page (a column's menu, a view's layout) is put away first.
  pressOutside();
  const offered = await items();
  const at = from.getBoundingClientRect();
  // As much wider as text is larger, so that a line whole at the usual size is whole at the largest; the menu keeps to the window.
  const size = Number.parseFloat(getComputedStyle(from).getPropertyValue('--size'));
  const wide = Math.min(Math.round(WIDE * Math.max(1, Number.isFinite(size) ? size : 1)), window.innerWidth - 8);
  offer({ x: at.right - wide - 2, y: at.bottom + 4 }, offered, { from, label, wide, fit: true });
}

/** Share, where a thing is shared by anything: the lines it opens, as things stand when it is pressed. */
export function ShareButton({ share }: { share: () => Lines | Promise<Lines> }) {
  const sharing = useRef<HTMLButtonElement>(null);
  return (
    <button ref={sharing} type="button" class="ghost head-share" aria-label="Share" aria-haspopup="menu" aria-expanded={offeredBy(sharing.current)} title="What this is shared by" onClick={() => void opensMenu(sharing.current, 'Share', share)}>
      {signs.share()}
      <span class="head-share-words">Share</span>
    </button>
  );
}

/** Copies an address that opens the thing `tab` is of, said to whoever presses it. */
export function copyLinkTo(tab: Tab): void {
  const link = linkTo(tab);
  if (link) void copy(link, 'Copied. It opens this page for whoever is signed in to this factory here.');
}

/** The icon that copies an address that opens a thing, where it has one. */
export function LinkButton({ tab }: { tab: Tab }) {
  if (!linkTo(tab)) return null;
  return (
    <button type="button" class="ghost icon" aria-label="Copy link" title="Copy an address that opens this page" onClick={() => copyLinkTo(tab)}>
      {signs.link()}
    </button>
  );
}

/** The thing's pin: the one the side panel lists under Pinned, so pinned here it is there at once. */
export function PinButton({ tab }: { tab: Tab }) {
  if (!linkTo(tab)) return null;
  const pinned = isPinned(lately.value, tab);
  return (
    <button
      type="button"
      class="ghost icon head-pin"
      aria-label={pinned ? 'Unpin' : 'Pin'}
      aria-pressed={pinned}
      title={pinned ? 'Pinned at the top of Resources. Press to unpin.' : 'Pin to the top of Resources'}
      onClick={() => pinThing(tab, !pinned)}
    >
      {signs.pin(pinned)}
    </button>
  );
}

/**
 * The lines of a table's or a library's menu that pin its newest row by one of its dates, or take that pin away (card
 * 1017): one for each date it has, said by its date where it has more than one; none where it has no date.
 */
export function pinNewestLines(tab: Tab): Offered[] {
  if (tab.kind !== 'table' && tab.kind !== 'library') return [];
  const table = (collections.value[tab.project] ?? []).find((one) => one.name === tab.name);
  const dates = table ? datesOf(table) : [];
  return dates.map((by) => {
    const pin = newestOf(tab.project, tab.name, by);
    const on = isPinned(lately.value, pin);
    return { label: pinNewestLabel(table!, by, on, dates.length > 1), mark: signs.pin(on), act: () => pinThing(pin, !on) };
  });
}

export function PageActs({ tab, edited, blind, quiet, share, menu, more, last, tool, own }: Props) {
  const gear = useRef<HTMLButtonElement>(null);
  const link = linkTo(tab);
  const said = edited ? saidOf(edited) : null;
  const project = projectOf(tab);
  const called = project ? (projects.value.find((one) => one.id === project)?.name ?? project) : null;
  const copyLink = () => copyLinkTo(tab);
  const lines = (): Lines => {
    const all: Lines = [];
    if (link && !own) all.push({ label: 'Copy link', mark: signs.link(), act: copyLink });
    if (!own) all.push(...pinNewestLines(tab));
    // Linked in the workspace the side panel is of, at the top of its tree, where it is not kept (card 865, G3).
    const address = addressOfTab(tab);
    const space = held.value.kind === 'space' ? held.value.id : null;
    if (address && space && !own && covers(me.value?.principal.scopes ?? [], 'projects:write'))
      all.push({ label: 'Link in this workspace', mark: signs.link(), act: () => void attempt(() => linkHere(space, address)) });
    all.push(...(menu?.() ?? []));
    // To a channel's Tools panel, for the reader or for everybody in it (`pinto.tsx`); not in a gear of the page's own lines.
    if (!own) all.push(...pinLines(tab).map((line, at) => (at === 0 ? { ...line, apart: all.length > 0 } : line)));
    if (project && !own) {
      // What is running and what was measured, held to this thing's project as that project's own page holds them.
      const narrowed = (to: Tab) => () => {
        narrowTo(project);
        openTab(to);
      };
      // Each by the mark its line of the side panel has.
      // A table's or a library's Analytics leads them, as what is known of the thing itself; a board's is a button of its head.
      const itsOwn = analysed && !analysed.button;
      if (itsOwn) all.push({ label: 'Analytics', mark: glyph('analytics'), apart: all.length > 0, act: openAnalytics });
      all.push(
        { label: `Activity of ${called}`, mark: glyph('activity'), apart: !itsOwn && all.length > 0, act: narrowed({ kind: 'activity' }) },
        { label: `Measurements of ${called}`, mark: glyph('metrics'), act: narrowed({ kind: 'metrics' }) },
      );
    }
    all.push(...(more?.() ?? []));
    if (said) all.push(note(said.whole, all.length > 0));
    return all;
  };
  // A board, a table, a library and a project are followed from their head; a channel and a page of a wiki from their own.
  const followable = followableOf(tab);
  const analysed = analysedOf(tab);
  // Shown in the place of the page it is of, with the way back over it (`sametab.tsx`); a line of a gear's menu likewise.
  const openAnalytics = () => analysed && placeFrom({ kind: 'analytics', project: analysed.project, name: analysed.name });
  // Over the drawer, at the window's end, while one is open beside this page (`drawerband.ts`, card 1013).
  const [mark, setMark] = useState<HTMLSpanElement | null>(null);
  const band = useBanded(mark);
  const row = (
      <div class="head-acts">
        {said && (
          <span class="head-edited" data-at={edited?.at} title={`${said.whole}.${blind ? ` ${blind}` : ''}`}>
            {said.short}
          </span>
        )}
        {quiet && (
          <span class="head-quiet" title={quiet.more}>
            {quiet.words}
          </span>
        )}
        {analysed?.button && (
          <button type="button" class="ghost head-analytics" {...placing({ kind: 'analytics', project: analysed.project, name: analysed.name })} aria-label="Analytics" title="Who looked at it, who did what, and everything that happened to its cards" onClick={openAnalytics}>
            <span class="glyph" aria-hidden="true">
              {kindSign('analytics', 13)}
            </span>
            <span class="head-analytics-says">Analytics</span>
          </button>
        )}
        {followable && <FollowButton thing={followable} />}
        {share && <ShareButton share={share} />}
        <LinkButton tab={tab} />
        <PinButton tab={tab} />
        {/* When it was changed is no line of its own for a gear: a gear of the page's own lines alone has one where it has any. */}
        {(!own || (menu?.().length ?? 0) + (more?.().length ?? 0) > 0) && <button ref={gear} type="button" class="ghost icon" aria-label="More for this page" aria-haspopup="menu" aria-expanded={offeredBy(gear.current)} title="What else can be done with this" onClick={() => void opensMenu(gear.current, 'More for this page', lines)}>
          {signs.gear()}
        </button>}
        {tool && (
          <button type="button" class={tool.count ? 'ghost icon head-tool counted' : 'ghost icon head-tool'} aria-label={tool.label} aria-pressed={tool.pressed} title={tool.title} onClick={tool.onPress}>
            {tool.mark}
            {tool.count ? <span class="head-tool-count">{tool.count}</span> : null}
          </button>
        )}
      </div>
  );
  return (
    <>
      <span ref={setMark} class={MARK} aria-hidden="true" />
      {band ? createPortal(row, band) : row}
      {!last && <span class="head-break" />}
      {!last && <span class="grow" />}
    </>
  );
}
