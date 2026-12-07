// One column of a board laid out in columns: its head, its cards drawn as far
// as they are in sight, and Show more at its foot where it has cards that
// were not read (`longcolumns.ts`).
//
// A column draws the cards in its list's sight and as much again above and
// below (at least `MARGIN` pixels), standing the rest by spacers as tall as
// they were last drawn or a guess (`placed` in `longcolumns.ts`), so a column
// of eight hundred cards draws some thirty, and a card is drawn before it is
// scrolled into sight: what is drawn follows the scroll a frame behind it,
// and a scroll of a whole screen in one frame still lands among cards drawn.
// No card is left for the browser to draw once in sight
// (`content-visibility`), which the desktop window's WebKit drew as an empty
// dark box for a moment while a column was scrolled. A spacer has no ground
// of its own: nothing of one is in sight but past a list's last card. A
// card is drawn again only where what it shows changed (`BoardCard`, `same`):
// a word that one card changed draws that card and nothing else. A carried
// card is let go before the card the pointer is above, of those drawn; below
// them all, before the first not drawn (`data-next`), so a column drawn in
// part takes a card where it is let go.

import type { Signal } from '@preact/signals';
import type { ComponentChildren } from 'preact';
import { memo } from '../memo.ts';
import { useLayoutEffect, useRef, useState } from 'preact/hooks';
import type { Item } from '../api.ts';
import type { Action } from '../cardactions.ts';
import type { Hold } from '../holding.ts';
import { progressSaid } from '../kinds.ts';
import type { Talker } from '../present.ts';
import type { Field, Row } from '../table.ts';
import { classes } from '../util.ts';
import { tintClass, tintsSaid } from '../tinting.ts';
import type { Tinted } from '../tinting.ts';
import { Waiting } from './cardactions.tsx';
import { CardKind, KindTag } from './cardkind.tsx';
import { CardMarks, hasMarks } from './cardmarks.tsx';
import type { Blocker } from '../blocked.ts';
import { CardStamps } from './stamped.tsx';
import type { Person } from './table.tsx';
import { Marked } from './viewfind.tsx';
import { MARGIN, placed } from '../longcolumns.ts';
import { rowOf } from './cardform.tsx';
import { columnKey, laneOn, picked } from './boardkeys.tsx';

/** How tall a card not yet drawn is taken to be, in pixels. */
const GUESS = 90;

/** What every card of the board is drawn with, the same for each. */
export interface Faces {
  words: string[];
  kinds: Row[];
  /** The board's releases, which a card's face names the one it goes out in of (`releasing.ts`). */
  releases: Row[];
  finished: string | undefined;
  parts: Map<string, { parts: string[]; done: number }>;
  /** What a card is part of, where it is a card of the board: its title. */
  parentOf: (card: Item) => { id: string; title?: string } | null;
  actions: Action[];
  stamps: Field[];
  people: Person[];
  holds: (card: string) => Hold[];
  said: (card: string) => Talker[] | undefined;
  /** What a card waits on that is not done (`blocked.ts`). */
  blockers: (card: Item) => Blocker[];
  /** Each the same function from one drawing to the next, so that a card is not drawn again for it. */
  onOpen: (card: Item) => void;
  /** A card of the board opened by its id: what a card is part of, from its breadcrumb. */
  onOpenId: (id: string) => void;
  onCarry: (card: string | null) => void;
  /** What colours a card by the view's rules, the same for a card from one drawing to the next (`tinting.ts`). */
  tint?: (card: Item) => Tinted | undefined;
}

interface ColumnProps {
  column: string;
  /** Its cards in the order they are shown, those the view and the column's own lane hold. */
  cards: Item[];
  head: ComponentChildren;
  /** How many of its cards were not read: Show more is offered where there are some. */
  left: number;
  onMore: () => Promise<unknown>;
  /** Read a page at a time (`boardpages.tsx`): its pager, at its foot in place of Show more. */
  pager?: ComponentChildren;
  /** Which page of it is shown, where it is read a page at a time: a page turned is seen from its top. */
  page?: number;
  /** The card being carried, where one is: read here, so that taking one up draws the columns again and not the board. */
  carrying: Signal<string | null>;
  /** It was let go in this column, before a card as the column shows them, or below them all (`null`). */
  onDrop: (before: string | null) => void;
  faces: Faces;
  /** Which board it is a column of, and its place there: what chooses it while cards wait to be moved by keys (`boardkeys.tsx`). */
  keyed?: { project: string; nth: number; count: number };
}

export function BoardColumn(props: ColumnProps) {
  const { column, cards, faces } = props;
  const carrying = props.carrying.value;
  const list = useRef<HTMLDivElement>(null);
  // Where a carried card would go in this column: before a card, at its foot (`null`), not here (`undefined`). The
  // column's own, so that a card carried over the board draws this column again and nothing else.
  const [over, setOver] = useState<string | null | undefined>(undefined);
  useLayoutEffect(() => {
    if (!carrying) setOver(undefined);
  }, [carrying]);
  const [sight, setSight] = useState({ top: 0, height: 900 });
  const [, setMeasured] = useState(0);
  const heights = useRef(new Map<string, number>()).current;
  const gap = useRef(7);
  const asked = useRef<number | null>(null);
  const [reading, setReading] = useState(false);
  // What is in sight follows the list's scroll and its height, read at most once a frame.
  const look = () => {
    if (asked.current !== null) return;
    asked.current = requestAnimationFrame(() => {
      asked.current = null;
      const at = list.current;
      if (at) setSight((was) => (was.top === at.scrollTop && was.height === at.clientHeight ? was : { top: at.scrollTop, height: at.clientHeight }));
    });
  };
  useLayoutEffect(() => {
    const at = list.current;
    if (!at) return;
    gap.current = Number.parseFloat(getComputedStyle(at).rowGap) || 0;
    const sized = new ResizeObserver(look);
    sized.observe(at);
    look();
    return () => {
      sized.disconnect();
      if (asked.current !== null) cancelAnimationFrame(asked.current);
    };
  }, []);
  const shown = placed(
    cards.map((card) => heights.get(card.id) ?? GUESS),
    gap.current,
    sight.top,
    sight.height,
    Math.max(MARGIN, sight.height),
  );
  const drawn = cards.slice(shown.first, shown.last + 1);
  // What was drawn is measured as it is laid out, and drawn again where a card is not as tall as it was taken to be.
  useLayoutEffect(() => {
    let changed = false;
    for (const one of list.current?.querySelectorAll<HTMLElement>(':scope > [data-card]') ?? []) {
      const id = one.dataset.card!;
      const tall = one.offsetHeight;
      if (tall > 0 && Math.abs((heights.get(id) ?? GUESS) - tall) >= 1) {
        heights.set(id, tall);
        changed = true;
      }
    }
    if (changed) setMeasured((n) => n + 1);
  });
  useLayoutEffect(() => {
    if (list.current && props.page !== undefined) list.current.scrollTop = 0;
  }, [props.page]);
  const next = cards[shown.last + 1]?.id;
  // What the keys go through (`boardkeys.tsx`): its cards whole, drawn or not, and a card not drawn scrolled to, as far
  // down the list as the cards over it are tall (as they were drawn, or a guess).
  const section = useRef<HTMLElement>(null);
  const now = useRef({ cards, left: props.left });
  now.current = { cards, left: props.left };
  useLayoutEffect(() => {
    if (!section.current) return;
    return laneOn(section.current, {
      cards: () => now.current.cards.map((card) => card.id),
      more: () => now.current.left > 0,
      reveal: (card) => {
        const at = list.current;
        const nth = now.current.cards.findIndex((one) => one.id === card);
        if (!at || nth < 0) return;
        const above = now.current.cards.slice(0, nth).reduce((sum, one) => sum + (heights.get(one.id) ?? GUESS) + gap.current, 0);
        at.scrollTop = Math.max(0, above - at.clientHeight / 3);
        setSight({ top: at.scrollTop, height: at.clientHeight });
      },
    });
  }, []);
  const letter = props.keyed ? columnKey(props.keyed.project, props.keyed.nth, props.keyed.count) : null;
  const more = async () => {
    // Pressed by keys, the keyboard goes on to the first card it read, as Show more goes away once there are no more.
    const keyed = Boolean(document.activeElement?.closest('.cards-more'));
    const had = cards.length;
    setReading(true);
    try {
      await props.onMore();
    } finally {
      setReading(false);
    }
    if (!keyed) return;
    const look = (left: number) => {
      const next = now.current.cards[had];
      const drawn = next && section.current?.querySelector<HTMLElement>(`[data-card="${CSS.escape(next.id)}"]`);
      if (drawn) drawn.focus();
      else if (left > 0) requestAnimationFrame(() => look(left - 1));
    };
    requestAnimationFrame(() => look(12));
  };
  return (
    <section
      ref={section}
      data-column={column}
      class={classes('column', over !== undefined && 'over')}
      onDragOver={(event) => {
        if (!carrying) return;
        event.preventDefault();
        const before = cardBelow(event);
        if (over !== before) setOver(before);
      }}
      onDragLeave={(event) => {
        if (!event.currentTarget.contains(event.relatedTarget as Node | null)) setOver(undefined);
      }}
      onDrop={(event) => {
        event.preventDefault();
        setOver(undefined);
        props.onDrop(cardBelow(event));
      }}
    >
      {props.head}
      {letter && (
        <span class="column-key" aria-label={`${letter}: move here`}>
          {letter}
        </span>
      )}
      <div class="cards" ref={list} onScroll={look} data-shown={cards.length}>
        {shown.above > 0 && <div class="cards-stand" aria-hidden="true" style={{ height: `${Math.max(0, shown.above - gap.current)}px` }} />}
        {drawn.map((item) => (
          <BoardCard
            key={item.id}
            item={item}
            faces={faces}
            parts={faces.parts.get(item.id)}
            parent={faces.parentOf(item)}
            holds={faces.holds(item.id)}
            said={faces.said(item.id)}
            blockers={faces.blockers(item)}
            carried={carrying === item.id}
            marked={over === item.id}
            tinted={faces.tint?.(item)}
          />
        ))}
        {shown.below > 0 && <div class="cards-stand" aria-hidden="true" data-next={next} style={{ height: `${Math.max(0, shown.below - gap.current)}px` }} />}
        {props.left > 0 && (
          <button type="button" class="ghost cards-more" disabled={reading} onClick={() => void more()}>
            Show more
            <span class="faint">{props.left}</span>
          </button>
        )}
      </div>
      {props.pager && <div class="cards-pages">{props.pager}</div>}
    </section>
  );
}

interface CardProps {
  item: Item;
  faces: Faces;
  parts: { parts: string[]; done: number } | undefined;
  parent: { id: string; title?: string } | null;
  holds: Hold[];
  said: Talker[] | undefined;
  blockers: Blocker[];
  carried: boolean;
  marked: boolean;
  tinted: Tinted | undefined;
}

/** Whether a card would be drawn the same: what it shows is what it was. */
function same(one: CardProps, two: CardProps): boolean {
  const a = one.faces;
  const b = two.faces;
  return (
    one.item === two.item &&
    one.carried === two.carried &&
    one.marked === two.marked &&
    one.tinted === two.tinted &&
    progressSaid(one.parts ?? { parts: [], done: 0 }) === progressSaid(two.parts ?? { parts: [], done: 0 }) &&
    one.parent?.id === two.parent?.id &&
    one.parent?.title === two.parent?.title &&
    JSON.stringify(one.holds) === JSON.stringify(two.holds) &&
    JSON.stringify(one.said ?? []) === JSON.stringify(two.said ?? []) &&
    JSON.stringify(one.blockers) === JSON.stringify(two.blockers) &&
    a.words.join('\n') === b.words.join('\n') &&
    a.kinds === b.kinds &&
    a.releases === b.releases &&
    a.finished === b.finished &&
    a.actions === b.actions &&
    a.people === b.people &&
    a.stamps.map((field) => field.name).join() === b.stamps.map((field) => field.name).join()
  );
}

/** A card's face in its column, drawn again only where what it shows changed. */
const BoardCard = memo(function BoardCard({ item, faces, parts, parent, holds, said, blockers, carried, marked, tinted }: CardProps) {
  // Chosen with `x` among several, for keys to act on together (`boardkeys.tsx`).
  const chosen = picked.value?.cards.includes(item.id) ?? false;
  return (
    <article
      class={classes('card', carried && 'dragging', chosen && 'card-picked', tintClass(tinted?.row, 'row'))}
      aria-description={tintsSaid(tinted) || undefined}
      data-picked={chosen || undefined}
      data-card={item.id}
      data-slides={item.id}
      draggable
      tabIndex={0}
      style={marked ? 'box-shadow:0 -2px 0 var(--text)' : ''}
      onDragStart={(event) => {
        event.dataTransfer?.setData('text/plain', item.id);
        if (event.dataTransfer) event.dataTransfer.effectAllowed = 'move';
        faces.onCarry(item.id);
      }}
      onDragEnd={() => faces.onCarry(null)}
      onClick={() => faces.onOpen(item)}
      onKeyDown={(event) => event.key === 'Enter' && faces.onOpen(item)}
    >
      <span class="card-head">
        <span class="card-trail">
          {parent && <Crumb parent={parent} open={faces.onOpenId} />}
          <span class="id">
            <Marked text={item.id} words={faces.words} />
          </span>
        </span>
        <KindTag card={item} kinds={faces.kinds} />
      </span>
      <span class="card-name">
        <Marked text={item.title} words={faces.words} />
      </span>
      <CardKind card={item} kinds={faces.kinds} releases={faces.releases} finished={faces.finished} parts={parts} parent={null} kindApart />
      <Waiting item={item} actions={faces.actions} />
      {faces.stamps.length > 0 && <CardStamps row={rowOf(item)} shown={faces.stamps} people={faces.people} />}
      {hasMarks(item, holds, said, blockers) && (
        <span class="row">
          <CardMarks item={item} holds={holds} said={said} blockers={blockers} />
        </span>
      )}
    </article>
  );
}, same);

/** The card the pointer is above, so a dropped card lands before it; below every card drawn, the first not drawn; else the foot. */
function cardBelow(event: DragEvent): string | null {
  const column = event.currentTarget as HTMLElement;
  for (const card of column.querySelectorAll<HTMLElement>('[data-card]')) {
    const box = card.getBoundingClientRect();
    if (event.clientY < box.top + box.height / 2) return card.dataset.card ?? null;
  }
  return column.querySelector<HTMLElement>('[data-next]')?.dataset.next ?? null;
}

/**
 * What a card is part of, before its id on the card's top row, as a breadcrumb (the owner, 2026-12-07, card 1046, in
 * place of a line under the title): its title, cut short where long and whole on hover, which opens it.
 */
function Crumb({ parent, open }: { parent: { id: string; title?: string }; open: (id: string) => void }) {
  const called = parent.title ?? parent.id;
  const go = (event: Event) => {
    // The card's own press is to open the card; this one opens what it is part of instead.
    event.stopPropagation();
    open(parent.id);
  };
  return (
    <>
      <button type="button" class="card-crumb faint truncate" title={`Part of ${called}`} data-parent={parent.id} onClick={go} onKeyDown={(event) => event.key === 'Enter' && go(event)}>
        {called}
      </button>
      <span class="card-crumb-sep faint" aria-hidden="true">
        ›
      </span>
    </>
  );
}
