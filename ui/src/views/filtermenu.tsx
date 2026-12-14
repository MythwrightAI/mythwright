// What a view's filter is changed by, as Notion's are: a list of its columns
// to choose one from, by typing some of its name (`ColumnPick`), and the
// editor of one condition (`FilterEditor`): which column, what it is to be
// (what the kind of column offers, `filtering.json`) and what it is given.
// Each is drawn wherever it is asked for, by what holds the filter: the
// dropdown under a view's Filter (`viewtune.tsx`), and a line of a panel.
// A rule of a group joined by and or by or is the same editor with its
// column chosen in it (`onField`) and no Remove of its own (`filtergroup.tsx`).
// Nothing is kept here but what is being typed.

import type { ComponentChildren } from 'preact';
import { useEffect, useRef, useState } from 'preact/hooks';
import { conditionCalled, conditionsOf, DAYS, becomes, filterable } from '../filtering.ts';
import type { Condition } from '../filtering.ts';
import { holds } from '../ordered.ts';
import { holding as stampHolding, REACHES } from '../stamps.ts';
import { optionLabel, optionTitle } from '../described.ts';
import { heading } from '../table.ts';
import type { Field, Row } from '../table.ts';
import { classes } from '../util.ts';
import { FieldMark } from './mark.tsx';
import { signs } from './signs.tsx';
import { Tag, worded } from './tag.tsx';
import { DayPick as Calendar } from './daypick.tsx';

/** The columns a view can be filtered or sorted by, to choose one from: what is typed narrows them, the arrows go through them, Enter chooses. */
export function ColumnPick({ fields, label, onPick, more }: { fields: Field[]; label: string; onPick: (field: Field) => void; more?: ComponentChildren }) {
  const [typed, setTyped] = useState('');
  const [at, setAt] = useState(0);
  const found = fields.filter((field) => heading(field).toLowerCase().includes(typed.trim().toLowerCase()));
  const marked = Math.min(at, Math.max(0, found.length - 1));
  const list = useRef<HTMLUListElement>(null);
  useEffect(() => list.current?.querySelector('[aria-selected="true"]')?.scrollIntoView({ block: 'nearest' }), [marked]);
  return (
    <div class="tune-pick">
      <input
        data-first
        type="text"
        class="tune-pick-box"
        role="combobox"
        aria-expanded="true"
        aria-controls="tune-pick-list"
        aria-activedescendant={found[marked] ? `tune-pick-${found[marked]!.name}` : undefined}
        aria-label={label}
        placeholder={`${label}…`}
        value={typed}
        onInput={(event) => {
          setTyped(event.currentTarget.value);
          setAt(0);
        }}
        onKeyDown={(event) => {
          if (event.key === 'ArrowDown' || event.key === 'ArrowUp') {
            event.preventDefault();
            setAt((marked + (event.key === 'ArrowDown' ? 1 : found.length - 1)) % Math.max(1, found.length));
          } else if (event.key === 'Enter' && found[marked]) {
            event.preventDefault();
            onPick(found[marked]!);
          }
        }}
      />
      <ul ref={list} id="tune-pick-list" class="tune-pick-list" role="listbox" aria-label={label}>
        {found.map((field, nth) => (
          <li key={field.name} id={`tune-pick-${field.name}`} role="option" aria-selected={nth === marked} class={classes('tune-pick-line', nth === marked && 'marked')} onPointerMove={() => nth !== marked && setAt(nth)} onClick={() => onPick(field)}>
            <FieldMark field={field} />
            <span class="grow truncate">{heading(field)}</span>
          </li>
        ))}
        {found.length === 0 && <li class="tune-pick-none faint">No column is called that</li>}
      </ul>
      {more}
    </div>
  );
}

/** What one column holds to be chosen among: a choice what it offers, somebody `me` first, anything else what the rows hold; with what is chosen now. */
export function thingsIn(field: Field, rows: Row[], now: string[]): string[] {
  if (field.stamp) return [...new Set([...stampHolding(field, rows, null).things, ...now])];
  const there = new Set<string>([...(field.kind === 'choice' ? field.of : []), ...(field.kind === 'actor' ? ['me'] : []), ...rows.flatMap((row) => holds(row, field)), ...now]);
  const at = (thing: string) => (field.kind === 'choice' ? (field.of.indexOf(thing) + field.of.length + 1) % (field.of.length + 1) : 0);
  return [...there].sort((a, b) => at(a) - at(b) || (a === 'me' ? -1 : b === 'me' ? 1 : a.localeCompare(b, undefined, { numeric: true })));
}

/** What a condition is given as a list, or one alone. */
function chosenOf(value: unknown): string[] {
  return Array.isArray(value) ? value.map(String) : typeof value === 'string' && value !== '' ? [value] : [];
}

interface EditorProps {
  fields: Field[];
  rows: Row[];
  say: (field: string, thing: string) => string;
  condition: Condition;
  onChange: (next: Condition) => void;
  /** Where it has no Remove of its own: a rule of a group, which its line removes (`filtergroup.tsx`). */
  onRemove?: () => void;
  /** Where its column may be chosen in it, as a rule of a group's is: what a column chosen starts it as. */
  onField?: (field: Field) => void;
  /** What the condition is of, as Remove says it: a filter, or a colour rule (`colourpart.tsx`). */
  what?: string;
}

/** The editor of one condition of a view's filter: its column, what it is to be, what it is given, and Remove. */
export function FilterEditor({ fields, rows, say, condition, onChange, onRemove, onField, what = 'filter' }: EditorProps) {
  const field = fields.find((one) => one.name === condition.field);
  const kind = field?.kind ?? 'text';
  const all = conditionsOf(kind).filter((one) => one.offered !== false || one.is === condition.is);
  const takes = conditionCalled(kind, condition.is)?.takes;
  const name = field ? heading(field) : condition.field;
  return (
    <div class="tune-editor" data-filter={condition.field}>
      <div class="tune-editor-head">
        {field && <FieldMark field={field} />}
        {onField ? (
          <select
            class="tune-field"
            aria-label="Which column"
            value={condition.field}
            onChange={(event) => {
              const chosen = fields.find((one) => one.name === event.currentTarget.value);
              if (chosen) onField(chosen);
            }}
          >
            {!field && <option value={condition.field}>{condition.field}</option>}
            {fields.filter(filterable).map((one) => (
              <option key={one.name} value={one.name}>
                {heading(one)}
              </option>
            ))}
          </select>
        ) : (
          <strong class="truncate">{name}</strong>
        )}
        <select data-first class="tune-is" aria-label={`What ${name} is to be`} value={condition.is} onChange={(event) => onChange(becomes(kind, condition, event.currentTarget.value))}>
          {all.map((one) => (
            <option key={one.is} value={one.is}>
              {one.says}
            </option>
          ))}
        </select>
        {onRemove && (
          <button type="button" class="ghost icon tune-remove" aria-label={`Remove the ${what} by ${name}`} title={`Remove this ${what}`} onClick={onRemove}>
            {signs.bin()}
          </button>
        )}
      </div>
      {takes === 'words' && <Typed key={`${condition.field}.${condition.is}`} label={`What ${name} ${conditionCalled(kind, condition.is)?.says}`} kind="text" value={condition.value} onValue={(value) => onChange({ ...condition, value })} />}
      {takes === 'number' && <Typed key={`${condition.field}.${condition.is}`} label={`The number ${name} is compared to`} kind="number" value={condition.value} onValue={(value) => onChange({ ...condition, value: value === '' ? undefined : Number(value) })} />}
      {takes === 'length' && <Typed key={`${condition.field}.${condition.is}`} label={`The length ${name} is compared to`} kind="length" value={condition.value} onValue={(value) => onChange({ ...condition, value: value.trim() === '' ? undefined : value })} />}
      {takes === 'day' && <DayPick name={name} value={condition.value} onValue={(value) => onChange({ ...condition, value })} />}
      {takes === 'reach' && (
        <select class="tune-value" aria-label={`How far back ${name} reaches`} value={typeof condition.value === 'string' ? condition.value : ''} onChange={(event) => onChange({ ...condition, value: event.currentTarget.value || undefined })}>
          <option value="">Choose…</option>
          {REACHES.map((one) => (
            <option key={one.word} value={one.word}>
              {one.word}
            </option>
          ))}
        </select>
      )}
      {takes === 'things' && field && <Things field={field} rows={rows} say={(thing) => say(field.name, thing)} chosen={chosenOf(condition.value)} onChosen={(value) => onChange({ ...condition, value })} />}
    </div>
  );
}

/** Words, a number or a length of time typed: kept here as they are typed, and given to the filter a moment after the last key, and at once on Enter or leaving. */
function Typed({ label, kind, value, onValue }: { label: string; kind: 'text' | 'number' | 'length'; value: unknown; onValue: (value: string) => void }) {
  const [typed, setTyped] = useState(value === undefined || value === null ? '' : String(value));
  const timer = useRef<ReturnType<typeof setTimeout> | null>(null);
  const sent = useRef(typed);
  // What was typed last and what takes it, for a timer and for the box going away before it is given.
  const latest = useRef({ typed, onValue });
  latest.current = { typed, onValue };
  const send = (now: string) => {
    if (timer.current) clearTimeout(timer.current);
    timer.current = null;
    if (now === sent.current) return;
    sent.current = now;
    latest.current.onValue(now);
  };
  // Put away with something typed and not yet given, it is given as it goes.
  useEffect(() => () => void (timer.current && send(latest.current.typed)), []);
  const typing = {
    class: 'tune-value',
    'aria-label': label,
    placeholder: kind === 'number' ? 'A number…' : kind === 'length' ? 'A length, as 2h or 1d 4h…' : 'Type a value…',
    value: typed,
    onInput: (event: { currentTarget: HTMLInputElement }) => {
      const now = event.currentTarget.value;
      setTyped(now);
      if (timer.current) clearTimeout(timer.current);
      timer.current = setTimeout(() => send(now), 400);
    },
    onFocusOut: () => send(typed),
    onKeyDown: (event: KeyboardEvent & { currentTarget: HTMLInputElement }) => event.key === 'Enter' && send(event.currentTarget.value),
  };
  return kind === 'number' ? <input type="number" step="any" {...typing} /> : <input type="text" {...typing} />;
}

/** A day: one of the table's words (Today, Past week), or a day chosen. */
function DayPick({ name, value, onValue }: { name: string; value: unknown; onValue: (value: string | undefined) => void }) {
  const said = typeof value === 'string' ? value : '';
  const word = DAYS.some((one) => one.is === said);
  const [exact, setExact] = useState(said !== '' && !word);
  return (
    <div class="tune-day">
      <select
        class="tune-value"
        aria-label={`The day ${name} is compared to`}
        value={exact ? 'exact' : said}
        onChange={(event) => {
          const now = event.currentTarget.value;
          setExact(now === 'exact');
          if (now !== 'exact') onValue(now || undefined);
        }}
      >
        <option value="">Choose…</option>
        {DAYS.map((one) => (
          <option key={one.is} value={one.is}>
            {one.says}
          </option>
        ))}
        <option value="exact">Exact date</option>
      </select>
      {exact && <Calendar class="tune-value" value={word ? '' : said} label={`The date ${name} is compared to`} empty="Choose a day" onChange={(day) => onValue(day ?? undefined)} />}
    </div>
  );
}

/** What a column holds, each a switch: what the filter is given is those turned on. What is typed narrows the list. */
function Things({ field, rows, say, chosen, onChosen }: { field: Field; rows: Row[]; say: (thing: string) => string; chosen: string[]; onChosen: (value: string[]) => void }) {
  const [typed, setTyped] = useState('');
  const all = thingsIn(field, rows, chosen);
  // Found by its longer name too, where its field says one (`described.ts`).
  const shown = all.filter((thing) => `${say(thing)} ${optionLabel(field, thing) ?? ''}`.toLowerCase().includes(typed.trim().toLowerCase()));
  return (
    <div class="tune-things">
      {all.length > 6 && <input type="text" class="tune-value" aria-label={`Find among what ${heading(field)} holds`} placeholder="Find…" value={typed} onInput={(event) => setTyped(event.currentTarget.value)} />}
      <div class="tune-things-list" role="group" aria-label={`What ${heading(field)} is to hold`}>
        {shown.map((thing) => (
          <label key={thing} class="tune-thing">
            <input type="checkbox" checked={chosen.includes(thing)} onChange={(event) => onChosen(event.currentTarget.checked ? [...chosen, thing] : chosen.filter((one) => one !== thing))} />
            {worded(field) ? <Tag of={thing} field={field} small /> : <span class="truncate">{say(thing)}</span>}
            {optionLabel(field, thing) && (
              <span class="faint truncate" title={optionTitle(field, thing)}>
                {optionLabel(field, thing)}
              </span>
            )}
          </label>
        ))}
        {all.length === 0 && <span class="faint">No row holds anything here yet.</span>}
      </div>
    </div>
  );
}
