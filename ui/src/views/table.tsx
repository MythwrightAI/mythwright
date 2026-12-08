// A table's records drawn from what they are: a cell by the kind its
// field is, read and changed, a field of a record's form, and the same
// rows as a list, a gallery and on a calendar. Laid out as a table they
// are drawn by `windowed.tsx`; a board, which is also the rows, is in
// `board.tsx` because cards on it are dragged between columns.
//
// Nothing here knows what the records are of, and what changing one does
// is whoever uses this to say.

import { Fragment } from 'preact';
import type { ComponentChildren } from 'preact';
import { useEffect, useRef, useState } from 'preact/hooks';
import { touched } from '../phone.ts';
import { isScopes } from '../scopes.ts';
import { Select } from '../select.tsx';
import { dayOf, dayString, heading, named, namedAll, nothingSaid, offeredBy, said, sorted, titleField, weeksOf } from '../table.ts';
import type { Field, Group, Named, Row } from '../table.ts';
import { actorKind, classes, initials, took } from '../util.ts';
import { worn } from '../clock.ts';
import { zoned } from '../zoned.ts';
import { Scopes } from './scopes.tsx';
import { Tag } from './tag.tsx';
import { RelationPick } from './relation.tsx';
import { NamedWords, hiddenSaid } from './pagenamed.tsx';
import { namesPages } from '../pagerelation.ts';
import { attachingOf } from './picturein.tsx';
import { WriteBox } from './writebox.tsx';
import { exactly, since } from '../stamps.ts';
import { namer } from './stamped.tsx';
import { Twist } from '../ui.tsx';
import { OpenFile } from './machinefile.tsx';
import { opensFile } from '../machinefile.ts';
import { tintClass, tintsSaid } from '../tinting.ts';
import type { Tinted } from '../tinting.ts';
import { declaredUnder, hueClass, hueOf } from '../hues.ts';
import { fieldDescription, optionLabel, optionTitle } from '../described.ts';
import { blueprintsOf, readBlueprints } from '../blueprintsheld.ts';
import type { Hue } from '../hues.ts';
import { dayWritten } from '../days.ts';
import { DayPick } from './daypick.tsx';
import { WITHHELD_WHY, withheldSaid } from '../crossboard.ts';

/** A moment as it is read on a page: how long ago it was, and exactly when where it is pointed at. */
export function When({ at }: { at: number }) {
  return (
    <time class="cell-when" dateTime={new Date(at).toISOString()} title={exactly(at)}>
      {since(at)}
    </time>
  );
}

/** Someone an `actor` field can hold: what is kept, and what they are called. */
export interface Person {
  value: string;
  name: string;
}

export interface Rows {
  /** The fields, in the order of the columns. */
  fields: Field[];
  rows: Row[];
  /** What one record is called: `card`. */
  what: string;
  people: Person[];
  /** What the fields that name a record of another collection can name, by that collection. */
  named?: Named;
  /** Opens a row: where it is asked to be apart (Ctrl or Cmd, or the middle button, on its Open), in a tab of its own where it has one. */
  onOpen: (row: Row, apart?: boolean) => void;
  /** What a row is opened into, under it, where the rows of other tables name it. */
  within?: (row: Row) => ComponentChildren;
  /** Which rows open into something, where not every row does (a run's steps: one with a log, a call): the rest have nothing that turns them. */
  opens?: (row: Row) => boolean;
  /** What turning a row open is said to show, where it is not what names it. */
  turnSaid?: string;
  /** The rows open as the table is first drawn in its tab (the step a run failed at); after that, those the reader left open. */
  openFirst?: readonly string[];
  /** What the rows opened are kept by in the tab, where its page draws more than one table that opens rows (a run's, and a call's in its row). */
  openedAs?: string;
  /** A cell a list draws of its own making, by its field's name, where what it says is more than its kind draws (a link): filtered, sorted and searched by its value all the same. */
  drawnBy?: Record<string, (row: Row) => ComponentChildren>;
  /** The table's columns in groups, where it says any: a table is drawn with their headings over its heads (`groups.ts`). */
  groups?: Group[] | null;
  /** The rows are in the order they are to be drawn in, as the reader sorted them: a list or a gallery orders them no other way. */
  inOrder?: boolean;
  /** What colours each row and its cells, by the view's rules (`tinting.ts`), each row worked out once; not given, none is. */
  tint?: (row: Row) => Tinted;
  /** How deep each row is set in under the one it is under, by its id, where the rows are a tree drawn as one (`rowtree.ts`). */
  depth?: ReadonlyMap<string, number>;
  /** The row whose drawer is open, by its id: marked where it is drawn, its mark swept in once (card 976). */
  current?: string | null;
}

/** What is in a cell, as it is read. */
export function Shown({ field, value, people, others, withheld = 0 }: { field: Field; value: unknown; people: Person[]; others?: Named; withheld?: number }) {
  if (withheld === 0 && (value === null || value === undefined || value === '' || (Array.isArray(value) && value.length === 0))) return null;
  // A moment every row has: how long ago, in the reader's words, and exactly when on pointing at it, in their zone.
  if (field.kind === 'time') return <When at={Number(value)} />;
  const pages = namesPages(field);
  if (field.kind === 'record') {
    const one = named(field, value, others ?? {});
    if (!one) return null;
    // One that is gone is still said, as what it was called here: its id.
    return one.gone ? (
      <span class="cell-names gone" title={`There is no ${one.id} in ${field.of[0]} any more`}>
        <s>{one.words}</s> no longer there
      </span>
    ) : (
      <span class="cell-names" data-id={one.hidden ? undefined : one.id} title={one.hidden ? hiddenSaid : one.id}>
        <NamedWords one={one} pages={pages} />
      </span>
    );
  }
  if (field.kind === 'records') {
    return (
      <span class="cell-tags">
        {namedAll(field, value, others ?? {}).map((one) =>
          one.gone ? (
            <span key={one.id} class="cell-names gone" title={`There is no ${one.id} in ${field.of[0]} any more`}>
              <s>{one.words}</s>
            </span>
          ) : (
            <span key={one.id} class="tag cell-names" data-id={one.hidden ? undefined : one.id} title={one.hidden ? hiddenSaid : one.id}>
              <NamedWords one={one} pages={pages} />
            </span>
          ),
        )}
        {/* Cards of other boards kept from whoever reads, only counted (card 1119). */}
        {withheld > 0 && (
          <span class="tag cell-names faint" title={WITHHELD_WHY}>
            {withheldSaid(withheld)}
          </span>
        )}
      </span>
    );
  }
  if (field.kind === 'choice') return <Tag of={value} field={field} />;
  if (field.kind === 'list' && Array.isArray(value)) {
    return (
      <span class="cell-tags">
        {value.map((one) => (
          <Tag key={String(one)} of={one} />
        ))}
      </span>
    );
  }
  if (field.kind === 'actor') {
    const words = String(value);
    const known = people.find((person) => person.value === words);
    const name = known?.name ?? namer(people)(words);
    // Their face first, as on a card's face: the same somebody looks the same in every view of the board.
    return (
      <span class={classes('cell-who', words.startsWith('agent:') && 'agent')}>
        <span class={classes('avatar', 'face', actorKind(words))} data-letters={initials(name)} aria-hidden="true" />
        {name}
      </span>
    );
  }
  if (field.kind === 'date') return <>{dayWritten(String(value))}</>;
  // A length of time a list's column holds in milliseconds (how long a card was in a column), as a card's times say one.
  if (field.kind === 'duration') return <span class="cell-length">{took(Number(value))}</span>;
  return <>{said(value)}</>;
}

/** What is written in a field, with the reader's zone after a time where its table says it is one with a zone. */
function ownZone(field: Field, written: string): string {
  return field.zoned ? zoned(written, worn.value.zone) : written;
}


/** A cell being changed: by what its field is. It says what it was changed to, or that it was left. */
export function Editing({ project, field, value, people, others, self, withheld, onHue, onDone }: { project?: string; field: Field; value: unknown; people: Person[]; others?: Named; self?: string; withheld?: number; onHue?: (option: string, hue: Hue | null) => void; onDone: (next?: unknown) => void }) {
  const box = useRef<HTMLDivElement>(null);
  // Whichever comes first, Enter or the caret leaving, is the answer.
  const answered = useRef(false);
  const done = (next?: unknown) => {
    if (answered.current) return;
    answered.current = true;
    onDone(next);
  };
  useEffect(() => box.current?.querySelector<HTMLElement>('input, select')?.focus(), []);
  // What was last chosen, for a field that is chosen from.
  const kept = useRef<unknown>(undefined);
  if (field.kind === 'choice' || field.kind === 'list') {
    const many = field.kind === 'list';
    const chosen = many ? (Array.isArray(value) ? value.map(String) : []) : value ? [String(value)] : [];
    // A choice is one press; labels are as many as are wanted, then away.
    return (
      <div
        class="cell-edit"
        ref={box}
        onFocusOut={(event) => {
          if (!box.current?.contains(event.relatedTarget as Node | null)) done(kept.current);
        }}
      >
        <Select
          label={heading(field)}
          chosen={chosen}
          options={field.of}
          many={many}
          makes={many}
          focused
          // A choice's options in their colours, each chosen from beside it by whoever may (`hues.ts`).
          hueOf={many ? undefined : (item) => hueOf(field, item)}
          declaredOf={many ? undefined : (item) => declaredUnder(field, item)}
          onHue={many || !onHue ? undefined : (item, hue) => onHue(String(item), hue)}
          labelOf={many ? undefined : (item) => optionLabel(field, item)}
          titleOf={many ? undefined : (item) => optionTitle(field, item)}
          onChange={(next) => {
            kept.current = many ? next.map(String) : (next[0] ?? null);
          }}
        />
      </div>
    );
  }
  // A text whose table offers the usual words is chosen from them, or written as any other: one press, or a word and Enter.
  if (offeredBy(field).length > 0) {
    const now = said(value).trim();
    return (
      <div
        class="cell-edit"
        ref={box}
        onFocusOut={(event) => {
          if (!box.current?.contains(event.relatedTarget as Node | null)) done(kept.current);
        }}
      >
        <Select
          label={heading(field)}
          chosen={now ? [now] : []}
          options={offeredBy(field)}
          makes
          clears
          focused
          onChange={(next) => {
            kept.current = next[0] === undefined ? '' : String(next[0]);
          }}
        />
      </div>
    );
  }
  if (field.kind === 'actor') {
    const now = value ? String(value) : '';
    return (
      <div class="cell-edit" ref={box}>
        <select value={now} aria-label={heading(field)} onChange={(event) => done(event.currentTarget.value || null)} onFocusOut={() => done()} onKeyDown={(event) => event.key === 'Escape' && done()}>
          <option value="">nobody</option>
          {now && !people.some((person) => person.value === now) && <option value={now}>{now}</option>}
          {people.map((person) => (
            <option key={person.value} value={person.value}>
              {person.name}
            </option>
          ))}
        </select>
      </div>
    );
  }
  if (field.kind === 'record' || field.kind === 'records') {
    // Picked from the table it names, searched a few rows at a time (`relation.tsx`): one press for one, as many as
    // are wanted for several, then away.
    return (
      <div
        class="cell-edit"
        ref={box}
        onFocusOut={(event) => {
          if (!box.current?.contains(event.relatedTarget as Node | null)) done(kept.current);
        }}
      >
        <RelationPick
          project={project ?? ''}
          field={field}
          value={value}
          others={others ?? {}}
          self={self}
          withheld={withheld}
          label={heading(field)}
          focused
          onChange={(next) => {
            kept.current = next;
          }}
        />
      </div>
    );
  }
  if (field.kind === 'date') {
    // The client's own calendar, open as the cell is changed (`daypick.tsx`): a day chosen is the answer, and closing it
    // with none chosen leaves the cell as it was.
    return (
      <div class="cell-edit" ref={box}>
        <DayPick value={said(value)} label={heading(field)} opened onChange={(day) => done(day)} onClose={() => done()} />
      </div>
    );
  }
  const number = field.kind === 'number';
  // A number that is not one changes nothing.
  const read = (text: string): unknown => (!number ? ownZone(field, text) : text.trim() === '' ? null : Number.isFinite(Number(text)) ? Number(text) : undefined);
  return (
    <div class="cell-edit" ref={box}>
      <input
        type="text"
        inputMode={number ? 'decimal' : undefined}
        aria-label={heading(field)}
        defaultValue={said(value)}
        onFocusOut={(event) => done(read(event.currentTarget.value))}
        onKeyDown={(event) => {
          if (event.key === 'Enter') done(read(event.currentTarget.value));
          else if (event.key === 'Escape') done();
        }}
      />
    </div>
  );
}

/**
 * One field of a record in a form: its name, and what it is changed with,
 * which is what its kind is changed with in a table. Where a table's cell
 * is pressed and then left, this stays open among the others until the
 * form is saved, and says each change as it is made.
 */
export function FieldInput({ project, field, value, people, others, self, withheld, placeholder, says, onChange }: { project?: string; field: Field; value: unknown; people: Person[]; others?: Named; self?: string; withheld?: number; placeholder?: string; says?: string; onChange: (next: unknown) => void }) {
  const name = heading(field);
  // A line under it saying what it does, where whoever draws it says one.
  const note = says ? <span class="field-says faint">{says}</span> : null;
  // What the column is for, as its tip, where its table says (card 1092); and the words it offers, the project's
  // blueprints among them where it says it offers those.
  const tip = fieldDescription(field) ?? undefined;
  const offered = useOffered(field, project);
  if (isScopes(field)) {
    // A list of scopes is read and filled by area, as it is in a table's cell.
    return (
      <div class="field-many" role="group" aria-label={name} title={tip}>
        <span>{name}</span>
        <Scopes field={field} value={value} onChange={onChange} />
      </div>
    );
  }
  if (field.kind === 'flag') {
    return (
      // Its name, and its switch a little past it: in a record's form every flag's switch stands in one column, as far
      // in as the longest flag's name and no further (`flagColumn`, the form's `--flag-column`), never at its far edge.
      <label class="flag-field" title={tip}>
        <span class="flag-name">{name}</span>
        <input type="checkbox" role="switch" class="switch" checked={value === true} onChange={(event) => onChange(event.currentTarget.checked)} />
      </label>
    );
  }
  if (field.kind === 'record' || field.kind === 'records') {
    // What it names, listed once by what each is called, each pressed for a menu that goes to it, and added from that
    // table by searching it (`relation.tsx`).
    return (
      <div class="field-many field-relation" title={tip}>
        <span>{name}</span>
        <RelationPick project={project ?? ''} field={field} value={value} others={others ?? {}} self={self} withheld={withheld} label={name} placeholder={placeholder} onChange={onChange} />
        {note}
      </div>
    );
  }
  if (field.kind === 'choice' || field.kind === 'actor') {
    const now = value ? String(value) : '';
    // Each option by its longer name where its table says one (`On`'s As a branch moves, card 1092).
    const options: { value: string; name: string }[] = field.kind === 'choice' ? field.of.map((one) => ({ value: one, name: optionLabel(field, one) ?? one })) : people;
    return (
      <label title={tip}>
        {name}
        {/* The option chosen is said in its colour at the box's edge (`hues.css`). */}
        <select value={now} class={field.kind === 'choice' && now ? `hue-said ${hueClass(field, now)}` : undefined} onChange={(event) => onChange(event.currentTarget.value || null)}>
          <option value="">{field.kind === 'actor' ? 'nobody' : nothingSaid(field)}</option>
          {now && !options.some((one) => one.value === now) && <option value={now}>{now}</option>}
          {options.map((one) => (
            <option key={one.value} value={one.value}>
              {one.name}
            </option>
          ))}
        </select>
      </label>
    );
  }
  if (offered.length > 0) {
    const now = said(value).trim();
    return (
      <div class="field-many" title={tip}>
        <span>{name}</span>
        <Select label={name} chosen={now ? [now] : []} options={offered} makes clears placeholder={placeholder} onChange={(next) => onChange(next[0] === undefined ? '' : String(next[0]))} />
        {note}
      </div>
    );
  }
  if (field.kind === 'date') {
    return (
      <label title={tip}>
        {name}
        <DayPick value={said(value)} label={name} onChange={onChange} />
      </label>
    );
  }
  if (field.kind === 'list') {
    // A thing at a time, as its cell takes them: one may hold a comma.
    const items = Array.isArray(value) ? value.map(String) : [];
    return (
      <div class="field-many" title={tip}>
        <span>{name}</span>
        <Select label={name} chosen={items} options={field.of} many makes placeholder={placeholder} onChange={(next) => onChange(next.map(String))} />
        {note}
      </div>
    );
  }
  if (opensFile(field)) {
    // Words that say where a file is: written as words are, however long, and opened beside them in a tab of its own.
    return (
      <div class="field-file" title={tip}>
        <label>
          {name}
          <input type="text" placeholder={placeholder} value={said(value)} onInput={(event) => onChange(event.currentTarget.value)} />
        </label>
        <OpenFile class="field-open-file" link path={said(value)} project={project} label={name} />
      </div>
    );
  }
  const number = field.kind === 'number';
  // Words that run over a line, or to several, are read and written as such.
  const words = said(value);
  if (!number && (words.includes('\n') || words.length > 80)) {
    // Written in as a document is, as a card's details are, and kept as the Markdown it was (`writebox.tsx`).
    return <WriteBox label={name} lines={Math.min(14, Math.max(3, words.split('\n').length + Math.floor(words.length / 90)))} value={words} picturing={self ? attachingOf(self) : undefined} onChange={onChange} />;
  }
  return (
    <label title={tip}>
      {name}
      <input
        type="text"
        inputMode={number ? 'decimal' : undefined}
        placeholder={placeholder}
        value={said(value)}
        onFocusOut={(event) => field.zoned && onChange(ownZone(field, event.currentTarget.value))}
        onInput={(event) => {
          const written = event.currentTarget.value;
          // A number that is not one is left as it was written, for the daemon to say what is wrong with it.
          onChange(!number ? written : written.trim() === '' ? null : Number.isFinite(Number(written)) ? Number(written) : written);
        }}
      />
    </label>
  );
}

/** The words `field` offers whoever fills it in `project`: its own, and the project's own blueprints where its table says it offers them (card 1092). */
function useOffered(field: Field, project?: string): string[] {
  const own = offeredBy(field);
  const wants = field.offers === 'blueprints' && !!project;
  useEffect(() => {
    if (wants && blueprintsOf.peek()[project!] === undefined) readBlueprints(project!);
  }, [wants, project]);
  if (!wants) return own;
  const names = (blueprintsOf.value[project!] ?? []).filter((one) => one.from === 'project').map((one) => one.name);
  return [...new Set([...own, ...names])];
}

/** What turning a row open shows, where nothing else is said: the rows of other tables that name it. */
export const WITHIN_SAID = 'What names this, in the other tables';

/** What turns a line open into the rows of the tables that name it, and closed again. */
export function Turn({ open, called, said = WITHIN_SAID, onTurn }: { open: boolean; called: string; said?: string; onTurn: () => void }) {
  return (
    <button class="within-turn" aria-expanded={open} aria-label={`${open ? 'Close' : 'Open'} what is in ${called}`} title={said} onClick={onTurn}>
      <Twist open={open} />
    </button>
  );
}

/** What is said of a record beside what it is known by: its choices, its labels, who, and what it names. */
/** The fields said beside what a record is known by, on its line or card. */
const asideOf = (fields: Field[]) => fields.filter((field) => ['choice', 'list', 'actor', 'record', 'records'].includes(field.kind));

function Aside({ fields, row, people, others, tinted }: { fields: Field[]; row: Row; people: Person[]; others?: Named; tinted?: Tinted }) {
  return (
    <>
      {asideOf(fields)
        .map((field) => {
          const shown = <Shown key={field.name} field={field} value={row.data[field.name]} people={people} others={others} withheld={row.withheld?.[field.name]} />;
          // A cell a rule colours is coloured where the line or card shows it (`tinting.ts`).
          const cell = tinted?.cells[field.name];
          return cell ? (
            <span key={field.name} class={tintClass(cell, 'cell')}>
              {shown}
            </span>
          ) : (
            shown
          );
        })}
    </>
  );
}

/** A line a record. */
export function ListLayout({ fields, rows, people, named: others, onOpen, within, opens, turnSaid, inOrder, tint, current }: Rows) {
  const title = titleField(fields);
  const [opened, setOpened] = useState<string[]>([]);
  const besides = asideOf(fields).map((field) => field.name);
  return (
    <div class="rows-list">
      {(inOrder ? rows : sorted(rows, fields, null)).map((row) => {
        const called = said(title && row.data[title.name]) || row.id;
        const tinted = tint?.(row);
        const line = (
          <button key={row.id} class={classes('rows-line', tintClass(tinted?.row, 'row'))} data-row={row.id} aria-current={current === row.id || undefined} aria-description={tintsSaid(tinted, besides) || undefined} onClick={() => onOpen(row)}>
            <span class="truncate grow">{called}</span>
            <Aside fields={fields} row={row} people={people} others={others} tinted={tinted} />
            <span class="id faint">{row.id}</span>
          </button>
        );
        if (!within || (opens && !opens(row))) return line;
        // A line that can be opened into what names it has what turns it before it.
        const isOpen = opened.includes(row.id);
        return (
          <Fragment key={row.id}>
            <div class="rows-turned">
              <Turn open={isOpen} called={called} said={turnSaid} onTurn={() => setOpened(isOpen ? opened.filter((one) => one !== row.id) : [...opened, row.id])} />
              {line}
            </div>
            {isOpen && <div class="rows-within">{within(row)}</div>}
          </Fragment>
        );
      })}
      {rows.length === 0 && <div class="faint rows-none">Nothing here yet.</div>}
    </div>
  );
}

/** A card a record. */
export function GalleryLayout({ fields, rows, people, named: others, onOpen, inOrder, tint, current }: Rows) {
  const title = titleField(fields);
  // What a record says at length, if it says anything: its other text.
  const words = fields.find((field) => field.kind === 'text' && field !== title);
  const shown = [...(words ? [words.name] : []), ...asideOf(fields).map((field) => field.name)];
  return (
    <div class="rows-gallery">
      {(inOrder ? rows : sorted(rows, fields, null)).map((row) => {
        const tinted = tint?.(row);
        return (
          <button key={row.id} class={classes('rows-card', tintClass(tinted?.row, 'row'))} data-row={row.id} aria-current={current === row.id || undefined} aria-description={tintsSaid(tinted, shown) || undefined} onClick={() => onOpen(row)}>
            <strong>{said(title && row.data[title.name]) || row.id}</strong>
            {words && said(row.data[words.name]) && <span class={classes('rows-card-words', tintClass(tinted?.cells[words.name], 'cell'))}>{said(row.data[words.name])}</span>}
            <span class="rows-card-foot">
              <Aside fields={fields} row={row} people={people} others={others} tinted={tinted} />
            </span>
          </button>
        );
      })}
      {rows.length === 0 && <div class="faint rows-none">Nothing here yet.</div>}
    </div>
  );
}

const WEEK = ['Mon', 'Tue', 'Wed', 'Thu', 'Fri', 'Sat', 'Sun'];

interface CalendarProps extends Rows {
  /** What the records are put on the days of: a date field, or `created` or `updated`. */
  by: string;
  /** Puts a record on another day. Not given where the day is not the reader's to change. */
  onMove?: (row: Row, day: string) => void;
}

/** The records on the days one of their dates says, a month at a time. */
export function CalendarLayout({ fields, rows, by, onOpen, onMove }: CalendarProps) {
  const today = dayString(new Date());
  const [shown, setShown] = useState(() => ({ year: new Date().getFullYear(), month: new Date().getMonth() }));
  const [carried, setCarried] = useState<string | null>(null);
  const [over, setOver] = useState<string | null>(null);
  const title = titleField(fields);
  const named = (row: Row) => said(title && row.data[title.name]) || row.id;
  const on = new Map<string, Row[]>();
  const nowhere: Row[] = [];
  for (const row of sorted(rows, fields, null)) {
    const day = dayOf(row, by);
    if (day) on.set(day, [...(on.get(day) ?? []), row]);
    else nowhere.push(row);
  }
  const turn = (months: number) => {
    const next = new Date(shown.year, shown.month + months, 1);
    setShown({ year: next.getFullYear(), month: next.getMonth() });
  };
  const chip = (row: Row) => (
    <button
      key={row.id}
      class={classes('cal-card', carried === row.id && 'dragging')}
      draggable={!!onMove}
      title={named(row)}
      onDragStart={(event) => {
        event.dataTransfer?.setData('text/plain', row.id);
        setCarried(row.id);
      }}
      onDragEnd={() => {
        setCarried(null);
        setOver(null);
      }}
      onClick={() => onOpen(row)}
    >
      <span class="truncate">{named(row)}</span>
    </button>
  );
  const what = by === 'created' ? 'the day each was made' : by === 'updated' ? 'the day each was last changed' : heading({ name: by, kind: 'date', of: [], required: false }).toLowerCase();
  return (
    <div class="cal">
      <div class="cal-head">
        <h2 class="grow">{new Date(shown.year, shown.month, 1).toLocaleDateString(undefined, { month: 'long', year: 'numeric' })}</h2>
        <span class="faint">by {what}</span>
        <button class="ghost icon" aria-label="The month before" onClick={() => turn(-1)}>
          ‹
        </button>
        <button class="ghost" onClick={() => setShown({ year: new Date().getFullYear(), month: new Date().getMonth() })}>
          Today
        </button>
        <button class="ghost icon" aria-label="The month after" onClick={() => turn(1)}>
          ›
        </button>
      </div>
      <div class="cal-grid" role="grid" aria-label="Calendar">
        {WEEK.map((day) => (
          <div key={day} class="cal-weekday" role="columnheader">
            {day}
          </div>
        ))}
        {weeksOf(shown.year, shown.month)
          .flat()
          .map((day) => (
            <div
              key={day}
              class={classes('cal-day', Number(day.slice(5, 7)) - 1 !== shown.month && 'other', day === today && 'today', over === day && 'over')}
              role="gridcell"
              data-day={day}
              onDragOver={(event) => {
                if (!carried || !onMove) return;
                event.preventDefault();
                if (over !== day) setOver(day);
              }}
              onDrop={(event) => {
                event.preventDefault();
                const row = rows.find((one) => one.id === carried);
                setCarried(null);
                setOver(null);
                if (row && onMove && dayOf(row, by) !== day) onMove(row, day);
              }}
            >
              <span class="cal-date">{Number(day.slice(8))}</span>
              {(on.get(day) ?? []).map(chip)}
            </div>
          ))}
      </div>
      {nowhere.length > 0 && (
        <div class="cal-nowhere">
          {/* A finger cannot carry one: under it, a card is given its day where the card is opened. */}
          <span class="faint">{!onMove ? 'With no day:' : touched ? 'With no day yet; open one to give it one:' : 'With no day yet; carry one on to a day to give it one:'}</span>
          {nowhere.map(chip)}
        </div>
      )}
    </div>
  );
}
