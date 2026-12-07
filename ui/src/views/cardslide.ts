// A card that moves to another column slides there, on the
// board's page and on any table laid out in columns (`ColumnsLayout` in
// `laid.tsx`).
//
// What is drawn says how its cards stand, as one word (`arrangementOf`).
// Where that is another than it was last drawn, the boxes of the cards
// are noted as the page is drawn again, before what is drawn reaches the
// page; once it has, they are read again, and each card that is somewhere
// else (`moved` in `slid.ts`) is moved by `transform` alone from where it
// was, by the style sheet in the drawer's time and easing (`--slide`), and
// is then where it always is with nothing on it. Nothing is laid out again
// for it, and no timer is asked.
//
// A card stays inside its column's list, which scrolls, and that list cuts
// off whatever of it is outside: so one whose way begins outside it (from
// another column) is flown over the board as a still copy of it
// (`still.ts`) from where it was to where it is, the card itself waiting
// out of sight in its place until the copy is there, when the copy goes.
// The copy is drawn inside a frame held to what is in sight of the board
// (its columns, within the window, left of a drawer lying over them), and
// flies only between the parts of the two columns in sight (`flight` in
// `slid.ts`): from or to a place scrolled away it enters or leaves at that
// column's edge, fading as it goes; with neither end in sight none flies.
//
// A card moved again while its copy is on its way is let land first: the
// copy goes on to where it was going, and once it is there (its animation
// over, which is the only time waited on) the card is asked where it is
// drawn now and, where that is elsewhere, flown on from there. So a card
// put in Ready and taken on to Doing by the fleet in the same moment is
// seen to come to Ready and then go to Doing, each in the drawer's time.
// Whatever draws the card again on its way (its face changed) has it kept
// out of sight in its place until its copy is there.
//
// Nothing that only closes up or opens in its own column slides under the
// pointer; a card that went to another column slides wherever the pointer
// is (`moved` in `slid.ts`). Nothing slides while somebody carries a card,
// nor for a change somebody made by hand (a card let go where the pointer
// left it is there already): whoever draws the cards says so (`quiet`, and
// `byHand` for the one card the next drawing puts where it was let go).
// Where less movement is asked for nothing slides. Several cards moved at
// once (a fleet taking ten) are one drawing, and slide together.

import { useLayoutEffect, useRef } from 'preact/hooks';
import { cut, flight, goesOn, leaves, moved, slidNow } from '../slid.ts';
import type { Box } from '../slid.ts';
import { stillOf } from '../still.ts';

/** What a card that slides is called while it does, which the style sheet moves. */
export const SLIDING = 'card-sliding';
/** What the still copy a card is flown as is called. */
export const FLYING = 'card-flying';
/** What the frame a copy flies in is called, which cuts off whatever of it is outside what is in sight of the board. */
export const FLIGHT = 'card-flight';
/** What a copy is called beside `FLYING` where it fades in or out at an edge of what is in sight. */
export const FADING = 'card-fading';
/** What a card waiting in its place for its copy to come is called, which the style sheet keeps out of sight. */
export const LANDING = 'card-landing';

/** Where the pointer last was over the page, or nothing where it has left it. */
let pointer: { x: number; y: number } | null = null;
if (typeof document !== 'undefined') {
  const at = (event: PointerEvent) => (pointer = event.pointerType === 'touch' && event.type === 'pointerup' ? null : { x: event.clientX, y: event.clientY });
  document.addEventListener('pointermove', at, { capture: true, passive: true });
  document.addEventListener('pointerdown', at, { capture: true, passive: true });
  document.addEventListener('pointerup', at, { capture: true, passive: true });
  document.documentElement.addEventListener('pointerleave', () => (pointer = null));
}

const stillAsked = (): boolean => typeof matchMedia === 'function' && matchMedia('(prefers-reduced-motion: reduce)').matches;
const boxOf = (one: Element): Box => {
  const { left, top, width, height } = one.getBoundingClientRect();
  return { left, top, width, height };
};

/** The copies flying now, by card: one moved again on its way lands, and is then sent on. */
const flying = new Map<string, HTMLElement>();

/** The cards under `root`, each by what it is: one drawn twice (in two bands) is neither. */
function cardsOf(root: HTMLElement): Map<string, HTMLElement> {
  const cards = new Map<string, HTMLElement>();
  const twice = new Set<string>();
  for (const one of root.querySelectorAll<HTMLElement>('[data-slides]')) {
    const id = one.dataset.slides!;
    if (cards.has(id)) twice.add(id);
    cards.set(id, one);
  }
  for (const id of twice) cards.delete(id);
  return cards;
}

/** Where each card is seen now, the list it is drawn in and what of that list is in sight: a card waiting for its copy is where its copy is. */
function seen(root: HTMLElement): { boxes: Map<string, Box>; lists: Map<string, Element | null>; sights: Map<string, Box | null> } {
  const cards = [...cardsOf(root)];
  const board = boardSight(root);
  const ofList = new Map<Element | null, Box | null>();
  const sightOf = (list: Element | null) => {
    if (!ofList.has(list)) ofList.set(list, listSight(list, board));
    return ofList.get(list)!;
  };
  return {
    boxes: new Map(cards.map(([id, one]) => [id, boxOf(flying.get(id) ?? one)])),
    lists: new Map(cards.map(([id, one]) => [id, one.parentElement])),
    sights: new Map(cards.map(([id, one]) => [id, sightOf(one.parentElement)])),
  };
}

/** What of the board's columns is in sight: their box within the window, and left of a drawer that lies over them. */
function boardSight(root: HTMLElement): Box | null {
  const board = root.matches('.board') ? root : (root.querySelector<HTMLElement>('.board') ?? root);
  let sight = cut(boxOf(board), { left: 0, top: 0, width: innerWidth, height: innerHeight });
  const drawer = document.querySelector('.drawer');
  if (sight && drawer) {
    const over = cut(boxOf(drawer), sight);
    if (over && over.left > sight.left) sight = { ...sight, width: over.left - sight.left };
    else if (over) sight = null;
  }
  return sight;
}

/** What of a column's list of cards is in sight: none where it is scrolled out of sight sideways. */
function listSight(list: Element | null, board: Box | null): Box | null {
  return list && board ? cut(boxOf(list), board) : null;
}

/** What of the board is in sight, its box held to the window. */
function inSightOf(root: HTMLElement): Box {
  const view = boxOf(root);
  return { left: Math.max(0, view.left), top: Math.max(0, view.top), width: Math.min(innerWidth, view.left + view.width) - Math.max(0, view.left), height: Math.min(innerHeight, view.top + view.height) - Math.max(0, view.top) };
}

function slide(card: HTMLElement, x: number, y: number): void {
  card.style.setProperty('--slid-x', `${x}px`);
  card.style.setProperty('--slid-y', `${y}px`);
  card.classList.add(SLIDING);
}

/**
 * Moves `card` from `from` to where it is, by `x` and `y`: within its list by itself, from outside it as a copy flown
 * over the board, from `fromSight`, what was in sight of the list it was in.
 */
function send(root: HTMLElement, id: string, card: HTMLElement, from: Box, fromSight: Box | null, x: number, y: number): void {
  const list = card.parentElement;
  if (list && leaves(from, boxOf(list))) fly(root, id, card, from, fromSight);
  else slide(card, x, y);
}

function fly(root: HTMLElement, id: string, card: HTMLElement, from: Box, fromSight: Box | null): void {
  const at = boxOf(card);
  const board = boardSight(root);
  const toSight = listSight(card.parentElement, board);
  const way = board && flight(from, fromSight, at, toSight);
  // Neither end in sight, or a column out of sight sideways: the card is simply where it is.
  if (!board || !way) return;
  const frame = document.createElement('div');
  frame.className = FLIGHT;
  frame.setAttribute('aria-hidden', 'true');
  Object.assign(frame.style, { left: `${board.left}px`, top: `${board.top}px`, width: `${board.width}px`, height: `${board.height}px` });
  const copy = stillOf(card, { called: FLYING, of: id, whole: true });
  Object.assign(copy.style, { left: `${way.to.left - board.left}px`, top: `${way.to.top - board.top}px`, width: `${at.width}px`, height: `${at.height}px` });
  copy.style.setProperty('--slid-x', `${Math.round(way.from.left - way.to.left)}px`);
  copy.style.setProperty('--slid-y', `${Math.round(way.from.top - way.to.top)}px`);
  if (way.shownFrom < 1 || way.shownTo < 1) {
    copy.classList.add(FADING);
    copy.style.setProperty('--shown-from', String(way.shownFrom));
    copy.style.setProperty('--shown-to', String(way.shownTo));
  }
  frame.append(copy);
  document.body.append(frame);
  card.classList.add(LANDING);
  flying.set(id, copy);
  const moving = copy.getAnimations();
  const landed = () => {
    if (flying.get(id) !== copy) return void frame.remove();
    flying.delete(id);
    // The card as it is drawn now, which may be in another column since it set out.
    const now = root.isConnected ? cardsOf(root).get(id) : undefined;
    const on = now && !stillAsked() ? goesOn(id, at, boxOf(now)) : null;
    if (now && on) {
      now.classList.remove(LANDING);
      send(root, id, now, at, toSight, on.x, on.y);
    } else now?.classList.remove(LANDING);
    // Taken off once what goes on from it is on the page, so that nothing is seen between.
    frame.remove();
  };
  if (moving.length === 0) landed();
  else void Promise.allSettled(moving.map((one) => one.finished)).then(landed);
}

/**
 * Slides the cards under `root` that a drawing moved, where the cards
 * stand as `arrangement` says now; nothing where the drawing is `quiet`.
 * Asked as the cards are drawn, every time.
 */
export function useCardSlide(root: { current: HTMLElement | null }, arrangement: string, quiet: boolean, byHand?: { current: string | null }): void {
  const last = useRef<string | null>(null);
  const before = useRef<ReturnType<typeof seen> | null>(null);
  // A card let go by hand is where the pointer left it: the drawing that puts it there does not slide it.
  const left = useRef<string | null>(null);
  // What is on the page now is what was drawn last: its boxes are noted before this drawing reaches it.
  if (last.current !== null && arrangement !== last.current && root.current && !quiet && !stillAsked()) {
    before.current = seen(root.current);
    left.current = byHand?.current ?? null;
    if (byHand) byHand.current = null;
  }
  last.current = arrangement;

  useLayoutEffect(() => {
    const was = before.current;
    before.current = null;
    const box = root.current;
    if (!box) return;
    // A card whose copy is on its way waits out of sight for it, however it was drawn again meanwhile.
    if (flying.size > 0) for (const [id, one] of cardsOf(box)) if (flying.has(id)) one.classList.add(LANDING);
    if (!was) return;
    const cards = cardsOf(box);
    // Where each is now with nothing moving it: what slid before is over, and what flies lands first.
    for (const [id, one] of cards) if (!flying.has(id)) one.classList.remove(SLIDING, LANDING);
    const now = new Map([...cards].map(([id, one]) => [id, boxOf(one)]));
    const elsewhere = new Set([...cards].filter(([id, one]) => was.lists.has(id) && was.lists.get(id) !== one.parentElement).map(([id]) => id));
    const all = moved(was.boxes, now, inSightOf(box), pointer, elsewhere).filter(({ id }) => id !== left.current);
    for (const { id, x, y } of slidNow(all, new Set(flying.keys()))) send(box, id, cards.get(id)!, was.boxes.get(id)!, was.sights.get(id) ?? null, x, y);
  });

  // A card that has slid is where it always is, with nothing on it.
  useLayoutEffect(() => {
    const box = root.current;
    if (!box) return;
    const over = (event: AnimationEvent) => {
      if (event.animationName === 'card-slid') (event.target as HTMLElement).classList.remove(SLIDING);
    };
    box.addEventListener('animationend', over);
    box.addEventListener('animationcancel', over);
    return () => {
      box.removeEventListener('animationend', over);
      box.removeEventListener('animationcancel', over);
    };
  }, [root.current]);
}
