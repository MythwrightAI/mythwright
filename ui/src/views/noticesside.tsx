// The notifications of whoever is signed in, a part of the inbox (card
// 1255; the bell at the top right was taken away, as a web app with no bar
// over its pages has nowhere for it, and Notion keeps them in its inbox).
// A line at the head of the inbox leads to them (`NoticesEntry`), with an
// orange dot while any waits unread (`--unread`, the dot the bell had), and
// they are listed in the inbox's panel in place of the box, as Saved is,
// its head leading back.
//
// What it lists is the bell's shelf (`noticed.ts`): news, one short line
// each, the latest first, a window at a time, and a line for each other
// workspace where something waits unread in a channel, which shows it. Not
// the box's lines again: the inbox keeps what waits on them, and nothing is
// in both. A line pressed opens what it is of (`openNotice`: a card, a row,
// a page, a run, a project's environments; a line of something said or
// followed as the inbox's line does) and has been read; Mark all read reads
// every line; Show more reads the next window; Choose what rings shows
// System at its Notifications. The arrows, Home and End go between the
// lines. `notifications.show` (Alt, Shift and N) shows it, and puts it away
// where it shows.

import { effect, signal } from '@preact/signals';
import { useEffect, useRef, useState } from 'preact/hooks';
import { elsewhereSays, happened, listedOf, stepTo } from '../bell.ts';
import { elsewhere, hold } from '../chosen.ts';
import { fromOf, headSays, heldStill, lineCalled, wordsOf } from '../inbox.ts';
import type { Line } from '../inbox.ts';
import { inbox, readsInbox } from '../inboxed.ts';
import { moreNotices, moreOfNotices, notices, noticesApi, opensNotice, readNotices, ringing } from '../noticed.ts';
import { savedOpen } from '../savedmessages.ts';
import { showSettings } from '../settingsshown.ts';
import { attempt, openTab, showCard, showSide, side } from '../store.ts';
import { grab } from '../titlebar.tsx';
import { SideFold } from '../ui.tsx';
import { ago, classes, when } from '../util.ts';
import { SpaceFoot } from './chosen.tsx';
import { openLine } from './inbox.tsx';
import { openRow } from './records.tsx';
import { signs } from './signs.tsx';

/** Whether the inbox's panel shows the notifications in place of the box. */
export const noticesOpen = signal(false);
// They are a place inside the inbox's panel: the panel showing anything else, the inbox shown again is the box, as the
// rail's Inbox says. Asked for while another panel shows, they are what it shows (`showNotices` sets this first).
effect(() => {
  if (side.value !== 'inbox') noticesOpen.value = false;
});

/**
 * Shows the notifications in the inbox's panel; where they show already, puts the panel away, as the rail's places do.
 * Whether there was a box to show them in.
 */
export function showNotices(): boolean {
  if (!readsInbox()) return false;
  if (side.peek() === 'inbox' && noticesOpen.peek()) return (showSide('inbox'), true);
  savedOpen.value = false;
  noticesOpen.value = true;
  showSide('inbox', false);
  return true;
}

/** At the head of the inbox: the way to the notifications, with the orange dot while any waits unread. */
export function NoticesEntry() {
  const unread = ringing.value;
  return (
    <button
      class="nav-item notices-entry"
      aria-label={unread > 0 ? 'Notifications, unread' : 'Notifications'}
      title="News: what names you, what you follow, and the factory's own"
      onClick={() => {
        savedOpen.value = false;
        noticesOpen.value = true;
      }}
    >
      <span class="glyph">{signs.bell(false)}</span>
      <span class="truncate grow">Notifications</span>
      {unread > 0 && <span class="inbox-dot rings" aria-hidden="true" />}
    </button>
  );
}

/** The inbox's panel showing the notifications: its head with the way back to the box, the lines, and the foot every side panel has. */
export function NoticesSide() {
  const list = useRef<HTMLDivElement>(null);
  // While the pointer is on the list it holds still, as the box's does: a line told then would push what is under it down.
  const was = useRef<string[] | null>(null);
  const [pointed, setPointed] = useState(false);
  // What is listed is the shelf as it was last read and followed since: read once more as it is shown.
  useEffect(() => void readNotices(), []);
  const all = listedOf(notices.value);
  if (!pointed) was.current = null;
  else was.current ??= all.map((line) => line.id);
  const held = was.current ? heldStill(was.current, all) : { lines: all, kept: 0 };
  const others = elsewhere.value;
  const unread = ringing.value;
  const keyed = (event: KeyboardEvent) => {
    const lined = [...(list.current?.querySelectorAll<HTMLElement>('.notice-line') ?? [])];
    const to = stepTo(lined.length, lined.indexOf(document.activeElement as HTMLElement), event.key);
    if (to === null || event.altKey || event.ctrlKey || event.metaKey) return;
    event.preventDefault();
    event.stopPropagation();
    lined[to]!.focus();
    lined[to]!.scrollIntoView({ block: 'nearest' });
  };
  return (
    <nav class="sidebar inbox-side notices-side" aria-label="Notifications">
      <div class="brand" onMouseDown={grab}>
        <span class="brand-back">
          <button class="ghost icon notices-back" aria-label="Back to the inbox" title="Back to the inbox" onClick={() => (noticesOpen.value = false)}>
            ‹
          </button>
          Notifications
        </span>
        <span class="brand-acts">
          <SideFold class="ghost icon side-fold" />
        </span>
      </div>
      {/* Always there, at one height: what waits, what came while the list was held still, and reading all of it. */}
      <div class="inbox-head">
        <span class="inbox-says truncate" role="status">
          {headSays(unread, held.kept)}
        </span>
        <button class="ghost inbox-all notices-all" disabled={unread <= 0} onClick={() => void attempt(() => noticesApi.readAll())}>
          <span class="truncate">Mark all read</span>
        </button>
      </div>
      <div
        ref={list}
        class="inbox-lines notices-lines"
        onKeyDown={keyed}
        onPointerEnter={(event) => event.pointerType === 'mouse' && setPointed(true)}
        onPointerLeave={() => setPointed(false)}
      >
        {others.map((where) => (
          <button key={where.id} class="notice-line notice-elsewhere" data-space={where.id} onClick={() => hold({ kind: 'space', id: where.id })}>
            <span class="notice-mark" aria-hidden="true">
              {signs.chat()}
            </span>
            <span class="notice-what truncate">{elsewhereSays(where)}</span>
            <span class="notice-go faint">Show it</span>
          </button>
        ))}
        {held.lines.map((line) => (
          <button key={line.id} class={classes('notice-line', line.read === null && 'unread')} data-line={line.id} aria-label={lineCalled(line)} title={when(line.raised)} onClick={() => openNotice(line)}>
            <span class="notice-mark" aria-hidden="true" />
            {line.kind === 'notice' ? (
              <span class="notice-what notice-said">{line.says}</span>
            ) : (
              <span class="notice-what truncate">
                <strong>{fromOf(line)}</strong> {happened(line)}
              </span>
            )}
            <span class="notice-when faint">{ago(line.raised)}</span>
            {line.kind !== 'notice' && <span class="notice-words">{wordsOf(line)}</span>}
          </button>
        ))}
        {moreNotices.value && (
          <button class="ghost link notices-more" onClick={() => void attempt(() => moreOfNotices())}>
            Show more
          </button>
        )}
        {held.lines.length === 0 && others.length === 0 && (
          <p class="inbox-none faint">You’re all caught up. Messages that name you and news of the factory itself show up here; card moves, merges and pages you follow do too once you choose them.</p>
        )}
      </div>
      <div class="notices-foot">
        <button class="ghost link notices-choose" onClick={() => showSettings('notifications')}>
          Choose what rings
        </button>
      </div>
      <SpaceFoot />
    </nav>
  );
}

/** Opens what a notification is of, and says it was read: a notice by what it is about, any other line as the inbox opens it. */
export function openNotice(line: Line): void {
  const to = opensNotice(line);
  if (!to) return openLine(line);
  if (line.read === null) void noticesApi.read(line.id).catch(() => undefined);
  switch (to.kind) {
    case 'card':
      return showCard(to.id, to.project);
    case 'record':
      void inbox.about(to.id).then(
        (row) => {
          openTab({ kind: 'table', project: row.project, name: row.collection });
          openRow(row.project, row.collection, row);
        },
        () => undefined,
      );
      return;
    case 'page':
      return openTab({ kind: 'topic', id: to.id });
    case 'run':
      return openTab({ kind: 'run', id: to.id });
    case 'project':
      return openTab({ kind: 'project', id: to.id });
    case 'environment':
      return openTab({ kind: 'environments', project: to.project });
    case 'channel':
      return openTab({ kind: 'channel', id: to.id });
    case 'releases':
      return openTab({ kind: 'releases' });
  }
}
