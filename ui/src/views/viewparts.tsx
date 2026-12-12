// The view's own lines of the Tools panel's list (`tabletools.tsx`), and the
// parts they open, as Notion's view settings are: the view's name written in
// place at the top, then Layout, Property visibility, Filter, Sort, Group,
// Load limit, Conditional colour (`colourpart.tsx`), Chart where the page has
// one, Copy link to view, and Remove this view.
//
// Each part draws what the page's own controls draw: Layout and Property
// visibility are the layout popover's panel (`LayoutPanel`) held to what
// the line is about; Filter and Sort are the editors the dropdowns under a
// view's Filter and Sort draw (`filtermenu.tsx`, `sortmenu.tsx`), on the
// same state (`useTuned`), so that a filter chosen here is a chip under the
// view at once and one chosen there is a line here. Every change is a change
// to the view as any is: the reader's draft of a view everybody sees until
// saved for everybody (`drafted.tsx`). Nothing is decided here.

import type { ComponentChildren } from 'preact';
import { useState } from 'preact/hooks';
import { asShown } from '../cardfields.ts';
import { BEGUN, STARTS, dependsOf } from '../blocked.ts';
import { FREEDS, chooseFreed, freedOf } from '../crossboard.ts';
import type { Freed } from '../crossboard.ts';
import type { Start } from '../blocked.ts';
import { startBlocked, turnOnDependencies } from '../shaped.ts';
import { attempt } from '../store.ts';
import { viewLink } from '../address.ts';
import { begun, conditionSaid, filterable, partSaid } from '../filtering.ts';
import type { Condition } from '../filtering.ts';
import { groupSaid, grouped, isGroup, joinOf, partsOf } from '../filtergroups.ts';
import { GroupEditor } from './filtergroup.tsx';
import { heading, titled } from '../table.ts';
import type { Field } from '../table.ts';
import { ColumnPick, FilterEditor } from './filtermenu.tsx';
import { COLUMNED, GROUPED, LayoutMark, LayoutPanel } from './layouts.tsx';
import type { LayoutMenuProps } from './layouts.tsx';
import { FieldMark } from './mark.tsx';
import { copy } from './pagehead.tsx';
import { signs } from './signs.tsx';
import { SortEditor } from './sortmenu.tsx';
import { LoadPart } from './loadpart.tsx';
import { ColoursPart } from './colourpart.tsx';
import { appearance } from '../appearancekept.ts';
import { loadSaid, pageSize } from '../paging.ts';
import type { Detail, ToolLine } from './tabledetails.tsx';
import { sortsSaid, ViewRule } from './viewtune.tsx';
import type { Tuned } from './viewtune.tsx';

/** What the view's lines and parts are drawn from. */
export interface ViewOf {
  /** How the view is laid out, and what changes it, as the layout popover has it. */
  layout: LayoutMenuProps;
  /** Its filter and sort, held as the dropdowns under it hold them. */
  tune: Tuned;
  /** The table it is a view of. */
  of: { project: string; name: string };
  /** Whether the page has a chart of it. */
  chart: boolean;
}

/** What a field is called among the view's columns. */
const namedIn = (fields: Field[], name: string) => heading(fields.find((field) => field.name === name) ?? { name });

/** How many of how many are shown, where a view shows some of its columns or a board's cards some of what every row has. */
function shownOf(layout: LayoutMenuProps): string | null {
  if (COLUMNED.includes(layout.layout) && layout.columns && layout.columns.length > 0 && layout.onColumn) return `${layout.columns.filter((one) => one.shown).length} of ${layout.columns.length} shown`;
  if (layout.layout === 'board' && layout.properties && layout.properties.length > 0 && layout.onProperty) return `${layout.properties.filter((one) => one.shown).length} of ${layout.properties.length} shown`;
  return null;
}

/** Whether the view can be gathered in groups as it is laid out, by something its rows name. */
const groups = (layout: LayoutMenuProps) => GROUPED.includes(layout.layout) && !!layout.groups && layout.groups.length > 0 && !!layout.onGroup;

/** How the view is laid out where it can be read a page at a time so: a table's rows and a board's columns (`paging.ts`). */
const loads = (layout: LayoutMenuProps) => ((layout.layout === 'table' || layout.layout === 'board') && layout.onPages ? layout.layout : null);

/** Whether the view's rows can be coloured by rules as it is laid out: a table, a list, a gallery and a board draw them (`tinting.ts`). */
const colours = (view: ViewOf) => !!view.tune.onColours && ['table', 'list', 'gallery', 'board'].includes(view.layout.layout);

/** The parts of the view's lines the page has, as it is laid out now. */
export function viewHas(view: ViewOf, part: string): boolean {
  if (part === 'properties') return shownOf(view.layout) !== null;
  if (part === 'group') return groups(view.layout);
  if (part === 'load') return loads(view.layout) !== null;
  if (part === 'chart') return view.chart && view.layout.layout !== 'chart';
  if (part === 'colours') return colours(view);
  return part === 'layout' || part === 'filter' || part === 'sort' || part === 'dependencies';
}

/** The view's name, written in place: Enter or leaving the field keeps it, Escape leaves it as it was. */
function ViewName({ name, onRename }: { name: string; onRename: (name: string) => void }) {
  return (
    <input
      class="tools-name"
      aria-label="What this view is called"
      title="What this view is called: Enter keeps it"
      defaultValue={titled(name)}
      key={name}
      onFocusOut={(event) => {
        const next = event.currentTarget.value.trim();
        if (next && next !== titled(name)) onRename(next);
        else event.currentTarget.value = titled(name);
      }}
      onKeyDown={(event) => {
        if (event.key === 'Enter') event.currentTarget.blur();
        if (event.key !== 'Escape') return;
        // Escape is the field's: the name is left as it was.
        event.preventDefault();
        event.currentTarget.value = titled(name);
        event.currentTarget.select();
      }}
    />
  );
}

/** The view's name at the top of the list and its settings, a line each, in Notion's order. */
export function viewLines(view: ViewOf, open: (at: string) => void): { top: ComponentChildren; group: Detail } {
  const { layout, tune, of } = view;
  const way = layout.layouts.find((one) => one.kind === layout.layout);
  const opens = (at: string) => ({ opens: at, act: () => open(at) });
  const lines: ToolLine[] = [{ label: 'Layout', mark: <LayoutMark kind={layout.layout} />, hint: way?.name ?? titled(layout.layout), ...opens('layout') }];
  const shown = shownOf(layout);
  if (shown !== null) lines.push({ label: 'Property visibility', mark: signs.eye(), hint: shown, ...opens('properties') });
  const filters = tune.filter.length;
  lines.push({ label: 'Filter', mark: signs.filter(), hint: filters === 0 ? 'None' : `${filters} ${filters === 1 ? 'filter' : 'filters'}`, ...opens('filter') });
  lines.push({ label: 'Sort', mark: signs.sort(), hint: tune.sorts.length === 0 ? 'None' : sortsSaid(tune.fields, tune.sorts), ...opens('sort') });
  if (groups(layout)) lines.push({ label: 'Group', mark: signs.bands(), hint: layout.group ? namedIn(layout.groups ?? [], layout.group) : 'None', ...opens('group') });
  // Whether a row can wait on others, as Notion's Dependencies: turned on here for any table (`DependenciesPart`).
  lines.push({ label: 'Dependencies', mark: signs.lock(), hint: dependsOf(tune.fields) ? 'On' : 'Off', ...opens('dependencies') });
  const paged = loads(layout);
  if (paged) lines.push({ label: 'Load limit', mark: signs.sheets(), hint: loadSaid(pageSize(layout.pages, paged, appearance.value.rows)), ...opens('load') });
  const rules = tune.colours?.length ?? 0;
  if (colours(view)) lines.push({ label: 'Conditional colour', mark: signs.drop(), hint: rules === 0 ? 'None' : `${rules} ${rules === 1 ? 'rule' : 'rules'}`, ...opens('colours') });
  // A glance at the rows as a chart, the reader's own in this browser; a view laid out as one is set up under Layout.
  if (view.chart && layout.layout !== 'chart') lines.push({ label: 'Chart', mark: signs.bars(), ...opens('chart') });
  lines.push({
    label: 'Copy link to view',
    mark: signs.link(),
    act: () => void copy(viewLink(of.project, of.name, layout.name), `Copied. It opens ${titled(layout.name)} for whoever is signed in to this factory here and may read it.`),
  });
  const remove = layout.onRemove;
  if (remove) lines.push({ label: 'Remove this view', mark: signs.bin(), look: 'grave', act: remove });
  return { top: <ViewName name={layout.name} onRename={layout.onRename} />, group: { heading: 'View settings', lines } };
}

/** What a view's records are gathered by: nothing, or one of the fields that name something, each a line to choose. */
function GroupPart({ layout }: { layout: LayoutMenuProps }) {
  const choices: (Field | null)[] = [null, ...(layout.groups ?? [])];
  return (
    <div class="tools-choices" role="radiogroup" aria-label="Group by">
      {choices.map((field) => {
        const on = (layout.group ?? null) === (field?.name ?? null);
        return (
          <button key={field?.name ?? ''} type="button" role="radio" aria-checked={on} class="ghost table-detail tools-choice" onClick={() => layout.onGroup?.(field?.name ?? null)}>
            <span class="table-detail-mark" aria-hidden="true">
              {field ? <FieldMark field={field} /> : signs.cross()}
            </span>
            <span class="truncate">{field ? heading(field) : 'None'}</span>
            {on && <span class="tools-chosen" aria-hidden="true">✓</span>}
          </button>
        );
      })}
    </div>
  );
}

/** What the view is filtered by, a line for each condition opening its editor, and a line to add another. */
function FilterPart({ at, tune, open }: { at: string; tune: Tuned; open: (at: string) => void }) {
  const [, which] = at.split('/');
  const named = (name: string) => namedIn(tune.fields, name);
  const kindOf = (name: string) => tune.fields.find((field) => field.name === name)?.kind ?? 'text';
  if (which === 'add') {
    return (
      <ColumnPick
        fields={tune.fields}
        label="Filter by"
        onPick={(field) => {
          const now = tune.now().filter;
          const there = now.findIndex((one) => !isGroup(one) && one.field === field.name);
          if (there < 0) tune.onFilter([...now, begun(field)]);
          open(`filter/${there < 0 ? now.length : there}`);
        }}
        more={
          <button
            type="button"
            class="ghost tune-pick-group"
            title="Rules joined by and or by or, held together as one filter"
            onClick={() => {
              const now = tune.now().filter;
              const first = tune.fields.find(filterable);
              tune.onFilter([...now, grouped<Condition>('any', first ? [begun(first)] : [])]);
              open(`filter/${now.length}`);
            }}
          >
            {signs.plus()}
            Add a filter group
          </button>
        }
      />
    );
  }
  const nth = which === undefined ? -1 : Number(which);
  const editing = tune.filter[nth];
  if (editing && isGroup(editing)) {
    return (
      <GroupEditor<Condition>
        join={joinOf(editing)}
        parts={partsOf(editing)}
        fresh={() => {
          const first = tune.fields.find(filterable);
          return first ? begun(first) : { field: '', is: 'contains' };
        }}
        leaf={(rule, change) => <ViewRule tune={tune} rule={rule} onChange={change} />}
        onChange={(join, parts) => tune.onFilter(tune.now().filter.map((one, k) => (k === nth ? grouped(join, parts) : one)))}
      />
    );
  }
  if (editing) {
    return (
      <FilterEditor
        fields={tune.fields}
        rows={tune.rows}
        say={tune.say}
        condition={editing}
        onChange={(next) => tune.onFilter(tune.now().filter.map((one, k) => (k === nth ? next : one)))}
        onRemove={() => {
          tune.onFilter(tune.now().filter.filter((_, k) => k !== nth));
          open('filter');
        }}
      />
    );
  }
  return (
    <div class="tools-part-lines">
      {tune.filter.length === 0 && <p class="faint tools-said">No filter: the view shows every {tune.what}. Each filter added holds at once.</p>}
      {tune.filter.map((one, k) => {
        if (isGroup(one)) {
          const whole = partSaid(tune.fields, one, tune.say);
          return (
            <div key={`${k}.group`} class="tools-condition">
              <button type="button" class="ghost table-detail" data-line={`filter/${k}`} title={whole} onClick={() => open(`filter/${k}`)}>
                <span class="table-detail-mark" aria-hidden="true">
                  {signs.filter()}
                </span>
                <span class="truncate">
                  {groupSaid(one)}: <span class="faint">{whole}</span>
                </span>
                <span class="table-detail-more" aria-hidden="true">
                  {signs.on()}
                </span>
              </button>
              <button type="button" class="ghost icon tools-condition-out" aria-label={`Remove the filter group: ${whole}`} title="Remove" onClick={() => tune.onFilter(tune.now().filter.filter((_, n) => n !== k))}>
                {signs.cross()}
              </button>
            </div>
          );
        }
        const said = conditionSaid(kindOf(one.field), one, (thing) => tune.say(one.field, thing));
        const field = tune.fields.find((each) => each.name === one.field);
        return (
          <div key={`${k}.${one.field}`} class="tools-condition">
            <button type="button" class="ghost table-detail" data-line={`filter/${k}`} title={`${named(one.field)}: ${said}`} onClick={() => open(`filter/${k}`)}>
              <span class="table-detail-mark" aria-hidden="true">
                {field ? <FieldMark field={field} /> : signs.filter()}
              </span>
              <span class="truncate">
                {named(one.field)}: <span class="faint">{said}</span>
              </span>
              <span class="table-detail-more" aria-hidden="true">
                {signs.on()}
              </span>
            </button>
            <button type="button" class="ghost icon tools-condition-out" aria-label={`Remove the filter ${named(one.field)}: ${said}`} title="Remove" onClick={() => tune.onFilter(tune.now().filter.filter((_, n) => n !== k))}>
              {signs.cross()}
            </button>
          </div>
        );
      })}
      <button type="button" class="ghost table-detail" data-line="filter/add" onClick={() => open('filter/add')}>
        <span class="table-detail-mark" aria-hidden="true">
          {signs.plus()}
        </span>
        <span class="truncate">Add a filter</span>
      </button>
    </div>
  );
}

/** What the view is sorted by: with nothing yet, the columns to choose one from; else a line for each. */
function SortPart({ tune }: { tune: Tuned }) {
  if (tune.sorts.length === 0) {
    return <ColumnPick fields={tune.fields} label="Sort by" onPick={(field) => tune.onSorts([{ field: field.name, down: false }])} />;
  }
  return <SortEditor fields={tune.fields} sorts={tune.sorts} single={tune.single} onChange={(next) => tune.onSorts(next)} />;
}

/** The table that is a project's board. */
const BOARD = 'board';

/**
 * A table's dependencies: turned on with two columns, Blocked by and Blocking, each naming the other back; once on,
 * which they are, and of a board, what moving a card that is blocked to Doing does (`blocked.ts`). The daemon keeps the
 * two in step and refuses a ring; what it refuses is said in its own sentence.
 */
function DependenciesPart({ view }: { view: ViewOf }) {
  const { fields } = view.tune;
  const { project, name } = view.of;
  const depends = dependsOf(fields);
  // The one chosen and not yet said back: the choice shown is the table's as the page has it, once the daemon says so.
  const [asked, setAsked] = useState<Start | null>(null);
  const [freeing, setFreeing] = useState<Freed | null>(null);
  if (!depends) {
    return (
      <div class="tools-part-lines dependencies-part">
        <p class="faint tools-said">A row can wait on others of this table, as Notion's dependencies: two properties, Blocked by and Blocking, each naming the other back, kept in step as either is changed.</p>
        <button type="button" class="primary" onClick={() => void attempt(() => turnOnDependencies(project, name))}>
          Turn on dependencies
        </button>
      </div>
    );
  }
  const now = depends.start;
  const choose = async (next: Start) => {
    setAsked(next);
    await attempt(() => startBlocked(project, name, depends.by, next));
    setAsked(null);
  };
  // A board's are called what its cards' forms call them (**Waits on**, **Blocking**).
  const called = (field: string) => {
    const one = fields.find((each) => each.name === field);
    return one ? heading(name === BOARD ? asShown(one) : one) : field;
  };
  // Only a board begins its cards: what moving a blocked one does is its setting, and what becomes of one freed.
  const board = name === BOARD;
  const freed = freedOf(fields.find((one) => one.name === depends.by));
  const free = async (next: Freed) => {
    setFreeing(next);
    await attempt(() => chooseFreed(project, name, depends.by, next));
    setFreeing(null);
  };
  const row = board ? 'card' : 'row';
  return (
    <div class="tools-part-lines dependencies-part">
      <p class="faint tools-said">
        {called(depends.by)} says what a {row} waits on, and {called(depends.blocking)} what waits on it: each names the other back. A {row} waiting
        on one that would wait on it is refused.
      </p>
      {board && (
        <div class="tools-choices" role="radiogroup" aria-label={`Moving a blocked card to ${BEGUN}`}>
          <p class="faint tools-said">Moving a card that waits on cards not done to {BEGUN}:</p>
          {STARTS.map((one) => (
            <button key={one.start} type="button" role="radio" aria-checked={now === one.start} aria-busy={asked === one.start} class="ghost table-detail tools-choice" title={one.says} onClick={() => void choose(one.start)}>
              <span class="dependencies-choice">
                <span>{one.label}</span>
                <span class="faint">{one.says}</span>
              </span>
              {now === one.start && <span class="tools-chosen" aria-hidden="true">✓</span>}
            </button>
          ))}
        </div>
      )}
      {board && (
        <div class="tools-choices" role="radiogroup" aria-label="A card freed">
          <p class="faint tools-said">A card in Backlog once the last card it waits on is done, on this board or another:</p>
          {FREEDS.map((one) => (
            <button key={one.freed} type="button" role="radio" aria-checked={freed === one.freed} aria-busy={freeing === one.freed} class="ghost table-detail tools-choice" title={one.says} onClick={() => void free(one.freed)}>
              <span class="dependencies-choice">
                <span>{one.label}</span>
                <span class="faint">{one.says}</span>
              </span>
              {freed === one.freed && <span class="tools-chosen" aria-hidden="true">✓</span>}
            </button>
          ))}
        </div>
      )}
    </div>
  );
}

/** The part a line of the view's opened, where `at` is one of them; nothing where it is not. */
export function ViewPart({ at, view, open }: { at: string; view: ViewOf; open: (at: string) => void }) {
  const first = at.split('/')[0];
  const never = () => undefined;
  if (first === 'layout') return <LayoutPanel {...view.layout} onPanel={undefined} onClose={never} inPanel part="layout" />;
  if (first === 'properties') return <LayoutPanel {...view.layout} onPanel={undefined} onClose={never} inPanel part="properties" />;
  if (first === 'group') return <GroupPart layout={view.layout} />;
  if (first === 'load') return <LoadPart said={view.layout.pages ?? null} as={loads(view.layout) ?? 'table'} onPages={(said) => view.layout.onPages?.(said)} />;
  if (first === 'filter') return <FilterPart at={at} tune={view.tune} open={open} />;
  if (first === 'sort') return <SortPart tune={view.tune} />;
  if (first === 'colours') return <ColoursPart at={at} tune={view.tune} open={open} />;
  if (first === 'dependencies') return <DependenciesPart view={view} />;
  return null;
}
