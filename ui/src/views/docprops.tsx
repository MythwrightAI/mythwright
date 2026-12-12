// A document's properties, at the top of Details in its page's tool window
// (`topicdrawer.tsx`, card 840), rows of the list the rest of Details is: the
// fields its library declares beyond its title, its text and where it is, each a
// row of its name and its value
// (`docprops.ts` decides which, and what each offers). One that says nothing says Empty. The block of
// settings at the head of the file is set aside from what is written in
// blocks (`write/blocks.ts`), so this is where it is read and changed in
// Write.
//
// Pressing a value changes it there: a yes or no is a switch, a list (tags)
// is chosen from what the library's documents hold, with a new one typed
// in, a choice from its options, a text or a number written in place, a
// day picked. A relation (`record`, `records`) says what it names by what
// each is called, opens each, and is changed by choosing from that table's
// records by typing (`relation.tsx`). Every change is written through the
// record, so the daemon keeps it where the library keeps the field: beside
// the file, in the file's block, or, for Public, as the file's first line
// (`<!-- public -->`); the page reads the file again where it changed.
// Nothing is changed while the page has changes nobody saved, nor by a
// reader who may not change the document, and each says why on hover.
//
// A row of a table has its properties so too (card 1131), as Notion's database pages have: every field of the row in
// its table's order and under its table's groups, each changed by its table cell's own editor and kept as it is left,
// Escape leaving it as it was; somebody, by the same picker as the cell; a list of scopes in the cell's panel; words
// over a line in the box a document is written in, kept as it is left and not a letter at a time; a button pressed as
// in its cell. A change refused is said, as a cell's is, and the value put back. Where only what keeps the table
// writes its rows (`byhand.ts`), each is read as words. A required field that says nothing says so beside it.

import { Fragment } from 'preact';
import { signal } from '@preact/signals';
import { useEffect, useLayoutEffect, useRef, useState } from 'preact/hooks';
import { api } from '../api.ts';
import type { Collection } from '../api.ts';
import { closedWhy, isEmpty, keptWhere, offeredFor, propsOf } from '../docprops.ts';
import { banded } from '../groups.ts';
import { opensFile } from '../machinefile.ts';
import { isScopes } from '../scopes.ts';
import { agents, attempt, collections, me } from '../store.ts';
import { RENAMING, columns, heading, knownBy, names, renames, said, titleField } from '../table.ts';
import { mayChoose } from '../icons.ts';
import { useCarrying } from './carrylines.tsx';
import type { Field, Group, Row } from '../table.ts';
import { useEvents } from '../ui.tsx';
import { RelationLinks, RelationPick } from './relation.tsx';
import { DayPick } from './daypick.tsx';
import { Editing, Shown } from './table.tsx';
import type { Person } from './table.tsx';
import { useNamed } from './others.ts';
import { useKept } from './returned.tsx';
import { fieldDescription, optionLabel } from '../described.ts';
import { Tag } from './tag.tsx';
import { rowsOf } from './within.tsx';
import { ButtonCell } from './pressed.tsx';
import { ReadValue } from './readfield.tsx';
import { ScopesEdit, ScopesSaid } from './scopes.tsx';
import { OpenFile } from './machinefile.tsx';
import { WriteBox } from './writebox.tsx';
import { attachingOf } from './picturein.tsx';
import { shownOf } from '../shownif.ts';

/** What a table's row's properties are drawn with beyond a library document's (card 1131). */
export interface RowOf {
  /** Its fields in its table's order, what is kept for itself left out: those its values now leave unasked
   *  (`shown_if`, card 1092) are left out as they are drawn, again at each change made in place. */
  fields: Field[];
  /** Its table's groups of columns, each a heading over its fields. */
  groups?: Group[] | null;
  /** The row as it was opened: drawn from the first frame, then read again. */
  seed?: Row;
  /** Why nothing of it is the reader's to change, where whoever draws it says (an agent's setup); and why one field is not. */
  closed?: string | null;
  closedFor?: (field: Field) => string | null;
  /** Where only what keeps its table writes its rows (`byhand.ts`): why, each field then read as words. */
  kept?: string | null;
  /** What one of its rows is called: `note`. */
  what?: string;
  /** Told as the reader's own change is about to be written, and as it was. */
  onWriting?: () => void;
  onWritten?: (row: Row) => void;
  /** Drawn in place under a row it names (card 1185, `linkedopen.tsx`): its view says the order, so none is carried. */
  still?: boolean;
  /** A long text shows its first four lines, with Show all (card 1185, card 1186). */
  fold?: boolean;
  /** Fields that say nothing are folded behind Show N empty, and shown in their places once it is pressed (card 1186). */
  empties?: boolean;
  /**
   * Read only, each value pressed (or Enter on it) to be changed elsewhere: under the row it names, a row's values open its
   * details at that field, where it is changed as any row's (the owner, card 1186).
   */
  opens?: (field: Field) => void;
}

/**
 * The field a row's details were opened to change (card 1186, `asked`): the first of its properties drawn for that row,
 * where it may be changed, opens its editor, or has the caret put on it, and says it was heard by putting this back.
 */
export const askedField = signal<{ record: string; field: string } | null>(null);

/** Opens `field` of the row `record` for changing, as its details are next drawn. */
export function askField(record: string, field: string): void {
  askedField.value = { record, field };
}

/** Who an `actor` field can be given to: the factory's agents, as a table's cells offer them. */
export function peopleHere(): Person[] {
  return agents.value.map((slot) => ({ value: `agent:${slot.name}`, name: slot.name }));
}

/** What a required field that says nothing says beside it. */
export const unsaidOf = (what: string): string => `Every ${what} has to say something here.`;

/** The rows, each a name and its value, of the list (`dl`) they are put in. */
export function DocProps({ project, library, record, dirty, only, row: noun = 'document', of }: { project: string; library: Collection; record: string; dirty: boolean; only?: (field: Field) => boolean; row?: 'document' | 'row'; of?: RowOf }) {
  // Kept by the tab, so that a document shown again has its properties from its first frame, and so the room its text
  // has under them, as the text is scrolled back where it was (`returned.tsx`).
  const [row, setRow] = useKept<Row | null>(`props:${record}`, of?.seed ?? null);
  const read = () => void api.record(record).then(setRow, () => setRow(null));
  useEffect(read, [record]);
  useEvents(RENAMING, (event) => renames(event, project, [library.name]) && read(), [project, library.name, record]);
  // Written elsewhere meanwhile (somebody else, a blueprint, another tab), it is read again, as its page is.
  useEvents(['record.updated'], (event) => (event.data as { record?: unknown } | undefined)?.record === record && read(), [record]);
  // A row of a table (card 1048) shows what `only` lets through of its fields; a document what its library declares beyond its file.
  const fields = of?.fields ?? (only ? library.fields.filter((field) => !field.hidden && only(field)) : propsOf(library.fields));
  // The table's rows, for the tags they hold already: read only where a list offers them.
  const all = fields.some((field) => field.kind === 'list') ? rowsOf(project, library.name) : null;
  // Whether the fields that say nothing are shown, where they are folded away (`empties`).
  const [bare, setBare] = useState(false);
  if (!row || fields.length === 0) return null;
  // Only what the row's own values say it needs, where its table says so (`shown_if`, card 1092): read from the row as it
  // is now, so that a change made in place shows and hides the fields it asks for (Runs set to At a time of day: At).
  const asked = of ? shownOf(fields, row.data) : fields;
  // Those that say nothing, folded away where they are asked to be: a required one stays, to say it has to say something.
  const quiet = of?.empties ? asked.filter((field) => isEmpty(row.data[field.name]) && !field.required) : [];
  const shown = bare ? asked : asked.filter((field) => !quiet.includes(field));
  const closed = of?.closed ?? closedWhy(me.value?.principal.scopes ?? [], library, dirty, noun);
  const change = async (field: Field, next: unknown) => {
    if (JSON.stringify(next ?? null) === JSON.stringify(row.data[field.name] ?? null)) return;
    of?.onWriting?.();
    const done = await attempt(() => api.setRecord(row.id, { [field.name]: next }));
    // Refused, it was said (`attempt`), and what the row holds is drawn again over what was chosen (a switch turned).
    if (!done) return setRow({ ...row });
    setRow(done);
    all?.read();
    of?.onWritten?.(done);
  };
  const lines = (
    <PropLines
      project={project}
      library={library}
      // Every column as the reader sees them stand, which where a property is put is said of: a row's in its table's
      // order (`columns`), a document's and a link's row as its table keeps them.
      standing={!of?.still && mayChoose(me.value?.principal.scopes ?? [], library) ? (of ? columns(library.fields, library.order_chosen) : library.fields).map((field) => field.name) : undefined}
      fields={shown}
      groups={of?.groups}
      row={row}
      data={row.data}
      closed={closed}
      closedFor={of?.closedFor}
      kept={of ? (of.kept ?? null) : null}
      what={of ? (of.what ?? 'row') : null}
      noun={noun}
      offered={(field) => offeredFor(field, all?.rows.value ?? [])}
      fold={of?.fold}
      opens={of?.opens}
      onChange={(field, next) => void change(field, next)}
    />
  );
  if (quiet.length === 0) return lines;
  return (
    <>
      {lines}
      <div class="doc-prop doc-prop-empties">
        <dt />
        <dd>
          <button type="button" class="ghost link doc-prop-more" aria-expanded={bare} onClick={() => setBare(!bare)}>
            {bare ? 'Hide empty' : `Show ${quiet.length} empty`}
          </button>
        </dd>
      </div>
    </>
  );
}

/**
 * The lines themselves, of a row that is or of one being made (`row` null, `rowmaking.tsx`): each field's name, and its
 * value changed in place. `what` is said of a required field that says nothing, where whoever draws them says it.
 */
export function PropLines(props: { project: string; library: Collection; standing?: string[]; fields: Field[]; groups?: Group[] | null; row: Row | null; data: Record<string, unknown>; closed: string | null; closedFor?: (field: Field) => string | null; kept: string | null; what: string | null; noun: 'document' | 'row'; offered: (field: Field) => string[]; fold?: boolean; opens?: (field: Field) => void; onChange: (field: Field, next: unknown) => void }) {
  const { project, library, fields, row, data, closed, kept, noun } = props;
  const people = peopleHere();
  // Carried to another line by its grip, a property is put there among its table's columns for everybody (card 1138):
  // where its table says no groups, which are its declaration's; what a record is known by stays first.
  const known = titleField(library.fields)?.name;
  const carried = fields.filter((field) => field.name !== known);
  const carrying = useCarrying(library, carried.map((field) => field.name), props.standing ?? [], props.standing !== undefined && !props.groups?.length);
  const drawn = carrying.moved ? [...fields.filter((field) => field.name === known), ...carrying.order.map((name) => carried.find((field) => field.name === name)!)] : fields;
  const line = (field: Field) => {
    const why = closed ?? props.closedFor?.(field) ?? null;
    const value = data[field.name];
    // Read as words where only what keeps the table writes it: it is what happened (`readfield.tsx`).
    const reads = kept !== null && closed === null;
    const opens = props.opens;
    // Asked for as its row's details opened (`askField`): only where it is changed, never where it is only read.
    const asked = !opens && !!row && askedField.value?.record === row.id && askedField.value.field === field.name;
    const unsaid = props.what !== null && field.required && isEmpty(value) && !why && !reads;
    return (
      <div key={field.name} class={carrying.carried === field.name ? 'doc-prop carried' : 'doc-prop'} data-prop={field.name} data-carry={field.name === known ? undefined : field.name}>
        <dt class="faint" title={noun === 'row' ? (fieldDescription(field) ?? heading(field)) : `${heading(field)}. ${keptWhere(field, library)}`}>
          {field.name !== known && carrying.grip(field.name, heading(field))}
          {heading(field)}
        </dt>
        <dd>
          {field.kind === 'button' ? (
            // Pressed as in its cell: opening reads, and what one does is asked as it is pressed.
            row && <ButtonCell field={field} row={row} at={{ project, name: library.name, fields }} />
          ) : names(field) ? (
            <Relation project={project} field={field} value={value} self={row?.id} closed={reads ? kept : why} reads={reads || !!opens} onChange={(next) => props.onChange(field, next)} />
          ) : reads ? (
            <span class="doc-prop-read">
              <ReadValue project={project} field={field} value={value} people={people} />
            </span>
          ) : (
            <Value
              field={{ ...field, of: props.offered(field) }}
              value={value}
              people={people}
              called={row ? knownBy(row, fields) : ''}
              picturing={row?.id}
              project={project}
              closed={why}
              fold={props.fold}
              opens={opens && (() => opens(field))}
              asked={asked}
              onChange={(next) => props.onChange(field, next)}
            />
          )}
          {unsaid && (
            <span class="doc-prop-unsaid" role="note">
              {unsaidOf(props.what!)}
            </span>
          )}
        </dd>
      </div>
    );
  };
  if (!props.groups?.length) return <>{drawn.map(line)}</>;
  // Where its table says its columns in groups, a heading over each group's, in the same order as its table's.
  return (
    <>
      {banded(fields, props.groups).map((band) => (
        <Fragment key={band.name ?? ''}>
          {band.name && (
            <div class="doc-prop-band">
              <h3 class="form-band">{band.name}</h3>
            </div>
          )}
          {band.fields.map(line)}
        </Fragment>
      ))}
    </>
  );
}

/** Whether a field's words are written in a box of their own rather than on a line: a document, or words over a line. */
function writtenLong(field: Field, value: unknown): boolean {
  if (field.kind === 'document') return true;
  if (field.kind !== 'text') return false;
  const words = said(value);
  return words.includes('\n') || words.length > 80;
}

/**
 * One property's value, and what it is changed with, there: a switch for a yes or no, a day from the calendar, a list
 * of scopes in its cell's panel, words over a line in a box, and the cell's editor for anything else.
 */
function Value({ field, value, people, called, picturing, project, closed, fold, opens, asked, onChange }: { field: Field; value: unknown; people: Person[]; called: string; picturing?: string; project: string; closed: string | null; fold?: boolean; opens?: () => void; asked?: boolean; onChange: (next: unknown) => void }) {
  const [editing, setEditing] = useState(false);
  const box = useRef<HTMLDivElement>(null);
  const shown = useRef<HTMLButtonElement>(null);
  // The key going down in the editor while its own handlers hear it (`onKeyDownCapture`), and nothing once they have.
  const pressing = useRef<string | null>(null);
  // Whether the editor was left by Enter or Escape: then the caret goes back to the value, so that Tab goes on from there
  // (card 1186), and not where the editor was, which is nothing once it is gone. It goes as the key comes up: put on the
  // value while Enter is still down, Enter would press it and open the editor again.
  const back = useRef(false);
  const done = () => {
    back.current = pressing.current === 'Enter' || pressing.current === 'Escape';
    pressing.current = null;
    setEditing(false);
  };
  // Before the key can come up: an effect run after the frame is drawn may hear it no more.
  useLayoutEffect(() => {
    if (editing || !back.current) return;
    back.current = false;
    const up = () => shown.current?.focus();
    window.addEventListener('keyup', up, { once: true });
    return () => window.removeEventListener('keyup', up);
  }, [editing]);
  // Words written in a box are kept as the box is left, not a letter at a time: something may be following the table.
  const typed = useRef<string | null>(null);
  const long = writtenLong(field, value);
  const leave = (keep: boolean) => {
    done();
    const words = typed.current;
    typed.current = null;
    if (keep && words !== null) onChange(words);
  };
  // Pressed anywhere else, it is left, and what was chosen is written, as when the caret leaves it.
  useEffect(() => {
    if (!editing || isScopes(field)) return;
    const away = (event: PointerEvent) => {
      if (box.current?.contains(event.target as Node)) return;
      if (long) return leave(true);
      const active = document.activeElement;
      if (active instanceof HTMLElement && box.current?.contains(active)) active.blur();
    };
    window.addEventListener('pointerdown', away, true);
    return () => window.removeEventListener('pointerdown', away, true);
  }, [editing]);
  // Opened, words written in a box have the caret in them at once, the box fetched or not yet (card 1186): pressed with
  // Enter, as by the pointer, they are written in with no second press.
  useEffect(() => {
    const at = box.current;
    if (!editing || !long || !at) return;
    const take = () => {
      const into = at.querySelector<HTMLElement>('[contenteditable="true"], textarea');
      into?.focus();
      return into !== null;
    };
    if (take()) return;
    const coming = new MutationObserver(() => take() && coming.disconnect());
    coming.observe(at, { childList: true, subtree: true });
    return () => coming.disconnect();
  }, [editing]);
  // Asked for as its row's details opened (card 1186): its editor opened where it has one, the caret on it otherwise.
  useLayoutEffect(() => {
    if (!asked) return;
    askedField.value = null;
    const own = shown.current ?? box.current;
    own?.scrollIntoView({ block: 'nearest' });
    if (closed || field.kind === 'flag' || field.kind === 'date' || field.kind === 'button') shown.current?.focus();
    else setEditing(true);
  }, [asked]);
  const folding = useFolding();
  const name = heading(field);
  // Read only (card 1186): what it says, pressed to change it where its row's details are.
  if (opens) {
    return (
      <>
        <button ref={shown} type="button" class="ghost doc-prop-value doc-prop-opens" aria-label={`${name}: ${isEmpty(value) ? 'Empty' : 'edit it in its details'}`} title={closed ?? `Edit ${name} in its details`} onClick={opens}>
          {isScopes(field) ? <ScopesSaid field={field} value={value} /> : isEmpty(value) ? <span class="doc-prop-empty">Empty</span> : long ? <Words words={said(value)} fold={fold ? folding : undefined} /> : field.kind === 'choice' ? <Tag of={value} field={field} said={optionLabel(field, value)} /> : <Shown field={field} value={value} people={people} />}
        </button>
        {fold && long && folding.more && (
          <button type="button" class="ghost link doc-prop-more" aria-expanded={folding.whole} onClick={() => folding.setWhole(!folding.whole)}>
            {folding.whole ? 'Show less' : 'Show all'}
          </button>
        )}
      </>
    );
  }
  if (field.kind === 'flag') {
    const on = value === true;
    return (
      <label class={closed ? 'doc-prop-flag closed' : 'doc-prop-flag'} title={closed ?? (on ? `Turn ${name} off` : `Turn ${name} on`)}>
        <input type="checkbox" role="switch" class="switch" aria-label={name} checked={on} disabled={closed !== null} onChange={(event) => onChange(event.currentTarget.checked)} />
      </label>
    );
  }
  // A day reads as any other value, a calendar's mark before it, and is chosen from the client's calendar (card 849).
  if (field.kind === 'date') {
    return <DayPick class="doc-prop-value doc-prop-day" value={typeof value === 'string' ? value : null} label={name} closed={closed} onChange={(next) => onChange(next)} />;
  }
  if (editing && !closed) {
    return (
      <div
        class={long ? 'doc-prop-pick doc-prop-long' : 'doc-prop-pick'}
        ref={box}
        // Left with Tab for another input, words written in a box are kept, as when it is pressed away from (card 1186):
        // not for a menu or a dialog of its own, which it is still being written with.
        onFocusOut={(event) => {
          const next = event.relatedTarget;
          if (!long || !(next instanceof Element) || event.currentTarget.contains(next) || next.closest('[role="menu"], [role="listbox"], [role="dialog"], .dropdown')) return;
          leave(true);
        }}
        // Escape is the editor's, to leave it as it was: never the drawer's, which would close under it.
        onKeyDownCapture={(event) => (pressing.current = event.key)}
        onKeyDown={(event) => {
          if (event.key === 'Escape') {
            event.stopPropagation();
            if (long || isScopes(field)) leave(false);
          }
          pressing.current = null;
        }}
      >
        {isScopes(field) ? (
          // A list of scopes is filled a line at a time, each written as it is changed, in the panel a cell has.
          <ScopesEdit field={field} value={value} called={called} onChange={(next) => onChange(next)} onClose={() => setEditing(false)} />
        ) : long ? (
          <WriteBox
            label={name}
            lines={Math.min(14, Math.max(3, said(value).split('\n').length + Math.floor(said(value).length / 90)))}
            value={said(value)}
            picturing={picturing ? attachingOf(picturing) : undefined}
            onChange={(words) => (typed.current = words)}
          />
        ) : (
          <Editing
            project={project}
            field={field}
            value={value}
            people={people}
            onDone={(next) => {
              done();
              if (next !== undefined) onChange(next);
            }}
          />
        )}
      </div>
    );
  }
  return (
    <>
      <button ref={shown} type="button" class={closed ? 'ghost doc-prop-value closed' : 'ghost doc-prop-value'} aria-label={`${name}: ${isEmpty(value) ? 'Empty' : 'change it'}`} title={closed ?? `Change ${name}`} aria-disabled={closed !== null} onClick={() => !closed && setEditing(true)}>
        {/* A list of scopes that says nothing stands for the usual, and says so, as its cell does. */}
        {/* A choice whose options have words of their own says them, as its row's form did (`Runs: Every…`, card 1092). */}
        {isScopes(field) ? <ScopesSaid field={field} value={value} /> : isEmpty(value) ? <span class="doc-prop-empty">Empty</span> : long ? <Words words={said(value)} fold={fold ? folding : undefined} /> : field.kind === 'choice' ? <Tag of={value} field={field} said={optionLabel(field, value)} /> : <Shown field={field} value={value} people={people} />}
      </button>
      {fold && long && folding.more && (
        <button type="button" class="ghost link doc-prop-more" aria-expanded={folding.whole} onClick={() => folding.setWhole(!folding.whole)}>
          {folding.whole ? 'Show less' : 'Show all'}
        </button>
      )}
      {/* Words that say where a file is open it in a tab of its own (`machinefile.ts`). */}
      {typeof value === 'string' && value && opensFile(field) && <OpenFile class="doc-prop-open-file" link path={value} project={project} label={name} />}
    </>
  );
}

/** Whether long words are shown whole, and whether there is more of them than their first lines. */
interface Folding {
  whole: boolean;
  setWhole: (whole: boolean) => void;
  more: boolean;
  setMore: (more: boolean) => void;
}

function useFolding(): Folding {
  const [whole, setWhole] = useState(false);
  const [more, setMore] = useState(false);
  return { whole, setWhole, more, setMore };
}

/**
 * Long words, as a value shows them. Folded (card 1185), they show their first lines whole and nothing after: cut where
 * a line ends, never inside a word and with no mark put over the last of them; whether anything is past them is
 * measured as they are drawn and as their room changes, and only then is Show all offered (card 1186).
 */
function Words({ words, fold }: { words: string; fold?: Folding }) {
  const shown = useRef<HTMLSpanElement>(null);
  useLayoutEffect(() => {
    const at = shown.current;
    if (!fold || !at) return;
    const measure = () => fold.setMore(fold.whole || at.scrollHeight > at.clientHeight + 1);
    measure();
    if (typeof ResizeObserver === 'undefined') return;
    const observer = new ResizeObserver(measure);
    observer.observe(at);
    return () => observer.disconnect();
  }, [words, fold?.whole]);
  return (
    <span ref={shown} class={fold ? (fold.whole ? 'doc-prop-words doc-prop-whole' : 'doc-prop-words doc-prop-folded') : 'doc-prop-words'}>
      {words}
    </span>
  );
}

/** One relation of the document: what it names, each opened from here, and the picker that changes it. */
function Relation({ project, field, value, self, closed, reads, onChange }: { project: string; field: Field; value: unknown; self?: string; closed: string | null; reads: boolean; onChange: (next: unknown) => void }) {
  const of = field.of[0] ?? '';
  // What it names is read by id as it is named, never the table it names whole (`others.ts`).
  const others = useNamed(project, [field], '');
  const table = (collections.value[project] ?? []).find((one) => one.name === of);
  const [picking, setPicking] = useState(false);
  // What was last chosen while the picker is open, written as it is left.
  const chosen = useRef<unknown>(value);
  const picked = useRef(false);
  const change = (next: unknown) => {
    // Chosen and then left, it is written once.
    if (!picked.current) return;
    picked.current = false;
    setPicking(false);
    if (JSON.stringify(next ?? null) !== JSON.stringify(value ?? null)) onChange(next);
  };
  if (picking) {
    return (
      <div
        class="doc-prop-pick"
        onFocusOut={(event) => {
          if (!event.currentTarget.contains(event.relatedTarget as Node | null)) change(chosen.current);
        }}
        onKeyDown={(event) => {
          if (event.key !== 'Escape') return;
          event.stopPropagation();
          picked.current = false;
          setPicking(false);
        }}
      >
        <RelationPick
          project={project}
          field={field}
          value={value}
          others={others}
          self={self}
          label={heading(field)}
          focused
          onChange={(next) => {
            chosen.current = next;
            // One record is one press, written at once; several are written as the picker is left.
            if (field.kind === 'record') change(next);
          }}
        />
      </div>
    );
  }
  const why = closed ?? `Choose what of ${of} this names`;
  return (
    <span class="doc-prop-relation">
      {isEmpty(value) ? <span class="doc-prop-empty">Empty</span> : <RelationLinks project={project} field={field} value={value} others={others} />}
      {!reads && (
        <button
          type="button"
          class="ghost doc-prop-change"
          disabled={closed !== null || !table}
          title={why}
          aria-label={`Change ${heading(field)}`}
          onClick={() => {
            chosen.current = value;
            picked.current = true;
            setPicking(true);
          }}
        >
          {isEmpty(value) ? 'Choose' : 'Change'}
        </button>
      )}
    </span>
  );
}
