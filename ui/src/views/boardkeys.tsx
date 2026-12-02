// A board by keys alone (`board` context, `commandspecs.ts`): the arrows
// and h, j, k and l go card by card and column by column, Enter opens a
// card, `m` moves it (then a column's letter or place, each column showing
// its letter while one is waited for), `a` gives it to somebody from the
// agents it may be given to, `x` chooses several for `m` and `a` to act on
// together, and `/` searches the board. Where the keyboard goes is the
// pure part (`keymoves.ts`, `boardStep`).
//
// A column draws only the cards in its sight (`boardcolumn.tsx`): each says
// here what it holds whole (`laneOn`), so a move goes to a card that is
// not drawn yet by scrolling the column to it and taking it as it is
// drawn, and past the last card read to the column's Show more.

import { signal } from '@preact/signals';
import { useEffect, useRef } from 'preact/hooks';
import type { Item } from '../api.ts';
import { assignedTo } from '../assigned.ts';
import { givable } from '../givable.ts';
import { workspaces } from '../spaces.ts';
import { agents, me } from '../store.ts';
import { assignedWords } from './assignee.tsx';
import { boardStep, columnChosen, columnLetters } from '../keymoves.ts';
import type { BoardLane, BoardMove } from '../keymoves.ts';
import { takeNextKey, typingIn } from '../keyed.ts';
import { pressOf } from '../commands.ts';
import { offer } from './rowmenu.tsx';

/** A column as the keys go through it: its cards whole, whether more are to be read, and how one not drawn is scrolled to. */
interface Laned {
  cards: () => string[];
  more: () => boolean;
  reveal: (card: string) => void;
}

/** What the board of a project does by keys, said by the board as it shows (`useBoardKeys`). */
export interface BoardKeys {
  columns: () => string[];
  move: (cards: string[], column: string) => void;
  /** Whom the cards may be given to, the one each has marked where they all have the same. */
  offers: (cards: string[]) => { label: string; value: string | null; chosen: boolean }[];
  give: (cards: string[], to: string | null) => void;
}

const lanes = new WeakMap<Element, Laned>();
const boards = new Map<string, BoardKeys>();

/** The cards chosen with `x` on a board, by its project. */
export const picked = signal<{ project: string; cards: string[] } | null>(null);
/** The cards waiting for the column they are moved to, by the board's project: each column shows its letter meanwhile. */
export const moving = signal<{ project: string; cards: string[] } | null>(null);

/** Says what the column `section` holds, until the function this hands back is called. */
export function laneOn(section: Element, laned: Laned): () => void {
  lanes.set(section, laned);
  return () => lanes.delete(section);
}

/** Says what the board of `project` does by keys, until the function this hands back is called. */
export function boardKeysOf(project: string, keys: BoardKeys): () => void {
  boards.set(project, keys);
  return () => {
    if (boards.get(project) === keys) boards.delete(project);
  };
}

/** The board the keyboard is on, or in the pane of: its element, project and columns. */
function boardAt(element: Element | null): { element: Element; project: string; keys: BoardKeys } | null {
  const pane = element?.closest('.view') ?? document.querySelector('.view[data-focused="true"]');
  const board = element?.closest<HTMLElement>('.board') ?? pane?.querySelector<HTMLElement>('.board') ?? null;
  const project = board?.dataset.board;
  const keys = project ? boards.get(project) : undefined;
  return board && project && keys ? { element: board, project, keys } : null;
}

/** The columns of the band of the board the keyboard is on, as the keys go through them. */
function lanesIn(board: Element): { section: Element; laned: Laned; lane: BoardLane }[] {
  return [...board.querySelectorAll(':scope > [data-column]')].flatMap((section) => {
    const laned = lanes.get(section);
    return laned ? [{ section, laned, lane: { cards: laned.cards(), more: laned.more() } }] : [];
  });
}

/** Gives a card the keyboard, scrolling its column to it first where it is not drawn. */
function focusCard(section: Element, laned: Laned, card: string): void {
  const drawn = section.querySelector<HTMLElement>(`[data-card="${CSS.escape(card)}"]`);
  if (drawn) {
    drawn.focus({ preventScroll: true });
    drawn.scrollIntoView({ block: 'nearest', inline: 'nearest' });
    return;
  }
  laned.reveal(card);
  const look = (left: number) => {
    const now = section.querySelector<HTMLElement>(`[data-card="${CSS.escape(card)}"]`);
    if (now) {
      now.focus({ preventScroll: true });
      now.scrollIntoView({ block: 'nearest', inline: 'nearest' });
    } else if (left > 0) requestAnimationFrame(() => look(left - 1));
  };
  requestAnimationFrame(() => look(12));
}

/** A move on the board from where the keyboard is: whether the keyboard is on a board to move on. */
export function boardMoved(element: Element | null, move: BoardMove): boolean {
  const at = boardAt(element);
  if (!at || typingIn(element)) return false;
  const board = element?.closest('.board') ?? at.element;
  const all = lanesIn(board);
  const card = element?.closest<HTMLElement>('[data-card]')?.dataset.card;
  const more = element?.closest('.cards-more') ? element.closest('[data-column]') : null;
  let here = { column: -1, card: -1 };
  if (card) {
    const column = all.findIndex((one) => one.lane.cards.includes(card));
    here = { column, card: column < 0 ? -1 : all[column]!.lane.cards.indexOf(card) };
  } else if (more) {
    const column = all.findIndex((one) => one.section === more);
    // From Show more, up is to the last card read, and the rest go as from it.
    here = { column, card: Math.max(0, (all[column]?.lane.cards.length ?? 1) - (move === 'up' ? 0 : 1)) };
  }
  const step = boardStep(
    all.map((one) => one.lane),
    here,
    move,
  );
  if (!step) return true;
  if ('more' in step) {
    all[step.more]!.section.querySelector<HTMLElement>('.cards-more')?.focus();
    return true;
  }
  const to = all[step.column]!;
  focusCard(to.section, to.laned, to.lane.cards[step.card]!);
  return true;
}

/** The cards a key on the board acts on: those chosen with `x`, or else the one with the keyboard. */
function actedOn(element: Element | null, project: string): string[] {
  const chosen = picked.peek();
  if (chosen?.project === project && chosen.cards.length > 0) return chosen.cards;
  const card = element?.closest<HTMLElement>('[data-card]')?.dataset.card;
  return card ? [card] : [];
}

/** `x`: the card with the keyboard chosen, or not, among those `m` and `a` act on together. */
export function boardPick(element: Element | null): boolean {
  const at = boardAt(element);
  const card = element?.closest<HTMLElement>('[data-card]')?.dataset.card;
  if (!at || !card) return false;
  const was = picked.peek()?.project === at.project ? picked.peek()!.cards : [];
  const cards = was.includes(card) ? was.filter((one) => one !== card) : [...was, card];
  picked.value = cards.length > 0 ? { project: at.project, cards } : null;
  return true;
}

/** Escape on a board with cards chosen: none chosen. Nothing where none was, so that Escape goes on to what else it closes. */
export function boardUnpick(element: Element | null): boolean {
  const at = boardAt(element);
  if (!at || picked.peek()?.project !== at.project) return false;
  picked.value = null;
  return true;
}

/** `m`: the cards wait for a column, chosen by the next key; anything else, Escape too, leaves them where they are. */
export function boardMove(element: Element | null): boolean {
  const at = boardAt(element);
  if (!at || typingIn(element)) return false;
  const cards = actedOn(element, at.project);
  if (cards.length === 0) return false;
  const columns = at.keys.columns();
  moving.value = { project: at.project, cards };
  takeNextKey((event) => {
    moving.value = null;
    const press = pressOf(event);
    const column = press ? columnChosen(press, columns.length) : -1;
    if (column < 0) return press === 'escape';
    at.keys.move(cards, columns[column]!);
    picked.value = null;
    // The keyboard goes with the card it was on, to its new column, once it is drawn there.
    const had = element?.closest<HTMLElement>('[data-card]')?.dataset.card;
    const card = had && cards.includes(had) ? had : cards[0]!;
    // Held there for the moments the board is read again with the card where it went: only while nothing else took the keyboard.
    const look = (left: number) => {
      const now = document.querySelector<HTMLElement>(`.board[data-board="${CSS.escape(at.project)}"] [data-column="${CSS.escape(columns[column]!)}"] [data-card="${CSS.escape(card)}"]`);
      const had = document.activeElement;
      const free = !had || had === document.body || (had instanceof HTMLElement && had.dataset.card === card);
      if (now && free && had !== now) now.focus();
      if (left > 0 && free) requestAnimationFrame(() => look(left - 1));
    };
    requestAnimationFrame(() => look(60));
    return true;
  });
  return true;
}

/** `a`: whom the cards are given to, chosen from a menu by its arrows, its letters and Enter. */
export function boardGive(element: Element | null): boolean {
  const at = boardAt(element);
  if (!at || typingIn(element)) return false;
  const cards = actedOn(element, at.project);
  if (cards.length === 0) return false;
  const from = (element?.closest<HTMLElement>('[data-card]') ?? (element as HTMLElement | null)) || undefined;
  const box = (from ?? at.element).getBoundingClientRect();
  const label = cards.length === 1 ? `Give ${cards[0]} to` : `Give ${cards.length} cards to`;
  offer(
    { x: box.left, y: box.bottom + 2 },
    at.keys.offers(cards).map((one) => ({ label: one.label, chosen: one.chosen, act: () => at.keys.give(cards, one.value) })),
    { from, label, wide: 240, fit: true },
  );
  return true;
}

/** `/`: the board's search, with the keyboard in it. */
export function boardSearch(element: Element | null): boolean {
  const at = boardAt(element);
  const pane = at?.element.closest('.view');
  if (!at || !pane || typingIn(element)) return false;
  const box = pane.querySelector<HTMLInputElement>('.view-find-box');
  if (box) {
    box.focus();
    box.select();
  } else pane.querySelector<HTMLElement>('.view-find-button')?.click();
  return true;
}

/** The letter a column is chosen by while cards wait to be moved on the board of `project`: none while none wait. */
export function columnKey(project: string | undefined, nth: number, count: number): string | null {
  const now = moving.value;
  return now && now.project === project ? (columnLetters(count)[nth] ?? null) : null;
}

/** What is said while cards wait for a column: how many, and what is pressed. */
export function MovingSaid({ project }: { project: string }) {
  const now = moving.value;
  if (!now || now.project !== project) return null;
  return (
    <div class="board-moving" role="status">
      Move {now.cards.length === 1 ? now.cards[0] : `${now.cards.length} cards`} to which column? Press its letter or its number; Esc to leave it.
    </div>
  );
}

/** What the board shows now, and how it moves and gives its cards: handed on each drawing, once it is read. */
export interface BoardNow {
  columns: string[];
  items: Item[];
  move: (cards: string[], column: string) => void;
  give: (cards: string[], to: string | null) => void;
}

/**
 * Has the board of `project` do what its keys ask, from what it last showed (`now`, filled once it is read): whom a
 * card may be given to is what its drawer offers (`givable`), nobody first.
 */
export function useBoardKeys(project: string): { current: BoardNow | null } {
  const now = useRef<BoardNow | null>(null);
  useEffect(
    () =>
      boardKeysOf(project, {
        columns: () => now.current?.columns ?? [],
        move: (cards, column) => now.current?.move(cards, column),
        give: (cards, to) => now.current?.give(cards, to),
        offers: (cards) => {
          const held = new Set(cards.map((card) => now.current?.items.find((item) => item.id === card)?.assignee ?? null));
          const has = held.size === 1 ? [...held][0]! : undefined;
          const whoIs = (actor: string) => assignedWords(assignedTo(actor, agents.value, me.value ? { actor: me.value.actor, name: me.value.account?.name ?? null } : null, []), false);
          return [
            { label: 'Nobody', value: null, chosen: has === null },
            ...givable(agents.value, project, workspaces.value, has ?? null).map((slot) => ({ label: whoIs(`agent:${slot.name}`), value: `agent:${slot.name}`, chosen: has === `agent:${slot.name}` })),
          ];
        },
      }),
    [project],
  );
  return now;
}
