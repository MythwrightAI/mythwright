// What a view has in the row under its tabs, on the left, as Notion has it
// under a view: a magnifier that opens a box whose words narrow the view's
// cards or rows in every way it is laid out (Ctrl+F on the page goes to it;
// Escape clears it), and Filter and Sort for the whole view. On a board
// their choices stand as chips under the row with Reset and Save while they
// are the reader's alone (`viewfind.ts` decides; this draws); on any other
// table they open the Tools panel beside it on its Filter or Sort. Each
// view keeps its own (`viewtools.ts`): what is typed or chosen on one is not
// another's.

import { Fragment } from 'preact';
import type { ComponentChildren } from 'preact';
import { useEffect, useLayoutEffect, useRef, useState } from 'preact/hooks';
import { keepView, viewsKept } from '../viewtools.ts';
import type { ViewKept } from '../viewtools.ts';
import { SORTS } from '../lanes.ts';
import type { Sort } from '../lanes.ts';
import { holding as toggled } from '../ordered.ts';
import { thingSaid } from '../stamps.ts';
import type { Field, Named } from '../table.ts';
import { chipsOf, daySaid, filterCalled, filters, marks, withoutChip } from '../viewfind.ts';
import type { Chip, Chosen, Filtering } from '../viewfind.ts';
import type { Row } from '../table.ts';
import { classes } from '../util.ts';
import { calledIn } from './layouts.tsx';
import { useScope } from './returned.tsx';
import { offer, offeredBy, putAway } from './rowmenu.tsx';
import type { Offered, Said } from './rowmenu.tsx';
import { signs } from './signs.tsx';
import { Tag, worded } from './tag.tsx';

/** Whether a key pressed there is being typed into something. */
function typingIn(target: EventTarget | null): boolean {
  return target instanceof HTMLElement && (target.isContentEditable || ['INPUT', 'TEXTAREA', 'SELECT'].includes(target.tagName));
}

/** Whether a key press asks for the board's search: Ctrl (or ⌘) and F, alone. */
export function asksToFind(event: Pick<KeyboardEvent, 'key' | 'ctrlKey' | 'metaKey' | 'shiftKey' | 'altKey'>): boolean {
  return (event.ctrlKey || event.metaKey) && !event.shiftKey && !event.altKey && event.key.toLowerCase() === 'f';
}

/** What the reader has of one view, and what changes it by what it was, so that two changes in one moment both stand. */
export type KeptView = [ViewKept, (change: (was: ViewKept) => ViewKept) => void];

/**
 * What the reader has of each view of the page, by where it is kept (`<project>.<table>.<view>`): kept by the page's tab
 * in this browser (`viewtools.ts`), and outside a tab while the page is. Asked for before the page knows its view.
 */
export function useViewsKept(): (at: string) => KeptView {
  const scope = useScope();
  const [own, setOwn] = useState<Record<string, ViewKept>>({});
  if (scope === null) return (at) => [own[at] ?? {}, (change) => setOwn((was) => ({ ...was, [at]: change(was[at] ?? {}) }))];
  const all = viewsKept.value[scope];
  return (at) => [all?.[at] ?? {}, (change) => keepView(scope, at, change(viewsKept.peek()[scope]?.[at] ?? {}))];
}

/** The row under a view's tabs, on its left, that holds the view's search, Filter and Sort. */
export function ViewTools({ children }: { children: ComponentChildren }) {
  return (
    <div class="view-tools" role="toolbar" aria-label="Search, filter and sort this view">
      {children}
    </div>
  );
}

/** The magnifier, and the box it opens: what is typed narrows the view's cards (or rows, `what`), and is the reader's alone. */
export function FindBox({ typed, onTyped, what = 'card' }: { typed: string; onTyped: (typed: string) => void; what?: string }) {
  const [open, setOpen] = useState(typed !== '');
  // Each time the box is asked for, it takes the keyboard as it is drawn, before anything is pressed in it.
  const [asked, setAsked] = useState(0);
  const box = useRef<HTMLInputElement>(null);
  const here = useRef<HTMLDivElement>(null);
  const toBox = () => {
    setOpen(true);
    setAsked((was) => was + 1);
  };
  useLayoutEffect(() => {
    if (asked === 0) return;
    box.current?.focus();
    box.current?.select();
  }, [asked]);
  // Ctrl+F on the board, where nothing is being typed into and the board is in the pane that has the keyboard, or alone.
  useEffect(() => {
    const onKey = (event: KeyboardEvent) => {
      if (!asksToFind(event) || typingIn(event.target)) return;
      const el = here.current;
      if (!el || el.offsetParent === null) return;
      const pane = el.closest('.view');
      if (pane && pane.getAttribute('data-focused') !== 'true' && document.querySelectorAll('.view').length > 1) return;
      event.preventDefault();
      toBox();
    };
    window.addEventListener('keydown', onKey);
    return () => window.removeEventListener('keydown', onKey);
  }, []);
  return (
    <div class={classes('view-find', open && 'open')} ref={here}>
      <button type="button" class="ghost icon board-act view-find-button" aria-label={`Search ${what}s`} title={`Search ${what}s (Ctrl F)`} aria-expanded={open} onClick={() => (open && typed === '' ? setOpen(false) : toBox())}>
        {signs.seek()}
      </button>
      {open && (
        <input
          ref={box}
          type="search"
          class="view-find-box"
          aria-label={`Search the ${what}s of this view`}
          placeholder="Type to search…"
          value={typed}
          onInput={(event) => onTyped(event.currentTarget.value)}
          onBlur={() => typed === '' && setOpen(false)}
          onKeyDown={(event) => {
            if (event.key !== 'Escape') return;
            // The box's alone: nothing else is put away by it, the drawer included.
            event.preventDefault();
            event.stopPropagation();
            onTyped('');
            setOpen(false);
            box.current?.blur();
          }}
        />
      )}
    </div>
  );
}

/** A card's words with what was typed marked wherever it is. */
export function Marked({ text, words }: { text: string; words: string[] }): ComponentChildren {
  if (words.length === 0) return text;
  return marks(text, words).map((piece, at) => (piece.marked ? <mark key={at} class="found">{piece.text}</mark> : piece.text));
}

/** What a thing a view is held to is called, as the Filter and the chips say it. */
export function thingCalled(fields: Field[], named: Named | undefined, people: { value: string; name: string }[]): (field: string, thing: string) => string {
  const who = (actor: string) => people.find((one) => one.value === actor)?.name ?? actor.replace(/^[a-z]+:/, '');
  return (name, thing) => {
    const field = fields.find((one) => one.name === name);
    if (!field) return thing;
    if (field.stamp) return thingSaid(field, thing, who);
    if (field.kind === 'actor') return who(thing);
    if (field.kind === 'date') return daySaid(thing);
    return calledIn(thing, field, named);
  };
}

/** What Filter and Sort are opened with: the view as it is shown now, what there is to hold it to, and what changes it. */
export interface WholeProps {
  chosen: Chosen;
  fields: Field[];
  /** Every card, as rows of the board, and the board's columns. */
  rows: Row[];
  columns: string[];
  /** What every row has that the view shows. */
  stamps: Field[];
  say: (field: string, thing: string) => string;
  onChosen: (next: Chosen) => void;
}

/** How the view is shown at the moment a switch of an open menu is pressed again: what it reads, since the menu was drawn before. */
const latest: { chosen: Chosen | null } = { chosen: null };

/** The switches of one field the view can be held by. */
function switches(one: Filtering, props: WholeProps): Offered[] {
  const now = () => latest.chosen ?? props.chosen;
  const has = (thing: string) => (now().only?.[one.field.name] ?? []).includes(thing);
  return one.things.map(
    (thing): Offered => ({
      label: props.say(one.field.name, thing),
      on: () => has(thing),
      act: () => {
        const next = { ...now(), only: toggled(now().only, one.field.name, thing, !has(thing)) };
        latest.chosen = next;
        props.onChosen(next);
      },
    }),
  );
}

/** The Filter's lines: a field at a time, each opening its switches beside it. */
function filterLines(props: WholeProps): (Offered | Said)[] {
  const found = filters(props.fields, props.rows, props.columns, props.chosen.only, props.stamps);
  if (found.length === 0) return [{ said: <span class="faint">Nothing the cards hold is there to filter them by yet.</span> }];
  const lines: (Offered | Said)[] = found.map((one): Offered => {
    const on = props.chosen.only?.[one.field.name]?.length ?? 0;
    return { label: one.label, hint: on > 0 ? `${on} on` : undefined, sub: switches(one, props), act: () => undefined };
  });
  if (props.chosen.only) lines.push({ label: 'Clear the filter', mark: signs.cross(), apart: true, act: () => props.onChosen({ ...props.chosen, only: null }) });
  return lines;
}

/** The two buttons beside the search: what holds the whole view to some cards, and the order every column shows them in. */
export function WholeButtons(props: WholeProps) {
  latest.chosen = props.chosen;
  const open = (from: HTMLElement, lines: (Offered | Said)[], label: string) => {
    if (offeredBy(from)) return putAway();
    const box = from.getBoundingClientRect();
    offer({ x: box.left, y: box.bottom + 2 }, lines, { from, label, wide: 240, fit: true });
  };
  const held = Object.keys(props.chosen.only ?? {}).length;
  const sorted = props.chosen.sort !== 'placed';
  return (
    <>
      <button type="button" class={classes('ghost board-act view-whole', held > 0 && 'on')} aria-haspopup="menu" title="Show only some of the cards, in every column" onClick={(event) => open(event.currentTarget, filterLines(props), 'Filter this view')}>
        {signs.filter()}
        Filter
      </button>
      <button
        type="button"
        class={classes('ghost board-act view-whole', sorted && 'on')}
        aria-haspopup="menu"
        title="The order every column shows its cards in, where it says none of its own"
        onClick={(event) =>
          open(
            event.currentTarget,
            SORTS.map(({ sort, label }): Offered => ({ label, chosen: props.chosen.sort === sort, act: () => props.onChosen({ ...props.chosen, sort }) })),
            'Sort this view',
          )
        }
      >
        {signs.sort()}
        Sort
      </button>
    </>
  );
}

/** What the chips under the row of views are drawn with. */
export interface ChipsProps extends WholeProps {
  /** The view as the reader has it is not as it is saved. */
  drafted: boolean;
  /** Keeps it with the view, for everybody; not given where the view is not the reader's to change. */
  onSave?: () => void;
  onReset: () => void;
}

/** How the whole view is held and ordered, a chip at a time, each taken away by its ×; and while that is the reader's alone, Reset and Save. */
export function ViewChips(props: ChipsProps) {
  const chips = chipsOf(props.chosen, props.fields, props.say);
  if (chips.length === 0 && !props.drafted) return null;
  const reopen = (chip: Chip, from: HTMLElement) => {
    if (offeredBy(from)) return putAway();
    const box = from.getBoundingClientRect();
    const one = filters(props.fields, props.rows, props.columns, props.chosen.only, props.stamps).find((each) => each.field.name === chip.key);
    const lines = one
      ? switches(one, props)
      : SORTS.map(({ sort, label }): Offered => ({ label, chosen: props.chosen.sort === (sort as Sort), act: () => props.onChosen({ ...props.chosen, sort }) }));
    offer({ x: box.left, y: box.bottom + 2 }, lines, { from, label: chip.key === 'sort' ? 'Sort this view' : `Filter by ${filterCalled(chip.key, props.fields)}`, wide: 200, fit: true });
  };
  return (
    <div class="view-chips" role="group" aria-label="How this view is filtered and sorted">
      {chips.map((chip) => (
        <span key={chip.key} class="view-chip" data-chip={chip.key}>
          <button type="button" class="ghost view-chip-said" aria-haspopup="menu" aria-label={chip.said} title={chip.said} onClick={(event) => reopen(chip, event.currentTarget)}>
            {chip.key === 'sort' ? signs.sort() : signs.filter()}
            <span class="view-chip-label">{chip.label}:</span>
            {chip.things.map((one, nth) => (
              <Fragment key={one.thing}>
                {nth > 0 && <span class="faint"> or </span>}
                {worded(props.fields.find((field) => field.name === chip.key)) ? <Tag of={one.said} small /> : <span>{one.said}</span>}
              </Fragment>
            ))}
          </button>
          <button type="button" class="ghost icon view-chip-out" aria-label={`Remove ${chip.said}`} title="Remove" onClick={() => props.onChosen(withoutChip(props.chosen, chip.key))}>
            {signs.cross()}
          </button>
        </span>
      ))}
      {props.drafted && (
        <span class="view-chips-acts">
          {!props.onSave && <span class="faint">Only you see this</span>}
          <button type="button" class="ghost" title="Back to the filter and order the view is saved with" onClick={props.onReset}>
            Reset
          </button>
          {props.onSave && (
            <button type="button" class="primary" title="Keep this filter and order with the view, for everybody who looks at it" onClick={props.onSave}>
              Save
            </button>
          )}
        </span>
      )}
    </div>
  );
}

/**
 * Filter and Sort of a table that is not a board: each opens the Tools panel beside it on that tab, where the view's
 * filter (saved with it) and the reader's own sort of it are, and is marked while the view is held or sorted.
 */
export function PanelButtons({ held, sorted, what, onShow }: { held: boolean; sorted: boolean; what: string; onShow: (tab: 'filter' | 'sort') => void }) {
  return (
    <>
      <button type="button" class={classes('ghost board-act view-whole', held && 'on')} title={`Show only some of the ${what}s of this view`} onClick={() => onShow('filter')}>
        {signs.filter()}
        Filter
      </button>
      <button type="button" class={classes('ghost board-act view-whole', sorted && 'on')} title={`The order this view shows its ${what}s in`} onClick={() => onShow('sort')}>
        {signs.sort()}
        Sort
      </button>
    </>
  );
}
