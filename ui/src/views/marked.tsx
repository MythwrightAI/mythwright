// A message marked to come back to (card 707): saved by the reader for
// themselves, or pinned by a manager of its channel for everybody in it.
//
// What can be done with a message is in its actions (`MessageActs`), shown
// while it is pointed at or has the keyboard, and on a phone once it is
// touched: Reply in thread, Add reaction (an emoji, card 1168), Save (a bookmark, filled while it is saved;
// `savedmessages.ts`), for whoever manages the channel, Pin to the
// channel (filled while it is pinned), and for whoever may change a message
// that carries something, More actions: Remove from this message
// (`unattached.tsx`). The keys of a message (`message.*`
// in `commandspecs.ts`: r, s and p) press the same buttons.
//
// A channel's pinned messages are pins of the same list as its pinned tabs
// (`talk::pins`, kind `message`; `toolspins.ts`), read once and again as
// the daemon says they changed. They are listed as its Pinned: at its head
// (`PinnedHead`, a list dropped down under its button, `elsewhere.ts`) and in one tab of its
// Tools panel (`PinnedList`), each opening the message where it was said,
// in its thread where it was said in one, and unpinned there by a manager.
// A member sees them and cannot unpin. A pinned message says so over its
// words (`PinnedMark`).

import type { RefObject } from 'preact';
import { createPortal } from 'preact';
import { useEffect, useLayoutEffect, useRef, useState } from 'preact/hooks';
import type { Channel, Message } from '../api.ts';
import { placed, stepTo } from '../elsewhere.ts';
import { hashed } from '../kept.ts';
import { lineOf, pinnedCalled } from '../marking.ts';
import { isMessagePin, messageKey, messageTab } from '../pinned.ts';
import type { PublicPin } from '../pinned.ts';
import { savedIds, savedOnce, toggleSaved } from '../savedmessages.ts';
import { channels, openTab, toast } from '../store.ts';
import { managesPins, pinForEveryone, pinsOf, unpinForEveryone } from '../toolspins.ts';
import { tabRound } from '../ui.tsx';
import { classes, when } from '../util.ts';
import { showThread } from './threadopen.ts';
import { signs } from './signs.tsx';
import { TakeOffMenu } from './unattached.tsx';
import { EmojiButton, toggleOnMessage } from './reactions.tsx';

/** Opens a message where it was said: its channel at it, and the thread it was said in, where it was said in one. */
export function openMessage(message: Pick<Message, 'id' | 'channel' | 'thread'>): void {
  if (message.thread) showThread(message.channel, message.thread);
  openTab({ kind: 'channel', id: message.channel }, { message: message.id });
}

/** The messages `channel` pins for everybody in it, in the order they were pinned. */
export function pinnedMessages(channel: string): PublicPin[] {
  return pinsOf(channel).filter(isMessagePin);
}

/** Pins `message` to its channel for everybody in it, or unpins it, and says so. */
async function togglePinned(channel: Channel, message: string, pinned: boolean): Promise<void> {
  const tab = messageTab(message);
  if (pinned) {
    if (await unpinForEveryone(channel.id, tab)) toast(`Unpinned from ${hashed(channel)}.`);
  } else if (await pinForEveryone(channel.id, tab)) toast(`Pinned to ${hashed(channel)} for everyone in it.`);
}


const THREAD = (
  <svg width="16" height="16" viewBox="0 0 16 16" aria-hidden="true">
    <path d="M2.5 3.5h11v7H8.2L5 13.2v-2.7H2.5z" fill="none" stroke="currentColor" stroke-width="1.3" stroke-linejoin="round" />
    <path d="M5.5 6.2h5M5.5 8.2h3" fill="none" stroke="currentColor" stroke-width="1.3" stroke-linecap="round" />
  </svg>
);

/**
 * What can be done with a message: Reply in thread (where `onThread` is, and nothing is said under it yet), Save, and Pin
 * to the channel for whoever manages it. Each says what it does, and Save and Pin whether they are on.
 */
export function MessageActs(props: { message: Message; continued?: boolean; onThread?: () => void; used?: () => void }) {
  const { message, onThread } = props;
  savedOnce();
  const channel = channels.value.find((one) => one.id === message.channel);
  const saved = savedIds.value.has(message.id);
  const pins = channel ? pinnedMessages(channel.id) : [];
  const pinned = pins.some((pin) => pin.key === messageKey(message.id));
  // A manager pins and unpins; nothing is pinned to an archived channel.
  const mayPin = !!channel && !channel.archived && managesPins(channel);
  const done = (work: () => void) => () => {
    // What a touch brought up has been used: it is not still there afterwards.
    props.used?.();
    work();
  };
  return (
    <span class={classes('message-actions', props.continued && 'unnamed')}>
      {onThread && (message.replies ?? 0) === 0 && (
        <button class="ghost icon" data-act="thread" aria-label="Reply in thread" title="Reply in thread (r)" onClick={done(onThread)}>
          {THREAD}
        </button>
      )}
      <EmojiButton label="Add reaction" act="react" onChoose={(emoji) => void toggleOnMessage(message, emoji, true)} />
      <button
        class={classes('ghost icon', saved && 'on')}
        data-act="save"
        aria-pressed={saved}
        aria-label={saved ? 'Remove from saved' : 'Save for later'}
        title={saved ? 'Remove from saved (s)' : 'Save for later (s): listed under Saved in your inbox'}
        onClick={done(() => void toggleSaved(message.id))}
      >
        {signs.bookmark(saved)}
      </button>
      {mayPin && channel && (
        <button
          class={classes('ghost icon', pinned && 'on')}
          data-act="pin"
          aria-pressed={pinned}
          aria-label={pinned ? `Unpin from ${hashed(channel)}` : `Pin to ${hashed(channel)}`}
          title={pinned ? `Unpin from ${hashed(channel)} (p)` : `Pin to ${hashed(channel)} for everyone in it (p)`}
          onClick={done(() => void togglePinned(channel, message.id, pinned))}
        >
          {signs.pin(pinned)}
        </button>
      )}
      <TakeOffMenu message={message} used={props.used} />
    </span>
  );
}

/** Over a pinned message's words: that it is pinned, and by whom. */
export function PinnedMark({ message }: { message: Message }) {
  const pin = pinnedMessages(message.channel).find((one) => one.key === messageKey(message.id));
  if (!pin) return null;
  return (
    <div class="pinned-mark faint" title={`Pinned for everyone in this channel by ${pin.by_name}, ${when(pin.added)}`}>
      {signs.pin(true)} Pinned by {pin.by_name}
    </div>
  );
}

/** The messages a channel pins, each opening where it was said; a manager unpins one from here. */
export function PinnedList({ channel, pins, onOpen }: { channel: Channel; pins: PublicPin[]; onOpen?: () => void }) {
  const manages = !channel.archived && managesPins(channel);
  const shown = pins.filter((pin) => pin.message);
  return (
    <div class="pinned-list" role="list" aria-label={`Pinned in ${hashed(channel)}`}>
      {shown.map((pin) => {
        const message = pin.message!;
        return (
          <div key={pin.key} class="pinned-line" role="listitem" data-message={message.id}>
            <button
              class="pinned-open"
              title="Open it where it was said"
              onClick={() => {
                onOpen?.();
                openMessage(message);
              }}
            >
              <span class="pinned-who">
                <strong>{message.author_name}</strong>
                <span class="faint">{when(message.created)}</span>
                {message.thread && <span class="faint">in a thread</span>}
              </span>
              <span class="pinned-words">{lineOf(message)}</span>
              <span class="pinned-by faint">Pinned by {pin.by_name}</span>
            </button>
            {manages && (
              <button class="ghost icon pinned-unpin" aria-label="Unpin" title={`Unpin from ${hashed(channel)} for everyone in it`} onClick={() => void togglePinned(channel, message.id, true)}>
                {signs.pin(true)}
              </button>
            )}
          </div>
        );
      })}
      {shown.length === 0 && <p class="faint pinned-none">Nothing is pinned here that you may read.</p>}
    </div>
  );
}

/** At a channel's head while it pins any message: how many, and pressed, the list dropped down under it. */
export function PinnedHead({ channel }: { channel: Channel }) {
  const button = useRef<HTMLButtonElement>(null);
  const [open, setOpen] = useState(false);
  const pins = pinnedMessages(channel.id);
  if (pins.length === 0) return null;
  const called = pinnedCalled(pins.length);
  return (
    <>
      <button ref={button} class={classes('ghost pinned-head', open && 'on')} aria-label={called} title={called} aria-haspopup="dialog" aria-expanded={open} onClick={() => setOpen(!open)}>
        {signs.pin()}
        <span>{pins.length}</span>
      </button>
      {open && createPortal(<PinnedDrop channel={channel} pins={pins} at={button} onAway={(back) => (setOpen(false), back && button.current?.focus())} />, document.body)}
    </>
  );
}

/** The list dropped down under the head's button: it takes the keyboard, arrows between its lines, Escape or a press outside puts it away. */
function PinnedDrop({ channel, pins, at, onAway }: { channel: Channel; pins: PublicPin[]; at: RefObject<HTMLButtonElement | null>; onAway: (back: boolean) => void }) {
  const box = useRef<HTMLDivElement>(null);
  const [place, setPlace] = useState<ReturnType<typeof placed> | null>(null);
  useLayoutEffect(() => {
    const put = () => {
      const was = at.current?.getBoundingClientRect();
      if (!was || was.width === 0) return onAway(false);
      setPlace(placed(was, window.innerWidth, window.innerHeight));
    };
    put();
    window.addEventListener('resize', put);
    return () => window.removeEventListener('resize', put);
  }, []);
  useEffect(() => {
    const pressed = (event: PointerEvent) => {
      const on = event.target as Node | null;
      if (!box.current?.contains(on) && !at.current?.contains(on)) onAway(false);
    };
    document.addEventListener('pointerdown', pressed, true);
    return () => document.removeEventListener('pointerdown', pressed, true);
  }, []);
  useLayoutEffect(() => {
    if (place) (box.current?.querySelector<HTMLElement>('.pinned-open') ?? box.current)?.focus({ preventScroll: true });
  }, [place !== null]);
  if (!place) return null;
  const keyed = (event: KeyboardEvent) => {
    if (event.key === 'Escape') {
      event.preventDefault();
      event.stopPropagation();
      return onAway(true);
    }
    if (event.key === 'Tab' && box.current) return tabRound(event, box.current);
    const lines = [...(box.current?.querySelectorAll<HTMLElement>('.pinned-open') ?? [])];
    const to = stepTo(lines.length, lines.indexOf(document.activeElement as HTMLElement), event.key);
    if (to === null || event.altKey || event.ctrlKey || event.metaKey) return;
    event.preventDefault();
    event.stopPropagation();
    lines[to]!.focus();
  };
  return (
    <div
      ref={box}
      class="pinned-drop bell-log"
      role="dialog"
      aria-label={`Pinned in ${hashed(channel)}`}
      tabIndex={-1}
      style={{ left: `${place.left}px`, top: `${place.top}px`, width: `${place.width}px`, maxHeight: `${place.maxHeight}px` }}
      onKeyDown={keyed}
    >
      <div class="bell-head">
        <strong>Pinned</strong>
        <span class="bell-says faint truncate">in {hashed(channel)}</span>
      </div>
      <div class="bell-lines">
        <PinnedList channel={channel} pins={pins} onOpen={() => onAway(false)} />
      </div>
    </div>
  );
}
