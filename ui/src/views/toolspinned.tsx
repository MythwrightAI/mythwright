// A tab pinned to a channel's Tools panel: its tab in the panel's row, and
// what it shows under it. A page is drawn there as its own tab draws it
// (`drawtab.ts`), a board in the compact form the panel's Board tab has;
// one that needs the room of a tab (a design's canvas, a repository's
// history) says so, and opens in one.
//
// One the channel pinned for everybody is marked quietly as the channel's,
// says who pinned it, and is hidden by its × for the reader alone (brought
// back from the +); its managers unpin it for everybody. One the reader
// pinned is unpinned by its ×. Each tab's own menu (pressed with the other
// button, or the menu key) says the same.

import type { ComponentChildren } from 'preact';
import { useEffect } from 'preact/hooks';
import type { Channel } from '../api.ts';
import { hashed } from '../kept.ts';
import type { PanelTab, Pinned } from '../pinned.ts';
import { drawnInPanel, pinKey } from '../pinned.ts';
import { openTab } from '../store.ts';
import type { Tab } from '../tab.ts';
import { hideForMe, managesPins, pinForEveryone, unpinForEveryone, unpinForMe } from '../toolspins.ts';
import { opensMenu } from '../viewmenu.ts';
import { showView } from '../viewshown.ts';
import { pageOf, titleOfTab } from './drawtab.ts';
import { offer } from './rowmenu.tsx';
import type { Offered } from './rowmenu.tsx';
import { signs } from './signs.tsx';

type Pin = Exclude<PanelTab, { kind: 'own' } | { kind: 'messages' }>;

const shows = (entry: Pin): Pinned => (entry.kind === 'everyone' ? entry.pin.tab : entry.tab);

/** The tab without the view it shows, as the workbench knows it; the view is shown as the table's for the reader. */
function asTab(tab: Pinned): Tab {
  const { view: _, ...rest } = tab;
  return rest as Tab;
}

/** Shows the view a pinned table or board shows, as the reader's view of it. */
function showsView(tab: Pinned): void {
  if (!tab.view) return;
  if (tab.kind === 'board') showView(tab.project, 'board', tab.view);
  else if (tab.kind === 'table' || tab.kind === 'library' || tab.kind === 'mockups') showView(tab.project, tab.name, tab.view);
}

/** Opens what a pinned tab shows in a tab of its own. */
function openApart(tab: Pinned): void {
  showsView(tab);
  openTab(asTab(tab));
}

/** What a pinned tab is called: its page's name, and the view it shows. */
export function pinTitle(tab: Pinned): string {
  const title = titleOfTab(asTab(tab)).title;
  return tab.view ? `${title}: ${tab.view}` : title;
}

/** Who pinned one of the channel's, in the words its mark says. */
const whose = (channel: Channel, entry: Pin) => (entry.kind === 'everyone' ? `Pinned for everyone in ${hashed(channel)} by ${entry.pin.by_name}` : '');

/** What a pinned tab's own menu offers. */
function menuOf(channel: Channel, entry: Pin): Offered[] {
  const tab = shows(entry);
  const manages = managesPins(channel);
  const lines: Offered[] = [{ label: 'Open in a tab', mark: signs.openOut(14), act: () => openApart(tab) }];
  if (entry.kind === 'mine') {
    if (manages)
      lines.push({
        label: `Pin for everyone in ${hashed(channel)}`,
        mark: signs.pin(),
        act: () => void pinForEveryone(channel.id, tab).then((done) => (done ? unpinForMe(channel.id, tab) : undefined)),
      });
    lines.push({ label: 'Unpin', mark: signs.cross(), apart: true, act: () => void unpinForMe(channel.id, tab) });
  } else {
    lines.push({ label: 'Hide for me', mark: signs.cross(), apart: true, act: () => void hideForMe(channel.id, tab) });
    if (manages) lines.push({ label: 'Unpin for everyone', mark: signs.bin(), look: 'grave', act: () => void unpinForEveryone(channel.id, tab) });
  }
  return lines;
}

interface TabProps {
  channel: Channel;
  entry: Pin;
  selected: boolean;
  onSelect: () => void;
}

/** A pinned tab in the panel's row of tabs. */
export function PinnedTab({ channel, entry, selected, onSelect }: TabProps) {
  const tab = shows(entry);
  const title = pinTitle(tab);
  const mark = titleOfTab(asTab(tab)).glyph;
  const everyone = entry.kind === 'everyone';
  const menu = (at: { x: number; y: number }, from: HTMLElement) => offer(at, menuOf(channel, entry), { from, label: `${title}: tab` });
  return (
    <button
      role="tab"
      class="view-tab context-pinned-tab"
      data-pin={entry.kind}
      data-key={pinKey(tab)}
      aria-selected={selected}
      title={everyone ? `${title}. ${whose(channel, entry)}` : `${title}. Pinned for you`}
      onClick={onSelect}
      onContextMenu={(event) => {
        event.preventDefault();
        menu({ x: event.clientX, y: event.clientY }, event.currentTarget);
      }}
      aria-keyshortcuts="Delete"
      onKeyDown={(event) => {
        // Delete does what its cross does, for whoever has no pointer.
        if (event.key === 'Delete') {
          event.preventDefault();
          void (everyone ? hideForMe(channel.id, tab) : unpinForMe(channel.id, tab));
          return;
        }
        if (!opensMenu(event)) return;
        event.preventDefault();
        const box = event.currentTarget.getBoundingClientRect();
        menu({ x: box.left, y: box.bottom + 4 }, event.currentTarget);
      }}
    >
      <span class="faint context-pinned-mark" aria-hidden="true">
        {mark}
      </span>
      {title}
      {everyone && (
        <span class="context-everyone" role="img" aria-label="Pinned for everyone" title={whose(channel, entry)}>
          {signs.pin(true)}
        </span>
      )}
      <span
        class="context-drop"
        role="button"
        aria-label={everyone ? `Hide the ${title} tab` : `Unpin the ${title} tab`}
        title={everyone ? 'Hide it for yourself (Delete). It can be brought back with the +.' : 'Unpin it (Delete). It can be pinned again with the +.'}
        onClick={(event) => {
          event.stopPropagation();
          void (everyone ? hideForMe(channel.id, tab) : unpinForMe(channel.id, tab));
        }}
      >
        ×
      </span>
    </button>
  );
}

interface BodyProps {
  channel: Channel;
  entry: Pin;
  /** The compact board the panel's Board tab draws, of a project. */
  board: (project: string) => ComponentChildren;
}

/** What a pinned tab shows, under the panel's row of tabs. */
export function PinnedBody({ channel, entry, board }: BodyProps) {
  const tab = shows(entry);
  const key = pinKey(tab);
  const title = pinTitle(tab);
  useEffect(() => showsView(tab), [key]);
  const manages = managesPins(channel);
  const drawn = drawnInPanel(tab);
  return (
    <div class="context-pinned" data-pin={entry.kind} data-key={key}>
      {/* Its page says what it is called: over it, only whose it is and the way to open it in a tab. */}
      <div class="row context-pinned-head">
        {entry.kind === 'everyone' ? (
          <span class="faint context-pinned-whose">
            <span class="truncate" title={whose(channel, entry)}>
              {whose(channel, entry)}.
            </span>
            {manages && (
              <button type="button" class="ghost link" onClick={() => void unpinForEveryone(channel.id, tab)}>
                Unpin for everyone
              </button>
            )}
          </span>
        ) : (
          <span class="faint context-pinned-whose truncate">Pinned for you</span>
        )}
        <span class="grow" />
        <button type="button" class="ghost icon" aria-label="Open in a tab" title={`Open ${title} in a tab of its own`} onClick={() => openApart(tab)}>
          {signs.openOut(15)}
        </button>
      </div>
      {!drawn ? (
        <p class="faint">
          {title} needs the room of a tab, and opens in one.{' '}
          <button type="button" class="ghost link" onClick={() => openApart(tab)}>
            Open it in a tab
          </button>
        </p>
      ) : tab.kind === 'board' ? (
        <div class="context-pinned-board">{board(tab.project)}</div>
      ) : (
        <div class="context-pinned-page">{pageOf(asTab(tab))}</div>
      )}
    </div>
  );
}
