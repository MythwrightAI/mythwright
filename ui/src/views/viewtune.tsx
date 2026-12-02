// A view's Filter and Sort, as Notion has them under a view: each a button in
// the row of tools under its tabs that drops a panel down under it, and what
// is in force a chip in a row under the tools. Filter lists the columns (what
// is typed narrows them); one chosen is a new filter, opened at once in its
// editor (`filtermenu.tsx`). Each filter is a chip saying its column, what it
// is to be and what it is given; pressed, it opens its editor; its × takes it
// away. All of them hold at once ("and"). Sort lists what the view is sorted
// by (`sortmenu.tsx`), one chip for all of it. What is chosen is a change to
// the view: the reader's own until saved for everybody, as any change to a
// view everybody sees is (`drafts.ts`).
//
// The column menu's Filter asks for a filter of its column here (`askFilter`),
// and the palette presses the buttons: everything that filters or sorts a
// view comes to these panels, which a panel's line can draw too.

import { signal } from '@preact/signals';
import type { ComponentChildren } from 'preact';
import { useEffect, useRef, useState } from 'preact/hooks';
import { begun, conditionSaid } from '../filtering.ts';
import type { Condition } from '../filtering.ts';
import { heading } from '../table.ts';
import type { Field, Row, Sort } from '../table.ts';
import { classes } from '../util.ts';
import { Dropdown } from './dropdown.tsx';
import { ColumnPick, FilterEditor } from './filtermenu.tsx';
import { signs } from './signs.tsx';
import { SortEditor } from './sortmenu.tsx';
import { Tag, worded } from './tag.tsx';
import { ViewTools } from './viewfind.tsx';

/** What a view's Filter and Sort are drawn with, and what changes them. */
export interface TuneProps {
  /** Where the view is kept (`<project>.<table>.<view>`): what a column's menu asks for a filter by. */
  at: string;
  /** Every column the view can be filtered and sorted by, what every row has among them. */
  fields: Field[];
  /** The rows in hand, for what a column holds to be offered. */
  rows: Row[];
  filter: Condition[];
  sorts: Sort[];
  onFilter: (next: Condition[]) => void;
  onSorts: (next: Sort[]) => void;
  /** How a thing a column holds is said: a record by what it is called, somebody by name. */
  say: (field: string, thing: string) => string;
  /** What a record of it is called: a card, a row. */
  what: string;
  /** Why it is sorted by one column at most, where it is. */
  single?: string;
}

/** A filter of a column asked for from outside the row of tools: its column's menu. */
const asked = signal<{ at: string; field: string } | null>(null);

/** Asks the view kept at `at` for a filter by `field`, opened in its editor. */
export function askFilter(at: string, field: string): void {
  asked.value = { at, field };
}

type Open = { what: 'pick'; opener: HTMLElement } | { what: 'edit'; at: number; opener: HTMLElement } | { what: 'sortpick'; opener: HTMLElement } | { what: 'sort'; opener: HTMLElement };

/** The Filter and Sort buttons, the chips of what is in force, and the panel one of them opened: drawn apart, opened as one. */
function useTune(given: TuneProps): { buttons: ComponentChildren; chips: ComponentChildren } {
  // What was chosen here stands until the view comes back saying it: a change is saved a moment after it is made, and
  // a second made meanwhile is made on the first, not on the view as it was before either.
  // Of the view it was chosen on alone: another view looked at has its own.
  const [kept, setOwn] = useState<{ at: string; filter?: Condition[]; sorts?: Sort[] }>({ at: given.at });
  const own = kept.at === given.at ? kept : { at: given.at };
  const same = (a: unknown, b: unknown) => JSON.stringify(a) === JSON.stringify(b);
  const caughtUp = `${given.at}${JSON.stringify(given.filter)}${JSON.stringify(given.sorts)}`;
  useEffect(
    () =>
      setOwn((was) =>
        was.at !== given.at
          ? { at: given.at }
          : { at: was.at, filter: was.filter && !same(was.filter, given.filter) ? was.filter : undefined, sorts: was.sorts && !same(was.sorts, given.sorts) ? was.sorts : undefined },
      ),
    [caughtUp],
  );
  const props: TuneProps = {
    ...given,
    filter: own.filter ?? given.filter,
    sorts: own.sorts ?? given.sorts,
    onFilter: (filter) => {
      latest.current = { ...latest.current, filter };
      setOwn((was) => ({ ...(was.at === given.at ? was : {}), at: given.at, filter }));
      given.onFilter(filter);
    },
    onSorts: (sorts) => {
      latest.current = { ...latest.current, sorts };
      setOwn((was) => ({ ...(was.at === given.at ? was : {}), at: given.at, sorts }));
      given.onSorts(sorts);
    },
  };
  const [open, setOpen] = useState<Open | null>(null);
  // Another view looked at puts away what was open on the one before.
  useEffect(() => setOpen(null), [given.at]);
  const filterButton = useRef<HTMLButtonElement>(null);
  const sortButton = useRef<HTMLButtonElement>(null);
  const close = () => setOpen(null);
  // The latest of what is chosen, for a change made before the page is drawn again.
  const latest = useRef(props);
  latest.current = { ...props, onFilter: props.onFilter, onSorts: props.onSorts };
  const added = (field: Field, opener: HTMLElement) => {
    const now = latest.current.filter;
    const there = now.findIndex((one) => one.field === field.name);
    if (there >= 0) return setOpen({ what: 'edit', at: there, opener });
    latest.current.onFilter([...now, begun(field)]);
    setOpen({ what: 'edit', at: now.length, opener });
  };
  // A column's menu asked for a filter by its column: added, and opened under Filter.
  const wanted = asked.value;
  useEffect(() => {
    if (!wanted || wanted.at !== props.at || !filterButton.current) return;
    asked.value = null;
    const field = props.fields.find((one) => one.name === wanted.field);
    if (field) added(field, filterButton.current);
  }, [wanted, props.at]);
  const toggle = (next: Open) => setOpen((was) => (was && was.opener === next.opener && was.what !== 'edit' ? null : next));
  const filtered = props.filter.length > 0;
  const sorted = props.sorts.length > 0;
  const named = (name: string) => heading(props.fields.find((field) => field.name === name) ?? { name });
  const kindOf = (name: string) => props.fields.find((field) => field.name === name)?.kind ?? 'text';
  // The condition being edited: as the filter has it, or as it last had it while the view is read again under it.
  const lastEdited = useRef<Condition | undefined>(undefined);
  const editing = open?.what === 'edit' ? (props.filter[open.at] ?? lastEdited.current) : undefined;
  lastEdited.current = editing;

  const panel = open && !(open.what === 'edit' && !editing) && (
    <Dropdown
      opener={open.opener}
      width={open.what === 'pick' || open.what === 'sortpick' ? 260 : 340}
      label={open.what === 'pick' ? 'Add a filter' : open.what === 'edit' ? `Filter by ${editing ? named(editing.field) : ''}` : open.what === 'sortpick' ? 'Sort by' : 'Sort this view'}
      step={open.what === 'edit' ? `edit ${open.at}` : open.what}
      shows={`${open.what}${open.what === 'edit' ? JSON.stringify(editing) : ''}${JSON.stringify(props.sorts)}`}
      onClose={close}
    >
      {open.what === 'pick' && <ColumnPick fields={props.fields} label="Filter by" onPick={(field) => added(field, open.opener)} />}
      {open.what === 'edit' && editing && (
        <FilterEditor
          fields={props.fields}
          rows={props.rows}
          say={props.say}
          condition={editing}
          onChange={(next) => latest.current.onFilter(latest.current.filter.map((one, nth) => (nth === open.at ? next : one)))}
          onRemove={() => {
            latest.current.onFilter(latest.current.filter.filter((_, nth) => nth !== open.at));
            close();
            (filterButton.current ?? open.opener).focus();
          }}
        />
      )}
      {open.what === 'sortpick' && (
        <ColumnPick
          fields={props.fields}
          label="Sort by"
          onPick={(field) => {
            latest.current.onSorts([{ field: field.name, down: false }]);
            setOpen({ what: 'sort', opener: open.opener });
          }}
        />
      )}
      {open.what === 'sort' && <SortEditor fields={props.fields} sorts={props.sorts} single={props.single} onChange={(next) => latest.current.onSorts(next)} />}
    </Dropdown>
  );

  const buttons = (
    <>
      <button
        ref={filterButton}
        type="button"
        class={classes('ghost board-act view-whole view-filter-open', filtered && 'on')}
        aria-haspopup="dialog"
        aria-expanded={open?.what === 'pick'}
        title={`Show only the ${props.what}s that meet some conditions`}
        onClick={(event) => toggle({ what: 'pick', opener: event.currentTarget })}
      >
        {signs.filter()}
        Filter
      </button>
      <button
        ref={sortButton}
        type="button"
        class={classes('ghost board-act view-whole view-sort-open', sorted && 'on')}
        aria-haspopup="dialog"
        aria-expanded={open?.what === 'sort' || open?.what === 'sortpick'}
        title={`The order this view shows its ${props.what}s in`}
        onClick={(event) => toggle({ what: sorted ? 'sort' : 'sortpick', opener: event.currentTarget })}
      >
        {signs.sort()}
        Sort
      </button>
      {panel}
    </>
  );

  const sortSaid = props.sorts.length === 1 ? `${named(props.sorts[0]!.field)} ${props.sorts[0]!.down ? '↓' : '↑'}` : `${props.sorts.length} sorts`;
  const chips =
    filtered || sorted ? (
      <div class="view-chips" role="group" aria-label="How this view is filtered and sorted">
        {sorted && (
          <span class="view-chip" data-chip="sort">
            <button type="button" class="ghost view-chip-said" aria-haspopup="dialog" aria-label={`Sorted by ${props.sorts.map((one) => named(one.field)).join(', then ')}`} title="What this view is sorted by" onClick={(event) => toggle({ what: 'sort', opener: event.currentTarget })}>
              {signs.sort()}
              <span class="truncate">{sortSaid}</span>
            </button>
          </span>
        )}
        {props.filter.map((one, at) => {
          const said = conditionSaid(kindOf(one.field), one, (thing) => props.say(one.field, thing));
          return (
            <span key={`${at}.${one.field}`} class="view-chip" data-chip={one.field}>
              <button type="button" class="ghost view-chip-said" aria-haspopup="dialog" aria-label={`${named(one.field)}: ${said}`} title={`${named(one.field)}: ${said}`} onClick={(event) => setOpen({ what: 'edit', at, opener: event.currentTarget })}>
                <span class="view-chip-label">{named(one.field)}:</span>
                {one.is === 'any' && worded(props.fields.find((field) => field.name === one.field)) && Array.isArray(one.value) ? (
                  one.value.map((thing) => <Tag key={String(thing)} of={thing} small />)
                ) : (
                  <span class="truncate">{said}</span>
                )}
              </button>
              <button
                type="button"
                class="ghost icon view-chip-out"
                aria-label={`Remove the filter ${named(one.field)}: ${said}`}
                title="Remove"
                onClick={() => {
                  // Taken away while its editor is open, the editor goes with it.
                  if (open?.what === 'edit') close();
                  props.onFilter(props.filter.filter((_, nth) => nth !== at));
                }}
              >
                {signs.cross()}
              </button>
            </span>
          );
        })}
        {filtered && (
          <button type="button" class="ghost view-chip-add" aria-haspopup="dialog" title="Add another filter: every one holds at once" onClick={(event) => toggle({ what: 'pick', opener: event.currentTarget })}>
            {signs.plus()}
            Add filter
          </button>
        )}
      </div>
    ) : null;
  return { buttons, chips };
}

/**
 * The row of a view's tools (its search, the page's own, as `children`), with Filter and Sort after it, and under it the
 * chips of what is in force. What stands at the row's right end (`end`: the draft note, `drafted.tsx`) is drawn over the
 * row's own room, so that it comes and goes without moving the chips or the table under them.
 */
export function TuneRow({ children, end, ...props }: TuneProps & { children: ComponentChildren; end?: ComponentChildren }) {
  const tune = useTune(props);
  return (
    <>
      <ViewTools>
        {children}
        {tune.buttons}
        {end}
      </ViewTools>
      {tune.chips}
    </>
  );
}
