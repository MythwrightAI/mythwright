// A table's automations, in the Automations part of its Tools panel
// (`tableparts.tsx`): each a line of the part's one list, opening its
// controls (`automations/<id>`: its sentence with its switch, Edit,
// Duplicate and Delete, and when it last acted and on what); and the editor
// of one (`automations/new`, `automations/<id>/edit`), three steps in plain words:
// When, If (a view's filter, by its own editor, `filtermenu.tsx`) and Then,
// with the sentence of what it will do as it is built, and Try it on a row,
// which shows what would be said and does nothing. What is being made is
// kept while the page is, so that going back a step loses nothing.

import type { ComponentChildren } from 'preact';
import { useEffect, useLayoutEffect, useRef, useState } from 'preact/hooks';
import { api } from '../api.ts';
import type { Collection } from '../api.ts';
import { assignedTo } from '../assigned.ts';
import { automationsOf, begunFor, changeAutomation, DOINGS, lastSaid, makeAutomation, making, putIn, sent, sentence, stepOf, tryAutomation, unfilled, USUAL_LIMIT, usualWords, WHENS, withConditions } from '../automations.ts';
import type { Automation, Making, Saying, Step, Tried, When } from '../automations.ts';
import { byHand } from '../byhand.ts';
import { begun, filterable } from '../filtering.ts';
import { isExternal } from '../external.ts';
import { usePeople } from '../peopleknown.ts';
import { agents, attempt, channels, me, toast } from '../store.ts';
import { heading, titleField } from '../table.ts';
import type { Field } from '../table.ts';
import { restore } from '../trash.ts';
import { useEvents } from '../ui.tsx';
import { ago, classes } from '../util.ts';
import { ColumnPick, FilterEditor } from './filtermenu.tsx';
import { openRow } from './records.tsx';
import { signs } from './signs.tsx';
import type { Tuned } from './viewtune.tsx';
import { DayPick } from './daypick.tsx';

/** What a table's automations are drawn with. */
interface Of {
  table: Collection;
  /** The view's columns and rows in hand, as its filter is drawn with them. */
  tune: Pick<Tuned, 'fields' | 'rows' | 'say'>;
  /** What one row is called. */
  what: string;
  open: (at: string) => void;
}

/** Whether whoever looks may make and change them. */
const mayMake = () => (me.value?.principal.scopes ?? []).some((scope) => scope === '*' || scope === 'admin' || scope === 'records' || scope === 'records:write');

/** What is being made of each table's, by the table and the automation, until it is saved or let go of. */
const drafts = new Map<string, Making>();

/** A row, or a card of a board. */
const rowCalled = (what: string) => (what === 'card' ? 'card' : 'row');

/** How one is said: the columns' headings, a value's words, people and channels by name. */
export function useSaying({ table, tune, what }: Pick<Of, 'table' | 'tune' | 'what'>): Saying {
  const people = usePeople();
  const mine = me.value ? { actor: me.value.actor, name: me.value.account?.name ?? null } : null;
  return {
    fields: tune.fields.length > 0 ? tune.fields : table.fields,
    say: tune.say,
    who: (actor) => (actor === mine?.actor ? 'you' : assignedTo(actor, agents.value, mine, people).name),
    channel: (name) => channels.value.find((one) => one.id === name || one.name === name)?.title ?? channels.value.find((one) => one.id === name)?.name ?? name,
    what: rowCalled(what),
  };
}

/** The table's automations, read once and again as one changes or acts. */
function useAutomations(table: Collection): { list: Automation[] | null; running: boolean; read: () => void } {
  const [found, setFound] = useState<{ automations: Automation[]; running: boolean } | null>(null);
  const read = () => void automationsOf(table.project, table.name).then(setFound, () => setFound({ automations: [], running: false }));
  useEffect(read, [table.project, table.name]);
  useEvents(
    ['record.created', 'record.updated', 'record.removed', 'automation.acted', 'automation.held', 'automation.due'],
    (event) => event.data?.project === table.project && (event.topic.startsWith('automation.') ? event.data?.collection === table.name : event.data?.collection === 'automations') && read(),
    [table.project, table.name],
    read,
  );
  return { list: found?.automations ?? null, running: found?.running ?? false, read };
}

/**
 * What fills a table and what acts on its rows, as one list (the owner, card 970: "just show this as a list, don't
 * overcomplicate it"): the lines of what fills it (`children`, `rowsource.tsx`), then each of its automations, the same
 * look as every line there, opening its controls on a click; then New automation.
 */
export function AutomationsListed({ table, what, open, children }: Pick<Of, 'table' | 'what' | 'open'> & { children: ComponentChildren }) {
  const { list, running } = useAutomations(table);
  const may = mayMake();
  const rows = what === 'card' ? 'cards' : 'rows';
  return (
    <div class="tools-group rows-source automations" role="group" aria-label={`What fills it and what acts on its ${rows}`} data-automations={list === null ? 'reading' : list.length}>
      <div class="table-details-lines" aria-busy={list === null ? 'true' : undefined}>
        {children}
        {(list ?? []).map((one) => (
          <button key={one.id} type="button" class={classes('ghost table-detail automation-line', !one.on && 'automation-off')} data-automation={one.id} data-line={`automations/${one.id}`} title={one.title} onClick={() => open(`automations/${one.id}`)}>
            <span class="table-detail-mark" aria-hidden="true">
              {signs.bolt()}
            </span>
            <span class="truncate">{one.title}</span>
            {!one.on && <span class="faint automation-line-off">Off</span>}
            <span class="table-detail-more" aria-hidden="true">
              {signs.on()}
            </span>
          </button>
        ))}
      </div>
      {list !== null && list.length > 0 && !running && <p class="tools-said automation-grave">What does them is not running: saving one starts it.</p>}
      {may && (
        <button type="button" class="automation-new" data-line="automations/new" onClick={() => open('automations/new')}>
          {signs.plus()} New automation
        </button>
      )}
    </div>
  );
}

/** One automation opened from the list: its controls. Its sentence, its switch, when it last acted and on what, and Edit, Duplicate and Delete. */
export function AutomationShown({ which, table, tune, what, open }: Of & { which: string }) {
  const { list, read } = useAutomations(table);
  const as = useSaying({ table, tune, what });
  const may = mayMake();
  if (list === null) return <p class="faint tools-said">Reading the automation</p>;
  const one = list.find((each) => each.id === which);
  if (!one) return <p class="faint tools-said">This automation is gone.</p>;
  const made = making(one);
  const says = made ? sentence(made, as) : one.title;
  const turn = (on: boolean) => void attempt(async () => (await changeAutomation(one.id, { on }), read()));
  const copy = async () => {
    if (!made) return;
    const done = await attempt(() => makeAutomation(table.project, table.name, { ...made, title: `${one.title} copy` }));
    if (done) toast('Duplicated. Both are on.');
  };
  const remove = async () => {
    const gone = await attempt(() => api.removeRecord(one.id));
    if (gone === undefined) return;
    const trash = (gone as { trash?: string | null } | null)?.trash;
    open('automations');
    toast('Automation deleted.', false, trash ? () => void attempt(() => restore(trash)) : undefined);
  };
  return (
    <section class={classes('automation', !one.on && 'automation-off')} data-automation={one.id} aria-label={one.title}>
      <div class="automation-head">
        <strong class="truncate grow">{one.title}</strong>
        {may ? (
          <label class="automation-switch">
            <span class="faint">{one.on ? 'On' : 'Off'}</span>
            <input type="checkbox" role="switch" class="switch" aria-label={`${one.title}: on`} checked={one.on} onChange={(event) => turn(event.currentTarget.checked)} />
          </label>
        ) : (
          <span class="faint">{one.on ? 'On' : 'Off'}</span>
        )}
      </div>
      <p class="automation-says">{says}</p>
      <LastActed one={one} onRow={(id) => void openActed(table, id)} />
      {may && (
        <div class="automation-acts">
          <button type="button" class="ghost" data-line={`automations/${one.id}/edit`} disabled={!made} onClick={() => open(`automations/${one.id}/edit`)}>
            Edit
          </button>
          <button type="button" class="ghost" disabled={!made} onClick={() => void copy()}>
            Duplicate
          </button>
          <button type="button" class="ghost" aria-label={`Delete ${one.title}`} onClick={() => void remove()}>
            Delete
          </button>
        </div>
      )}
    </section>
  );
}

/** When one last acted, and on what, which opens it; what is wrong with it. */
export function LastActed({ one, onRow }: { one: Automation; onRow: (id: string) => void }) {
  const now = Date.now();
  return (
    <div class="automation-last">
      {lastSaid(one, (at) => ago(at, now)).map((line) =>
        line.record && !line.grave ? (
          <button key={line.words} type="button" class="ghost automation-row" onClick={() => onRow(line.record!)}>
            {line.words}
          </button>
        ) : (
          <p key={line.words} class={line.grave ? 'automation-grave' : 'faint'}>
            {line.words}
          </p>
        ),
      )}
    </div>
  );
}

/** Opens the row an automation acted on, as its table opens one. */
async function openActed(table: Collection, id: string): Promise<void> {
  const row = await attempt(() => api.record(id));
  if (row) openRow(table.project, table.name, row);
}

/** One being made (`new`), or changed, by its id. */
export function AutomationEditor({ which, table, tune, what, open }: Of & { which: string }) {
  const { list } = useAutomations(table);
  const was = which === 'new' ? null : (list ?? []).find((one) => one.id === which);
  if (which !== 'new' && list === null) return <p class="faint tools-said">Reading the automation</p>;
  const start = was ? making(was) : begunFor(me.value?.actor ?? '', table.fields);
  if ((which !== 'new' && !was) || !start) return <p class="faint tools-said">This automation is gone, or says what cannot be changed here.</p>;
  return <Editor key={which} which={which} start={start} table={table} tune={tune} what={what} open={open} />;
}

function Editor({ which, start, table, tune, what, open }: Of & { which: string; start: Making }) {
  const key = `${table.project}.${table.name}.${which}`;
  const [made, setMade] = useState<Making>(() => drafts.get(key) ?? start);
  const [adding, setAdding] = useState(false);
  const [saving, setSaving] = useState(false);
  const as = useSaying({ table, tune, what });
  const row = rowCalled(what);
  const form = useRef<HTMLFormElement>(null);
  // The keyboard goes to the list of properties as it is opened, and to the condition one of them made.
  const was = useRef({ adding: false, count: made.conditions.length });
  useLayoutEffect(() => {
    const before = was.current;
    was.current = { adding, count: made.conditions.length };
    if (adding && !before.adding) form.current?.querySelector<HTMLElement>('.tune-pick-box')?.focus();
    else if (made.conditions.length > before.count) [...(form.current?.querySelectorAll<HTMLElement>('.tune-editor .tune-is') ?? [])].at(-1)?.focus();
  }, [adding, made.conditions.length]);
  const put = (next: Making) => {
    drafts.set(key, next);
    setMade(next);
  };
  const fields = as.fields;
  const conditioned = fields.filter(filterable);
  const conditions = (next: Making['conditions']) => put(withConditions(made, next, table.fields));
  const steps = (next: Step[]) => put({ ...made, steps: next });
  const missing = unfilled(made, fields);
  const says = sentence(made, as);
  const leave = () => {
    drafts.delete(key);
    open(which === 'new' ? 'automations' : `automations/${which}`);
  };
  const save = async () => {
    setSaving(true);
    const named = { ...made, title: made.title.trim() || titleFor(made, as) };
    const done = await attempt(() => (which === 'new' ? makeAutomation(table.project, table.name, named) : changeAutomation(which, sent(table.name, named))));
    setSaving(false);
    if (!done) return;
    toast(which === 'new' ? 'Saved. It is on.' : 'Saved.');
    leave();
  };
  return (
    <form
      ref={form}
      class="automation-editor"
      onSubmit={(event) => {
        event.preventDefault();
        if (!missing && !saving) void save();
      }}
    >
      <label class="automation-field">
        <span>Name</span>
        <input data-first type="text" aria-label="Name" maxLength={80} placeholder={titleFor(made, as)} value={made.title} onInput={(event) => put({ ...made, title: event.currentTarget.value })} />
      </label>
      <Stage title="When">
        <select aria-label="When" value={made.when} onChange={(event) => put({ ...made, when: event.currentTarget.value as When })}>
          {WHENS.map((one) => (
            <option key={one.when} value={one.when}>
              {one.says.replace('row', row)}
            </option>
          ))}
        </select>
        <p class="faint">{WHENS.find((one) => one.when === made.when)!.more.replace('row', row)}</p>
      </Stage>
      <Stage title="If">
        {made.conditions.length === 0 && <p class="faint">Every {row}.</p>}
        {made.conditions.map((condition, nth) => (
          <FilterEditor
            key={`${nth}.${condition.field}`}
            fields={fields}
            rows={tune.rows}
            say={tune.say}
            condition={condition}
            what="condition"
            onChange={(next) => conditions(made.conditions.map((one, k) => (k === nth ? next : one)))}
            onRemove={() => conditions(made.conditions.filter((_, k) => k !== nth))}
          />
        ))}
        {adding ? (
          <div
            onKeyDown={(event) => {
              if (event.key !== 'Escape') return;
              event.preventDefault();
              event.stopPropagation();
              setAdding(false);
            }}
          >
            <ColumnPick
              fields={conditioned}
              label="Property"
              onPick={(field) => {
                setAdding(false);
                conditions([...made.conditions, begun(field)]);
              }}
            />
          </div>
        ) : (
          <button type="button" class="ghost automation-add" onClick={() => setAdding(true)}>
            {signs.plus()} Add a condition
          </button>
        )}
      </Stage>
      <Stage title="Then">
        {made.steps.map((step, nth) => (
          <StepEditor key={nth} step={step} table={table} as={as} rest={made.steps.length} onChange={(next) => steps(made.steps.map((one, k) => (k === nth ? next : one)))} onRemove={() => steps(made.steps.filter((_, k) => k !== nth))} conditions={made.conditions} />
        ))}
        <button type="button" class="ghost automation-add" onClick={() => steps([...made.steps, stepOf('tell', usual(table, made.conditions))])}>
          {signs.plus()} Add something else to do
        </button>
        <label class="automation-limit">
          <span class="faint">At most</span>
          <input type="number" min={1} max={1000} step={1} aria-label="How many times an hour at most" placeholder={String(USUAL_LIMIT)} value={made.limit ?? ''} onInput={(event) => put({ ...made, limit: event.currentTarget.value === '' ? null : Number(event.currentTarget.value) })} />
          <span class="faint">times an hour</span>
        </label>
      </Stage>
      <p class="automation-sentence" aria-live="polite">
        {signs.bolt()} <span>{says}</span>
      </p>
      <TryIt table={table} made={made} missing={missing} row={row} />
      <div class="automation-foot">
        <button type="submit" class="primary" disabled={missing !== null || saving}>
          Save
        </button>
        <button type="button" class="ghost" onClick={leave}>
          Cancel
        </button>
        {missing && <span class="faint">{missing}</span>}
      </div>
    </form>
  );
}

/** What one is called where nobody named it: its conditions, or when it acts. */
function titleFor(made: Making, as: Saying): string {
  const said = sentence({ ...made, steps: [] }, as).replace(/^When /, '').replace(/, do nothing\.$/, '').replace(/^a (row|card) comes to match /, '');
  const words = said.charAt(0).toUpperCase() + said.slice(1);
  return words.length > 80 ? `${words.slice(0, 79)}…` : words;
}

/** What a thing added to do starts with. */
export function usual(table: Collection, conditions: Making['conditions']) {
  const own = channels.value.find((one) => one.project === table.project && one.name === table.project) ?? channels.value.find((one) => one.project === table.project);
  return {
    me: me.value?.actor ?? '',
    says: usualWords(table.fields, conditions),
    channel: own ? (own.kept ? own.id : own.name) : '',
    agent: agents.value.find((slot) => slot.project === table.project && !isExternal(slot))?.name ?? '',
    field: settable(table)[0]?.name ?? '',
  };
}

/** The fields an automation may set: those people write, of a kind a value is chosen or typed of here. */
function settable(table: Collection): Field[] {
  if (!byHand(table)) return [];
  const kinds = ['text', 'number', 'choice', 'flag', 'date', 'actor'];
  return table.fields.filter((field) => kinds.includes(field.kind) && !field.quiet && !field.hidden && !(table.name === 'board' && field.name === 'status'));
}

function Stage({ title, children }: { title: string; children: ComponentChildren }) {
  return (
    <fieldset class="automation-stage" data-stage={title}>
      <legend>{title}</legend>
      {children}
    </fieldset>
  );
}

interface StepProps {
  step: Step;
  table: Collection;
  as: Saying;
  conditions: Making['conditions'];
  /** How many there are: the last cannot be removed. */
  rest: number;
  onChange: (next: Step) => void;
  onRemove: () => void;
}

/** One thing done: what, to whom or where, and the words. */
export function StepEditor({ step, table, as, conditions, rest, onChange, onRemove }: StepProps) {
  const set = settable(table);
  const offered = DOINGS.filter((one) => one.do !== 'set' || set.length > 0 || step.do === 'set');
  const field = step.do === 'set' ? set.find((one) => one.name === step.field) : undefined;
  return (
    <div class="automation-step" data-step={step.do}>
      <div class="automation-step-head">
        <select
          class="grow"
          aria-label="What to do"
          value={step.do}
          onChange={(event) => {
            const kept = usual(table, conditions);
            onChange(stepOf(event.currentTarget.value as Step['do'], { ...kept, says: 'says' in step ? step.says : kept.says }));
          }}
        >
          {offered.map((one) => (
            <option key={one.do} value={one.do}>
              {one.says}
            </option>
          ))}
        </select>
        {rest > 1 && (
          <button type="button" class="ghost icon" aria-label="Remove this" title="Remove" onClick={onRemove}>
            {signs.cross()}
          </button>
        )}
      </div>
      {(step.do === 'tell' || step.do === 'ring') && <Whom chosen={step.to} notice={step.do === 'ring'} as={as} onChosen={(to) => onChange({ ...step, to })} />}
      {step.do === 'say' && (
        <label class="automation-field">
          <span>Channel</span>
          <select aria-label="Channel" value={step.channel} onChange={(event) => onChange({ ...step, channel: event.currentTarget.value })}>
            <option value="">Choose…</option>
            {channels.value
              .filter((one) => !one.archived && !one.conversation)
              .map((one) => (
                <option key={one.id} value={one.kept ? one.id : one.name}>
                  #{one.title ?? one.name}
                </option>
              ))}
          </select>
        </label>
      )}
      {step.do === 'ask' && (
        <>
          <label class="automation-field">
            <span>Agent</span>
            <select aria-label="Agent" value={step.agent} onChange={(event) => onChange({ ...step, agent: event.currentTarget.value })}>
              <option value="">Choose…</option>
              {agents.value
                .filter((slot) => !isExternal(slot))
                .map((slot) => (
                  <option key={slot.name} value={slot.name}>
                    {slot.name}
                  </option>
                ))}
            </select>
          </label>
          <p class="faint">Each time is a turn of the agent, which its program is paid for as any turn is. Its reply is said in the project’s channel.</p>
        </>
      )}
      {step.do === 'set' && (
        <>
          <label class="automation-field">
            <span>Property</span>
            <select aria-label="Property" value={step.field} onChange={(event) => onChange({ do: 'set', field: event.currentTarget.value, to: null })}>
              {set.map((one) => (
                <option key={one.name} value={one.name}>
                  {heading(one)}
                </option>
              ))}
            </select>
          </label>
          {field && <SetTo field={field} value={step.to} as={as} onValue={(to) => onChange({ ...step, to })} />}
        </>
      )}
      {'says' in step && <Words label={step.do === 'ask' ? 'What to ask' : 'Message'} value={step.says} fields={byTitle(table.fields)} onValue={(says) => onChange({ ...step, says })} />}
    </div>
  );
}

/** Whom it tells, each a chip with its ×, and a list to add another from, you first. */
function Whom({ chosen, notice, as, onChosen }: { chosen: string[]; notice: boolean; as: Saying; onChosen: (to: string[]) => void }) {
  const people = usePeople();
  const mine = me.value?.actor;
  // An agent the factory starts has no inbox: it is asked instead. One from outside is told in its own.
  const outside = notice ? [] : agents.value.filter((slot) => isExternal(slot)).map((slot) => `agent:${slot.name}`);
  const all = [...(mine ? [mine] : []), ...people.map((one) => one.actor).filter((actor) => actor !== mine), ...outside];
  const rest = all.filter((actor) => !chosen.includes(actor));
  return (
    <div class="automation-whom" role="group" aria-label="Whom to tell">
      {chosen.map((actor) => (
        <span key={actor} class="automation-chip">
          {actor === mine ? 'Me' : as.who(actor)}
          <button type="button" class="ghost icon" aria-label={`Do not tell ${actor === mine ? 'me' : as.who(actor)}`} onClick={() => onChosen(chosen.filter((one) => one !== actor))}>
            {signs.cross()}
          </button>
        </span>
      ))}
      {rest.length > 0 && (
        <select aria-label="Add somebody to tell" value="" onChange={(event) => event.currentTarget.value && onChosen([...chosen, event.currentTarget.value])}>
          <option value="">{chosen.length === 0 ? 'Choose whom…' : 'Add…'}</option>
          {rest.map((actor) => (
            <option key={actor} value={actor}>
              {actor === mine ? 'Me' : as.who(actor)}
            </option>
          ))}
        </select>
      )}
    </div>
  );
}

/** What a property is set to: chosen, ticked or typed, by its kind. */
function SetTo({ field, value, as, onValue }: { field: Field; value: unknown; as: Saying; onValue: (to: unknown) => void }) {
  const people = usePeople();
  const label = `What ${heading(field)} is set to`;
  const said = value === null || value === undefined ? '' : String(value);
  if (field.kind === 'choice' || field.kind === 'actor' || field.kind === 'flag') {
    const offered = field.kind === 'choice' ? field.of : field.kind === 'flag' ? ['true', 'false'] : [...people.map((one) => one.actor), ...agents.value.map((slot) => `agent:${slot.name}`)];
    const worded = (one: string) => (field.kind === 'flag' ? (one === 'true' ? 'Checked' : 'Unchecked') : field.kind === 'actor' ? as.who(one) : one);
    return (
      <label class="automation-field">
        <span>To</span>
        <select aria-label={label} value={said} onChange={(event) => onValue(event.currentTarget.value === '' ? null : field.kind === 'flag' ? event.currentTarget.value === 'true' : event.currentTarget.value)}>
          <option value="">Nothing</option>
          {offered.map((one) => (
            <option key={one} value={one}>
              {worded(one)}
            </option>
          ))}
        </select>
      </label>
    );
  }
  const typed = (written: string) => onValue(written === '' ? null : field.kind === 'number' ? Number(written) : written);
  const box = { 'aria-label': label, value: said, onInput: (event: { currentTarget: HTMLInputElement }) => typed(event.currentTarget.value) };
  return (
    <label class="automation-field">
      <span>To</span>
      {field.kind === 'number' ? <input type="number" step="any" {...box} /> : field.kind === 'date' ? <DayPick value={said} label={label} onChange={(day) => onValue(day)} /> : <input type="text" {...box} />}
    </label>
  );
}

/** The fields words may name, what a row is called by first. */
function byTitle(fields: Field[]): Field[] {
  const named = fields.filter((one) => !one.quiet && !one.hidden);
  const first = titleField(named);
  return first ? [first, ...named.filter((one) => one !== first)] : named;
}

/** The words, with the row's properties to put in by name. */
function Words({ label, value, fields, onValue }: { label: string; value: string; fields: Field[]; onValue: (says: string) => void }) {
  const box = useRef<HTMLTextAreaElement>(null);
  const put = (field: Field) => {
    const area = box.current;
    const { words, at } = putIn(value, heading(field), area?.selectionStart ?? value.length, area?.selectionEnd ?? value.length);
    onValue(words);
    requestAnimationFrame(() => {
      area?.focus();
      area?.setSelectionRange(at, at);
    });
  };
  return (
    <div class="automation-words">
      <label class="automation-field">
        <span>{label}</span>
        <textarea ref={box} rows={2} aria-label={label} value={value} onInput={(event) => onValue(event.currentTarget.value)} />
      </label>
      <div class="automation-puts" role="group" aria-label="Put in a property">
        {fields.slice(0, 12).map((field) => (
          <button key={field.name} type="button" class="ghost automation-put" title={`Put in what ${heading(field)} says`} onClick={() => put(field)}>
            {heading(field)}
          </button>
        ))}
      </div>
    </div>
  );
}

/** Tried on a row: whether it matches and what would be said, with nothing done. */
function TryIt({ table, made, missing, row }: { table: Collection; made: Making; missing: string | null; row: string }) {
  const [tried, setTried] = useState<Tried | null>(null);
  const [wrong, setWrong] = useState<string | null>(null);
  const tryOn = (record: string | null) => {
    setWrong(null);
    tryAutomation(table.project, table.name, made, record).then(setTried, (err: unknown) => {
      setTried(null);
      setWrong(err instanceof Error ? err.message : String(err));
    });
  };
  // What was tried is of what it said then.
  useEffect(() => {
    setTried(null);
    setWrong(null);
  }, [JSON.stringify(made)]);
  return (
    <div class="automation-try" aria-live="polite">
      <div class="automation-try-head">
        <button type="button" class="ghost" disabled={missing !== null} onClick={() => tryOn(tried?.row?.id ?? null)}>
          {signs.play()} Try it on a {row}
        </button>
        {tried?.row && (
          <select aria-label={`Which ${row} to try it on`} value={tried.row.id} onChange={(event) => tryOn(event.currentTarget.value)}>
            {tried.rows.map((one) => (
              <option key={one.id} value={one.id}>
                {one.title}
              </option>
            ))}
          </select>
        )}
      </div>
      {wrong && <p class="automation-grave">{wrong}</p>}
      {tried && !tried.row && <p class="faint">There is no {row} yet to try it on.</p>}
      {tried?.row && (
        <div class="automation-tried" data-matches={tried.matches}>
          <p>
            {tried.matches ? signs.bolt() : null} <strong>{tried.row.title}</strong> {tried.matches ? 'matches.' : 'does not match: nothing would happen. If it did:'}
          </p>
          {tried.says.map((one, nth) => (
            <p key={nth} class="automation-would">
              {one.says === '' ? 'A property would be set.' : one.says}
            </p>
          ))}
          <p class="faint">Nothing was sent.</p>
        </div>
      )}
    </div>
  );
}

