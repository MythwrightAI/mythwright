// A view's Filter and Sort, as Notion has them under a view: each a button in
// the row of tools under its tabs that drops a panel down under it, and what
// is in force a chip in a row under the tools. Filter lists the columns (what
// is typed narrows them); one chosen is a new filter, opened at once in its
// editor (`filtermenu.tsx`). Each filter is a chip saying its column, what it
// is to be and what it is given; pressed, it opens its editor; its × takes it
// away. All of them hold at once ("and"); rules joined by "or" are a filter
// group, one chip that opens the group's builder (`filtergroup.tsx`), as
// Notion's advanced filter is. Sort lists what the view is sorted by
// (`sortmenu.tsx`), one chip for all of it. What is chosen is a change to
// the view: the reader's own until saved for everybody, as any change to a
// view everybody sees is (`drafts.ts`).
//
// The column menu's Filter asks for a filter of its column here (`askFilter`),
// and the palette presses the buttons: everything that filters or sorts a
// view comes to these panels, which a panel's line can draw too.

import { signal } from '@preact/signals';
import type { ComponentChildren } from 'preact';
import { useEffect, useRef, useState } from 'preact/hooks';
import { QueryLine, readLine, withRead } from '../queryline.ts';
import type { Queried } from '../queryline.ts';
import { begun, conditionSaid, filterable, partSaid } from '../filtering.ts';
import type { Condition, FilterPart } from '../filtering.ts';
import { groupSaid, grouped, isGroup, joinOf, partsOf } from '../filtergroups.ts';
import type { Clause, Join } from '../filtergroups.ts';
import { heading } from '../table.ts';
import type { Field, Row, Sort } from '../table.ts';
import type { Colouring } from '../tinting.ts';
import { classes, many } from '../util.ts';
import { Dropdown } from './dropdown.tsx';
import { ColumnPick, FilterEditor } from './filtermenu.tsx';
import { GroupEditor } from './filtergroup.tsx';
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
  filter: FilterPart[];
  sorts: Sort[];
  onFilter: (next: FilterPart[]) => void;
  onSorts: (next: Sort[]) => void;
  /** How a thing a column holds is said: a record by what it is called, somebody by name. */
  say: (field: string, thing: string) => string;
  /** What a record of it is called: a card, a row. */
  what: string;
  /** Why it is sorted by one column at most, where it is. */
  single?: string;
  /** What colours its rows and cells, in order (`tinting.ts`), and what changes it: not given, the page colours nothing. */
  colours?: Colouring[];
  onColours?: (next: Colouring[]) => void;
}

/** What a view is sorted by, as its chip says it: one column and its way (`Points ↓`), or how many (`2 sorts`). */
export function sortsSaid(fields: Field[], sorts: Sort[]): string {
  const named = (name: string) => heading(fields.find((field) => field.name === name) ?? { name });
  return sorts.length === 1 ? `${named(sorts[0]!.field)} ${sorts[0]!.down ? '↓' : '↑'}` : `${sorts.length} sorts`;
}

/** A filter of a column asked for from outside the row of tools: its column's menu. */
const asked = signal<{ at: string; field: string } | null>(null);

/** Asks the view kept at `at` for a filter by `field`, opened in its editor. */
export function askFilter(at: string, field: string): void {
  asked.value = { at, field };
}

type Open = { what: 'pick'; opener: HTMLElement } | { what: 'edit'; at: number; opener: HTMLElement } | { what: 'group'; at: number; opener: HTMLElement } | { what: 'sortpick'; opener: HTMLElement } | { what: 'sort'; opener: HTMLElement };

/**
 * What was chosen of each view's filter and sort and is not yet said back by the view, by where the view is kept
 * (`at`): one for every place that draws the view's Filter and Sort (the dropdowns under its tabs, the lines of its
 * Tools panel), so that they are one state and never two copies.
 */
const chosen = signal<Record<string, Chosen>>({});

/** What was chosen of a view and is not yet said back by it. */
interface Chosen {
  filter?: FilterPart[];
  sorts?: Sort[];
  colours?: Colouring[];
}

const same = (a: unknown, b: unknown) => JSON.stringify(a) === JSON.stringify(b);

/** Keeps what was chosen of the view at `at`, or lets it go where nothing is. */
function choose(at: string, now: Chosen): void {
  const { [at]: _, ...rest } = chosen.peek();
  chosen.value = now.filter || now.sorts || now.colours ? { ...rest, [at]: now } : rest;
}

/** A view's filter and sort as they are drawn, with the latest of them for a change made before the page is drawn again. */
export type Tuned = TuneProps & { now: () => { filter: FilterPart[]; sorts: Sort[]; colours: Colouring[] } };

/**
 * A view's filter and sort as whatever draws them has them: what was chosen stands until the view comes back saying it
 * (a change is saved a moment after it is made, and a second made meanwhile is made on the first, not on the view as it
 * was before either), of the view it was chosen on alone. `now` is the latest of it, for a change made before the page
 * is drawn again. Every place that draws a view's Filter or Sort holds it through this.
 */
export function useTuned(given: TuneProps): Tuned {
  const own = chosen.value[given.at] ?? {};
  const caughtUp = `${given.at}${JSON.stringify(given.filter)}${JSON.stringify(given.sorts)}${JSON.stringify(given.colours ?? [])}`;
  useEffect(() => {
    const was = chosen.peek()[given.at];
    if (!was) return;
    const next = {
      filter: was.filter && !same(was.filter, given.filter) ? was.filter : undefined,
      sorts: was.sorts && !same(was.sorts, given.sorts) ? was.sorts : undefined,
      colours: was.colours && !same(was.colours, given.colours ?? []) ? was.colours : undefined,
    };
    if (!same(next, was)) choose(given.at, next);
  }, [caughtUp]);
  const latest = useRef(given);
  latest.current = given;
  const now = () => {
    const was = chosen.peek()[latest.current.at] ?? {};
    return { filter: was.filter ?? latest.current.filter, sorts: was.sorts ?? latest.current.sorts, colours: was.colours ?? latest.current.colours ?? [] };
  };
  return {
    ...given,
    filter: own.filter ?? given.filter,
    sorts: own.sorts ?? given.sorts,
    colours: own.colours ?? given.colours,
    now,
    // What comes to the view as it is said now is nothing chosen: nothing would say it back.
    onFilter: (filter) => {
      choose(latest.current.at, { ...chosen.peek()[latest.current.at], filter: same(filter, latest.current.filter) ? undefined : filter });
      latest.current.onFilter(filter);
    },
    onSorts: (sorts) => {
      choose(latest.current.at, { ...chosen.peek()[latest.current.at], sorts: same(sorts, latest.current.sorts) ? undefined : sorts });
      latest.current.onSorts(sorts);
    },
    onColours: given.onColours
      ? (colours) => {
          choose(latest.current.at, { ...chosen.peek()[latest.current.at], colours: same(colours, latest.current.colours ?? []) ? undefined : colours });
          latest.current.onColours?.(colours);
        }
      : undefined,
  };
}

/**
 * The Filter and Sort buttons, the chips of what is in force, and the panel one of them opened: drawn apart, opened as
 * one. `sortless`, of a chart (card 1060), offers no Sort and says none: a chart puts its bars in an order of its own,
 * and a sort its view was saved with stays with it.
 */
export function useTune(given: TuneProps, sortless = false): { buttons: ComponentChildren; chips: ComponentChildren; query: (line: string) => Promise<Queried> } {
  const props = useTuned(given);
  const [open, setOpen] = useState<Open | null>(null);
  // Another view looked at puts away what was open on the one before.
  useEffect(() => setOpen(null), [given.at]);
  const filterButton = useRef<HTMLButtonElement>(null);
  const sortButton = useRef<HTMLButtonElement>(null);
  const close = () => setOpen(null);
  // The latest of what is chosen, for a change made before the page is drawn again.
  const latest = {
    get current() {
      return { ...props.now(), onFilter: props.onFilter, onSorts: props.onSorts };
    },
  };
  const added = (field: Field, opener: HTMLElement) => {
    const now = latest.current.filter;
    const there = now.findIndex((one) => !isGroup(one) && one.field === field.name);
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
  const sorted = !sortless && props.sorts.length > 0;
  const named = (name: string) => heading(props.fields.find((field) => field.name === name) ?? { name });
  const kindOf = (name: string) => props.fields.find((field) => field.name === name)?.kind ?? 'text';
  // The condition being edited: as the filter has it, or as it last had it while the view is read again under it.
  const lastEdited = useRef<Condition | undefined>(undefined);
  const editingPart = open?.what === 'edit' ? props.filter[open.at] : undefined;
  const editing = open?.what === 'edit' ? ((editingPart && !isGroup(editingPart) ? editingPart : undefined) ?? lastEdited.current) : undefined;
  lastEdited.current = editing;
  // The group being built, the same way.
  const lastGroup = useRef<FilterPart | undefined>(undefined);
  const groupPart = open?.what === 'group' ? props.filter[open.at] : undefined;
  const building = open?.what === 'group' ? ((groupPart && isGroup(groupPart) ? groupPart : undefined) ?? lastGroup.current) : undefined;
  lastGroup.current = building;
  // A group added from Filter: rules any one of which holds, the reason for a group beside the chips, which all hold.
  const addGroup = (opener: HTMLElement) => {
    const now = latest.current.filter;
    const first = props.fields.find(filterable);
    latest.current.onFilter([...now, grouped<Condition>('any', first ? [begun(first)] : [])]);
    setOpen({ what: 'group', at: now.length, opener });
  };
  // With no sort, Sort is the columns to sort by and never an editor of nothing (card 1062): opened so, or come to it
  // as the last sort is taken away.
  const what = open?.what === 'sort' && props.sorts.length === 0 ? 'sortpick' : open?.what;

  const panel = open && !(open.what === 'edit' && !editing) && !(open.what === 'group' && !building) && (
    <Dropdown
      opener={open.opener}
      width={what === 'pick' || what === 'sortpick' ? 260 : what === 'group' ? 560 : 340}
      // The sorts are as wide as what they hold, no wider than that (card 1062).
      fit={what === 'sort'}
      label={what === 'pick' ? 'Add a filter' : what === 'edit' ? `Filter by ${editing ? named(editing.field) : ''}` : what === 'group' ? 'Filter group' : what === 'sortpick' ? 'Sort by' : 'Sort this view'}
      step={open.what === 'edit' || open.what === 'group' ? `${open.what} ${open.at}` : what}
      shows={`${what}${what === 'edit' ? JSON.stringify(editing) : ''}${what === 'group' ? JSON.stringify(building) : ''}${JSON.stringify(props.sorts)}`}
      onClose={close}
    >
      {open.what === 'pick' && (
        <ColumnPick
          fields={props.fields}
          label="Filter by"
          onPick={(field) => added(field, open.opener)}
          more={
            <button type="button" class="ghost tune-pick-group" title="Rules joined by and or by or, held together as one filter" onClick={() => addGroup(open.opener)}>
              {signs.plus()}
              Add a filter group
            </button>
          }
        />
      )}
      {open.what === 'group' && building && isGroup(building) && (
        <GroupEditor<Condition>
          join={joinOf(building)}
          parts={partsOf(building)}
          fresh={() => {
            const first = props.fields.find(filterable);
            return first ? begun(first) : { field: '', is: 'contains' };
          }}
          leaf={(rule, change) => <ViewRule tune={props} rule={rule} onChange={change} />}
          onChange={(join: Join, parts: Clause<Condition>[]) => latest.current.onFilter(latest.current.filter.map((one, nth) => (nth === open.at ? grouped(join, parts) : one)))}
        />
      )}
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
      {what === 'sortpick' && (
        <ColumnPick
          fields={props.fields}
          label="Sort by"
          onPick={(field) => {
            latest.current.onSorts([{ field: field.name, down: false }]);
            setOpen({ what: 'sort', opener: open.opener });
          }}
        />
      )}
      {what === 'sort' && <SortEditor fields={props.fields} sorts={props.sorts} single={props.single} onChange={(next) => latest.current.onSorts(next)} />}
    </Dropdown>
  );

  const buttons = (
    <>
      <button
        ref={filterButton}
        type="button"
        aria-label="Filter"
        class={classes('ghost board-act view-whole view-tune-icon view-filter-open', filtered && 'on')}
        aria-haspopup="dialog"
        aria-expanded={open?.what === 'pick'}
        title={`Filter: show only the ${many(props.what)} that meet some conditions`}
        onClick={(event) => toggle({ what: 'pick', opener: event.currentTarget })}
      >
        {signs.filter()}
      </button>
      {!sortless && <button
        ref={sortButton}
        type="button"
        aria-label="Sort"
        class={classes('ghost board-act view-whole view-tune-icon view-sort-open', sorted && 'on')}
        aria-haspopup="dialog"
        aria-expanded={open?.what === 'sort' || open?.what === 'sortpick'}
        title={`Sort: the order this view shows its ${many(props.what)} in`}
        onClick={(event) => toggle({ what: sorted ? 'sort' : 'sortpick', opener: event.currentTarget })}
      >
        {signs.sort()}
      </button>}
      {panel}
    </>
  );

  const sortSaid = sortsSaid(props.fields, props.sorts);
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
          if (isGroup(one)) {
            const whole = partSaid(props.fields, one, props.say);
            return (
              <span key={`${at}.group`} class="view-chip view-chip-group" data-chip="group">
                <button type="button" class="ghost view-chip-said" aria-haspopup="dialog" aria-label={`Filter group: ${whole}`} title={whole} onClick={(event) => setOpen({ what: 'group', at, opener: event.currentTarget })}>
                  {signs.filter()}
                  <span class="truncate">{groupSaid(one)}</span>
                </button>
                <button
                  type="button"
                  class="ghost icon view-chip-out"
                  aria-label={`Remove the filter group: ${whole}`}
                  title="Remove"
                  onClick={() => {
                    if (open?.what === 'group' || open?.what === 'edit') close();
                    props.onFilter(props.filter.filter((_, nth) => nth !== at));
                  }}
                >
                  {signs.cross()}
                </button>
              </span>
            );
          }
          const said = conditionSaid(kindOf(one.field), one, (thing) => props.say(one.field, thing));
          return (
            <span key={`${at}.${one.field}`} class="view-chip" data-chip={one.field}>
              <button type="button" class="ghost view-chip-said" aria-haspopup="dialog" aria-label={`${named(one.field)}: ${said}`} title={`${named(one.field)}: ${said}`} onClick={(event) => setOpen({ what: 'edit', at, opener: event.currentTarget })}>
                <span class="view-chip-label">{named(one.field)}:</span>
                {one.is === 'any' && worded(props.fields.find((field) => field.name === one.field)) && Array.isArray(one.value) ? (
                  one.value.map((thing) => <Tag key={String(thing)} of={thing} field={props.fields.find((field) => field.name === one.field)} small />)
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
                  if (open?.what === 'edit' || open?.what === 'group') close();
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
  // A line typed in the search, read by the daemon: what it says held at once with what is in force, as a chip each.
  const query = async (line: string) => {
    const read = await readLine(props.at, line);
    if (read.filter.length > 0) latest.current.onFilter(withRead(latest.current.filter, read.filter));
    return read;
  };
  return { buttons, chips, query };
}

/** One rule of a view's filter group: its column chosen in it, what it is to be and what it is given, as a filter's own
 * editor draws them (`FilterEditor`). */
export function ViewRule({ tune, rule, onChange }: { tune: Pick<TuneProps, 'fields' | 'rows' | 'say'>; rule: Condition; onChange: (next: Condition) => void }) {
  return <FilterEditor fields={tune.fields} rows={tune.rows} say={tune.say} condition={rule} onChange={onChange} onField={(field) => onChange(begun(field))} />;
}

/**
 * The row of a view's tools: Filter and Sort, with its search (the page's own, as `children`) after them, and under it the
 * chips of what is in force. What stands at the row's right end (`end`: the draft note, `drafted.tsx`) is drawn over the
 * row's own room, so that it comes and goes without moving the chips or the table under them; a New button (`adds`)
 * stands at the end, the note beside it, and the view's Layout gear (`gear`) last of all, across from Filter, Sort and
 * search (card 1052).
 */
export function TuneRow({ children, end, adds, gear, ...props }: TuneProps & { children: ComponentChildren; end?: ComponentChildren; adds?: ComponentChildren; gear?: ComponentChildren }) {
  const tune = useTune(props);
  return (
    <>
      <ViewTools>
        {tune.buttons}
        <QueryLine.Provider value={tune.query}>{children}</QueryLine.Provider>
        {adds}
        {end}
        {gear}
      </ViewTools>
      {tune.chips}
    </>
  );
}
