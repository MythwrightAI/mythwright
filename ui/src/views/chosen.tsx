// The foot of a side panel: which workspace the panel is of, said and
// chosen there. Help is at the top right of the window (`help.tsx`).
//
// The panel is bounded by one workspace: its projects are what is
// listed, each as a project always was, and its channels and theirs. So
// the workspace is not a row among the projects but what the whole panel
// is of, and it is said where the panel ends: a strip that stays at the
// foot while the lists scroll above it, the same under Resources and
// under Channels, with one choice for both. At its left is the
// workspace: a square that stands for it (the first letter of its name:
// a workspace has no picture yet), its name and a small arrow, one
// button. Pressed, its menu says the workspace again with
// how many workspaces there are; says who is signed in; offers every workspace by
// name, each with how many wait unread in its channels; makes a new one;
// and then, set apart at its foot, opens Settings at the part for the
// workspace showing (where it is called something else and taken away),
// says where somebody is invited for whoever may invite, and signs out.
//
// What waits unread in a channel of another workspace is not said here:
// it is in the log under the bell at the top right (`bell.tsx`), with
// what else was addressed to whoever is signed in, and the menu says how
// many wait in each workspace it offers.
//
// A factory always has a workspace, so the strip always says one once
// they are read. Until then its left says nothing and is nothing to
// press: an empty list that was never read says nothing of what there
// is.
//
// Which workspace is showing is one person's own (`chosen.ts`). Choosing
// changes nothing else: what is open stays open, and what somebody
// folded, grouped and pinned is as they left it.
//
// Its menu is the one the rows of the panel open (`RowMenu`), opened
// upward: it lies over the page and pushes nothing about, stays while
// the pointer crosses to it, and is worked by the keyboard.

import { useRef } from 'preact/hooks';
import { held, hold, waiting } from '../chosen.ts';
import { counted } from '../help.ts';
import { workspaces } from '../spaces.ts';
import { me, openTab, settingsPart, signOut } from '../store.ts';
import { foldSide, side } from '../sidepanel.ts';
import { sameHeld } from '../workspaces.ts';
import type { Held } from '../workspaces.ts';
import { offer, offeredBy, putAway } from './grouped.tsx';
import type { Offered, Said } from './grouped.tsx';
import { Elevated } from './elevated.tsx';
import { Face, signs } from './signs.tsx';
import { forSpace } from './spaces.tsx';

/**
 * What is offered, from its head down: the workspace showing, with what
 * it holds; who is signed in; each choice; a new one; and set apart at
 * the foot, Settings, inviting for whoever may, and signing out.
 * Calling the one showing something else and taking it away are in
 * Settings, under the workspace (`spacesettings.tsx`).
 */
function offered(now: Held): (Offered | Said)[] {
  const all = workspaces.value;
  const showing = now.kind === 'space' ? (all.find((one) => one.id === now.id) ?? null) : null;
  const choice = (to: Held, label: string): Offered => {
    const shown = sameHeld(to, now);
    // What waits in what is showing is said in the list itself, where it is.
    return { label, chosen: shown, count: shown ? 0 : waiting(to), mark: <Face name={label} />, act: () => hold(to) };
  };
  const lines: (Offered | Said)[] = [
    {
      said: (
        <span class="menu-head">
          <Face name={showing?.name ?? ''} none={!showing} />
          <span class="menu-head-said">
            <strong class="truncate">{showing?.name ?? ''}</strong>
            <small class="truncate">{counted(all.length, 'workspace', 'workspaces')}</small>
          </span>
        </span>
      ),
    },
    { said: <span class="menu-quiet truncate">Signed in as {me.value?.principal.name}</span>, apart: true },
    ...all.map((one) => choice({ kind: 'space', id: one.id }, one.name)),
    ...forSpace(),
  ];
  const settings = (part: 'workspace' | 'people') => () => {
    settingsPart.value = part;
    openTab({ kind: 'settings' });
  };
  // Opened from here it shows what is of the workspace this menu is of.
  lines.push({ label: 'Settings', mark: signs.gear(), apart: true, act: settings('workspace') });
  // For whoever may invite somebody as things stand (the daemon says: the factory's owner, on a plan that has more than one person).
  if (me.value?.can_invite) lines.push({ label: 'Invite members', mark: signs.envelope(), act: settings('people') });
  lines.push({ label: 'Log out', mark: signs.door(), act: () => void signOut() });
  return lines;
}

/** Opens the menu of workspaces upward from the foot's button `button`, as wide as it, taking the keyboard. */
function openFrom(button: HTMLElement): void {
  const at = button.getBoundingClientRect();
  offer({ x: at.left, y: at.top - 4 }, offered(held.value), { up: true, wide: Math.max(at.width, 256), label: 'Workspace', from: button });
}

/**
 * The menu of workspaces, opened as pressing the foot's workspace opens it, for the command that chooses one
 * (`workspace.choose`): with the side panel folded away it is brought back first, and the menu opened once its foot is
 * drawn; with a panel that has no foot showing, over the page. Whether there is a workspace to choose among yet.
 */
export function askSpace(): boolean {
  if (!me.value || held.value.kind !== 'space') return false;
  const found = () => document.querySelector<HTMLButtonElement>('.sidebar .space-pick');
  const now = found();
  if (now) {
    if (!offeredBy(now)) openFrom(now);
    return true;
  }
  // A panel with no foot (the inbox, the search, the packages) has the menu over the page, near its top, as a palette is.
  const over = () => offer({ x: Math.max(8, innerWidth / 2 - 140), y: 72 }, offered(held.value), { wide: 280, label: 'Workspace' });
  if (side.value !== null) return (over(), true);
  foldSide();
  // Drawn a frame or two after the panel comes back; one whose foot is not drawn by then has the menu over the page.
  let frames = 0;
  const look = () => {
    const button = found();
    if (button) openFrom(button);
    else if ((frames += 1) < 10) requestAnimationFrame(look);
    else over();
  };
  requestAnimationFrame(look);
  return true;
}

/** Whether the panel is of workspace `id` already, which its command then has nothing to do for. */
const showing = (id: string): boolean => {
  const now = held.value;
  return now.kind === 'space' && now.id === id;
};

/** Has the side panel be of workspace `id`, as choosing it in the menu does (`spacecommands.ts`): whether it changed. */
export function switchTo(id: string): boolean {
  if (showing(id) || !workspaces.value.some((one) => one.id === id)) return false;
  hold({ kind: 'space', id });
  return true;
}

/** Whether a workspace's command is offered: not for the one the panel is of, nor one that is gone. */
export const offersSpace = (id: string): boolean => !showing(id) && workspaces.value.some((one) => one.id === id);

/** The workspace at the left of the foot: what the panel is of, and the way to another. */
function SpacePick() {
  const button = useRef<HTMLButtonElement>(null);
  const all = workspaces.value;
  const now = held.value;
  const name = now.kind === 'space' ? (all.find((one) => one.id === now.id)?.name ?? '') : '';
  const open = offeredBy(button.current);
  return (
    <button
      ref={button}
      class="space-pick"
      aria-haspopup="menu"
      aria-expanded={open}
      aria-label={`Workspace: ${name}`}
      title={`This panel is of the workspace ${name}: its resource groups, and the channels that belong to it or to them. Which one it is of is your own choice, kept in this browser.`}
      onClick={(event) => {
        if (open) return putAway();
        openFrom(event.currentTarget);
      }}
    >
      <Face name={name} />
      <span class="space-said">
        <strong class="truncate">{name}</strong>
      </span>
      <span class="space-turn">{signs.chevron()}</span>
    </button>
  );
}

/** The foot of a side panel that lists by workspace: which one it is of, with the way to another. */
export function SpaceFoot() {
  return (
    <>
      {/* While this person is elevated: how long is left, and End (`elevated.tsx`). */}
      <Elevated />
      <div class="space-foot">
      {/* Until the workspaces are read there is nothing to say here, and nothing to press. */}
      {held.value.kind === 'space' ? <SpacePick /> : <span class="grow" />}
      </div>
    </>
  );
}
