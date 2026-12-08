// The middle of the window: the open tabs, in groups that can be put side by
// side or one above the other, and the view showing in each group.
//
// Everything is drawn flat and placed by `places`: a row of tabs for each
// group, then every view that is showing, then the dividers. A view is a
// child of the whole area and not of its group, so moving a tab to another
// group moves its view on the screen without making it again.
//
// In a browser there is no row of tabs: one thing shows at a time, in
// place, and the browser's own tabs are the tabs (`inplace.ts`). What is
// over the thing there is a bar that holds what brings the side panel back
// while it is folded away, with what is shown, and nothing else.
//
// A tab is dragged with the pointer and not with the browser's own drag and
// drop: that one behaves differently in each of the windows the desktop app
// is drawn in, and cannot be followed over a framed page at all. It is held
// under the pointer, and along a row the other tabs move aside for it, as a
// browser's own row does (card 772, `tabdrag.ts`, `tabheld.ts`); its order
// is changed only when it is let go.

import { effect, signal } from '@preact/signals';
import type { ComponentChildren } from 'preact';
import { useEffect, useLayoutEffect, useRef } from 'preact/hooks';
import { api } from './api.ts';
import { aim, groups, holding, landing, places } from './panes.ts';
import type { Box, Divider, Group, Zone } from './panes.ts';
import { inView, oneRow, phone } from './phone.ts';
import {
  attempt,
  channels,
  closeTab,
  closing,
  dockTab,
  draftOf,
  edited,
  focusGroup,
  keepDraft,
  collections,
  focused,
  layout,
  leaveFor,
  leaving,
  meta,
  placeTab,
  projectName,
  projects,
  rememberLayout,
  resizeSplit,
  select,
  side,
  tabKey,
  tabs,
  unread,
} from './store.ts';
import type { Tab } from './store.ts';
import { placeOf } from './placesaid.ts';
import { fromOf } from './tab.ts';
import { CORNER, cornered, grab } from './titlebar.tsx';
import { Modal, SideFold } from './ui.tsx';
import { hushTips } from './tips.ts';
import { rolled, shifted, slotAt } from './tabdrag.ts';
import { readRow, settle, still } from './tabheld.ts';
import type { Row } from './tabheld.ts';
import { titled } from './running.ts';
import { whatIs } from './views/running.tsx';
import { Returned } from './views/returned.tsx';
import { forgetReturned } from './returned.ts';
import { Away } from './away.ts';
import type { AwayOf } from './away.ts';
import { awayNow, keepWithin, letGoOfAway } from './awaketabs.ts';
import { channelsWait } from './conversed.ts';
import { lineSentence, lineTitle } from './inboxed.ts';
import { Bell } from './views/bell.tsx';
import { ProgramMark } from './views/help.tsx';
import { classes } from './util.ts';
import { barShown, inPlace } from './inplace.ts';
import { cramped } from './cramped.ts';
import { drawerTop } from './drawertop.ts';
import { useUnderPlus } from './tabunder.ts';
import { titleShowing } from './profiles.ts';
import { Activity } from './views/activity.tsx';
import { BoardView } from './views/board.tsx';
import { LibraryView } from './views/library.tsx';
import { MockupsView } from './views/mockups.tsx';
import { RecordsView } from './views/records.tsx';
import { ChannelView } from './views/channel.tsx';
import { ExtensionView } from './views/extensions.tsx';
import { TypePage } from './views/typepage.tsx';
import { FileView } from './views/file.tsx';
import { PageView } from './views/livepage.tsx';
import { Home } from './views/home.tsx';
import { StartScreen } from './views/startscreen.tsx';
import { InstanceView } from './views/instance.tsx';
import { PipelineRun } from './views/pipelinerun.tsx';
import { PipelinesView } from './views/pipelines.tsx';
import { DesignView } from './views/design.tsx';
import { AnalyticsView, analysedTitle } from './views/analytics.tsx';
import { BlueprintsView } from './views/blueprints.tsx';
import { runTitle } from './runread.ts';
import { Metrics } from './views/metrics.tsx';
import { ProjectHome } from './views/project.tsx';
import { GitView } from './views/gitpage.tsx';
import { RepoView } from './views/repo.tsx';
import { ProjectEnvironments } from './views/projectenvs.tsx';
import { InsightsView } from './views/insights.tsx';
import { Profile, System } from './views/settings.tsx';
import { MembersView } from './views/members.tsx';
import { Secrets } from './views/secrets.tsx';
import { Releases } from './views/releases.tsx';
import { AboutView } from './views/about.tsx';
import { ApiPage } from './views/apipage.tsx';
import { InboxPage } from './views/inboxpage.tsx';
import { TopicPage } from './views/topicpage.tsx';
import { GraphView } from './views/graph.tsx';
import { MachineFile } from './views/machinefile.tsx';
import { FormPage } from './views/formfill.tsx';
import { RowTab, rowTabTitle } from './views/rowpage.tsx';
import { fileName } from './machinefile.ts';
import { TopicIcon } from './views/pageicon.tsx';
import { titleOf } from './topicsread.ts';
import { TrashView } from './views/trash.tsx';
import { calledOf } from './kept.ts';
import { kindSign, signs } from './views/signs.tsx';
import { headWord } from './views/thingwas.tsx';
import { Trail } from './views/sametab.tsx';
import { drawsTabs } from './views/drawtab.ts';
import { pinLines } from './views/pinto.tsx';
import { offer } from './views/rowmenu.tsx';
import { opensMenu } from './viewmenu.ts';
import { newTab } from './blanktab.ts';
import { boundTo, keysSaid } from './views/keycaps.tsx';
import { newestTab } from './newestread.ts';

/** How tall a row of tabs is, in pixels. The stylesheet is told, as `--strip`. */
const STRIP = 37;
/** How far a pressed tab must be moved before it is being dragged and not clicked. */
const SLACK = 5;
/** The least a divider leaves a group, in pixels across and down. */
const NARROWEST = 320;
const SHORTEST = 160;
/** Nearer the edge of the area than this, as a share of it, is at the edge. */
const EDGE = 1e-6;

/**
 * A tab being dragged, set as it is taken and cleared as it is let go: where in it the pointer took it, its size, and
 * how far its top is below its row's.
 */
interface Carried {
  key: string;
  dx: number;
  dy: number;
  w: number;
  h: number;
  dropped: number;
}
/** What letting go where the pointer is would do: put it down among a group's tabs at a place (`index`, before `before`), or in a part of a group. */
interface Target {
  group: string;
  over: 'tabs' | Zone;
  before: string | null;
  index: number;
}
/**
 * Three signals, so that what each draws is drawn again only when it changes: the workbench as a tab is taken and let
 * go, a row as the place it would go changes, and the held tab at every move.
 */
const carried = signal<Carried | null>(null);
const target = signal<Target | null>(null);
const pointer = signal<{ left: number; top: number; width: number }>({ left: 0, top: 0, width: 0 });
/**
 * A tab let go and being drawn going to its place, from where it was held. Every tab is in its place from the moment it
 * is let go: this is a picture of one, over them, and takes no pointer.
 */
const settling = signal<{ key: string; left: number; top: number; width: number; h: number } | null>(null);
/** The tab the pointer went down on, where, and where in it. */
let pressed: { key: string; x: number; y: number; dx: number; dy: number } | null = null;
/** Where the pointer is while a tab is carried, for a row scrolled under it at its end, which moves no pointer. */
let at = { x: 0, y: 0 };
/** The frame a row scrolled at its end is scrolled again in, while it is. */
let rolling = 0;
/** A drag ends with a click on the tab that was dragged, which is not a click on it. */
let swallow = false;
/** The element everything here is placed in. */
let area: HTMLElement | null = null;

const percent = (share: number) => `${share * 100}%`;
/**
 * How wide what a group shows is: as its box is, and where its box reaches the workbench's right edge, narrower by the
 * room an open drawer takes there (`--drawer-room`, on `.main` while one is open, `drawer.css`): the drawer is attached
 * beside the page, which narrows, and does not lie over it.
 */
const besideDrawer = (box: { x: number; w: number }) => (box.x + box.w > 1 - EDGE ? `calc(${percent(box.w)} - var(--drawer-room, 0px))` : percent(box.w));

/** Where a held tab's left edge is over a row, as wide as that row's tabs are: the pointer as far along it as where it was taken. */
const leftIn = (row: Row, x: number, held: Carried) => x - held.dx * (row.width / held.w);

/** What letting go of a tab at a point in the window would do. */
function aimed(x: number, y: number, held: Carried): Target | null {
  const rect = area?.getBoundingClientRect();
  if (!area || !rect) return null;
  const hit = aim(layout.value, (x - rect.left) / rect.width, (y - rect.top) / rect.height, STRIP / rect.height);
  if (!hit) return null;
  if (hit.over === 'tabs') {
    // Among a row's tabs, by where the held tab is and not by what is under the pointer: the tabs move aside under it.
    const row = readRow(area, hit.group);
    if (!row) return { ...hit, before: null, index: 0 };
    const others = row.keys.filter((key) => key !== held.key);
    const index = slotAt(leftIn(row, x, held), row.origin, row.pitch, others.length);
    return { ...hit, before: others[index] ?? null, index };
  }
  // In the middle of its own group a tab is already where it would go, and
  // a group's only tab has no one to be put beside.
  const home = holding(layout.value, held.key);
  if (home?.id === hit.group && (hit.over === 'center' || home.tabs.length === 1)) return null;
  return { ...hit, before: null, index: -1 };
}

/** The pointer is at a point while a tab is carried: where letting go would put it, and the held tab under the pointer. */
function follow(x: number, y: number): void {
  const held = carried.value;
  if (!held || !area) return;
  at = { x, y };
  const to = aimed(x, y, held);
  const was = target.value;
  if (to?.group !== was?.group || to?.over !== was?.over || to?.index !== was?.index || to?.before !== was?.before) target.value = to;
  // Along a row it is held in the row, as a browser's is; anywhere else it hangs under the pointer where it was taken.
  const row = to?.over === 'tabs' ? readRow(area, to.group) : null;
  pointer.value = row ? { left: leftIn(row, x, held), top: row.top + held.dropped, width: row.width } : { left: x - held.dx, top: y - held.dy, width: held.w };
  // Looked at in the next frame, when the row has the room it makes for the tab.
  if (row && !rolling) roll();
}

/** A row that scrolls is scrolled a frame's worth while the pointer is held near one of its ends, and again at the next frame while it still is. */
function roll(): void {
  rolling = requestAnimationFrame(() => {
    rolling = 0;
    const to = target.value;
    const row = area && carried.value && to?.over === 'tabs' ? readRow(area, to.group) : null;
    if (!row) return;
    const by = rolled(at.x, row.start, row.end, row.element.scrollLeft, row.element.scrollWidth - row.element.clientWidth);
    // With room made for the tab the row's tabs may be narrower than they were as the pointer came over it.
    if (by === 0 && row.width === pointer.value.width) return;
    row.element.scrollLeft += by;
    follow(at.x, at.y);
  });
}

/** A pressed tab is taken once it is moved far enough: held where it was, under the pointer where it was pressed. */
function take(tab: HTMLElement, from: NonNullable<typeof pressed>): void {
  const box = tab.getBoundingClientRect();
  carried.value = { key: from.key, dx: from.dx, dy: from.dy, w: box.width, h: box.height, dropped: tab.offsetTop };
  pointer.value = { left: from.x - from.dx, top: from.y - from.dy, width: box.width };
  hushTips(true);
}

/** The pointer goes down on a tab drawn at `box`: from here every movement comes to it, wherever the pointer goes, over another group or a page in a frame. */
function press(tab: HTMLElement, key: string, box: DOMRect, event: PointerEvent): void {
  settling.value = null;
  pressed = { key, x: event.clientX, y: event.clientY, dx: event.clientX - box.left, dy: event.clientY - box.top };
  tab.setPointerCapture(event.pointerId);
}

/** A press where a tab is still drawn going to its place is a press on that tab, and on nothing it is drawn over. */
function pressedSettling(event: PointerEvent): void {
  const on = settling.value;
  const box = on && event.button === 0 ? area?.querySelector('.tab-held')?.getBoundingClientRect() : undefined;
  const tab = on && area?.querySelector<HTMLElement>(`.tabs > .tab[data-key="${CSS.escape(on.key)}"]`);
  if (!on || !box || !tab || event.clientX < box.left || event.clientX > box.right || event.clientY < box.top || event.clientY > box.bottom) return;
  event.preventDefault();
  event.stopPropagation();
  swallow = false;
  press(tab, on.key, box, event);
  tab.focus();
}

function letGo(apply: boolean): void {
  const held = carried.value;
  const to = target.value;
  pressed = null;
  if (!held) return;
  cancelAnimationFrame(rolling);
  rolling = 0;
  settling.value = still() ? null : { key: held.key, ...pointer.value, h: held.h };
  carried.value = null;
  target.value = null;
  swallow = true;
  hushTips(false);
  if (apply && to) {
    if (to.over === 'tabs') placeTab(held.key, to.group, to.before);
    else dockTab(held.key, to.group, to.over);
  }
}

/** What a tab's view is told of being away, the same each time for each tab and each way (`away.ts`). */
const awayValues = new Map<string, AwayOf>();
const awayOf = (key: string, away: boolean): AwayOf => {
  const name = `${away ? 1 : 0}${key}`;
  let value = awayValues.get(name);
  if (!value) awayValues.set(name, (value = { away, overflowed: () => letGoOfAway(key) }));
  return value;
};

export function Workbench() {
  const dragging = carried.value;
  useEffect(() => {
    if (!dragging) return;
    // Heard before anything else, and by nothing else: the one press puts the tab back, and does not put a drawer away too.
    const onKey = (event: KeyboardEvent) => {
      if (event.key !== 'Escape') return;
      event.preventDefault();
      event.stopImmediatePropagation();
      letGo(false);
    };
    window.addEventListener('keydown', onKey, true);
    return () => window.removeEventListener('keydown', onKey, true);
  }, [dragging !== null]);
  // Closed from elsewhere while it is carried (what it shows was removed), it is let go of: no pointer would say so.
  const gone = dragging !== null && !tabs.value.some((tab) => tabKey(tab) === dragging.key);
  useEffect(() => {
    if (gone) letGo(false);
  }, [gone]);

  // A phone has room for one group: every tab is in its row, and the groups are kept for a wider screen.
  const arranged = phone.value ? oneRow(layout.value, focused.value) : layout.value;
  const placed = places(arranged);
  const open = new Map(tabs.value.map((tab) => [tabKey(tab), tab]));
  const all = groups(arranged);
  // In the order of their keys, which moving a tab does not change: a view
  // that only changes place is then left alone on the page.
  const views = all
    .flatMap((entry) => {
      const tab = entry.active ? open.get(entry.active) : undefined;
      return tab ? [{ key: entry.active!, tab, box: placed.groups.find((box) => box.id === entry.id)! }] : [];
    })
    .map((one) => ({ ...one, away: false }));
  // The tabs shown lately, kept drawn and hidden in their groups' places (`awaketabs.ts`): shown again, each is there.
  const awake = awayNow().flatMap((key) => {
    const tab = open.get(key);
    const box = placed.groups.find((one) => one.id === holding(arranged, key)?.id) ?? placed.groups[0];
    return tab && box && !views.some((one) => one.key === key) ? [{ key, tab, box, away: true }] : [];
  });
  const drawn = [...views, ...awake].sort((a, b) => (a.key < b.key ? -1 : 1));
  // What those away draw between them is held to a figure: past it, the one shown longest ago is let go of.
  useLayoutEffect(() => keepWithin((key) => area?.querySelector(`.view[data-away][data-tab="${CSS.escape(key)}"]`)?.getElementsByTagName('*').length ?? 0));
  // The page at the right edge beside an open drawer is never narrower than a page can be read at: where it would be (a
  // split whose right group is narrow), the drawer lies over the page under the row of tabs, as it does where the whole
  // workbench is too narrow for both (`drawer.css`). So no row ends so near its start that its tail covers its tabs.
  const share = Math.min(...placed.groups.filter((box) => box.x + box.w > 1 - EDGE).map((box) => box.w));
  useLayoutEffect(() => cramped(area, share), [share]);
  // And where an open drawer's top is: under the action row of the page beside it (card 995).
  useLayoutEffect(() => drawerTop(area), []);
  // A window with no tab open (Start closed too) shows the start screen in the one group there is then, as an editor's
  // empty window does. In a browser something always shows: the start page at `/`.
  const bare = !inPlace && tabs.value.length === 0 ? placed.groups[0] : undefined;

  // In a browser the bar over what is shown is drawn only where it holds something (`barShown`); where it is not, nothing is over it.
  // The mark and the bell are always at its right, so it is always drawn.
  const bar = !inPlace || barShown(side.value !== null, phone.value, true);
  return (
    <div
      class={classes('panes', dragging && 'dragging', inPlace && 'in-place', inPlace && !bar && 'barless')}
      style={{ '--strip': `${bar ? STRIP : 0}px` }}
      ref={(element) => {
        area = element;
      }}
      onPointerDownCapture={pressedSettling}
    >
      {inPlace
        ? bar && <PlaceBar shown={views[0]?.tab} />
        : all.map((entry) => <Strip key={entry.id} entry={entry} box={placed.groups.find((box) => box.id === entry.id)!} open={open} />)}
      {drawn.map(({ key, tab, box, away }) => (
        <div
          key={key}
          class="view"
          // Which tab it is of, for what is kept by the tab while its view is away.
          data-tab={key}
          // Kept drawn while another shows: nothing of it laid out, painted, pressed or reached (`awake.ts`).
          data-away={away || undefined}
          inert={away}
          aria-hidden={away || undefined}
          // Which of the panes has the keyboard, for a key that goes to what is in it.
          data-focused={!away && focused.value === box.id}
          data-group={box.id}
          style={{
            left: percent(box.x),
            width: besideDrawer(box),
            top: `calc(${percent(box.y)} + var(--strip))`,
            height: `calc(${percent(box.h)} - var(--strip))`,
          }}
          onPointerDownCapture={() => away || focusGroup(box.id)}
        >
          {/* What it showed is kept by its tab, and it is drawn again as it was left when its tab shows again. */}
          <Away.Provider value={awayOf(key, away)}>
            <Returned scope={key} find={() => document.querySelector(`.view[data-tab="${CSS.escape(key)}"]`)}>
              {fromOf(tab) && <Trail tab={tab} />}
              <View tab={tab} />
            </Returned>
          </Away.Provider>
        </div>
      ))}
      {bare && (
        <div
          class="view view-bare"
          data-group={bare.id}
          data-focused={focused.value === bare.id}
          style={{ left: percent(bare.x), width: besideDrawer(bare), top: `calc(${percent(bare.y)} + var(--strip))`, height: `calc(${percent(bare.h)} - var(--strip))` }}
          onPointerDownCapture={() => focusGroup(bare.id)}
        >
          <StartScreen />
        </div>
      )}
      {placed.dividers.map((divider) => (
        <Between key={divider.path} divider={divider} />
      ))}
      {cornered && <div class="tabs-corner" style={{ width: CORNER }} onMouseDown={grab} />}
      {dragging && <Landing />}
      <Held />
      <Closing />
      <Leaving />
    </div>
  );
}

/**
 * In a browser, the bar over the one thing that shows: what brings the side panel back while it is folded away, and
 * what is shown, said as its tab would say it, or where it is where its page names it (`placesaid.ts`). It is no row
 * of tabs: there is nothing in it to choose or close.
 */
function PlaceBar({ shown }: { shown: Tab | undefined }) {
  const at = shown ? placeOf(shown) : null;
  const said = !shown ? null : at === null ? tabTitle(shown) : { glyph: kindSign('mark', 12), title: projectName(at) };
  // With the panel away so is the rail, on a phone, and with it the mark that something waits in a channel: it is here instead.
  const waiting = phone.value && channelsWait(channels.value, unread.value);
  return (
    <div class="placebar">
      {side.value === null && <SideFold class={classes('tabs-side', waiting && 'tabs-side-waiting')} />}
      {said && shown?.kind !== 'home' && (
        <span class="placebar-shown" title={tabTitle(shown!).title}>
          <span class="faint">{said.glyph}</span>
          <span class="truncate">{said.title}</span>
          {edited.value.has(tabKey(shown!)) && <span class="tab-edited" role="img" aria-label="not saved" title="Not saved" />}
        </span>
      )}
      <span class="grow" />
      <span class="tabs-tail">
        {!phone.value && <ProgramMark />}
        <Bell />
      </span>
    </div>
  );
}

// In a browser the browser's tab says what it shows, after the factory's profile and before the product (`titleShowing`).
if (inPlace)
  effect(() => {
    const said = meta.value;
    if (!said) return;
    const key = groups(layout.value).find((entry) => entry.id === focused.value)?.active;
    const shown = tabs.value.find((tab) => tabKey(tab) === key);
    document.title = titleShowing(said.name, said.profile, shown && shown.kind !== 'home' ? tabTitle(shown).title : null);
  });

/** One group's row of tabs. */
function Strip({ entry, box, open }: { entry: Group; box: Box; open: Map<string, Tab> }) {
  // While a tab is carried, the tabs of this row moved aside: to open its place where it would go here, or to close up
  // behind it where it would go elsewhere; where it would go nowhere, back at its own place.
  const held = carried.value;
  const to = target.value;
  const keys = entry.tabs.filter((key) => open.has(key));
  const gap = !held ? null : to?.over === 'tabs' && to.group === entry.id ? to.index : !to && keys.includes(held.key) ? keys.indexOf(held.key) : null;
  const moved = held ? shifted(keys, held.key, gap) : null;
  // A row it is carried over and is not in is a tab longer while it is, its tabs as wide as they will be and the + after them.
  const opening = held !== null && gap !== null && !keys.includes(held.key);
  // In the desktop app the first row is also the top of the window: its
  // empty parts move the window, and the row that reaches the right-hand
  // corner stops short of the window's buttons.
  const top = cornered && box.y < EDGE;
  // The mark and the bell are at the top right of the window: in the row of the group there, the window's own buttons after them.
  const topRight = box.y < EDGE && box.x + box.w > 1 - EDGE;
  // That row ends where the window's buttons begin, or at the window's edge. While the side panel's edge is held the panel
  // is drawn over the page, which stays where it is (`views/sideedge.tsx`, card 1055), so the row's end does not move.
  const across = top && topRight ? `${percent(box.w)} - ${CORNER}px` : percent(box.w);
  // A row lower down at the right edge stands beside an open drawer, which is attached under the page's action row (card
  // 995, `drawertop.ts`); the first row runs across the top over both, as the window's buttons do.
  const width = topRight ? `calc(${across})` : box.y > EDGE ? besideDrawer(box) : percent(box.w);
  // On a phone the row is scrolled with a finger and its tabs do not shrink
  // to fit, so the one showing may be off the end of it: it is brought in.
  const row = useRef<HTMLDivElement>(null);
  const narrow = phone.value;
  // Wherever the row is wider than its group, the tab showing is brought in, and clear of the + and of the mark and the bell at its end.
  useLayoutEffect(() => {
    const strip = row.current;
    const tab = strip?.querySelector<HTMLElement>('.tab[aria-selected="true"]');
    const end = ['.tabs-tail', '.tabs-new'].reduce((sum, part) => sum + (strip?.querySelector<HTMLElement>(part)?.offsetWidth ?? 0), 0);
    if (strip && tab) strip.scrollLeft = inView(strip.scrollLeft, strip.clientWidth - end, tab.offsetLeft, tab.offsetLeft + tab.offsetWidth);
  }, [entry.active, entry.tabs.length, narrow]);
  // The + stays in sight against the mark and the bell, which stay at the row's end: the stylesheet is told how wide they
  // are (`--tail`), as they are drawn, the bell being the wider while it has a count.
  useLayoutEffect(() => {
    const strip = row.current;
    const tail = strip?.querySelector<HTMLElement>('.tabs-tail');
    if (!strip) return;
    if (!tail) return void strip.style.removeProperty('--tail');
    const said = () => strip.style.setProperty('--tail', `${tail.getBoundingClientRect().width}px`);
    said();
    const sized = new ResizeObserver(said);
    sized.observe(tail);
    return () => sized.disconnect();
  }, [topRight]);
  useUnderPlus(row, [entry.active, entry.tabs.length]);
  // A wheel turned over a row that scrolls moves it sideways: a mouse has no other way to, the row's bar being hidden.
  useEffect(() => {
    const strip = row.current;
    if (!strip) return;
    const turned = (event: WheelEvent) => {
      if (strip.scrollWidth <= strip.clientWidth || Math.abs(event.deltaY) <= Math.abs(event.deltaX)) return;
      strip.scrollLeft += event.deltaY;
      event.preventDefault();
    };
    strip.addEventListener('wheel', turned, { passive: false });
    return () => strip.removeEventListener('wheel', turned);
  }, []);
  // With the panel away so is the rail, on a phone, and with it the mark that something unread is waiting in a channel: it is here instead. What
  // waits in the inbox is on the bell.
  const waiting = narrow && channelsWait(channels.value, unread.value);
  return (
    <div
      class={classes('tabs', focused.value === entry.id && 'focused')}
      role="tablist"
      // Which group they are of, for the keys that go between the panes (`panekeys.ts`).
      data-group={entry.id}
      ref={row}
      style={{ left: percent(box.x), top: percent(box.y), width }}
      onPointerDownCapture={() => focusGroup(entry.id)}
      onMouseDown={top ? grab : undefined}
    >
      {/* With the side panel folded away, what brings it back is here, before the first tab of the first row. */}
      {side.value === null && box.x < EDGE && box.y < EDGE && <SideFold class={classes('tabs-side', waiting && 'tabs-side-waiting')} />}
      {entry.tabs.map((key) => {
        const tab = open.get(key);
        if (!tab) return null;
        const { title } = tabTitle(tab);
        return (
          <button
            key={key}
            class={classes('tab', (held?.key === key || settling.value?.key === key) && 'dragged')}
            role="tab"
            data-key={key}
            // Nothing says what a tab is while one is carried: its name was shown over the row it was carried along.
            title={held ? undefined : tabTip(tab)}
            // By so many of its own width, every tab of a row being as wide as every other: right however wide they come to be.
            style={moved?.has(key) ? { transform: `translateX(calc(${moved.get(key)!} * (100% + var(--tab-apart, 0px))))` } : undefined}
            aria-selected={entry.active === key}
            onClick={() => {
              if (swallow) swallow = false;
              else select(key);
            }}
            onAuxClick={(event) => event.button === 1 && closeTab(key)}
            // Its own menu: what it shows pinned to a channel's Tools panel (`pinto.tsx`), where it is something a tab of it shows.
            onContextMenu={(event) => {
              const lines = pinLines(tab);
              if (!lines.length) return;
              event.preventDefault();
              offer({ x: event.clientX, y: event.clientY }, lines, { from: event.currentTarget, label: `${title}: tab` });
            }}
            onKeyDown={(event) => {
              const lines = opensMenu(event) ? pinLines(tab) : [];
              if (!lines.length) return;
              event.preventDefault();
              const box = event.currentTarget.getBoundingClientRect();
              offer({ x: box.left, y: box.bottom + 4 }, lines, { from: event.currentTarget, label: `${title}: tab` });
            }}
            onPointerDown={(event) => {
              swallow = false;
              if (event.button !== 0 || (event.target as Element).closest('.close')) return;
              press(event.currentTarget, key, event.currentTarget.getBoundingClientRect(), event);
            }}
            onPointerMove={(event) => {
              // A finger moved along the row is scrolling it. There is nowhere on a phone to carry a tab to.
              if (pressed?.key !== key || phone.value) return;
              if (!carried.value) {
                if (Math.hypot(event.clientX - pressed.x, event.clientY - pressed.y) < SLACK) return;
                take(event.currentTarget, pressed);
              }
              follow(event.clientX, event.clientY);
            }}
            onPointerUp={() => letGo(true)}
            onPointerCancel={() => letGo(false)}
          >
            <Face tab={tab} quiet={held !== null} />
            <span
              class="close"
              role="button"
              aria-label={`Close ${title}`}
              onClick={(event) => {
                event.stopPropagation();
                closeTab(key);
              }}
            >
              ✕
            </span>
          </button>
        );
      })}
      {opening && <span class="tabs-gap" />}
      {/* A new tab, as a browser's +: after the last tab, and at the row's end, in sight, while its tabs scroll under it. */}
      <button class="tabs-new" type="button" aria-label="New tab" title={newTabSaid()} onClick={() => newTab(entry.id)}>
        {signs.plus()}
      </button>
      <span class="tabs-end" />
      {/* What stays at the row's end while its tabs scroll under it, in the row at the top right: the program's mark and the
          bell. The ? that stood between them is System › Version now (card 1116). */}
      {topRight && (
        <span class="tabs-tail">
          {!phone.value && <ProgramMark />}
          <Bell />
        </span>
      )}
    </div>
  );
}

/** The line between the two halves of a split, which is dragged to share the space differently. */
function Between({ divider }: { divider: Divider }) {
  const row = divider.dir === 'row';
  const { within } = divider;
  const start = row ? within.x : within.y;
  const span = row ? within.w : within.h;
  const style = row
    ? { left: percent(start + span * divider.share), top: percent(within.y), height: percent(within.h) }
    : { top: percent(start + span * divider.share), left: percent(within.x), width: percent(within.w) };
  return (
    <div
      class={`divider divider-${divider.dir}`}
      role="separator"
      aria-orientation={row ? 'vertical' : 'horizontal'}
      style={style}
      onPointerDown={(event) => {
        if (event.button !== 0) return;
        event.preventDefault();
        event.currentTarget.setPointerCapture(event.pointerId);
      }}
      onPointerMove={(event) => {
        const rect = area?.getBoundingClientRect();
        if (!rect || !event.currentTarget.hasPointerCapture(event.pointerId)) return;
        const at = row ? (event.clientX - rect.left) / rect.width : (event.clientY - rect.top) / rect.height;
        // Neither side is made too small to use, where there is room for both not to be.
        const least = Math.min(0.5, (row ? NARROWEST : SHORTEST) / (span * (row ? rect.width : rect.height)));
        resizeSplit(divider.path, Math.min(1 - least, Math.max(least, (at - start) / span)));
      }}
      onPointerUp={rememberLayout}
      onDblClick={() => {
        resizeSplit(divider.path, 0.5);
        rememberLayout();
      }}
    />
  );
}

/** While a tab is dragged over a group's page: the part of it the tab would take. */
function Landing() {
  const rect = area?.getBoundingClientRect();
  const to = target.value;
  const box = to && to.over !== 'tabs' ? places(layout.value).groups.find((entry) => entry.id === to.group) : null;
  // The body of the group, under its tabs, in pixels; then the half of it a tab dropped here would take.
  const place =
    rect && box && to && to.over !== 'tabs'
      ? landing(
          { x: box.x * rect.width, y: box.y * rect.height + STRIP, w: box.w * rect.width, h: box.h * rect.height - STRIP },
          to.over,
        )
      : null;
  return place && <div class="landing" style={{ left: place.x, top: place.y, width: place.w, height: place.h }} />;
}

/**
 * The tab being dragged, held under the pointer where it was taken: along a row in the row, as a browser's is, and
 * anywhere else hanging under the pointer. It is drawn apart from its row, which cuts off what goes past it; the tab
 * itself is left in its row, not drawn, until it is let go and this has been drawn going to it.
 */
function Held() {
  const drawn = useRef<HTMLDivElement>(null);
  const held = carried.value;
  const going = settling.value;
  useLayoutEffect(() => {
    if (going) return settle(area, drawn.current, going.key, () => settling.value === going && (settling.value = null));
  }, [going]);
  const of = held ?? going;
  const tab = of ? tabs.value.find((open) => tabKey(open) === of.key) : undefined;
  if (!of || !tab) return null;
  const { left, top, width } = held || !going ? pointer.value : going;
  return (
    <div class="tab-held" ref={drawn} aria-hidden="true" style={{ width, height: of.h, transform: `translate(${left}px, ${top}px)` }}>
      <Face tab={tab} quiet />
      <span class="close">✕</span>
    </div>
  );
}

/** What a tab shows before its cross, in its row and held: its sign, its name, and that it is not saved. `quiet`, none of it says anything pointed at. */
function Face({ tab, quiet }: { tab: Tab; quiet: boolean }) {
  const { glyph, title } = tabTitle(tab);
  // A private channel's tab has its lock where an open one's has its `#`, as its row and its head do; a conversation's its envelope.
  const of = tab.kind === 'channel' ? channels.value.find((channel) => channel.id === tab.id) : undefined;
  const [locked, conversed] = [of?.kept === true && !of.conversation, of?.conversation === true];
  const why = conversed ? 'A conversation' : 'Private: read by whoever is in it and nobody else';
  return (
    <>
      {locked || conversed ? (
        <span class="faint kept-lock" role="img" aria-label={conversed ? 'Conversation' : 'Private'} title={quiet ? undefined : why}>
          {conversed ? signs.envelope(11) : signs.lock(11)}
        </span>
      ) : (
        <span class="faint">{glyph}</span>
      )}
      <span class="truncate">{title}</span>
      {edited.value.has(tabKey(tab)) && <span class="tab-edited" role="img" aria-label="not saved" title={quiet ? undefined : 'Not saved'} />}
    </>
  );
}

/** Asked when a tab holding unsaved changes is closed. */
function Closing() {
  const key = closing.value;
  const tab = key ? tabs.value.find((open) => tabKey(open) === key) : undefined;
  if (!key || !tab) return null;
  const keep = () => (closing.value = null);
  const save = async () => {
    const draft = draftOf(key);
    if (tab.kind === 'file' && draft) {
      const done = await attempt(() => api.writeFile(tab.project, tab.path, draft.text));
      if (done === undefined) return;
    }
    closeTab(key, true);
  };
  return (
    <Modal onClose={keep}>
      <h2>{tabTitle(tab).title} has changes that are not saved</h2>
      <p class="muted">Closing it without saving loses them.</p>
      <div class="row" style="justify-content:flex-end;flex-wrap:wrap">
        <button type="button" onClick={keep}>
          Keep it open
        </button>
        <button type="button" onClick={() => closeTab(key, true)}>
          Discard them
        </button>
        <button class="primary" type="button" onClick={() => void save()}>
          Save and close
        </button>
      </div>
    </Modal>
  );
}

/**
 * Asked in a browser when something is opened in place of a thing holding unsaved changes, as closing a tab with
 * them asks: stay, throw them away and go, or save and go. Back and Forward ask nothing, and what is half written is
 * kept by the thing's key to come back to.
 */
function Leaving() {
  const asked = leaving.value;
  const key = asked ? (groups(layout.value).find((entry) => entry.id === focused.value)?.active ?? null) : null;
  const tab = key ? tabs.value.find((open) => tabKey(open) === key) : undefined;
  if (!asked || !key || !tab) return null;
  const stay = () => (leaving.value = null);
  // What it showed is let go of with what was written, so that Back finds it read anew, as a tab closed and opened again is.
  const discard = () => {
    keepDraft(key, null);
    forgetReturned(key);
    leaveFor(asked);
  };
  const save = async () => {
    const draft = draftOf(key);
    if (tab.kind === 'file' && draft) {
      const done = await attempt(() => api.writeFile(tab.project, tab.path, draft.text));
      if (done === undefined) return;
    }
    keepDraft(key, null);
    forgetReturned(key);
    leaveFor(asked);
  };
  return (
    <Modal onClose={stay}>
      <h2>{tabTitle(tab).title} has changes that are not saved</h2>
      <p class="muted">Leaving it without saving loses them.</p>
      <div class="row" style="justify-content:flex-end;flex-wrap:wrap">
        <button type="button" onClick={stay}>
          Stay
        </button>
        <button type="button" onClick={discard}>
          Discard them
        </button>
        <button class="primary" type="button" onClick={() => void save()}>
          Save and go
        </button>
      </div>
    </Modal>
  );
}

function View({ tab }: { tab: Tab }) {
  switch (tab.kind) {
    case 'channel':
      return <ChannelView id={tab.id} />;
    case 'file':
      return <FileView project={tab.project} path={tab.path} />;
    case 'livepage':
      return <PageView project={tab.project} path={tab.path} />;
    case 'board':
      return <BoardView project={tab.project} />;
    case 'library':
      return <LibraryView project={tab.project} name={tab.name} />;
    case 'mockups':
      return <MockupsView project={tab.project} name={tab.name} />;
    case 'table':
      // Its project is the path above it, beside which its Tools panel stands (card 1112), where no path is drawn over it.
      return <RecordsView project={tab.project} name={tab.name} trail={!fromOf(tab)} />;
    case 'analytics':
      return <AnalyticsView project={tab.project} name={tab.name} />;
    case 'project':
      return <ProjectHome id={tab.id} />;
    case 'repo':
      return <RepoView project={tab.project} />;
    case 'git':
      return <GitView project={tab.project} />;
    case 'environments':
      return <ProjectEnvironments project={tab.project} />;
    case 'insights':
      return <InsightsView project={tab.project} />;
    case 'instance':
      return <InstanceView id={tab.id} />;
    case 'run':
      return <PipelineRun id={tab.id} />;
    case 'pipelines':
      return <PipelinesView project={tab.project} at={tab.at} />;
    case 'design':
      return <DesignView project={tab.project} />;
    case 'blueprints':
      return <BlueprintsView project={tab.project} />;
    case 'activity':
      return <Activity />;
    case 'metrics':
      return <Metrics />;
    case 'members':
      return <MembersView at={tab.at} />;
    case 'extension':
      return <ExtensionView name={tab.name} />;
    case 'type':
      return <TypePage name={tab.name} />;
    case 'settings':
      return <System />;
    case 'secrets':
      return <Secrets />;
    case 'trash':
      return <TrashView came={tab.came} />;
    case 'profile':
      return <Profile />;
    case 'releases':
      return <Releases />;
    case 'about':
      return <AboutView />;
    case 'api':
      return <ApiPage />;
    case 'inbox':
      return <InboxPage id={tab.id} />;
    case 'topic':
      return <TopicPage id={tab.id} wiki={tab.wiki} />;
    case 'graph':
      return <GraphView />;
    case 'machine':
      return <MachineFile path={tab.path} />;
    case 'form':
      return <FormPage project={tab.project} table={tab.table} form={tab.form} />;
    case 'row':
      return <RowTab project={tab.project} name={tab.name} id={tab.id} />;
    default:
      return <Home at={tabKey(tab)} />;
  }
}

/** What the + says where it is pointed at: what it does, and the keys that do it too, where any are bound. */
function newTabSaid(): string {
  const keys = boundTo('tab.new')[0]?.keys;
  return keys ? `New tab (${keysSaid(keys)})` : 'New tab';
}

/**
 * What a tab says where it is pointed at: what it is called whole, since a
 * tab is cut to its room and a narrow one shows a few letters; a file's
 * folder with it and its project, for two files of one name (every project
 * has a `docs/welcome.md`); a told line's first sentence.
 */
function tabTip(tab: Tab): string {
  if (tab.kind === 'inbox') return lineSentence(tab.id);
  if (tab.kind === 'file' || tab.kind === 'livepage') return `${tab.path}, of ${projects.value.find((p) => p.id === tab.project)?.name ?? tab.project}`;
  return tabTitle(tab).title;
}

/** What a tab says: a project's thing that somebody named something else in the side panel says that name (`headWord`). */
export function tabTitle(tab: Tab): { glyph: ComponentChildren; title: string } {
  switch (tab.kind) {
    case 'channel':
      return { glyph: '#', title: calledOf(channels.value.find((channel) => channel.id === tab.id) ?? { name: 'channel' }) };
    case 'file':
      return { glyph: kindSign('page', 12), title: tab.path.split('/').pop() ?? tab.path };
    case 'livepage':
      // A page that runs, by its file's name: the glyph says it is the page and not its source.
      return { glyph: kindSign('run', 12), title: tab.path.split('/').pop() ?? tab.path };
    case 'board':
      return { glyph: kindSign('board', 12), title: `${projects.value.find((p) => p.id === tab.project)?.name ?? tab.project} ${headWord(tab.project, 'board', 'board')}` };
    case 'library':
      return { glyph: kindSign('library', 12), title: `${projects.value.find((p) => p.id === tab.project)?.name ?? tab.project} ${headWord(tab.project, `library:${tab.name}`, tab.name)}` };
    case 'mockups':
      return { glyph: kindSign('mockups', 12), title: `${projects.value.find((p) => p.id === tab.project)?.name ?? tab.project} ${headWord(tab.project, `mockups:${tab.name}`, tab.name)}` };
    case 'table': {
      // What people call it, where it is called something beside its name (`called.ts`).
      const table = (collections.value[tab.project] ?? []).find((one) => one.name === tab.name);
      const project = projects.value.find((p) => p.id === tab.project)?.name ?? tab.project;
      const called = table?.title_chosen || table?.title || tab.name;
      // Called as its project is, it is said once (card 1112: `nephilim nephilim`).
      return { glyph: kindSign('table', 12), title: called.trim().toLowerCase() === project.trim().toLowerCase() ? project : `${project} ${called}` };
    }
    case 'analytics':
      return { glyph: kindSign('analytics', 12), title: `${analysedTitle(tab.project, tab.name)} analytics` };
    case 'project':
      // The product's mark, as a project's line in the side panel is drawn: a project has no picture of its own.
      return { glyph: kindSign('mark', 12), title: projects.value.find((p) => p.id === tab.id)?.name ?? tab.id };
    case 'repo':
      return { glyph: kindSign('repo', 12), title: `${projects.value.find((p) => p.id === tab.project)?.name ?? tab.project} ${headWord(tab.project, 'repo', 'repo')}` };
    case 'git':
      return { glyph: kindSign('git', 12), title: `${projects.value.find((p) => p.id === tab.project)?.name ?? tab.project} ${headWord(tab.project, 'git', 'git')}` };
    case 'environments':
      return { glyph: kindSign('environments', 12), title: `${projects.value.find((p) => p.id === tab.project)?.name ?? tab.project} ${headWord(tab.project, 'environments', 'environments')}` };
    case 'insights':
      return { glyph: kindSign('bars', 12), title: `${projects.value.find((p) => p.id === tab.project)?.name ?? tab.project} insights` };
    case 'instance':
      // What it runs, and under which key: the id alone says nothing, and is what the tab is known by underneath.
      return { glyph: kindSign('blueprint', 12), title: titled(tab.id, whatIs(tab.id)) };
    case 'run':
      // What it is a run of, once its page has read it: the id alone says nothing.
      return { glyph: kindSign('run', 12), title: runTitle(tab.id) };
    case 'blueprints':
      return { glyph: kindSign('blueprint', 12), title: `${projects.value.find((p) => p.id === tab.project)?.name ?? tab.project} ${headWord(tab.project, 'blueprints', 'blueprints')}` };
    case 'design':
      return { glyph: kindSign('design', 12), title: `${projects.value.find((p) => p.id === tab.project)?.name ?? tab.project} ${headWord(tab.project, 'design', 'design')}` };
    case 'pipelines':
      return { glyph: kindSign('pipeline', 12), title: `${projects.value.find((p) => p.id === tab.project)?.name ?? tab.project} ${headWord(tab.project, 'pipelines', 'pipelines')}` };
    case 'activity':
      return { glyph: kindSign('activity', 12), title: 'Activity' };
    case 'metrics':
      return { glyph: kindSign('metrics', 12), title: 'Measurements' };
    case 'api':
      return { glyph: kindSign('api', 12), title: 'API' };
    case 'members':
      return { glyph: kindSign('person', 15), title: 'Members' };
    case 'extension':
      return { glyph: kindSign('package', 12), title: tab.name };
    case 'type':
      return { glyph: kindSign('type', 12), title: tab.name };
    case 'settings':
      return { glyph: kindSign('gear', 12), title: 'System' };
    case 'secrets':
      return { glyph: kindSign('secret', 12), title: 'Secrets' };
    case 'trash':
      // A bin, drawn: no letter says it as plainly.
      return { glyph: kindSign('bin', 15), title: 'Trash' };
    case 'profile':
      return { glyph: kindSign('person', 12), title: 'Profile' };
    case 'releases':
      return { glyph: kindSign('news', 12), title: "What's new" };
    case 'about':
      // By what the program is called, which the daemon says: before that is read, what the page is.
      return { glyph: kindSign('mark', 12), title: meta.value?.name ? `About ${meta.value.name}` : 'About' };
    case 'inbox':
      // The message's first words: what the tab is known by is the line's id, which says nothing.
      return { glyph: kindSign('envelope', 12), title: lineTitle(tab.id) };
    case 'graph':
      return { glyph: kindSign('graph', 12), title: 'Graph' };
    case 'machine':
      // By its file's name, as a project's file is: where it is whole is under the tab's head.
      return { glyph: kindSign('page', 12), title: fileName(tab.path) };
    case 'form':
      return { glyph: kindSign('form', 12), title: 'Form' };
    case 'row':
      return { glyph: kindSign('page', 12), title: rowTabTitle(tab) };
    case 'newest':
      // By the newest row's title as it was last read: the pin itself names only the table and the date. Drawn as the
      // page it opens (card 1014: never a letter a font may lack).
      return { glyph: kindSign('page', 12), title: newestTab(tab).title };
    case 'topic':
      // What it is called as last read, or as it was opened: its id says nothing.
      return { glyph: <TopicIcon id={tab.id} size={12} />, title: titleOf(tab.id) ?? tab.title ?? 'Page' };
    case 'home':
      // A new tab is called one, as a browser calls its own, until what is opened from it takes its place (`blanktab.ts`).
      return { glyph: kindSign('home', 12), title: tab.n === undefined ? 'Start' : 'New tab' };
    default:
      return { glyph: kindSign('home', 12), title: 'Start' };
  }
}

// The Tools panel beside a channel draws a page pinned to it as its tab does, and calls it the same.
drawsTabs((tab) => <View tab={tab} />, tabTitle);
