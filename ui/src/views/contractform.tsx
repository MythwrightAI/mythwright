// A pipeline's contract in the drawer, new or to edit (`editContract` in `fills.tsx`): Form and Text over the one
// text (card 1292; the owner, 2026-12-10: "a more designer friendly option instead of just typing everything"). The
// Form shows the parts a person sets (`contractform.ts`), each with what it means as its tip in `mw help pipeline`'s
// words; the Text is the TOML. Either carries its changes to the other, every part the Form does not show kept as it is
// written in the Text and counted. It is saved as the text, by the one route, and what the daemon refuses is shown at
// the part it names in the Form and under the Text as before.

import type { ComponentChildren } from 'preact';
import { useEffect, useMemo, useRef, useState } from 'preact/hooks';
import { ApiError, api, call } from '../api.ts';
import type { Doc } from '../contracttoml.ts';
import { APPROVE, DELETES, FILE_WHEN, KINDS, SOURCE_KINDS, formOf, newField, placed, writeForm } from '../contractform.ts';
import type { FieldRow, Form } from '../contractform.ts';
import { NEW_CONTRACT, newRetention } from '../fills.ts';
import { isRetention, retainFormOf, retainPlaced, writeRetainForm } from '../retainform.ts';
import type { RetainForm } from '../retainform.ts';
import { toast } from '../store.ts';
import { RetainTab } from './retainform.tsx';

const TIPS = {
  name: 'What the pipeline is called.',
  fills: 'The table it fills, by its name: made if the project has none.',
  kind: 'Where its rows come from: an event a script or a service says (mw emit), or a file of the project.',
  topic: "The topic of the event that brings a row, as build.ran: who may say it is the key's scope.",
  path: "The file its rows are read from, in the project's folder.",
  when: 'When it is read: as each event comes; a file once, each time Sync now is pressed, every so long, at a time of day, or as it changes.',
  key: 'A field a row is known by: said again, the row is changed; none, and a row is added each time.',
  approve: 'A file kept in sync: asked only where its shape changes (and past the guard), or every round.',
  deletes: 'A file kept in sync: rows it no longer has go to the Trash (guarded), or are kept.',
  history: 'Each round keeps what it changed, to be seen as its diff.',
  blueprint: "A blueprint of the project's own, handed what came and what it is handed below; it gives back the row, or why none.",
  with: 'What the blueprint is handed beside what came, as { shapes = "build" }.',
  from: 'What came, by name: a.b for one inside another.',
  to: "The table's field it is written to: lowercase letters, digits and _.",
  fieldKind: 'What the field is: text, number, yes or no, date, list, a choice, or a link to a row of another table.',
  of: 'For a choice, what it may be, with commas between; for a link, the table it names.',
  description: 'What the field is for, shown wherever it is read.',
} as const;

const KIND_WORDS: Record<string, string> = { text: 'Text', number: 'Number', flag: 'Yes or no', date: 'Date', list: 'List', choice: 'Choice', record: 'Link to a row', records: 'Links to rows' };
const WHEN_WORDS: Record<string, string> = { once: 'Once, as it is connected', asked: 'When I press Sync now', every: 'Every so long', at: 'At a time of day', watch: 'As the file changes' };

interface Heard {
  topic: string;
  count: number;
}

/** What the form offers: the project's tables, its files, and the topics said lately from outside. */
function useOffered(project: string): { tables: string[]; files: string[]; topics: Heard[] } {
  const [tables, setTables] = useState<string[]>([]);
  const [files, setFiles] = useState<string[]>([]);
  const [topics, setTopics] = useState<Heard[]>([]);
  useEffect(() => {
    void api.collections(project).then((all) => setTables(all.filter((one) => one.store === 'local').map((one) => one.name)), () => {});
    void api.tree(project).then((all) => setFiles(all.filter((one) => !one.dir).map((one) => one.path)), () => {});
    // The newest thousand events, and of them those a script or a service said (`from`), counted by their topic.
    void call<{ events: { topic: string; source?: { from?: string } }[] }>('GET', '/events/recent?limit=1000').then((read) => {
      const counts = new Map<string, number>();
      for (const one of read.events) if (one.source?.from) counts.set(one.topic, (counts.get(one.topic) ?? 0) + 1);
      setTopics([...counts].map(([topic, count]) => ({ topic, count })).sort((a, b) => b.count - a.count || a.topic.localeCompare(b.topic)));
    }, () => {});
  }, [project]);
  return { tables, files, topics };
}

function Part({ label, tip, at, misses, children }: { label: string; tip: string; at: string; misses: Map<string, string[]>; children: ComponentChildren }) {
  const said = misses.get(at) ?? [];
  return (
    <label class="contract-part" data-part={at} title={tip}>
      <span>{label}</span>
      {children}
      {said.map((one) => (
        <span key={one} class="contract-miss" role="alert">
          {one}
        </span>
      ))}
    </label>
  );
}

function FormTab({ project, form, onForm, misses, onText }: { project: string; form: Form; onForm: (next: Form) => void; misses: Map<string, string[]>; onText: () => void }) {
  const offered = useOffered(project);
  const [dragged, setDragged] = useState<number | null>(null);
  const set = (change: Partial<Form>) => onForm({ ...form, ...change });
  const setField = (at: number, change: Partial<FieldRow>) => set({ fields: form.fields.map((one, nth) => (nth === at ? { ...one, ...change } : one)) });
  const move = (from: number, to: number) => {
    if (to < 0 || to >= form.fields.length || from === to) return;
    const next = [...form.fields];
    const [one] = next.splice(from, 1);
    next.splice(to, 0, one!);
    set({ fields: next });
  };
  const input = (value: string, onValue: (value: string) => void, { invalid, ...more }: Record<string, unknown> = {}) => (
    <input type="text" value={value} spellcheck={false} aria-invalid={invalid ? true : undefined} onInput={(event) => onValue(event.currentTarget.value)} {...more} />
  );
  const file = form.kind === 'file';
  const whenWord = form.when.split(/\s+/)[0] ?? '';
  const whenRest = form.when.slice(whenWord.length).trim();
  const fieldMisses = (row: FieldRow, at: number) => [...(misses.get(`field:${at}`) ?? []), ...(row.to ? (misses.get(`to:${row.to}`) ?? []) : [])];
  return (
    <div class="contract-fields-form" role="tabpanel" aria-label="Form">
      <section class="contract-group">
        <Part label="Name" tip={TIPS.name} at="name" misses={misses}>
          {input(form.name, (name) => set({ name }), { placeholder: 'Build times', invalid: misses.has('name') })}
        </Part>
        <Part label="Table it fills" tip={TIPS.fills} at="fills" misses={misses}>
          {input(form.fills, (fills) => set({ fills }), { list: 'contract-tables', placeholder: 'A table of the project, or a new name', invalid: misses.has('fills') })}
          <datalist id="contract-tables">
            {offered.tables.map((one) => (
              <option key={one} value={one} />
            ))}
          </datalist>
        </Part>
      </section>
      <section class="contract-group">
        <h4>Source</h4>
        <Part label="Rows come from" tip={TIPS.kind} at="source.kind" misses={misses}>
          <select
            value={form.kind}
            onChange={(event) => {
              const kind = event.currentTarget.value;
              set({ kind, when: kind === 'file' ? (form.when === 'each' ? 'once' : form.when) : 'each' });
            }}
          >
            {!form.kind && <option value="">Choose…</option>}
            {SOURCE_KINDS.map((one) => (
              <option key={one} value={one}>
                {one === 'event' ? 'An event' : 'A file of the project'}
              </option>
            ))}
            {form.kind && !(SOURCE_KINDS as readonly string[]).includes(form.kind) && <option value={form.kind}>{form.kind} (not yet)</option>}
          </select>
        </Part>
        {!file && (
          <Part label="Event" tip={TIPS.topic} at="source.topic" misses={misses}>
            {input(form.topic, (topic) => set({ topic }), { list: 'contract-topics', placeholder: 'build.ran', invalid: misses.has('source.topic') })}
            <datalist id="contract-topics">
              {offered.topics.map((one) => (
                <option key={one.topic} value={one.topic}>{`${one.count} lately`}</option>
              ))}
            </datalist>
          </Part>
        )}
        {!file && offered.topics.length > 0 && (
          <div class="contract-heard" role="group" aria-label="Events heard lately">
            <span class="faint">Heard lately:</span>
            {offered.topics.slice(0, 8).map((one) => (
              <button key={one.topic} type="button" class="ghost contract-topic" aria-pressed={form.topic === one.topic} data-topic={one.topic} title={`Said ${one.count === 1 ? 'once' : `${one.count} times`} among the newest events`} onClick={() => set({ topic: one.topic })}>
                {one.topic} <span class="faint">{one.count}</span>
              </button>
            ))}
          </div>
        )}
        {file && (
          <Part label="File" tip={TIPS.path} at="source.path" misses={misses}>
            {input(form.path, (path) => set({ path }), { list: 'contract-files', placeholder: 'data/sales.csv', invalid: misses.has('source.path') })}
            <datalist id="contract-files">
              {offered.files.map((one) => (
                <option key={one} value={one} />
              ))}
            </datalist>
          </Part>
        )}
      </section>
      <section class="contract-group">
        <h4>Sync</h4>
        <Part label="When" tip={TIPS.when} at="sync.when" misses={misses}>
          {file ? (
            <span class="contract-when">
              <select value={whenWord} onChange={(event) => set({ when: { every: 'every 1h', at: 'at 02:00' }[event.currentTarget.value] ?? event.currentTarget.value })}>
                {FILE_WHEN.map((one) => (
                  <option key={one} value={one}>
                    {WHEN_WORDS[one]}
                  </option>
                ))}
                {!(FILE_WHEN as readonly string[]).includes(whenWord) && <option value={whenWord}>{form.when}</option>}
              </select>
              {(whenWord === 'every' || whenWord === 'at') &&
                input(whenRest, (rest) => set({ when: `${whenWord} ${rest}`.trim() }), { 'aria-label': whenWord === 'every' ? 'How long between' : 'Time of day and zone', placeholder: whenWord === 'every' ? '1h' : '02:00 Europe/Zagreb' })}
            </span>
          ) : (
            <select value={form.when} onChange={(event) => set({ when: event.currentTarget.value })}>
              <option value="each">As each event comes</option>
              {form.when !== 'each' && <option value={form.when}>{form.when}</option>}
            </select>
          )}
        </Part>
        <Part label="Row known by" tip={TIPS.key} at="sync.key" misses={misses}>
          <select value={form.key} onChange={(event) => set({ key: event.currentTarget.value })}>
            <option value="">Nothing: a row is added each time</option>
            {form.fields
              .filter((one) => one.to)
              .map((one) => (
                <option key={one.to} value={one.to}>
                  {one.to}
                </option>
              ))}
            {form.key && !form.fields.some((one) => one.to === form.key) && <option value={form.key}>{form.key}</option>}
          </select>
        </Part>
        {file && (
          <>
            <Part label="Ask me to approve" tip={TIPS.approve} at="sync.approve" misses={misses}>
              <select value={form.approve} onChange={(event) => set({ approve: event.currentTarget.value })}>
                {APPROVE.map((one) => (
                  <option key={one} value={one}>
                    {one === 'shape' ? 'Only when its shape changes' : 'Every round'}
                  </option>
                ))}
              </select>
            </Part>
            <Part label="Rows it no longer has" tip={TIPS.deletes} at="sync.deletes" misses={misses}>
              <select value={form.deletes} onChange={(event) => set({ deletes: event.currentTarget.value })}>
                {DELETES.map((one) => (
                  <option key={one} value={one}>
                    {one === 'trash' ? 'Go to the Trash' : 'Are kept'}
                  </option>
                ))}
              </select>
            </Part>
          </>
        )}
        <label class="contract-check" title={TIPS.history}>
          <input type="checkbox" checked={form.history} onChange={(event) => set({ history: event.currentTarget.checked })} />
          Keep what each round changed
        </label>
      </section>
      {(form.blueprint || form.with) && (
        <section class="contract-group">
          <h4>Shape</h4>
          <Part label="Shaped by the blueprint" tip={TIPS.blueprint} at="shape.blueprint" misses={misses}>
            {input(form.blueprint, (blueprint) => set({ blueprint }), { invalid: misses.has('shape.blueprint') })}
          </Part>
          <Part label="Handed to it" tip={TIPS.with} at="shape.with" misses={misses}>
            {input(form.with, (value) => set({ with: value }), { class: 'contract-mono', placeholder: '{ shapes = "build" }', invalid: misses.has('shape.with') })}
          </Part>
        </section>
      )}
      <section class="contract-group" data-part="fields">
        <h4>Fields</h4>
        {(misses.get('fields') ?? []).map((one) => (
          <span key={one} class="contract-miss" role="alert">
            {one}
          </span>
        ))}
        <ol class="contract-rows">
          <li class="contract-row contract-row-head" aria-hidden="true">
            <span />
            <span title={TIPS.from}>Comes from</span>
            <span title={TIPS.to}>Field</span>
            <span title={TIPS.fieldKind}>Kind</span>
            <span title={TIPS.description}>Description</span>
            <span />
          </li>
          {form.fields.map((row, at) => {
            const named = row.to || row.from || `field ${at + 1}`;
            const said = fieldMisses(row, at);
            return (
              <li
                key={row.block ?? `new-${at}`}
                class={dragged === at ? 'contract-row dragging' : 'contract-row'}
                data-field={at}
                onDragOver={(event) => event.preventDefault()}
                onDrop={() => {
                  if (dragged !== null) move(dragged, at);
                  setDragged(null);
                }}
              >
                <button
                  type="button"
                  class="ghost icon contract-grip"
                  draggable
                  aria-label={`Move ${named}: up and down arrows`}
                  title="Drag, or press the up and down arrows, to put it in order"
                  onDragStart={(event) => {
                    event.dataTransfer?.setData('text/plain', String(at));
                    setDragged(at);
                  }}
                  onDragEnd={() => setDragged(null)}
                  onKeyDown={(event) => {
                    const to = event.key === 'ArrowUp' ? at - 1 : event.key === 'ArrowDown' ? at + 1 : null;
                    if (to === null) return;
                    event.preventDefault();
                    move(at, to);
                    requestAnimationFrame(() => (document.querySelector(`.contract-row[data-field="${to}"] .contract-grip`) as HTMLElement | null)?.focus());
                  }}
                >
                  ⋮⋮
                </button>
                {input(row.from, (from) => setField(at, { from }), { 'aria-label': `Comes from, ${named}`, title: TIPS.from, placeholder: 'Comes from' })}
                {input(row.to, (to) => setField(at, { to }), { 'aria-label': `Field, ${named}`, title: TIPS.to, placeholder: 'Field', invalid: said.length > 0 })}
                <select aria-label={`Kind, ${named}`} title={TIPS.fieldKind} value={row.kind} onChange={(event) => setField(at, { kind: event.currentTarget.value })}>
                  {!row.kind && <option value="">Choose…</option>}
                  {KINDS.map((one) => (
                    <option key={one} value={one}>
                      {KIND_WORDS[one]}
                    </option>
                  ))}
                  {row.kind && !(KINDS as readonly string[]).includes(row.kind) && <option value={row.kind}>{row.kind}</option>}
                </select>
                {input(row.description, (description) => setField(at, { description }), { 'aria-label': `Description, ${named}`, title: TIPS.description, placeholder: 'Description' })}
                <button type="button" class="ghost icon" aria-label={`Remove ${named}`} title="Remove the field" onClick={() => set({ fields: form.fields.filter((_, nth) => nth !== at) })}>
                  ×
                </button>
                {['choice', 'record', 'records'].includes(row.kind) && (
                  <label class="contract-of" title={TIPS.of}>
                    <span>{row.kind === 'choice' ? 'Options' : 'Table it links to'}</span>
                    {input(row.of, (of) => setField(at, { of }), { placeholder: row.kind === 'choice' ? 'passed, failed' : 'board' })}
                  </label>
                )}
                {said.map((one) => (
                  <span key={one} class="contract-miss" role="alert">
                    {one}
                  </span>
                ))}
              </li>
            );
          })}
        </ol>
        <button type="button" class="ghost contract-add" onClick={() => set({ fields: [...form.fields, newField()] })}>
          + Add a field
        </button>
      </section>
      {form.more > 0 && (
        <p class="faint contract-more">
          {form.more === 1 ? '1 more setting' : `${form.more} more settings`} in{' '}
          <button type="button" class="link" onClick={onText}>
            Text
          </button>
          , kept as they are written.
        </p>
      )}
    </div>
  );
}

/** What a new contract is: one that fills a table, or one that keeps a table (`table`, where it is named) to its last days. */
export type NewKind = { kind: 'fill' } | { kind: 'retain'; table?: string };

export function ContractForm({ project, name, onDone, made = { kind: 'fill' } }: { project: string; name: string | null; onDone: () => void; made?: NewKind }) {
  const [text, setText] = useState<string | null>(name ? null : made.kind === 'retain' ? newRetention(made.table) : NEW_CONTRACT);
  const [version, setVersion] = useState(0);
  const [wrong, setWrong] = useState('');
  const [saving, setSaving] = useState(false);
  const [tab, setTab] = useState<'form' | 'text'>('form');
  // What the Form was read from, and what it showed of it then: its changes are written over that text.
  const [read, setRead] = useState<{ doc: Doc; was: Form; now: Form } | null>(null);
  // A retention's Form is its own (card 887): read from the same text, written back the same way.
  const [kept, setKept] = useState<{ doc: Doc; was: RetainForm; now: RetainForm } | null>(null);
  const retention = text !== null && isRetention(text);
  const [unread, setUnread] = useState('');
  const tabs = useRef<HTMLDivElement>(null);
  useEffect(() => {
    if (!name) return;
    void call<{ text?: string; version?: number }>('GET', `/fills/${encodeURIComponent(project)}/${encodeURIComponent(name)}`).then(
      (one) => (setText(one.text ?? ''), setVersion(one.version ?? 0)),
      (err) => setWrong(err instanceof Error ? err.message : String(err)),
    );
  }, [project, name]);
  // The Form is read from the text each time it is shown.
  useEffect(() => {
    if (tab !== 'form' || text === null || read || kept) return;
    try {
      if (isRetention(text)) {
        const { doc, form } = retainFormOf(text);
        setKept({ doc, was: form, now: structuredClone(form) });
        setUnread('');
        return;
      }
      const { doc, form } = formOf(text);
      setRead({ doc, was: form, now: structuredClone(form) });
      setUnread('');
    } catch (err) {
      setUnread(err instanceof Error ? err.message : String(err));
    }
  }, [tab, text, read, kept]);
  const misses = useMemo(() => {
    const at = new Map<string, string[]>();
    for (const one of wrong ? (retention ? retainPlaced(wrong) : placed(wrong)) : []) at.set(one.at, [...(at.get(one.at) ?? []), one.said]);
    return at;
  }, [wrong, retention]);
  const onKept = (now: RetainForm) => {
    if (!kept) return;
    setKept({ ...kept, now });
    setText(writeRetainForm(kept.doc, kept.was, now));
  };
  const onForm = (now: Form) => {
    if (!read) return;
    setRead({ ...read, now });
    try {
      setText(writeForm(read.doc, read.was, now));
    } catch (err) {
      setWrong(`\`[shape] with\` ${err instanceof Error ? err.message : String(err)}`);
    }
  };
  const show = (next: 'form' | 'text') => {
    if (next === tab) return;
    if (next === 'form') {
      setRead(null);
      setKept(null);
    }
    setTab(next);
  };
  const save = async () => {
    setSaving(true);
    setWrong('');
    try {
      await call('PUT', `/fills/${encodeURIComponent(project)}`, { contract: text ?? '' });
      toast(name ? `${name} is set: its next version.` : 'The pipeline is set.');
      onDone();
    } catch (err) {
      setWrong(err instanceof ApiError || err instanceof Error ? err.message : String(err));
    }
    setSaving(false);
  };
  if (text === null) return <p class="faint">{wrong || 'Reading its contract'}</p>;
  // Shown under it all: in the Text every miss, in the Form those it has no part for.
  const loose = tab === 'text' ? (wrong ? [wrong] : []) : (misses.get('') ?? []);
  return (
    <div class="contract-form stack">
      <div class="pills contract-tabs" role="tablist" aria-label="Edit as" ref={tabs}>
        {(['form', 'text'] as const).map((one) => (
          <button
            key={one}
            type="button"
            role="tab"
            aria-selected={tab === one}
            tabIndex={tab === one ? 0 : -1}
            onClick={() => show(one)}
            onKeyDown={(event) => {
              if (event.key !== 'ArrowLeft' && event.key !== 'ArrowRight') return;
              const next = one === 'form' ? 'text' : 'form';
              show(next);
              requestAnimationFrame(() => (tabs.current?.querySelector('[aria-selected="true"]') as HTMLElement | null)?.focus());
            }}
          >
            {one === 'form' ? 'Form' : 'Text'}
          </button>
        ))}
      </div>
      <p class="faint">
        {name ? `Version ${version}. ` : ''}
        {retention ? 'The table it keeps to its last days, how, and when.' : 'Where its rows come from, when, and what each field is made of.'} It is checked as it is saved; `mw help pipeline` says every part.
      </p>
      {tab === 'text' && (
        <textarea class="contract-text" aria-label="Contract" spellcheck={false} rows={22} value={text} onInput={(event) => setText(event.currentTarget.value)} />
      )}
      {tab === 'form' && unread && (
        <p class="pipeline-step-why contract-unread">
          {unread}. Change it in{' '}
          <button type="button" class="link" onClick={() => show('text')}>
            Text
          </button>
          .
        </p>
      )}
      {tab === 'form' && read && !unread && <FormTab project={project} form={read.now} onForm={onForm} misses={misses} onText={() => show('text')} />}
      {tab === 'form' && kept && !unread && <RetainTab project={project} form={kept.now} onForm={onKept} misses={misses} />}
      {loose.map((one) => (
        <p key={one} class="pipeline-step-why" role="alert">
          {one}
        </p>
      ))}
      <div class="row">
        <button type="button" class="primary" disabled={saving} onClick={() => void save()}>
          {saving ? 'Saving' : 'Save'}
        </button>
        <button type="button" class="ghost" onClick={onDone}>
          Cancel
        </button>
      </div>
    </div>
  );
}
