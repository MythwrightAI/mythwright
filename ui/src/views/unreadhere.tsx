// What the inbox says of the channels unread (card 1478). A line for each other workspace where something waits says
// how much, how much of it people and agents said and how much the factory's tools did, and Switch to it, which holds
// the side panel to that workspace and unfolds there the list of what is unread in its channels; the tools' share is
// read apart by Mark tools' read. That list, Unread in channels, is a part of the inbox's own: each channel where
// something waits, the one said in last first, with how many and the newest thing said there, which opens it.
// The plain values are `unreadkinds.ts`; what follows the stream is `unreadheard.ts`.

import { elsewhere, held, hold } from '../chosen.ts';
import { elsewhereSays } from '../elsewhere.ts';
import type { Elsewhere } from '../elsewhere.ts';
import { hashed } from '../kept.ts';
import { workspaces } from '../spaces.ts';
import { channels, openTab, projects, turn, turned, unread } from '../store.ts';
import { readTools, unreadAsked, waitingBy } from '../unreadheard.ts';
import { newestFirst, split, splitAll, splitSays } from '../unreadkinds.ts';
import { Twist } from '../ui.tsx';
import { holdsChannel } from '../workspaces.ts';
import type { Held } from '../workspaces.ts';
import { signs } from './signs.tsx';

/** Where the list is kept unfolded, as any fold of the panel's. */
const UNREAD = 'inbox:unread';

/** The channels of `of` that are listed, where something waits unread. */
const waitingIn = (of: Held) => channels.value.filter((one) => !one.archived && holdsChannel(of, one, workspaces.value, projects.value) && (unread.value[one.id] ?? 0) > 0);

/** A line of another workspace where something waits: what, split by who said it, Switch to it, and the tools' share read apart. */
export function ElsewhereLine({ where }: { where: Elsewhere }) {
  const ids = waitingIn({ kind: 'space', id: where.id }).map((one) => one.id);
  const parts = splitAll(ids, unread.value, waitingBy.value);
  const switchTo = () => {
    hold({ kind: 'space', id: where.id });
    unreadAsked.value = true;
    if (!turned.peek().has(UNREAD)) turn(UNREAD);
  };
  return (
    <div class="inbox-elsewhere" data-space={where.id}>
      <span class="inbox-elsewhere-mark" aria-hidden="true">
        {signs.chat()}
      </span>
      <span class="inbox-elsewhere-what">
        <span class="truncate inbox-elsewhere-count">{elsewhereSays(where)}</span>
        {parts.tools > 0 && <span class="faint inbox-elsewhere-split">{splitSays(parts)}</span>}
      </span>
      <span class="inbox-elsewhere-acts">
        <button type="button" class="ghost small inbox-elsewhere-go" onClick={switchTo}>
          Switch to {where.name}
        </button>
        {parts.tools > 0 && (
          <button type="button" class="ghost small inbox-elsewhere-tools" title={`Mark what the factory's tools said in ${where.name} as read: what people and agents said stays unread`} onClick={() => readTools(ids)}>
            Mark tools' read
          </button>
        )}
      </span>
    </div>
  );
}

/** Each other workspace where something waits. */
export function ElsewhereLines() {
  return (
    <>
      {elsewhere.value.map((where) => (
        <ElsewhereLine key={where.id} where={where} />
      ))}
    </>
  );
}

/** Unread in channels: the channels of the workspace the panel is of where something waits, the one said in last first. */
export function UnreadHere() {
  const now = held.value;
  const here = newestFirst(waitingIn(now), unread.value, waitingBy.value);
  if (here.length === 0) return null;
  const open = turned.value.has(UNREAD);
  const ids = here.map((one) => one.id);
  const parts = splitAll(ids, unread.value, waitingBy.value);
  const total = parts.people + parts.tools;
  return (
    <div class="grouped inbox-unread" data-asked={unreadAsked.value || undefined}>
      <div class="nav-row group-row">
        <button class="nav-twist" aria-label={open ? 'Fold Unread in channels' : 'Unfold Unread in channels'} aria-expanded={open} onClick={() => turn(UNREAD)}>
          <Twist open={open} />
        </button>
        <button class="nav-item group-name" title={`${total} unread in the channels here${parts.tools > 0 ? `: ${splitSays(parts)}` : ''}`} onClick={() => turn(UNREAD)}>
          <span class="glyph">{signs.chat()}</span>
          <span class="truncate">Unread in channels</span>
          <span class="hint">{total}</span>
        </button>
        {open && parts.tools > 0 && (
          <button type="button" class="ghost small inbox-unread-tools" title="Mark what the factory's tools said here as read: what people and agents said stays unread" onClick={() => readTools(ids)}>
            Mark tools' read
          </button>
        )}
      </div>
      {open &&
        here.map((channel) => {
          const count = unread.value[channel.id] ?? 0;
          const newest = waitingBy.value[channel.id]?.newest ?? null;
          const one = split(channel.id, count, waitingBy.value);
          return (
            <button key={channel.id} type="button" class="inbox-unread-line" data-channel={channel.id} onClick={() => openTab({ kind: 'channel', id: channel.id })}>
              <span class="inbox-unread-name truncate">{hashed(channel)}</span>
              <span class="badge inbox-unread-count" title={splitSays(one)}>
                {count}
              </span>
              {newest && (
                <span class="inbox-unread-newest faint truncate">
                  {newest.author_name}: {newest.body.replace(/\s+/g, ' ')}
                </span>
              )}
            </button>
          );
        })}
    </div>
  );
}
