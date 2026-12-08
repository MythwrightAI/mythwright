// Changing a table's columns from the page: what the menu of a column's
// head opens for it (`headmenu.tsx`), and the form a column is added by.
//
// A table's columns are the people's who look at it as well as its
// blueprint's (`added.ts`): a column is added from the `+` after the
// last head and from Insert left and Insert right of a column's menu;
// any column is called something else in place, at the menu's head; one
// somebody added is made to hold another kind of thing, and is taken
// away behind a question that says what goes; and what a choice offers
// is added to, called something else, put in order and taken away in a
// list of the kind a cell's choice is made from, with no frame of its
// own; an option opened says its colour, its longer name and what it
// means (`describing.tsx`). A declared column offers its label, its icon and the order of
// what it offers, and says whose it is. The same parts are drawn by Edit
// properties in a table's Tools panel (`tableparts.tsx`), `bare`: the
// panel's head is their way back.
//
// Everything here asks the daemon and draws nothing of its own accord:
// the table comes back as it then is, and every page that shows it
// follows what the daemon says (`collection.fields`). What is refused is
// said in the daemon's own sentence.

import { createPortal } from 'preact';
import { useEffect, useLayoutEffect, useRef, useState } from 'preact/hooks';
import { filling, goes, KINDS, kindCalled, labelled, mayShape, option, placing, refusedLabel } from '../added.ts';
import type { Place } from '../added.ts';
import { offered } from '../byhand.ts';
import { placed } from '../icons.ts';
import { colour } from '../pills.ts';
import { addColumn, callColumn, colourOptions, describeColumn, markFile, offerOptions, removeColumn, renameOption, retypeColumn, showOn } from '../shaped.ts';
import { tableCalled } from '../called.ts';
import { declaredUnder, hueOf } from '../hues.ts';
import type { Hue } from '../hues.ts';
import { HueOpen, HuePick } from './huepick.tsx';
import { OptionAbout } from './describing.tsx';
import { opensFile } from '../machinefile.ts';
import { attempt, collections, me, refreshCollections, tablesChangedHere } from '../store.ts';
import { heading } from '../table.ts';
import type { Field, Group, Row } from '../table.ts';
import { classes } from '../util.ts';
import { PAGES } from '../pagerelation.ts';
import { USUAL } from '../buttons.ts';
import type { Button } from '../buttons.ts';
import { ButtonSettings } from './buttonform.tsx';
import type { Choosing } from './iconpicker.tsx';
import { KindMark, stroke } from './mark.tsx';

/** The table as the page last read it, where it has. */
const tableOf = (of: Choosing) => (collections.value[of.project] ?? []).find((one) => one.name === of.name);

/** Whether whoever is signed in may add a column to the table, retype one and take one away: never of a table whose rows are not written by hand (`byhand.ts`). */
export function useShaping(of: Choosing | undefined): boolean {
  if (!of || of.list) return false;
  const table = tableOf(of);
  return useColumnsChanged(of) && mayShape(me.value?.principal.scopes ?? [], table ?? { name: of.name });
}

/**
 * Whether whoever is signed in may add a button to the table and no other column: of a table whose rows are not written
 * by hand (`byhand.ts`), since a button changes no row by being there, by whoever may change the table's columns.
 */
export function useButtonsAdded(of: Choosing | undefined): boolean {
  if (!of || of.list) return false;
  return !useColumnsChanged(of) && mayShape(me.value?.principal.scopes ?? [], tableOf(of) ?? { name: of.name });
}

/** Whether the table's columns are changed here at all, by anybody: called something else, what a choice offers, added and taken away. Not of a table whose rows are not written by hand. */
export function useColumnsChanged(of: Choosing | undefined): boolean {
  return !of || offered(tableOf(of)).columns;
}

/**
 * How whoever is signed in gives an option of one of the table's choices a colour (`hues.ts`): where they may change the
 * table's columns, of a table whose rows are not written by hand too, since a colour gives nothing; nothing where not.
 */
export function huesBy(of: Choosing | undefined): ((field: string, option: string, hue: Hue | null) => void) | undefined {
  if (!of || !mayShape(me.value?.principal.scopes ?? [], tableOf(of) ?? { name: of.name })) return undefined;
  return (field, option, hue) => void asked(of, () => colourOptions(of.project, of.name, field, { [option]: hue }));
}

/** What says what a column and its options are, for everybody (`describing.tsx`), as its colours are: whoever may change the table's columns, of a declared table too; nothing for anybody else. */
export function describedBy(of: Choosing | undefined): ((field: string, said: Parameters<typeof describeColumn>[3]) => void) | undefined {
  if (!of || !mayShape(me.value?.principal.scopes ?? [], tableOf(of) ?? { name: of.name })) return undefined;
  return (field, said) => void asked(of, () => describeColumn(of.project, of.name, field, said));
}

/** Asks the daemon something of a table's columns, and has every page that shows the table draw it as it then is. */
export async function asked<T>(of: Choosing, work: () => Promise<T>): Promise<T | undefined> {
  const answer = await attempt(work);
  if (answer === undefined) return undefined;
  // Every page hears of it and reads the table again; this one does not wait to be told.
  tablesChangedHere(of.project);
  void refreshCollections(of.project);
  of.then?.();
  return answer;
}

const MARKS: Record<string, string> = {
  type: 'M3 4.5h10M8 4.5v8M5.5 12.5h5',
  options: 'M2.5 4.5h7M2.5 8h11M2.5 11.5h5M12 3l1.5 1.5L12 6',
  takes: 'M5 7V5a3 3 0 0 1 6 0v2M3.5 7h9v6.5h-9z',
  'insert-left': 'M13.5 2.5v11M2.5 8h7M6 5v6',
  'insert-right': 'M2.5 2.5v11M6.5 8h7M10 5v6',
  duplicate: 'M5.5 5.5h8v8h-8zM2.5 10.5v-8h8',
  delete: 'M3 4.5h10M6.5 4.5V3h3v1.5M4.5 4.5l.6 8.5h5.8l.6-8.5',
  back: 'M9.5 3.5 5 8l4.5 4.5',
  on: 'm3.5 8.5 3 3 6-7',
  off: 'M4 4l8 8M12 4l-8 8',
  rename: 'M3 13l.6-2.6L10.8 3.2l2 2L5.6 12.4zM9.6 4.4l2 2',
  // An arrow back to where it came from: the rows named list the rows that name them.
  shown: 'M13.5 5.5h-8a3 3 0 0 0 0 6h5M11 3l2.5 2.5L11 8',
  // What a relation shown on the rows it names is shown as there: a small chart of them, or a list.
  chart: 'M2.5 13.5h11M3.5 11l3-3.5 2.5 2 3.5-5',
  file: 'M4 2.5h5.5L12.5 5.5v8h-8.5zM9.5 2.5v3h3M6 8.5h4.5M6 11h4.5',
  button: 'M2.5 4.5h11v7h-11zM6 8h4',
};
export const ShapeMark = ({ of }: { of: string }) => (
  <svg width="14" height="14" viewBox="0 0 16 16" aria-hidden="true" {...stroke}>
    <path d={MARKS[of] ?? ''} />
  </svg>
);

const Back = ({ words, onBack }: { words: string; onBack: () => void }) => (
  <button type="button" class="headmenu-line headmenu-back" title="Back to what can be done with this column" onClick={onBack}>
    <ShapeMark of="back" />
    <strong class="grow truncate">{words}</strong>
  </button>
);

/** Keys that are the box's own while the caret is in it: the menu's arrows are not taken from somebody who is writing. */
const own = (event: KeyboardEvent) => {
  if (['Home', 'End', 'ArrowLeft', 'ArrowRight'].includes(event.key)) event.stopPropagation();
};

/**
 * What a column is called, written in place at the head of its menu:
 * Enter, or the caret leaving, calls it that for everybody; Escape
 * leaves it as it was. What cannot be a column's name is said under it
 * as it is written, and is not asked.
 */
export function NameBox({ of, field, fields, onDone }: { of: Choosing; field: Field; fields: Field[]; onDone: () => void }) {
  const was = heading(field);
  const [typed, setTyped] = useState(was);
  // Given up with Escape: what is written is not the answer.
  const left = useRef(false);
  const changed = typed.trim() !== was;
  const refused = changed ? refusedLabel(fields, typed, field.name) : null;
  const say = () => {
    const label = labelled(typed);
    if (left.current || !changed || refused || !label) return;
    left.current = true;
    void asked(of, () => callColumn(of.project, of.name, field.name, label));
  };
  return (
    <>
      <input
        class="headmenu-name grow"
        aria-label={`Name of ${was}`}
        aria-invalid={refused !== null}
        title={`What this column is called, for everybody. Blueprints and files go on calling it ${field.name}`}
        value={typed}
        maxLength={64}
        spellcheck={false}
        onInput={(event) => setTyped(event.currentTarget.value)}
        onKeyDown={(event) => {
          own(event);
          if (event.key === 'Escape') left.current = true;
          if (event.key !== 'Enter') return;
          event.preventDefault();
          if (refused) return;
          say();
          onDone();
        }}
        onFocusOut={say}
      />
      {refused && (
        <div class="headmenu-refused" role="alert">
          {refused}
        </div>
      )}
    </>
  );
}

/**
 * Whether a column's words say where a file is, for everybody: a switch
 * of the column's menu, for whoever may save a view, of any text column but what a record is known by (its name),
 * a declared one too (its declaration's `file`, stood over). Each of its
 * cells then has Open beside its words (`machinefile.ts`).
 */
export function FileLine({ of, field }: { of: Choosing; field: Field }) {
  const on = opensFile(field);
  return (
    <button
      type="button"
      class="headmenu-line"
      role="menuitemcheckbox"
      aria-checked={on}
      title={on ? 'Its words say where a file is, opened beside them in a tab of its own; pressed, they are words again' : 'Its words say where a file is: each cell has Open beside it, which opens the file in a tab of its own'}
      onClick={() => void asked(of, () => markFile(of.project, of.name, field.name, !on))}
    >
      <ShapeMark of="file" />
      <span class="grow">Opens a file</span>
      {on && <ShapeMark of="on" />}
    </button>
  );
}

/**
 * Whether the rows a relation names show the rows that name them, among their properties (card 851): a switch of the
 * column's menu, for whoever may save a view, of any relation to a table (a day's Week, Show on Weeks: each week lists
 * its days).
 */
export function ShownOnLine({ of, field }: { of: Choosing; field: Field }) {
  const on = field.shown_on === true;
  const table = (collections.value[of.project] ?? []).find((one) => one.name === field.of[0]);
  const there = table ? tableCalled(table) : (field.of[0] ?? '');
  return (
    <button
      type="button"
      class="headmenu-line headmenu-shown-on"
      role="menuitemcheckbox"
      aria-checked={on}
      title={on ? `Each row of ${there} lists the rows that name it here; pressed, it lists them no more` : `Each row of ${there} lists the rows that name it here, among its properties`}
      onClick={() => void asked(of, () => showOn(of.project, of.name, field.name, !on))}
    >
      <ShapeMark of="shown" />
      <span class="grow">Show on {there}</span>
      {on && <ShapeMark of="on" />}
    </button>
  );
}

/**
 * What a choice offers, as a list that is carried: each thing is a tag
 * on a row, taken by its grip to another place or moved with Alt and an
 * arrow. Where `edits`, one is called something else in place, taken
 * away, and added at the foot. Each is drawn in its colour as `hued`
 * says, and where `onHue`, its colour is chosen from the button beside it
 * (`huepick.tsx`). It keeps nothing: each change is handed over whole,
 * and it draws what it is handed.
 */
export function OptionsList({ label, options, edits, hued, onOffer, onRename, onHue, onDescribe }: { label: string; options: string[]; edits: boolean; hued?: Field; onOffer: (next: string[]) => void; onRename: (from: string, to: string) => void; onHue?: (option: string, hue: Hue | null) => void; onDescribe?: (said: Parameters<typeof describeColumn>[3]) => void }) {
  const list = useRef<HTMLDivElement>(null);
  // The option whose colours are shown in the list's place, while they are.
  const [huing, setHuing] = useState<string | null>(null);
  const [typed, setTyped] = useState('');
  const [renaming, setRenaming] = useState<{ from: string; to: string } | null>(null);
  // While one is carried: the order as it would be, drawn here and told to nobody until it is let go.
  const [carried, setCarried] = useState<{ order: string[]; at: number } | null>(null);
  const shown = carried?.order ?? options;
  const moved = (order: string[], from: number, to: number) => {
    const next = [...order];
    const [one] = next.splice(from, 1);
    next.splice(to, 0, one!);
    return next;
  };
  const drag = (event: PointerEvent, from: number) => {
    const grip = event.currentTarget as HTMLElement;
    const rows = list.current;
    if (!rows) return;
    event.preventDefault();
    grip.setPointerCapture(event.pointerId);
    let at = from;
    let order = options;
    setCarried({ order, at });
    const onMove = (now: PointerEvent) => {
      const row = rows.querySelector<HTMLElement>('.select-option');
      const height = row?.getBoundingClientRect().height || 1;
      const to = Math.max(0, Math.min(order.length - 1, Math.floor((now.clientY - rows.getBoundingClientRect().top) / height)));
      if (to === at) return;
      order = moved(order, at, to);
      at = to;
      setCarried({ order, at });
    };
    const onUp = () => {
      grip.removeEventListener('pointermove', onMove);
      grip.removeEventListener('pointerup', onUp);
      grip.removeEventListener('pointercancel', onUp);
      setCarried(null);
      if (order.join('\n') !== options.join('\n')) onOffer(order);
    };
    grip.addEventListener('pointermove', onMove);
    grip.addEventListener('pointerup', onUp);
    grip.addEventListener('pointercancel', onUp);
  };
  const add = () => {
    const made = option(typed);
    setTyped('');
    if (made !== '' && !options.includes(made)) onOffer([...options, made]);
  };
  // The box is answered once: Enter takes it away, and the caret leaving it as it goes is no second answer.
  const answered = useRef(false);
  const rename = () => {
    if (!renaming || answered.current) return;
    answered.current = true;
    const to = option(renaming.to);
    setRenaming(null);
    if (to !== '' && to !== renaming.from && !options.includes(to)) onRename(renaming.from, to);
  };
  if (huing !== null && onHue) {
    return (
      <div class="options-edit">
        <button type="button" class="ghost options-back" onClick={() => setHuing(null)}>
          ‹ All options
        </button>
        {onDescribe && hued && <OptionAbout field={hued} option={huing} onSay={onDescribe} />}
        <HuePick
          option={huing}
          hue={hueOf(hued, huing)}
          declared={declaredUnder(hued, huing)}
          onPick={(hue) => {
            onHue(huing, hue);
            setHuing(null);
          }}
        />
      </div>
    );
  }
  return (
    <div class="options-edit">
      <div ref={list} role="list" aria-label={`What ${label} offers`}>
        {shown.map((one, at) => (
          <div key={one} role="listitem" data-option={one} class={classes('select-option', carried?.at === at && 'dragged')}>
            <button
              type="button"
              class="select-grip options-grip"
              aria-label={`Move ${one}`}
              title="Drag to put it somewhere else in the order; or Alt and an arrow"
              disabled={options.length < 2}
              onPointerDown={(event) => drag(event, at)}
              onKeyDown={(event) => {
                const by = event.altKey ? { ArrowUp: -1, ArrowDown: 1 }[event.key] : undefined;
                if (by === undefined || at + by < 0 || at + by >= options.length) return;
                event.preventDefault();
                event.stopPropagation();
                onOffer(moved(options, at, at + by));
              }}
            >
              ⠿
            </button>
            {renaming?.from === one ? (
              <input
                class="options-word grow"
                aria-label={`What ${one} is called`}
                value={renaming.to}
                ref={(box) => box?.focus()}
                onInput={(event) => setRenaming({ from: one, to: event.currentTarget.value })}
                onKeyDown={(event) => {
                  own(event);
                  if (event.key === 'Enter') (event.preventDefault(), rename());
                  if (event.key === 'Escape') (event.stopPropagation(), (answered.current = true), setRenaming(null));
                }}
                onFocusOut={rename}
              />
            ) : (
              <span class="grow options-tag">
                <span class={hueOf(hued, one) ? `tag hue-${hueOf(hued, one)}` : `tag tag-${colour(one)}`}>
                  <span class="truncate">{one}</span>
                </span>
              </span>
            )}
            {onHue && renaming?.from !== one && <HueOpen option={one} hue={hueOf(hued, one)} described={onDescribe !== undefined} onOpen={() => setHuing(one)} />}
            {edits && renaming?.from !== one && (
              <>
                <button type="button" class="options-act" aria-label={`Rename ${one}`} title="Call it something else; rows that chose it say the new word" onClick={() => ((answered.current = false), setRenaming({ from: one, to: one }))}>
                  <ShapeMark of="rename" />
                </button>
                <button type="button" class="options-act" aria-label={`Remove ${one}`} title="Remove it; one a row still chooses stays until the row says something else" disabled={options.length < 2} onClick={() => onOffer(options.filter((other) => other !== one))}>
                  <ShapeMark of="off" />
                </button>
              </>
            )}
          </div>
        ))}
      </div>
      {edits && (
        <input
          class="options-add"
          aria-label={`Add something ${label} offers`}
          placeholder="Add an option"
          value={typed}
          onInput={(event) => setTyped(event.currentTarget.value)}
          onKeyDown={(event) => {
            own(event);
            if (event.key !== 'Enter') return;
            event.preventDefault();
            event.stopPropagation();
            add();
          }}
          onFocusOut={add}
        />
      )}
    </div>
  );
}

/** What a choice there is offers, opened in its column's menu: each change asks the daemon, and the list is drawn from what the table then says. */
export function Options({ of, field, shapes, onBack, bare }: { of: Choosing; field: Field; shapes: boolean; onBack: () => void; bare?: boolean }) {
  // The table as it is now, which is a moment ahead of the menu's own once something was asked.
  const now = tableOf(of)?.fields.find((one) => one.name === field.name) ?? field;
  const edits = shapes && now.added === true;
  const hues = huesBy(of);
  const describes = describedBy(of);
  return (
    <>
      {!bare && <Back words={`What ${heading(field)} offers`} onBack={onBack} />}
      <OptionsList
        label={heading(field)}
        options={now.of}
        edits={edits}
        hued={now}
        onHue={hues && ((option, hue) => hues(field.name, option, hue))}
        onDescribe={describes && ((said) => describes(field.name, said))}
        onOffer={(next) => void asked(of, () => offerOptions(of.project, of.name, field.name, next))}
        onRename={(from, to) => void asked(of, () => renameOption(of.project, of.name, field.name, from, to))}
      />
      {!edits && <div class="headmenu-whose faint">{now.added ? 'Their order is yours to change. Adding to them takes changing the table’s columns.' : 'Their order is yours to change, for everybody. What it offers is said where the table is declared.'}</div>}
    </>
  );
}

/** What a kind needs said beside itself: what a choice offers, or the table a relation is of (or pages). */
function KindNeeds({ label, kind, said, tables, onSay }: { label: string; kind: string; said: string[]; tables: string[]; onSay: (next: string[]) => void }) {
  if (kind === 'choice') {
    return <OptionsList label={label} options={said} edits onOffer={onSay} onRename={(from, to) => onSay(said.map((one) => (one === from ? to : one)))} />;
  }
  if (kind === 'record' || kind === 'records') {
    return (
      <label class="colform-of">
        <span class="faint">Rows of</span>
        <select aria-label="The table whose rows it names" value={said[0] ?? ''} onChange={(event) => onSay(event.currentTarget.value ? [event.currentTarget.value] : [])}>
          <option value="">a table…</option>
          {/* Pages anywhere whoever names one may read it: a wiki's, or a library's documents (`pagerelation.ts`). */}
          <option value={PAGES}>Pages</option>
          {tables.map((one) => (
            <option key={one} value={one}>
              {one}
            </option>
          ))}
        </select>
      </label>
    );
  }
  return null;
}

/** Whether a kind has been told what it needs. */
const told = (kind: string, said: string[]) => (kind === 'choice' || kind === 'record' || kind === 'records' ? said.length > 0 : true);

/** The kinds to choose from, one line each: every kind somebody may add, or only those `only` says. */
function KindLines({ chosen, onChoose, only }: { chosen: string; onChoose: (kind: string) => void; only?: string[] }) {
  return (
    <div class="headmenu-list" role="radiogroup" aria-label="What it holds">
      {KINDS.filter((one) => !only || only.includes(one.kind)).map((one) => (
        <button key={one.kind} type="button" class="headmenu-line" role="menuitemradio" aria-checked={chosen === one.kind} title={one.says} onClick={() => onChoose(one.kind)}>
          <KindMark kind={one.kind} />
          <span class="grow">{one.name}</span>
          {chosen === one.kind && <ShapeMark of="on" />}
        </button>
      ))}
    </div>
  );
}

/** The other tables of a project that whoever looks may name rows of. */
const tablesOf = (of: Choosing) => (collections.value[of.project] ?? []).map((one) => one.name);

/**
 * Changing what kind of thing a column somebody added holds, opened in
 * its menu: a kind is pressed and asked for, or, where it needs
 * something said (what a choice offers, the table a relation is of),
 * that is said first. The daemon refuses a kind some row does not fit,
 * in a sentence that says how many.
 */
export function Kinds({ of, field, onBack, onDone, bare }: { of: Choosing; field: Field; onBack: () => void; onDone: () => void; bare?: boolean }) {
  const [kind, setKind] = useState<string | null>(null);
  const [said, setSaid] = useState<string[]>([]);
  const ask = async (to: string, with_: string[]) => {
    if ((await asked(of, () => retypeColumn(of.project, of.name, field.name, to, with_))) !== undefined) onDone();
  };
  const choose = (to: string) => {
    if (to === field.kind) return onBack();
    if (told(to, [])) return void ask(to, []);
    setKind(to);
    setSaid([]);
  };
  if (kind) {
    return (
      <>
        <Back words={`${heading(field)} as ${kindCalled(kind)}`} onBack={() => setKind(null)} />
        <KindNeeds label={heading(field)} kind={kind} said={said} tables={tablesOf(of)} onSay={setSaid} />
        <div class="colform-foot">
          <button type="button" class="primary" disabled={!told(kind, said)} onClick={() => void ask(kind, said)}>
            Change type
          </button>
        </div>
      </>
    );
  }
  return (
    <>
      {!bare && <Back words={`${heading(field)} holds`} onBack={onBack} />}
      <KindLines chosen={field.kind} onChoose={choose} />
      <div class="headmenu-whose faint">A kind is taken where every row fits it; what does not fit is said, and nothing is changed.</div>
    </>
  );
}

/** What filling a column takes, and whether whoever looks may: read from what the table and the field say, and nothing to press. */
export function Takes({ of, field, onBack, bare }: { of: Choosing; field: Field; onBack: () => void; bare?: boolean }) {
  const table = tableOf(of) ?? { name: of.name };
  const { needs, may, notes } = filling(field, table, me.value?.principal.scopes ?? []);
  return (
    <>
      {!bare && <Back words={`Filling ${heading(field)} takes`} onBack={onBack} />}
      <div class="takes" role="list" aria-label={`What filling ${heading(field)} takes`}>
        {needs.map((one) => (
          <div key={one.words} role="listitem" class={classes('takes-line', one.held ? 'takes-held' : 'takes-lacking')}>
            <ShapeMark of={one.held ? 'on' : 'off'} />
            <span class="grow">
              {one.words}
              <span class="faint"> · {one.held ? 'you hold it' : 'you do not hold it'}</span>
            </span>
          </div>
        ))}
        {notes.map((note) => (
          <div key={note} role="listitem" class="takes-line">
            <span class="headmenu-tick" />
            <span class="grow faint">{note}</span>
          </div>
        ))}
      </div>
      <div class="headmenu-whose">{may ? 'You may fill it.' : 'You may not fill it.'}</div>
    </>
  );
}

/** The question a column is taken away behind: what goes with it, said before anything is asked of the daemon. */
export function Gone({ of, field, rows, onBack, onDone, bare }: { of: Choosing; field: Field; rows: Row[]; onBack: () => void; onDone: () => void; bare?: boolean }) {
  return (
    <>
      {!bare && <Back words={`Delete ${heading(field)}?`} onBack={onBack} />}
      <div class="headmenu-ask" role="alert">
        {goes(field, rows)}
      </div>
      <div class="colform-foot">
        <button type="button" class="ghost" onClick={onBack}>
          Keep it
        </button>
        <button
          type="button"
          class="danger"
          onClick={async () => {
            if ((await asked(of, () => removeColumn(of.project, of.name, field.name))) !== undefined) onDone();
          }}
        >
          Delete column
        </button>
      </div>
    </>
  );
}

/** Adds a copy of a column beside it: the same kind and what it offers, and none of what its rows hold. */
export function duplicate(of: Choosing, field: Field, place: Place): void {
  void asked(of, () => addColumn(of.project, of.name, { like: field.name, place }));
}

interface AddProps {
  of: Choosing;
  /** The table's fields and groups, and the view the column is put in. */
  fields: Field[];
  groups?: Group[] | null;
  /** The order somebody put the table's columns in (card 1138), which `fields` stand in. */
  chosen?: readonly string[] | null;
  view: { name: string; kind: string; columns?: string[] | null };
  /** The column it stands beside, and on which side; after the last, where none is said. */
  beside: string | null;
  side: -1 | 1;
  /** What opened it, which it is put under and gives the caret back to. */
  opener: { current: HTMLElement | null };
  onClose: () => void;
  /** The kinds it offers, where not every kind: a kept table is given buttons only. */
  only?: string[];
}

/**
 * The form a column is added by: what it is called, what it holds, and
 * what that kind needs said. It is one panel with no frame on the
 * page's body, put under what opened it and kept wholly in the window,
 * as a column's menu is; it moves nothing, and is put away by Escape and
 * by a press outside it.
 */
export function AddColumn({ of, fields, groups, chosen, view, beside, side, opener, onClose, only }: AddProps) {
  const panel = useRef<HTMLDivElement>(null);
  const name = useRef<HTMLInputElement>(null);
  const [place, setPlace] = useState<{ left: number; top: number } | null>(null);
  const [label, setLabel] = useState('');
  const [kind, setKind] = useState(only?.[0] ?? 'text');
  const [said, setSaid] = useState<string[]>([]);
  const [button, setButton] = useState<Button>(USUAL);
  const [asking, setAsking] = useState(false);
  const refused = label.trim() === '' ? null : refusedLabel(fields, label);
  const ready = labelled(label) !== null && refused === null && told(kind, said) && !asking;
  const close = (back: boolean) => {
    onClose();
    if (back) opener.current?.focus({ preventScroll: true });
  };
  const where = () => {
    const box = panel.current;
    const at = opener.current?.getBoundingClientRect() ?? { left: 8, top: 8, bottom: 8 };
    return placed(at, { width: box?.offsetWidth ?? 252, height: box?.offsetHeight ?? 0 }, { width: window.innerWidth, height: window.innerHeight });
  };
  useLayoutEffect(() => setPlace(where()), [kind, said.length, refused, JSON.stringify(button)]);
  useEffect(() => name.current?.focus({ preventScroll: true }), [place === null]);
  useEffect(() => {
    const away = (event: Event) => {
      const inside = event.target instanceof Node && (panel.current?.contains(event.target) || opener.current?.contains(event.target));
      if (!inside) close(false);
    };
    const key = (event: KeyboardEvent) => {
      if (event.key === 'Escape') close(true);
    };
    const put = (event: Event) => {
      if (event.type === 'scroll' && event.target instanceof Node && panel.current?.contains(event.target)) return;
      setPlace(where());
    };
    window.addEventListener('pointerdown', away, true);
    window.addEventListener('keydown', key);
    window.addEventListener('resize', put);
    window.addEventListener('scroll', put, true);
    return () => {
      window.removeEventListener('pointerdown', away, true);
      window.removeEventListener('keydown', key);
      window.removeEventListener('resize', put);
      window.removeEventListener('scroll', put, true);
    };
  }, []);
  const add = async () => {
    const called = labelled(label);
    if (!ready || !called) return;
    setAsking(true);
    const pressing = kind === 'button' ? { button } : {};
    const done = await asked(of, () => addColumn(of.project, of.name, { label: called, kind, of: said, place: placing({ fields, groups, order_chosen: chosen }, view, beside, side), ...pressing }));
    setAsking(false);
    if (done !== undefined) close(true);
  };
  return createPortal(
    <div
      ref={panel}
      class="headmenu colform"
      role="dialog"
      aria-label="Add a column"
      style={`left:${place?.left ?? 0}px;top:${place?.top ?? 0}px;${place ? '' : 'visibility:hidden'}`}
      onKeyDown={(event) => {
        if (event.key === 'Enter' && event.target === name.current) (event.preventDefault(), void add());
      }}
    >
      <input ref={name} class="headmenu-name" aria-label="What the column is called" aria-invalid={refused !== null} placeholder="Column name" maxLength={64} spellcheck={false} value={label} onInput={(event) => setLabel(event.currentTarget.value)} />
      {refused && (
        <div class="headmenu-refused" role="alert">
          {refused}
        </div>
      )}
      <div class="headmenu-rule" role="separator" />
      <KindLines
        chosen={kind}
        only={only}
        onChoose={(next) => {
          setKind(next);
          setSaid([]);
        }}
      />
      <KindNeeds label={label.trim() || 'it'} kind={kind} said={said} tables={tablesOf(of)} onSay={setSaid} />
      {kind === 'button' && <ButtonSettings of={of} value={button} onChange={setButton} />}
      <div class="colform-foot">
        <span class="grow faint">For everybody who opens this table.</span>
        <button type="button" class="primary" disabled={!ready} onClick={() => void add()}>
          Add column
        </button>
      </div>
    </div>,
    document.body,
  );
}

/** The `+` after a table's last head, for whoever may add a column: pressed, the form is under it. */
export function AddHead({ of, fields, groups, chosen, view, only }: Omit<AddProps, 'beside' | 'side' | 'opener' | 'onClose'>) {
  const button = useRef<HTMLButtonElement>(null);
  const [open, setOpen] = useState(false);
  return (
    <>
      <button ref={button} type="button" class="grid-add" aria-label="Add a column" aria-haspopup="dialog" aria-expanded={open} title="Add a column to this table, for everybody who opens it" onClick={() => setOpen(!open)}>
        +
      </button>
      {open && <AddColumn of={of} fields={fields} groups={groups} chosen={chosen} view={view} beside={null} side={1} opener={button} only={only} onClose={() => setOpen(false)} />}
    </>
  );
}
