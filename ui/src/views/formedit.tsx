// A view laid out as a form (card 926, F6): made from Add a view, and edited where it is drawn, as Notion's form
// builder is. Whoever may change the table writes its title, lead, questions, thanks and how often it may be sent,
// shares it, says who may send it and copies its address; anybody else who reads the table sees it drawn as a
// sender sees it, with nothing to send. Each change is saved as it is made; the daemon checks it as it saves it
// (`typed::forms::Form::check`) and says why where it refuses.

import { toClipboard } from '../clipboard.ts';
import { useEffect, useRef, useState } from 'preact/hooks';
import type { JSX } from 'preact';
import { api, call } from '../api.ts';
import type { Collection, Member } from '../api.ts';
import { attempt, toast } from '../store.ts';
import { refreshCollections, tablesChangedHere } from '../tablesread.ts';
import { titleField } from '../table.ts';
import type { Field, View } from '../table.ts';
import { formAddress, letIn, limitSaid, readForm } from '../formsapi.ts';
import type { FormLimit, FormRead, FormSaid, Question } from '../formsapi.ts';
import { FormFill } from './formfill.tsx';
import { askedOf } from '../described.ts';

/** The kinds of field a form may ask: what a person fills in, and nothing that names other rows or people (`typed::forms::ASKABLE`). */
export const ASKABLE = ['text', 'choice', 'list', 'number', 'flag', 'date'];

/** Whether a field may be asked: of a kind a person fills in, written by hand, and no more guarded than a row is. */
export function askable(field: Field): boolean {
  return ASKABLE.includes(field.kind) && !field.quiet && !field.stamp && !field.takes && !field.takes_each && Object.keys(field.takes_of ?? {}).length === 0;
}

/** What a new form asks: the fields the table needs (C4), or where it needs none its title field. */
export function formOf(fields: Field[]): FormSaid {
  const needed = fields.filter((field) => field.required && !field.stamp);
  const title = titleField(fields);
  const asked = needed.length > 0 ? needed : title ? [title] : fields.filter(askable).slice(0, 1);
  return { questions: asked.map((field) => ({ field: field.name, required: field.required })) };
}

/** The form a view keeps, drawn as whoever sends it reads it (F5's answer, made from the view and its table's fields). */
function asRead(project: string, table: string, form: FormSaid, fields: Field[]): FormRead {
  const questions = form.questions.flatMap((question) => {
    const field = fields.find((one) => one.name === question.field);
    // As the daemon reads it for a sender (`forms::read`): what the column and its options say of themselves too (`described.ts`).
    return field ? [{ ...question, kind: field.kind, ...(field.kind === 'choice' ? { of: field.of } : {}), ...askedOf(field, question.help) }] : [];
  });
  return { project, table, form: form.id ?? '', title: form.title ?? '', lead: form.lead ?? '', thanks: form.thanks ?? '', questions, limit: form.limit ?? null };
}

interface Group {
  id: string;
  name: string;
}

interface LayoutProps {
  project: string;
  table: Collection;
  view: View;
  /** Whether the reader may change the table: they edit the form. */
  writes: boolean;
  /** Shares the reader's own private view, where they may. */
  share?: () => void;
}

/** A form view: edited in place by whoever may change the table, drawn as it will be sent to anybody else. */
export function FormLayout({ project, table, view, writes, share }: LayoutProps): JSX.Element {
  const form = view.form ?? formOf(table.fields);
  if (!writes) {
    return (
      <div class="form-view">
        <FormFill form={asRead(project, table.name, form, table.fields)} />
      </div>
    );
  }
  return <FormEditor project={project} table={table} view={view} form={form} share={share} />;
}

function FormEditor({ project, table, view, form, share }: { project: string; table: Collection; view: View; form: FormSaid; share?: () => void }) {
  const [drawn, setDrawn] = useState<FormSaid>(form);
  // Each change is made from the form as the change before it left it, and saved after it: two made in the time one
  // save takes each keep the other. The table read again is drawn only once nothing is being saved.
  const latest = useRef(form);
  const saving = useRef<Promise<unknown>>(Promise.resolve());
  const pending = useRef(0);
  useEffect(() => {
    if (pending.current > 0) return;
    latest.current = form;
    setDrawn(form);
  }, [view.name, JSON.stringify(form)]);
  const fields = table.fields;
  const save = (change: (was: FormSaid) => FormSaid) => {
    const next = change(latest.current);
    latest.current = next;
    setDrawn(next);
    pending.current += 1;
    const { id: _, senders: __, granted_by: ___, ...said } = next;
    saving.current = saving.current.then(async () => {
      const done = await attempt(() => api.saveView(project, table.name, { name: view.name, kind: 'form', form: said, hides: view.hides ?? [] }));
      pending.current -= 1;
      if (done) tablesChangedHere(project);
      if (pending.current === 0) void refreshCollections(project);
    });
  };
  const questions = drawn.questions;
  const put = (at: number, change: Partial<Question>) => save((was) => ({ ...was, questions: was.questions.map((one, nth) => (nth === at ? { ...one, ...change } : one)) }));
  const move = (from: number, to: number) => {
    if (to < 0 || to >= questions.length) return;
    save((was) => {
      const next = [...was.questions];
      const [one] = next.splice(from, 1);
      next.splice(to, 0, one!);
      return { ...was, questions: next };
    });
  };
  const [dragged, setDragged] = useState<number | null>(null);
  const unasked = fields.filter((field) => askable(field) && !questions.some((one) => one.field === field.name));
  const needed = (name: string) => fields.some((field) => field.name === name && field.required);
  const text = (value: string | undefined, onDone: (value: string) => void, placeholder: string, many = false) => {
    // What is typed is the box's own until it is left, when it is saved: drawn again from what is saved, it would lose
    // what is being typed whenever another change came back from the daemon.
    const props = { key: value ?? '', defaultValue: value ?? '', placeholder, onBlur: (event: Event) => (event.target as HTMLInputElement).value !== (value ?? '') && onDone((event.target as HTMLInputElement).value) };
    return many ? <textarea rows={2} {...props} /> : <input type="text" {...props} />;
  };
  return (
    <div class="form-view form-editor">
      <div class="form-head">
        <span class="form-title-edit">{text(drawn.title, (title) => save((was) => ({ ...was, title })), 'Untitled form')}</span>
        {text(drawn.lead, (lead) => save((was) => ({ ...was, lead })), 'What the form is for, in a line or two', true)}
      </div>
      <ol class="form-questions">
        {questions.map((question, at) => {
          const field = fields.find((one) => one.name === question.field);
          return (
            <li
              key={question.field}
              class={dragged === at ? 'form-question-edit dragging' : 'form-question-edit'}
              draggable
              onDragStart={() => setDragged(at)}
              onDragOver={(event) => event.preventDefault()}
              onDrop={() => {
                if (dragged !== null) move(dragged, at);
                setDragged(null);
              }}
              onDragEnd={() => setDragged(null)}
            >
              <span class="form-grip" aria-hidden="true" title="Drag to put it in order">
                ⋮⋮
              </span>
              <div class="form-question-body">
                <span class="faint form-field">{field?.label_chosen ?? question.field}</span>
                {text(question.ask, (ask) => put(at, { ask }), 'What it asks')}
                {text(question.help, (help) => put(at, { help }), 'A line of help')}
              </div>
              <label class="form-required-edit form-check">
                <input type="checkbox" checked={question.required ?? false} disabled={needed(question.field)} onChange={(event) => put(at, { required: (event.target as HTMLInputElement).checked })} />
                Required
              </label>
              <span class="form-question-moves">
                <button type="button" class="ghost icon" aria-label="Up" disabled={at === 0} onClick={() => move(at, at - 1)}>
                  ↑
                </button>
                <button type="button" class="ghost icon" aria-label="Down" disabled={at === questions.length - 1} onClick={() => move(at, at + 1)}>
                  ↓
                </button>
                <button
                  type="button"
                  class="ghost icon"
                  aria-label={`Take out ${question.ask || question.field}`}
                  title={needed(question.field) ? 'The table needs it, so the form asks it' : 'Take the question out'}
                  disabled={needed(question.field)}
                  onClick={() => save((was) => ({ ...was, questions: was.questions.filter((_, nth) => nth !== at) }))}
                >
                  ×
                </button>
              </span>
            </li>
          );
        })}
      </ol>
      {unasked.length > 0 && (
        <label class="form-add">
          <span>Add a question</span>
          <select
            aria-label="Add a question"
            value=""
            onChange={(event) => {
              const name = (event.target as HTMLSelectElement).value;
              const field = fields.find((one) => one.name === name);
              if (field) save((was) => ({ ...was, questions: [...was.questions, { field: field.name, required: field.required }] }));
            }}
          >
            <option value="">Choose a field…</option>
            {unasked.map((field) => (
              <option key={field.name} value={field.name}>
                {field.label_chosen ?? field.name}
              </option>
            ))}
          </select>
        </label>
      )}
      <label class="form-thanks">
        <span>Thanks</span>
        {text(drawn.thanks, (thanks) => save((was) => ({ ...was, thanks })), 'Thank you: it was sent.')}
      </label>
      <HowOften limit={drawn.limit ?? null} onLimit={(limit) => save((was) => ({ ...was, limit }))} />
      <Sharing project={project} table={table} view={view} form={form} share={share} />
    </div>
  );
}

/** How often the form may be sent (F4): off, or a count over a span, by each person or everybody. */
function HowOften({ limit, onLimit }: { limit: FormLimit | null; onLimit: (limit: FormLimit | null) => void }) {
  const now = limit ?? { count: 1, per: 'day' as const, each: true };
  return (
    <fieldset class="form-often">
      <legend>How often</legend>
      <label class="form-check">
        <input type="checkbox" checked={limit !== null} onChange={(event) => onLimit((event.target as HTMLInputElement).checked ? now : null)} /> Limit how often it is sent
      </label>
      {limit && (
        <span class="form-often-said">
          <input type="number" min={1} aria-label="Times" value={limit.count} onChange={(event) => onLimit({ ...limit, count: Math.max(1, Number((event.target as HTMLInputElement).value) || 1) })} />
          <select aria-label="Over" value={limit.per} onChange={(event) => onLimit({ ...limit, per: (event.target as HTMLSelectElement).value as FormLimit['per'] })}>
            <option value="hour">an hour</option>
            <option value="day">a day</option>
            <option value="week">a week</option>
            <option value="ever">in all</option>
          </select>
          <select aria-label="By" value={limit.each ? 'each' : 'all'} onChange={(event) => onLimit({ ...limit, each: (event.target as HTMLSelectElement).value === 'each' })}>
            <option value="each">by each person</option>
            <option value="all">by everybody together</option>
          </select>
          <span class="faint">{limitSaid(limit)}</span>
        </span>
      )}
    </fieldset>
  );
}

/** Share, Who may send it and Copy link, with what is plainly true of each (F6). */
function Sharing({ project, table, view, form, share }: { project: string; table: Collection; view: View; form: FormSaid; share?: () => void }) {
  const [people, setPeople] = useState<Member[]>([]);
  const [groups, setGroups] = useState<Group[]>([]);
  const [read, setRead] = useState<FormRead | null>(null);
  const id = form.id ?? null;
  useEffect(() => {
    if (!id) return;
    void api.people().then(setPeople, () => setPeople([]));
    void call<{ groups: Group[] }>('GET', '/groups').then((answer) => setGroups(answer.groups), () => setGroups([]));
    void readForm(project, table.name, id).then(setRead, () => setRead(null));
  }, [id, JSON.stringify(form.senders ?? []), JSON.stringify(form.questions)]);
  if (view.visibility === 'private' || !id) {
    return (
      <div class="form-sharing">
        <p class="faint">Only you see this form. Share it to give it an address others can send it at.</p>
        {share && (
          <button type="button" onClick={share}>
            Share
          </button>
        )}
      </div>
    );
  }
  const senders = form.senders ?? [];
  const say = async (next: string[]) => {
    const done = await attempt(() => letIn(project, table.name, id, next));
    if (done) {
      tablesChangedHere(project);
      void refreshCollections(project);
    }
  };
  const turned = (who: string, on: boolean) => void say(on ? [...senders, who] : senders.filter((one) => one !== who));
  const address = `${location.origin}${formAddress(project, table.name, id)}`;
  return (
    <div class="form-sharing">
      <fieldset class="form-senders">
        <legend>Who may send it</legend>
        <label class="form-check">
          <input type="checkbox" checked={senders.includes('members')} onChange={(event) => turned('members', (event.target as HTMLInputElement).checked)} /> Members
        </label>
        {people.map((person) => (
          <label key={person.actor} class="form-check">
            <input type="checkbox" checked={senders.includes(person.actor)} onChange={(event) => turned(person.actor, (event.target as HTMLInputElement).checked)} /> {person.name}
          </label>
        ))}
        {groups.map((group) => (
          <label key={group.id} class="form-check">
            <input type="checkbox" checked={senders.includes(`group:${group.id}`)} onChange={(event) => turned(`group:${group.id}`, (event.target as HTMLInputElement).checked)} /> {group.name}
          </label>
        ))}
      </fieldset>
      {table.reads ? null : <p class="faint">On a table that is not private, everyone who may edit it can add rows anyway.</p>}
      <p class="faint">Whoever may send it sees the table's name and these questions, and nothing else of it.</p>
      {read?.broken && <p class="form-refused">This form cannot be sent: {read.broken}</p>}
      {read?.lapsed && <p class="form-refused">Whoever let its senders in may no longer change the table: say who may send it again.</p>}
      <button type="button" onClick={() => void toClipboard(address).then(() => toast('Copied.'), () => toast('It could not be copied here: select it and copy it.', true))}>
        Copy link
      </button>
    </div>
  );
}
