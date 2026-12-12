// The Form of a pipeline that keeps a table to its last days (card 887), beside its Text in the drawer
// (`contractform.tsx`): its name, the table it keeps (the project's tables of rows that happened or that people
// write), how many days, what a row is aged by (a date field of that table, or when each row was made), when a round
// keeps it, and what becomes of the rows past it. Read from the text and written back into it (`retainform.ts`); what
// the daemon refuses is shown at the part it names.

import type { ComponentChildren } from 'preact';
import { useEffect, useState } from 'preact/hooks';
import { api } from '../api.ts';
import type { Collection } from '../api.ts';
import { RETAIN_DELETES } from '../retainform.ts';
import type { RetainForm } from '../retainform.ts';

const TIPS = {
  name: 'What the pipeline is called.',
  table: 'The table it keeps to its last days, by its name.',
  days: 'How many days of rows it keeps: 1 to 3,650.',
  field: 'What a row is aged by: a date field of the table (a row dated before the day so many days ago goes), or when each row was made.',
  when: 'When a round keeps the table: every so long, or at a time of day with its zone.',
  deletes: 'What becomes of the rows past its days: to the Trash, where they can be given back, or let go for good.',
} as const;

/** The project's tables a retention may keep: of the factory's own database, and none the factory itself reads (`settings::retained::refused`). */
function useTables(project: string): Collection[] {
  const [tables, setTables] = useState<Collection[]>([]);
  useEffect(() => {
    void api.collections(project).then((all) => setTables(all.filter((one) => one.store === 'local' && !(one as { model?: string | null }).model && one.name !== 'board')), () => {});
  }, [project]);
  return tables;
}

function Part({ label, tip, at, misses, children }: { label: string; tip: string; at: string; misses: Map<string, string[]>; children: ComponentChildren }) {
  return (
    <label class="contract-part" data-part={at} title={tip}>
      <span>{label}</span>
      {children}
      {(misses.get(at) ?? []).map((one) => (
        <span key={one} class="contract-miss" role="alert">
          {one}
        </span>
      ))}
    </label>
  );
}

export function RetainTab({ project, form, onForm, misses }: { project: string; form: RetainForm; onForm: (next: RetainForm) => void; misses: Map<string, string[]> }) {
  const tables = useTables(project);
  const set = (change: Partial<RetainForm>) => onForm({ ...form, ...change });
  const table = tables.find((one) => one.name === form.table);
  // A date field ages a row; a field of words is offered too, as a table made before its column was a date keeps one.
  const dated = (table?.fields ?? []).filter((one) => one.kind === 'date' || one.kind === 'text');
  const whenWord = form.when.split(/\s+/)[0] ?? '';
  const whenRest = form.when.slice(whenWord.length).trim();
  return (
    <div class="contract-fields-form retain-form" role="tabpanel" aria-label="Form">
      <section class="contract-group">
        <Part label="Name" tip={TIPS.name} at="name" misses={misses}>
          <input type="text" value={form.name} spellcheck={false} placeholder="Build samples, last 30 days" aria-invalid={misses.has('name') || undefined} onInput={(event) => set({ name: event.currentTarget.value })} />
        </Part>
        <Part label="Table it keeps" tip={TIPS.table} at="retain.table" misses={misses}>
          <select value={form.table} onChange={(event) => set({ table: event.currentTarget.value, field: '' })}>
            {!form.table && <option value="">Choose…</option>}
            {tables.map((one) => (
              <option key={one.name} value={one.name}>
                {one.name}
              </option>
            ))}
            {form.table && !table && <option value={form.table}>{form.table}</option>}
          </select>
        </Part>
      </section>
      <section class="contract-group">
        <h4>Keeps</h4>
        <Part label="Its last days" tip={TIPS.days} at="retain.days" misses={misses}>
          <input type="number" min={1} max={3650} value={form.days} aria-invalid={misses.has('retain.days') || undefined} onInput={(event) => set({ days: event.currentTarget.value })} />
        </Part>
        <Part label="A row's age by" tip={TIPS.field} at="retain.field" misses={misses}>
          <select value={form.field} onChange={(event) => set({ field: event.currentTarget.value })}>
            <option value="">When each row was made</option>
            {dated.map((one) => (
              <option key={one.name} value={one.name}>
                {one.kind === 'date' ? one.name : `${one.name} (words)`}
              </option>
            ))}
            {form.field && !dated.some((one) => one.name === form.field) && <option value={form.field}>{form.field}</option>}
          </select>
        </Part>
        <Part label="When" tip={TIPS.when} at="retain.when" misses={misses}>
          <span class="contract-when">
            <select value={whenWord} onChange={(event) => set({ when: event.currentTarget.value === 'every' ? 'every 6h' : 'at 03:00 UTC' })}>
              <option value="every">Every so long</option>
              <option value="at">At a time of day</option>
              {whenWord !== 'every' && whenWord !== 'at' && <option value={whenWord}>{form.when || 'Choose…'}</option>}
            </select>
            {(whenWord === 'every' || whenWord === 'at') && (
              <input
                type="text"
                value={whenRest}
                spellcheck={false}
                aria-label={whenWord === 'every' ? 'How long between' : 'Time of day and zone'}
                placeholder={whenWord === 'every' ? '6h' : '03:00 Europe/Zagreb'}
                onInput={(event) => set({ when: `${whenWord} ${event.currentTarget.value}`.trim() })}
              />
            )}
          </span>
        </Part>
        <Part label="Rows past its days" tip={TIPS.deletes} at="retain.deletes" misses={misses}>
          <select value={form.deletes} onChange={(event) => set({ deletes: event.currentTarget.value })}>
            {RETAIN_DELETES.map((one) => (
              <option key={one} value={one}>
                {one === 'trash' ? 'Go to the Trash' : 'Are let go for good'}
              </option>
            ))}
          </select>
        </Part>
      </section>
    </div>
  );
}
