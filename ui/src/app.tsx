// The frame: the rail, the side panel, the workbench of tabs, and the drawer.

import { news } from './releases.ts';
import { Fragment } from 'preact';
import type { ComponentChildren } from 'preact';
import { seatChannelsOf } from './seatchannels.ts';
import { useEffect, useLayoutEffect, useState } from 'preact/hooks';
import { api } from './api.ts';
import type { Channel } from './api.ts';
import { phone } from './phone.ts';
import { FirstEnvironment } from './views/projectsecrets.tsx';
import { followWriting } from './quietwriting.ts';
import { railHidden } from './railshown.ts';
import { pageOfDrawer } from './views/pagetop.tsx';
import { drawerWidth, drawn } from './drawer.ts';
import './drawerleaves.ts';
// What waits unread in each channel is split by who said it from the first message heard (card 1478).
import './unreadheard.ts';
import { back, drawerOwner } from './drawerkept.ts';
import { drawerScope } from './returned.ts';
import { Returned } from './views/returned.tsx';
import { DrawerBack, useDrawerSteps } from './views/drawerback.tsx';
import { sideWidth } from './side.ts';
import { saidOf } from './standing.ts';
import { DRAWER_WIDTH, DrawerEdge } from './views/draweredge.tsx';
import { PanelHead } from './views/panelhead.tsx';
import { AboutMark, drawerAbout } from './views/aboutmark.tsx';
import { SideEdge } from './views/sideedge.tsx';
import { Draining } from './views/draining.tsx';
import { Restarting } from './views/restarting.tsx';
import { ElevationAsk } from './views/elevated.tsx';
import { SIDE_COMING, useSideSlid } from './views/sideslide.ts';
import {
  active,
  asking,
  attempt,
  channels,
  daemonBehind,
  drawer,
  edited,
  foldSide,
  me,
  meta,
  openTab,
  paletteOpen,
  projects,
  ready,
  reload,
  shortcutsOpen,
  showSide,
  side,
  standing,
  tabKey,
  toasts,
  turn,
  turned,
  unread,
} from './store.ts';
import { holdBand, holdWhere } from './drawerband.ts';
import { drawerText, drawerWorn } from './drawerread.ts';
import { peekOf } from './views/peeked.ts';
import type { SideView, Tab } from './store.ts';
import { opensOut } from './drawerpage.ts';
import { openedOut } from './views/drawerout.tsx';
import { cornered, grab, TitleBar } from './titlebar.tsx';
import { names } from './inplace.ts';
import { Modal, SideFold, Twist, useFocus } from './ui.tsx';
import { AskGroup, channelItemsNow, GroupedChannels, grouping, madeInto, NewGroup, outOfGroup, putMade, RowMenu } from './views/grouped.tsx';
import { PinPicker } from './views/pinpicker.tsx';
import { AskToMake } from './views/repomade.tsx';
import { ProjectTree } from './views/projecttree.tsx';
import { OutlineAsked } from './views/outline.tsx';
import { NewPageAsked } from './views/newpage.tsx';
import { TypeAsked } from './views/typeused.tsx';
import { TableRemoveAsked } from './views/tableremoved.tsx';
import { TrustAsked } from './views/trusted.tsx';
import { LinkAsked } from './views/outlinelinks.tsx';
import { NewProject } from './views/newproject.tsx';
import { AskSpace, madeFor, ProjectsListed, SpaceChoice } from './views/spaces.tsx';
import { AskDoor, PrivateChoice } from './views/keptdoor.tsx';
import { AskConversed } from './views/conversed.tsx';
import { AskDirect, MembersFold } from './views/direct.tsx';
import { AgentAsked } from './views/agentacts.tsx';
import { ColumnAsked } from './views/columnset.tsx';
import { channelsWait } from './conversed.ts';
import { kindSign, signs } from './views/signs.tsx';
import { calledOf } from './kept.ts';
import { SpaceFoot } from './views/chosen.tsx';
import { readsInbox } from './inboxed.ts';
import { InboxRail, InboxSide } from './views/inbox.tsx';
import { Lately, overPanel } from './views/lately.tsx';
import { Fold, Section } from './views/navtree.tsx';
import { followPanes } from './panekeys.ts';
import { keepTree } from './treekeys.ts';
import { FoldAll } from './views/folding.tsx';
import { SECTIONS } from './folds.ts';
import { FACTORY, NothingFound, PanelSeek, resourcesFound, Sought, typedIn } from './views/panelseek.tsx';
import { narrowed, ofMembers, ofProject, shows } from './panelsought.ts';
import { topicsFound } from './views/topics.tsx';
import { NewWikiButton, WikiAsked, WikiTree } from './views/wikitree.tsx';
import { GraphButton } from './views/graphbutton.tsx';
import { CHANNELS_CALLED } from './sidepanel.ts';
import { workspaces } from './spaces.ts';
import { listed as listedIn } from './workspaces.ts';
import { held } from './chosen.ts';
import { covers } from './holds.ts';
import { NewFolderAsk, newFolderFor } from './views/treeview.tsx';
import { NewGroupAsk } from './views/projectplaced.tsx';
import { actorKind, classes, initials, isBot } from './util.ts';
import { Standing, Who } from './views/who.tsx';
import { Auth } from './views/auth.tsx';
import { AskUpdate } from './views/came.tsx';
import { ExtensionsSide, installSource } from './views/extensions.tsx';
import { CreateAsked } from './views/extensionmade.tsx';
import { Palette } from './views/search.tsx';
import { SearchSide } from './views/searchside.tsx';
import { Shortcuts } from './views/shortcuts.tsx';
import { VimLine } from './views/vimline.tsx';
import { BlockedAsk } from './views/blockedask.tsx';
import { AttachAsked } from './views/attachmany.tsx';
import { StopAsked } from './views/stopwork.tsx';
import { Where } from './views/where.tsx';
import { Across } from './views/across.tsx';
import { Arriving } from './views/bringing.tsx';
import { searchKeys } from './shortcuts.ts';
import { commandsOpen, turnTabs } from './commandlist.ts';
import { hearKeys } from './keyed.ts';
import { Commands } from './views/commands.tsx';
import { Workbench } from './workbench.tsx';
import { RowActs } from './views/rowacts.tsx';
import { ActivityLine, ApiLine, ExtensionsLine, MetricsLine, TrashLine } from './views/factoryparts.tsx';
import { SlideMark } from './views/slidemark.tsx';
import { MeterReadout } from './views/meterreadout.tsx';

// The desktop window on Linux takes Ctrl and Tab, with Shift or not, before its web view can (GTK moves the keyboard
// between widgets with them), and turns the tabs by this.
if (typeof window !== 'undefined') (window as unknown as { __turnTabs: (step: 1 | -1) => void }).__turnTabs = turnTabs;

export function App() {
  // Every key pressed is heard by the keymap: the client's keys, a package's and the person's own (`keyed.ts`).
  useEffect(() => hearKeys(), []);
  // Where the keyboard was in each pane, to give it back there when the pane is gone to by keys (`panekeys.ts`).
  useEffect(() => followPanes(), []);
  // Typing in a page fades the tabs and the rail away, as Notion's do, till the pointer moves (`quietwriting.ts`).
  useEffect(() => followWriting(), []);
  // The rail hidden by its key, beside a page wider than a phone's (`railshown.ts`); on a phone it goes with the side panel.
  const railAway = railHidden.value && !phone.value;
  // The side panel's tree, kept as a tree is for keys alone (`treekeys.ts`): drawn again with each panel the rail shows.
  useLayoutEffect(() => {
    const tree = document.querySelector<HTMLElement>('.shell > .sidebar .nav');
    return tree ? keepTree(tree) : undefined;
  }, [side.value, ready.value, me.value]);
  // The drawer's way back to what it held before: where it was scrolled, and Alt and the left arrow.
  useDrawerSteps();
  // Folded away, a copy of the side panel slides out over the room it gave back; brought back, it slides in (`sideslide.ts`).
  const slid = useSideSlid(ready.value && me.value ? side.value : undefined, phone.value);
  // And it says when it is where it will be, as the drawer does: at once where nothing slides it in, or another panel took its place.
  useLayoutEffect(() => drawn(slid.shell.current?.querySelector<HTMLElement>(':scope > .sidebar') ?? null));

  if (!ready.value) return null;
  if (!me.value) {
    return (
      <>
        <TitleBar />
        <Auth />
      </>
    );
  }
  return (
    <div
      ref={slid.shell}
      class={classes('shell', side.value === null && 'side-closed', railAway && 'rail-hidden', slid.coming && SIDE_COMING, cornered && 'cornered')}
      // How wide the side panel was left; a phone lays it out its own way.
      style={phone.value ? undefined : { '--side-width': `${sideWidth.value}px` }}
    >
      <TitleBar corner />
      {/* Which factory this is, across the top of a screen too narrow to keep the side panel beside the page. */}
      <Where />
      {/* That it is a copy of another, or what it was told to say, across the top of every page. */}
      <Across />
      {!railAway && <Rail />}
      {side.value === 'channels' && <ChannelsSide />}
      {side.value === 'topics' && <TopicsSide />}
      {side.value === 'resources' && <ResourcesSide />}
      {/* The inbox of whoever is signed in, a view of the rail as the others are (`views/inbox.tsx`). */}
      {side.value === 'inbox' && readsInbox() && <InboxSide />}
      {side.value === 'search' && <SearchSide />}
      {side.value === 'extensions' && <ExtensionsSide />}
      {side.value !== null && !phone.value && <SideEdge />}
      {asking.value === 'project' && <NewProject onClose={() => (asking.value = null)} />}
      {asking.value === 'channel' && (
        <Ask
          onClose={() => {
            asking.value = null;
            madeInto.value = null;
            madeFor.value = null;
          }}
        />
      )}
      <AskGroup />
      <NewFolderAsk />
      <NewGroupAsk />
      <AskSpace />
      <AskToMake />
      <AskDoor />
      <AskConversed />
      <AskDirect />
      <AgentAsked />
      <ColumnAsked />
      <AskUpdate />
      <RowMenu />
      <PinPicker />
      <OutlineAsked />
      <NewPageAsked />
      <TypeAsked />
      {/* Create extension, from the Extensions panel's + or the menu of Extensions under Factory (`extensionmade.tsx`). */}
      <CreateAsked install={installSource} />
      <TableRemoveAsked />
      <TrustAsked />
      <LinkAsked />
      {/* A project with no environment asked to make one to keep its secrets in (`projectsecrets.tsx`). */}
      <FirstEnvironment />
      {/* On a phone the side panel lies over the page, and the page under it is pressed to put it away. */}
      {phone.value && side.value !== null && <div class="side-under" onClick={foldSide} />}
      {/* How wide the drawer was left; it is never wider than this, the workbench it lies over. */}
      <div class="main" style={{ [DRAWER_WIDTH]: `${drawerWidth.value}px` }}>
        <Workbench />
        {/* One element for as long as a drawer is open, whatever it is handed meanwhile: it slides in when it opens, and not when its contents change. */}
        {drawer.value && (
          // Given back to its tab, it is simply there: it does not come in again.
          <aside class={back.value ? 'drawer drawer-back' : 'drawer'} ref={drawn} aria-label={drawer.value.title} {...drawerWorn(drawerText.value)}>
            {!phone.value && <DrawerEdge />}
            {/* A page's own drawer, beside the page that says its name, does not say it again (the owner): its Details have its
                Title. On a phone it lies over the whole page, and says what it is of. Its head is every right panel's (card 881).
                Beside a page it is the first row of the workbench's right, as a side peek is (card 1218): the » and Open in new
                tab at its left, then where what it holds is or its name, and at its right what it offers, with the action row
                of a document it shows. The page beside it keeps its own row, never drawn here (card 1241, `drawerband.ts`). */}
            {phone.value ? (
              <PanelHead
                class="drawer-head"
                title={drawer.value.untitled ? null : drawer.value.title}
                acts={
                  <>
                    {drawer.value.acts?.()}
                    {drawerAbout(drawer.value) && <AboutMark about={drawerAbout(drawer.value)!} />}
                    {opensOut(drawer.value.page, active.value) && <DrawerOut />}
                  </>
                }
                away={{ class: 'drawer-fold', label: 'Close', title: 'Close (Esc)', onPress: () => (drawer.value = null) }}
              />
            ) : (
              <PanelHead
                class="drawer-head drawer-head-beside"
                first={
                  <>
                    <button type="button" class="ghost icon panel-top-away drawer-fold" aria-label="Close" title="Close (Esc)" onClick={() => (drawer.value = null)}>
                      {signs.foldRight()}
                    </button>
                    {/* What it holds opened on its own page, in a tab, where it has one that is not the page showing (`drawerpage.ts`). */}
                    {opensOut(drawer.value.page, active.value) && <DrawerOut />}
                    {peekOf(drawer.value) && <div class="drawer-where" ref={holdWhere} />}
                  </>
                }
                title={pageOfDrawer(drawer.value) || drawer.value.untitled ? null : drawer.value.title}
                acts={
                  <>
                    {drawer.value.acts?.()}
                    <div class="drawer-band" ref={holdBand} />
                    {drawerAbout(drawer.value) && <AboutMark about={drawerAbout(drawer.value)!} />}
                  </>
                }
              />
            )}
            {/* What it held before something in it was pressed, to go back to (`drawerback.tsx`). */}
            <DrawerBack now={drawer.value} />
            <div class="drawer-body">
              {/* What it holds is kept by its tab, as the tab's view is: drawn again as it was left when it is given back. */}
              {drawerOwner.value ? (
                <Returned key={drawerOwner.value} scope={drawerScope(drawerOwner.value)} find={() => document.querySelector('.main > .drawer > .drawer-body')}>
                  {drawer.value.body()}
                </Returned>
              ) : (
                drawer.value.body()
              )}
            </div>
          </aside>
        )}
      </div>
      {paletteOpen.value && <Palette />}
      <MeterReadout />
      {shortcutsOpen.value && <Shortcuts />}
      {commandsOpen.value && <Commands />}
      <VimLine />
      <BlockedAsk />
      <AttachAsked />
      <StopAsked />
      <div class="toasts" role="status">
        <Notices />
        <Arriving />
        {toasts.value.map((entry) => (
          <div key={entry.id} class={classes('toast', entry.bad && 'bad', entry.undo && 'undoable')}>
            {entry.text}
            {entry.undo && (
              <button
                type="button"
                class="ghost toast-undo"
                onClick={() => {
                  toasts.value = toasts.value.filter((one) => one.id !== entry.id);
                  entry.undo?.();
                }}
              >
                Undo
              </button>
            )}
          </div>
        ))}
      </div>
    </div>
  );
}

/**
 * What stays on screen until someone deals with it: the client was replaced
 * while this page was open, or it is newer than the daemon it talks to.
 * Neither interrupts; both say what to do.
 */
/** Opens what the drawer holds on its own page, in a tab (`drawerpage.ts`). */
function DrawerOut() {
  return (
    <button class="ghost icon drawer-out" aria-label="Open in new tab" title="Open in new tab" onClick={() => openedOut(drawer.value?.page)}>
      {signs.openOut()}
    </button>
  );
}

function Notices() {
  const why = reload.value;
  return (
    <>
      {why && (
        <div class="toast notice">
          <p>
            {why === 'ready'
              ? 'A new version of the client is ready.'
              : 'Part of the client could not be loaded; it has probably been updated since this page was opened.'}
            {edited.value.size > 0 && ' Save your edits first: reloading discards them.'}
          </p>
          <div class="row">
            <button class="primary" onClick={() => location.reload()}>
              Reload
            </button>
            <button class="ghost" onClick={() => (reload.value = null)}>
              Later
            </button>
          </div>
        </div>
      )}
      <Draining />
      <Restarting />
      <ElevationAsk />
      {daemonBehind.value && (
        <div class="toast notice">
          <p>
            This client is newer than the daemon it is talking to, so some things will not work until the daemon is
            restarted. What the daemon runs keeps running while it does.
          </p>
          <div class="row">
            <button class="ghost" onClick={() => (daemonBehind.value = false)}>
              Dismiss
            </button>
          </div>
        </div>
      )}
    </>
  );
}

/** A cog, drawn to the same size and weight as the other icons on the rail. */
const COG =
  'M7.02 3.76L7.80 1.80L10.20 1.80L10.98 3.76L11.30 3.90L13.24 3.06L14.94 4.76L14.10 6.70L14.24 7.02L16.20 7.80L16.20 10.20L14.24 10.98L14.10 11.30L14.94 13.24L13.24 14.94L11.30 14.10L10.98 14.24L10.20 16.20L7.80 16.20L7.02 14.24L6.70 14.10L4.76 14.94L3.06 13.24L3.90 11.30L3.76 10.98L1.80 10.20L1.80 7.80L3.76 7.02L3.90 6.70L3.06 4.76L4.76 3.06L6.70 3.90zM9 6.5a2.5 2.5 0 1 0 0 5a2.5 2.5 0 1 0 0-5z';

/** A glass with a handle, on the rail's grid: the Search panel. */
const SEEK = 'M7.6 2.8a4.8 4.8 0 1 0 0 9.6a4.8 4.8 0 1 0 0-9.6zM11.1 11.1l4.1 4.1';

/** Whether the keys in front of whoever reads are a Mac's, which say ⌘ for Ctrl. */
const mac = typeof navigator !== 'undefined' && /Mac|iPhone|iPad/.test(navigator.platform);

/** A tray with something in it, on the rail's grid: the inbox. */
const INBOX = 'M2.5 10.5l2-6.5h9l2 6.5v4h-13zM2.5 10.5h3.6l.9 1.8h4l.9-1.8h3.6';

/** The far-left strip: which view the side panel shows, and at its foot who is signed in, the way to System and, last, the page about the program. */
function Rail() {
  // One size and one weight of line for everything on the rail. Drawn on
  // a grid of 18 and shown a little larger: at 18 they read as small beside
  // the panel's own text, and the button has the room.
  const icon = (d: string) => (
    <svg width="20" height="20" viewBox="0 0 18 18" aria-hidden="true">
      <path d={d} fill="none" stroke="currentColor" stroke-width="1.4" stroke-linejoin="round" stroke-linecap="round" />
    </svg>
  );
  const waiting = channelsWait(channels.value, unread.value);
  // What the program is called is what its daemon says: before that is read, what the place is.
  const about = meta.value?.name ? `About ${meta.value.name}` : 'About';
  const view = (name: SideView, label: string, drawing: ComponentChildren, more?: string) => (
    <button
      class={classes('rail-button', name === 'channels' && waiting && side.value !== 'channels' && 'waiting')}
      aria-label={label}
      aria-pressed={side.value === name}
      data-tip={side.value === name ? `${label} (click to hide${more ? `; ${more}` : ''})` : more ? `${label} (${more})` : label}
      onClick={() => showSide(name)}
    >
      {drawing}
    </button>
  );
  return (
    <div class="rail">
      {view('channels', CHANNELS_CALLED, icon('M2.5 3.5h13v8.5H8.2L5 14.8V12H2.5z'))}
      {/* Just after the channels: the pages (the code's topics), a place of their own, drawn as the panel's own signs are. */}
      {view('topics', 'Pages', signs.topic(20))}
      {view('resources', 'Resources', icon('M2.5 4.5h4.5l1.5 1.5h7v8.5h-13z'))}
      {/* Directly below Resources: the reader's box, with how many lines wait on it. */}
      <InboxRail icon={icon(INBOX)} />
      {/* Under the inbox: the search of everything, in the side panel. Its keys open it as a dialog, which its tip says. */}
      {view('search', 'Search', icon(SEEK), `in a dialog: ${searchKeys(mac)}`)}
      {/* A plug, the panel's own sign for Extensions (card 1311), drawn at the rail's size as Pages is. */}
      {view('extensions', 'Extensions', signs.plug(20))}
      <span class="grow" />
      {/* Who is signed in, over the settings they are changed in. */}
      {me.value && (
        <button class="rail-button rail-me" aria-label={`You: ${me.value.principal.name}`} data-tip={me.value.principal.name} onClick={() => openTab({ kind: 'profile' })}>
          <span class="avatar">{initials(me.value.principal.name)}</span>
        </button>
      )}
      {/* System, the factory's own settings (card 1116), apart from a page's, which its gear's Settings panel holds. */}
      {/* A dot on it while the newest release is one this browser has not been shown, as the ? had (its Version lists them):
          said beside its name, which stays System. */}
      <button class="rail-button" aria-label="System" aria-description={news.value ? 'There is something new' : undefined} data-tip="System" onClick={() => openTab({ kind: 'settings' })}>
        {icon(COG)}
        {news.value && <span class="help-new" aria-hidden="true" />}
      </button>
      {/* The program itself, by its mark, the rail's last item, under System (card 1295: the owner asked for the logo as the
          last item; at its top over the channels from card 1255, at the end of the row of tabs from card 1020): the page
          about it, opened as the settings are. */}
      <button class="rail-button rail-about" aria-label={about} data-tip={about} onClick={() => openTab({ kind: 'about' })}>
        {signs.mark(20)}
      </button>
      {/* The mark beside the place pressed, which slides to the one pressed next. */}
      <SlideMark axis="y" chosen='.rail-button[aria-pressed="true"]' />
    </div>
  );
}

/**
 * A channel in the side panel: its name, which opens it, and folded under
 * it who is in it. The people are in one place and the agents in another,
 * each agent with how it stands just now, so that a look at the panel says
 * who is at work where without opening anything.
 */
function ChannelTree({ channel, more }: { channel: Channel; more?: ComponentChildren }) {
  const key = `channel:${channel.id}`;
  const open = turned.value.has(key);
  const tab: Tab = { kind: 'channel', id: channel.id };
  const current = active.value === tabKey(tab);
  const count = unread.value[channel.id];
  const called = calledOf(channel);
  // A project's conductor, the factory's bot in this project's channels, is among the bots.
  const of = (kind: string) => channel.members.filter((member) => (isBot(actorKind(member.actor)) ? 'bot' : actorKind(member.actor)) === kind);
  const group = (label: string, kind: string) => {
    const members = of(kind);
    if (members.length === 0 && (kind === 'bot' || kind === 'council')) return null;
    return (
      <Fold at={`${key}:${kind}`} label={label} unfolded>
        {members.map((member) => {
          const who = (
            <Who member={member} class={classes('nav-who', kind)}>
              {kind === 'agent' ? <Standing agent={member.actor.slice('agent:'.length)} /> : <span class="glyph">{kindSign(kind === 'bot' ? 'diamond' : kind === 'council' ? 'council' : 'dot', 9)}</span>}
              <span class="truncate">{member.name}</span>
              {member.actor === me.value?.actor && <span class="faint">you</span>}
            </Who>
          );
          // A council and its seat channels are one place of the tree, as a channel and what is folded under it are: the
          // seats' own tree draws the line down from the council's name, and the fold's goes on past them only to a
          // council after it. Side by side in the fold's tree, each drew a line of its own (card 1565).
          if (kind !== 'council') return <Fragment key={member.actor}>{who}</Fragment>;
          return (
            <div key={member.actor} class="council-place">
              {who}
              <SeatChannels asking={channel} council={member.actor.slice('council:'.length)} />
            </div>
          );
        })}
        {members.length === 0 && <span class="nav-who faint">nobody yet</span>}
      </Fold>
    );
  };
  return (
    <div>
      <div class={classes('nav-row', current && 'current')}>
        <button class="nav-twist" aria-label={open ? `Fold ${called}` : `Unfold ${called}`} aria-expanded={open} onClick={() => turn(key)}>
          <Twist open={open} />
        </button>
        <button class="nav-item" aria-current={current} data-names={names(tab)} title={channel.topic.trim() ? `${called}: ${channel.topic.trim()}` : undefined} onClick={() => openTab(tab)}>
          {/* A private channel is told from the rest by a lock where an open one has its `#`: shown only to whoever is in it. */}
          {channel.kept ? (
            <span class="glyph kept-lock" role="img" aria-label="Private" title="Private: read by whoever is in it and nobody else">
              {signs.lock(13)}
            </span>
          ) : (
            <span class="glyph">#</span>
          )}
          <span class="truncate">{called}</span>
          {count ? <span class="count">{count}</span> : null}
        </button>
        {more && <RowActs>{more}</RowActs>}
      </div>
      {open && (
        <div class="tree">
          {group('People', 'user')}
          {group('Agents', 'agent')}
          {group('Bots', 'bot')}
          {group('Councils', 'council')}
        </div>
      )}
    </div>
  );
}

/**
 * A blind council's seat channels, nested under it as Notion nests a page under its parent (card 1334): each by the
 * agent it is of, with its lock, opening the channel as a tab. Only those the reader has, so whoever did not add the
 * council sees none.
 */
function SeatChannels({ asking, council }: { asking: Channel; council: string }) {
  const seats = seatChannelsOf(channels.value, asking, council);
  if (seats.length === 0) return null;
  return (
    <div class="tree seat-channels" aria-label={`Where the seats of @${council} answer`}>
      {seats.map(({ agent, channel: seat }) => {
        const tab: Tab = { kind: 'channel', id: seat.id };
        const current = active.value === tabKey(tab);
        const count = unread.value[seat.id];
        return (
          <div key={seat.id} class={classes('nav-row', 'seat-channel', current && 'current')} data-channel={seat.id}>
            <button class="nav-item" aria-current={current} title={seat.title ?? agent} onClick={() => openTab(tab)}>
              <span class="glyph kept-lock" role="img" aria-label="Private" title="Private: read by whoever is in it and nobody else">
                {signs.lock(13)}
              </span>
              <span class="truncate">{agent}</span>
              {count ? <span class="count">{count}</span> : null}
            </button>
          </div>
        );
      })}
    </div>
  );
}

/**
 * Said at a side panel's head only while what the page shows is not being
 * kept up: nothing is there while events arrive, which is how it is meant
 * to be, and nothing again once they are back.
 */
function StreamLost() {
  const said = saidOf(standing.value);
  if (!said) return null;
  return <span class="stream-lost" role="status" aria-label={said} title={said} />;
}

/**
 * The side panel for talking: the channels, as they were before there were
 * topics, which have a place of their own now. What is typed in
 * its box narrows them, and one line says where nothing says it.
 */
function ChannelsSide() {
  const text = typedIn('channels');
  const found = text.trim() === '' ? null : narrowed(channelItemsNow(), text);
  const out = outOfGroup();
  return (
    <nav class="sidebar" aria-label={CHANNELS_CALLED}>
      {/* Headed by what it is, as the other side panels are, and not by what the product is called nor which factory this is. It says so once: what makes a group or a channel is here, and no second heading is over the list. */}
      {/* A channel dragged onto it leaves its group: it is there before anything is dragged, and is outlined while one is over it. */}
      <div class={classes('brand', out.over && 'drop')} onMouseDown={grab} {...out.takes}>
        <span>{CHANNELS_CALLED}</span>
        <span class="brand-acts">
          <StreamLost />
          <FoldAll of="channels" />
          <NewGroup />
          <button class="ghost icon brand-act" aria-label="New channel" title="New channel" onClick={() => (asking.value = 'channel')}>
            +
          </button>
          <SideFold class="ghost icon side-fold" />
        </span>
      </div>
      {/* What is typed here narrows the channels listed; what was said in them is found by searching everything, which the box offers. */}
      <PanelSeek panel="channels" />
      <div class="nav">
        {/* The channels, with what is offered where there is none yet. */}
        <GroupedChannels found={found} row={(channel, more) => <ChannelTree channel={channel} more={more} />} />
        {found && found.shown.size === 0 && <NothingFound text={text} />}
      </div>
      {/* Which workspace the panel is of, where the factory has any: the same choice under Channels and under Resources (`chosen.tsx`). */}
      <SpaceFoot />
    </nav>
  );
}

/**
 * The side panel of a forum's topics, a place of the rail of
 * its own just after the channels: the wikis of the workspace it is of,
 * one tree of their pages, with those that are closed under Closed
 * (`views/wikitree.tsx`).
 */
function TopicsSide() {
  const text = typedIn('topics');
  const found = topicsFound(text);
  return (
    <nav class="sidebar" aria-label="Pages">
      <div class="brand" onMouseDown={grab}>
        <span>Pages</span>
        <span class="brand-acts">
          <StreamLost />
          <FoldAll of="topics" />
          <GraphButton />
          <NewWikiButton />
          <SideFold class="ghost icon side-fold" />
        </span>
      </div>
      <PanelSeek panel="topics" />
      <div class="nav">
        <WikiTree found={found} text={text} />
      </div>
      <WikiAsked />
      {/* Which workspace the panel is of: the same choice as under the other panels that list by workspace (`chosen.tsx`). */}
      <SpaceFoot />
    </nav>
  );
}

/**
 * The side panel for what there is to work on, in two parts that are
 * not of a kind. The factory is the whole installation: what is running on
 * it, what has happened and how it is doing, across every project (each of
 * those views can be narrowed to one). The projects are what is worked
 * on, each with what runs in it under it (its Blueprints).
 */
function ResourcesSide() {
  // What is typed in the box narrows everything listed here, to what the panel has read (`panelseek.tsx`).
  const text = typedIn('resources');
  const { found, any } = resourcesFound(text);
  const searching = found !== null;
  const some = (...ids: string[]) => ids.some((id) => shows(found, id));
  const projectsShown = listedIn(projects.value, workspaces.value, held.value).some((project) => shows(found, ofProject.project(project.id)));
  return (
    <nav class="sidebar" aria-label="Resources">
      <div class="brand" onMouseDown={grab}>
        <span>Resources</span>
        <span class="brand-acts">
          <FoldAll />
          <SideFold class="ghost icon side-fold" />
        </span>
      </div>
      <PanelSeek panel="resources" />
      {/* Its lines are gone through by keys as a tree's are (`treekeys.ts`). */}
      <div class="nav" {...overPanel}>
        <Sought.Provider value={found}>
          {/* What whoever is signed in keeps to hand: what they pinned, and what they lately opened. Neither is drawn while it is empty. */}
          <Lately />
          {/* Each part folds, as everything under it does, and starts folded (`folds.ts`); what was typed in the box holds open a part it finds something in.
              The parts stand in the order of `SECTIONS`: what is kept to hand, the projects that are worked on, and the factory's. */}
          {(!searching || projectsShown) && (
            <Section
              at={SECTIONS.projects}
              label="Projects"
              held={searching}
              act={
                <>
                  {/* A folder of the workspace's own tree (card 865, G3), where the panel is of one and its reader may arrange it. */}
                  {held.value.kind === 'space' && covers(me.value?.principal.scopes ?? [], 'projects:write') && (
                    <button class="ghost icon" aria-label="New folder" title="New folder in this workspace" onClick={() => (newFolderFor.value = held.value.kind === 'space' ? held.value.id : null)}>
                      {signs.folder()}
                    </button>
                  )}
                  <button class="ghost icon" aria-label="New project" title="New project" onClick={() => (asking.value = 'project')}>
                    +
                  </button>
                </>
              }
            >
              {/* Those of the workspace the panel is of, where there is any; and all of them, as they always were, where there is none. */}
              <ProjectsListed tree={(project, more, inside) => (shows(found, ofProject.project(project.id)) ? <ProjectTree key={project.id} project={project} more={more} inside={inside} /> : null)} />
              {projects.value.length === 0 && !searching && (
                <p class="faint" style="padding:2px 8px;font-size:calc(12px * var(--size))">
                  Projects appear here. Ask an agent to set one up, or add one with +.
                </p>
              )}
            </Section>
          )}
          {some(FACTORY.activity, FACTORY.metrics, FACTORY.api, FACTORY.extensions, ofMembers.part, FACTORY.trash) && (
            <Section at={SECTIONS.factory} label="Factory" held={searching}>
              {/* Drawn as a project's lines are, a mark where theirs are, and the toggle's room kept: nothing is in them. */}
              {/* Each unfolds to its page's parts, as Members to who is in it (`factoryparts.tsx`). */}
              {some(FACTORY.activity) && <ActivityLine />}
              {some(FACTORY.metrics) && <MetricsLine />}
              {/* Every route of the factory's own API, each tried from there: anybody signed in may read them. */}
              {some(FACTORY.api) && <ApiLine />}
              {/* Everybody here and the agents of the workspace: the name opens the Members page, the people and the agents a tab
                  each (`members.tsx`); the arrow lists them, each pressed for what can be done with them (`direct.tsx`). */}
              <MembersFold found={found} />
              {/* The extensions this workspace uses, each its page; pressed, the Extensions panel (card 1080). */}
              {some(FACTORY.extensions) && <ExtensionsLine />}
              {/* What was deleted, to be given back: the factory's, whatever workspace the panel is of. */}
              {some(FACTORY.trash) && <TrashLine />}
            </Section>
          )}
          {!any && <NothingFound text={text} files />}
        </Sought.Provider>
      </div>
      {/* What a library's page in a project's tree asks (its title, as a page is made under it), as the Pages panel draws it. */}
      <WikiAsked />
      {/* Which workspace the panel is of, where the factory has any: the same choice under Channels and under Resources (`chosen.tsx`). */}
      <SpaceFoot />
    </nav>
  );
}

function Ask({ onClose }: { onClose: () => void }) {
  const [name, setName] = useState('');
  // The workspace it is to be in: the one the lists are held to, so that what is added while looking at a workspace
  // is not added out of sight. Unsaid (the workspaces are not read yet), the daemon puts it in the usual one.
  const [space, setSpace] = useState(() => (held.value.kind === 'space' ? held.value.id : ''));
  // A channel may be private: read by whoever is in it and nobody else. And then, said under it, hold its agents to itself.
  const [kept, setKept] = useState(false);
  const [alone, setAlone] = useState(false);
  // The group a channel is to go in, where it is made from a group's menu: as it was when the dialog opened.
  const [into] = useState(() => madeInto.peek());
  const intoName = into ? (grouping.value.groups.find((group) => group.id === into)?.name ?? null) : null;
  // The project it belongs to, where it is made from that project's group's menu (`forProjectChannels`): no workspace to choose.
  const [of] = useState(() => projects.peek().find((one) => one.id === madeFor.peek()) ?? null);
  const input = useFocus<HTMLInputElement>();
  const submit = async (event: Event) => {
    event.preventDefault();
    const channel = await attempt(() => (of ? api.createChannel(name, of.id, undefined, kept, kept && alone) : api.createChannel(name, undefined, space || undefined, kept, kept && alone)));
    // Made from a group's menu, it goes in that group, and is then opened as any is.
    if (channel && into) putMade(channel, into, space);
    if (channel) openTab({ kind: 'channel', id: channel.id });
    onClose();
  };
  return (
    <Modal onClose={onClose}>
      <h2>New channel</h2>
      <form class="stack" onSubmit={submit}>
        {/* Where it is to be comes first, and is filled already with the workspace showing: the caret begins in the name under it. */}
        {of ? <p class="faint" style="margin:0">It belongs to {of.name}.</p> : <SpaceChoice value={space} onChange={setSpace} />}
        <label>
          Name
          <input ref={input} required value={name} placeholder="general" onInput={(event) => setName(event.currentTarget.value)} />
        </label>
        <PrivateChoice kept={kept} alone={alone} onKept={setKept} onAlone={setAlone} />
        {intoName && <p class="faint" style="margin:0;font-size:calc(12px * var(--size))">It goes in {intoName}, a group of your own.</p>}
        <div class="row" style="justify-content:flex-end">
          <button type="button" onClick={onClose}>
            Cancel
          </button>
          <button class="primary" type="submit">
            Create
          </button>
        </div>
      </form>
    </Modal>
  );
}
