// Pin to another channel: a picker over the page (card 1107), opened from a page's Pin to another channel (`pinto.tsx`),
// in a table's Settings, a page's gear or a tab's own menu.
//
// It was a menu of every channel twice, For me and For everyone, in one alphabetical run with nothing to find one by
// (the owner, 2026-12-07: "I cant really seem to select any channels I want"). Here each channel the reader is in is
// one line, by name, narrowed by what is typed in the box at its top: those of the workspace the side panel is of
// first, the rest after a rule, each saying its workspace (what is listed is `pinpick.ts`'s). Who it is pinned for is a
// choice at the end of the line: For me, and For everyone where the reader manages the channel. By the keyboard the box
// keeps the caret, Up and Down go a line, Left and Right between its two choices, Enter pins and Escape puts it away;
// by the pointer, a choice pressed pins, and the channel's name pressed pins for the reader. It is a dialog
// (`Modal`), so the keyboard goes back to what opened it, and on a phone it is as wide as the screen leaves it.

import { signal } from '@preact/signals';
import { Fragment } from 'preact';
import { useLayoutEffect, useRef, useState } from 'preact/hooks';
import type { Channel } from '../api.ts';
import { held } from '../chosen.ts';
import { hashed } from '../kept.ts';
import type { Pinned } from '../pinned.ts';
import { moved, picked } from '../pinpick.ts';
import type { At } from '../pinpick.ts';
import { workspaces } from '../spaces.ts';
import { projects } from '../store.ts';
import { managesPins, pinTo, pinnable } from '../toolspins.ts';
import { Modal, useFocus } from '../ui.tsx';
import { classes } from '../util.ts';
import { spaceOfChannel } from '../workspaces.ts';

/** What the picker is open for: what is pinned, and the project it is of, which holds it to that workspace's channels. */
interface Asked {
  pin: Pinned;
  project?: string;
}

const asked = signal<Asked | null>(null);

/** Opens the picker for `pin`. */
export function askPinTo(pin: Pinned, project: string | undefined): void {
  asked.value = { pin, project };
}

/** The picker, where one is asked for: drawn once at the top of the app. */
export function PinPicker() {
  const now = asked.value;
  return now ? <Picker key={now.project ?? ''} asked={now} onClose={() => (asked.value = null)} /> : null;
}

/** A channel as the picker lists it. */
interface Line {
  id: string;
  name: string;
  space: string | null;
  channel: Channel;
}

function Picker({ asked: { pin, project }, onClose }: { asked: Asked; onClose: () => void }) {
  const [typed, setTyped] = useState('');
  const [at, setAt] = useState<At>({ line: 0, everyone: false });
  const input = useFocus<HTMLInputElement>();
  const list = useRef<HTMLDivElement>(null);
  // Every one, the channel offered by name above the line that opened it too: what is found by typing is never short of one.
  const lines: Line[] = pinnable(project).map((channel) => ({ id: channel.id, name: hashed(channel).replace(/^#/, ''), space: spaceOfChannel(channel, workspaces.value, projects.value)?.id ?? null, channel }));
  const side = held.value.kind === 'space' ? held.value.id : null;
  const { here, rest } = picked(lines, typed, side);
  const all = [...here, ...rest];
  const shares = (line: number) => managesPins(all[line]?.channel);
  const shown = { line: Math.min(at.line, Math.max(0, all.length - 1)), everyone: at.everyone && shares(Math.min(at.line, all.length - 1)) };
  useLayoutEffect(() => list.current?.querySelector('[aria-selected="true"]')?.scrollIntoView({ block: 'nearest' }), [shown.line, shown.everyone, all.length]);

  const pick = (line: Line, everyone: boolean) => {
    onClose();
    void pinTo(line.channel, pin, everyone && managesPins(line.channel), hashed(line.channel));
  };
  const onKey = (event: KeyboardEvent) => {
    if (event.key === 'Enter') {
      event.preventDefault();
      const line = all[shown.line];
      if (line) pick(line, shown.everyone);
      return;
    }
    const to = moved(event.key, shown, all.length, shares);
    if (!to) return;
    event.preventDefault();
    setAt(to);
  };
  const choiceId = (index: number, everyone: boolean) => `pin-pick-${index}-${everyone ? 'everyone' : 'me'}`;
  const spaceName = (id: string | null) => workspaces.value.find((one) => one.id === id)?.name ?? '';
  return (
    <Modal onClose={onClose} class="pin-picker" label="Pin to another channel">
      <h2 class="pin-picker-head">Pin to another channel</h2>
      <input
        ref={input}
        class="pin-picker-find"
        role="combobox"
        aria-expanded="true"
        aria-controls="pin-picker-list"
        aria-activedescendant={all.length ? choiceId(shown.line, shown.everyone) : undefined}
        aria-label="Find a channel"
        placeholder="Find a channel by name"
        value={typed}
        onInput={(event) => {
          setTyped(event.currentTarget.value);
          setAt({ line: 0, everyone: false });
        }}
        onKeyDown={onKey}
      />
      <div class="pin-picker-list" id="pin-picker-list" role="listbox" aria-label="Channels" ref={list}>
        {all.length === 0 && <p class="faint pin-picker-none">{typed.trim() ? 'No channel you are in is called that.' : 'You are in no other channel to pin it to.'}</p>}
        {all.map((line, index) => {
          const first = index === here.length && here.length > 0;
          const chosen = index === shown.line;
          const everyone = managesPins(line.channel);
          const choice = (all: boolean) => (
            <span
              id={choiceId(index, all)}
              role="option"
              aria-selected={chosen && shown.everyone === all}
              aria-label={`${hashed(line.channel)}, for ${all ? 'everyone in it' : 'me'}`}
              class="pin-pick-choice"
              title={all ? `Pinned for everybody in ${hashed(line.channel)}, who sees it where they may read it` : `Pinned for you alone, in ${hashed(line.channel)}`}
              onMouseMove={(event) => {
                event.stopPropagation();
                if (!chosen || shown.everyone !== all) setAt({ line: index, everyone: all });
              }}
              onMouseDown={(event) => event.preventDefault()}
              onClick={() => pick(line, all)}
            >
              {all ? 'For everyone' : 'For me'}
            </span>
          );
          return (
            <Fragment key={line.id}>
              {first && (
                <div class="pin-picker-rule faint" role="presentation">
                  Other workspaces
                </div>
              )}
              <div role="group" aria-label={hashed(line.channel)} class={classes('pin-pick-line', chosen && 'chosen')} data-channel={line.id} onMouseMove={() => !chosen && setAt({ line: index, everyone: false })}>
                <span class="pin-pick-says" onMouseDown={(event) => event.preventDefault()} onClick={() => pick(line, false)}>
                  <span class="truncate">{hashed(line.channel)}</span>
                  {index >= here.length && <span class="faint truncate pin-pick-where">{spaceName(line.space)}</span>}
                </span>
                <span class="pin-pick-for">
                  {choice(false)}
                  {everyone && choice(true)}
                </span>
              </div>
            </Fragment>
          );
        })}
      </div>
      <p class="faint pin-picker-keys" aria-hidden="true">
        Up and Down choose a channel, Left and Right for me or for everyone, Enter pins
      </p>
    </Modal>
  );
}
