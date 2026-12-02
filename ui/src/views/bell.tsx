// The bell at the top right: in the desktop window at the end of the row
// of tabs that reaches the window's right, after Split and before the
// window's own buttons; in a browser at the end of the bar over what is
// shown. An orange dot on it (`--unread`, the one orange the owner wants,
// card 760) says that something waits unread on it, with no number (the
// log's head says how many); with none waiting there, a grey dot says that
// something waits in a channel of another workspace.
//
// Pressed, it drops a log down under itself (`Log`): what happened that
// whoever is signed in may want to know of, the latest first, a window at
// a time (their bell, `noticed.ts`), and a line for each other workspace
// where something waits unread, after a line that leads to what they saved
// (`savedside.tsx`). Not their inbox, which keeps what waits on
// them. Opening it takes nobody anywhere. A line pressed opens what it is
// of (`openNotice`: a card, a row, a page, a run, a project's
// environments; a line of something said or followed as the inbox's line
// does), has been read, and puts the log away; Mark all read reads every
// line; Show more reads the next window; Open the inbox at its foot shows
// the box in the side panel, and Choose what rings shows Settings at its
// Notifications.
//
// The log lies over the page on the page's body, placed by the bell's box
// (`placed` in `bell.ts`), so nothing that holds the bell clips it, and it
// pushes nothing about. It takes the keyboard as it opens: the arrows go
// between its lines, Home and End to either end, Enter opens one, Escape
// puts it away and gives the keyboard back to what had it; a press outside
// it puts it away too. It is the command `notifications.show` (`commandspecs.ts`).

import type { RefObject } from 'preact';
import { createPortal } from 'preact/compat';
import { useEffect, useLayoutEffect, useRef, useState } from 'preact/hooks';
import { bellCalled, bellOpen, elsewhereSays, happened, listedOf, placed, stepTo } from '../bell.ts';
import { elsewhere, hold, outOfSight } from '../chosen.ts';
import { fromOf, headSays, heldStill, lineCalled, wordsOf } from '../inbox.ts';
import type { Line } from '../inbox.ts';
import { inbox, readsInbox } from '../inboxed.ts';
import { moreNotices, moreOfNotices, notices, noticesApi, opensNotice, readNotices, ringing } from '../noticed.ts';
import { attempt, openTab, settingsPart, showCard, showSide } from '../store.ts';
import { tabRound } from '../ui.tsx';
import { ago, classes, when } from '../util.ts';
import { openLine } from './inbox.tsx';
import { openRow } from './records.tsx';
import { signs } from './signs.tsx';
import { BellSaved } from './savedside.tsx';

/** What had the keyboard as the log opened, to be given it back as the log is put away by keys. */
let before: HTMLElement | null = null;

/** Drops the log down, or puts it away where it is down. */
export function toggleBell(from?: HTMLElement): boolean {
  if (!readsInbox()) return false;
  if (bellOpen.peek()) return (putAway(true), true);
  before = from ?? (document.activeElement instanceof HTMLElement ? document.activeElement : null);
  bellOpen.value = true;
  // What is shown is the bell as it was last read and followed since; a reading that failed while the page could not ask is not.
  void readNotices();
  return true;
}

/** Puts the log away; `back`, with the keyboard given back to what had it before (the bell, where that is gone). */
function putAway(back: boolean): void {
  if (!bellOpen.peek()) return;
  bellOpen.value = false;
  if (!back) return;
  const to = before?.isConnected ? before : document.querySelector<HTMLElement>('.bell');
  before = null;
  to?.focus();
}

/** The bell: what waits, said on it, and the log it drops down. Not drawn for whoever has no inbox, since it would list nothing. */
export function Bell() {
  const button = useRef<HTMLButtonElement>(null);
  if (!readsInbox()) return null;
  const unread = ringing.value;
  const away = outOfSight.value;
  const open = bellOpen.value;
  const called = bellCalled(unread, away);
  return (
    <>
      <button
        ref={button}
        class={classes('ghost icon bell', open && 'bell-open')}
        aria-label={called}
        title={called}
        aria-haspopup="dialog"
        aria-expanded={open}
        // Pressed by the pointer, the keyboard is given back to the bell as the log is put away.
        onClick={() => toggleBell(button.current ?? undefined)}
      >
        {signs.bell(open)}
        {/* An orange dot over the bell's corner while anything waits unread on it, and no number: nothing in the row moves as one comes. */}
        {unread > 0 && <span class="bell-unread" aria-hidden="true" />}
        {unread <= 0 && away > 0 && <span class="bell-dot" aria-hidden="true" />}
      </button>
      {open && createPortal(<Log bell={button} />, document.body)}
    </>
  );
}

/** Where the log is, as the bell's box and the window's size put it. */
function usePlace(bell: RefObject<HTMLButtonElement | null>): ReturnType<typeof placed> | null {
  const [place, setPlace] = useState<ReturnType<typeof placed> | null>(null);
  useLayoutEffect(() => {
    const put = () => {
      const box = bell.current?.getBoundingClientRect();
      if (!box || box.width === 0) return putAway(false);
      const next = placed(box, window.innerWidth, window.innerHeight);
      setPlace((was) => (was && JSON.stringify(was) === JSON.stringify(next) ? was : next));
    };
    put();
    window.addEventListener('resize', put);
    return () => window.removeEventListener('resize', put);
  }, []);
  return place;
}

/** The log dropped down under the bell. */
function Log({ bell }: { bell: RefObject<HTMLButtonElement | null> }) {
  const box = useRef<HTMLDivElement>(null);
  const place = usePlace(bell);
  // While the pointer is on the list it holds still, as the inbox's does: a line told then would push what is under it down.
  const was = useRef<string[] | null>(null);
  const [pointed, setPointed] = useState(false);
  const all = listedOf(notices.value);
  if (!pointed) was.current = null;
  else was.current ??= all.map((line) => line.id);
  const held = was.current ? heldStill(was.current, all) : { lines: all, kept: 0 };
  const others = elsewhere.value;
  const unread = ringing.value;

  // A press anywhere but on the log or the bell puts it away, and the press goes on to what it was on.
  useEffect(() => {
    const pressed = (event: PointerEvent) => {
      const at = event.target as Node | null;
      if (box.current?.contains(at) || bell.current?.contains(at)) return;
      putAway(false);
    };
    document.addEventListener('pointerdown', pressed, true);
    return () => document.removeEventListener('pointerdown', pressed, true);
  }, []);
  // It takes the keyboard as it opens: its first line, or itself where it lists nothing.
  useLayoutEffect(() => {
    if (!place) return;
    const first = box.current?.querySelector<HTMLElement>('.bell-line');
    (first ?? box.current)?.focus({ preventScroll: true });
  }, [place !== null]);

  const keyed = (event: KeyboardEvent) => {
    if (event.key === 'Escape') {
      event.preventDefault();
      event.stopPropagation();
      return putAway(true);
    }
    // Tab goes round inside it, as in every dialog here; Escape is the way out.
    if (event.key === 'Tab' && box.current) return tabRound(event, box.current);
    const lined = [...(box.current?.querySelectorAll<HTMLElement>('.bell-line') ?? [])];
    const to = stepTo(lined.length, lined.indexOf(document.activeElement as HTMLElement), event.key);
    if (to === null || event.altKey || event.ctrlKey || event.metaKey) return;
    event.preventDefault();
    event.stopPropagation();
    lined[to]!.focus();
    lined[to]!.scrollIntoView({ block: 'nearest' });
  };
  // The keyboard taken elsewhere (by Tab past its end, or a key that went to another pane) puts it away.
  const left = (event: FocusEvent) => {
    const to = event.relatedTarget as Node | null;
    if (to && !box.current?.contains(to) && !bell.current?.contains(to)) putAway(false);
  };

  if (!place) return null;
  return (
    <div
      ref={box}
      class="bell-log"
      role="dialog"
      aria-label="Notifications"
      tabIndex={-1}
      style={{ left: `${place.left}px`, top: `${place.top}px`, width: `${place.width}px`, maxHeight: `${place.maxHeight}px` }}
      onKeyDown={keyed}
      onFocusOut={left}
    >
      <div class="bell-head">
        <strong>Notifications</strong>
        <span class="bell-says faint truncate" role="status">
          {headSays(unread, held.kept)}
        </span>
        <button class="ghost bell-all" disabled={unread <= 0} onClick={() => void attempt(() => noticesApi.readAll())}>
          Mark all read
        </button>
      </div>
      <div class="bell-lines" onPointerEnter={(event) => event.pointerType === 'mouse' && setPointed(true)} onPointerLeave={() => setPointed(false)}>
        {others.map((where) => (
          <button
            key={where.id}
            class="bell-line bell-elsewhere"
            data-space={where.id}
            onClick={() => {
              hold({ kind: 'space', id: where.id });
              putAway(false);
            }}
          >
            <span class="bell-mark" aria-hidden="true">
              {signs.chat()}
            </span>
            <span class="bell-what truncate">{elsewhereSays(where)}</span>
            <span class="bell-go faint">Show it</span>
          </button>
        ))}
        {held.lines.map((line) => (
          <button
            key={line.id}
            class={classes('bell-line', line.read === null && 'unread')}
            data-line={line.id}
            aria-label={lineCalled(line)}
            title={when(line.raised)}
            onClick={() => {
              putAway(false);
              openNotice(line);
            }}
          >
            <span class="bell-mark" aria-hidden="true" />
            {line.kind === 'notice' ? (
              <span class="bell-what bell-said">{line.says}</span>
            ) : (
              <span class="bell-what truncate">
                <strong>{fromOf(line)}</strong> {happened(line)}
              </span>
            )}
            <span class="bell-when faint">{ago(line.raised)}</span>
            {line.kind !== 'notice' && <span class="bell-words">{wordsOf(line)}</span>}
          </button>
        ))}
        {moreNotices.value && (
          <button class="ghost link bell-more" onClick={() => void attempt(() => moreOfNotices())}>
            Show more
          </button>
        )}
        {held.lines.length === 0 && others.length === 0 && (
          <p class="bell-none faint">You’re all caught up. Messages that name you and news of the factory itself show up here; card moves, merges and pages you follow do too once you choose them.</p>
        )}
      </div>
      {/* What the reader saved of what was said: a line of its own over the foot, out of the arrows' way (`savedside.tsx`). */}
      <BellSaved onGo={() => putAway(false)} />
      <div class="bell-foot">
        <button
          class="ghost link bell-choose"
          onClick={() => {
            putAway(false);
            settingsPart.value = 'notices';
            openTab({ kind: 'settings' });
          }}
        >
          Choose what rings
        </button>
        <button
          class="ghost link bell-inbox"
          onClick={() => {
            putAway(false);
            showSide('inbox', false);
          }}
        >
          Open the inbox
        </button>
      </div>
    </div>
  );
}

/** Opens what a line of the bell is of, and says it was read: a notice by what it is about, any other line as the inbox opens it. */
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
