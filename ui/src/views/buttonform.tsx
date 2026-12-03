// What a press of a button does, said where a column is added (Add a
// property, kind Button) and in a button's column menu (What a press does):
// the words on it; Open (the file a column says, the row or page a column
// names, a web address made from the row, or the row itself, each in the
// drawer, in this tab or in a new tab) or Do (one of the things an
// automation does, by its own editor, `StepEditor`, done for the row as
// whoever presses it). It keeps nothing: each change is handed over whole.
// The daemon checks what is saved and says what it refuses in a sentence.

import { useState } from 'preact/hooks';
import type { Collection } from '../api.ts';
import { stepOf } from '../automations.ts';
import { OPENS, openedBy, USUAL, WHERES } from '../buttons.ts';
import type { Button } from '../buttons.ts';
import { collections, refreshCollections, tablesChangedHere, attempt } from '../store.ts';
import { heading } from '../table.ts';
import type { Field } from '../table.ts';
import { pressButton } from '../shaped.ts';
import { StepEditor, usual, useSaying } from './automations.tsx';
import type { Choosing } from './iconpicker.tsx';

const tableOf = (of: Choosing): Collection | undefined => (collections.value[of.project] ?? []).find((one) => one.name === of.name);

/** What a press does, said: handed each change whole. */
export function ButtonSettings({ of, value, onChange, own }: { of: Choosing; value: Button; onChange: (next: Button) => void; own?: string }) {
  const table = tableOf(of);
  const fields = (table?.fields ?? []).filter((one) => one.name !== own);
  const as = useSaying({ table: table ?? ({ project: of.project, name: of.name, fields } as Collection), tune: { fields, rows: [], say: (_field, thing) => thing }, what: 'row' });
  const does = value.do !== undefined;
  const open = value.open ?? 'row';
  const by = openedBy(open, fields);
  const put = (next: Partial<Button>) => onChange({ ...value, ...next });
  const opening = (to: string) => {
    const first = openedBy(to, fields)[0]?.name;
    onChange({ label: value.label, open: to, ...(to === 'file' || to === 'record' ? { field: first ?? '' } : {}), ...(to === 'link' ? { link: 'https://', in: 'new' } : { in: value.in === 'new' || value.in === 'same' ? value.in : 'drawer' }) });
  };
  return (
    <div class="buttonform" role="group" aria-label="What a press does">
      <label>
        <span>Words on it</span>
        <input type="text" aria-label="Words on the button" placeholder="Its column’s name" maxLength={64} value={value.label ?? ''} onInput={(event) => put({ label: event.currentTarget.value })} />
      </label>
      <div class="buttonform-ways" role="group" aria-label="A press">
        <button type="button" class="ghost" aria-pressed={!does} onClick={() => does && onChange({ label: value.label, ...USUAL })}>
          Opens
        </button>
        <button type="button" class="ghost" aria-pressed={does} onClick={() => !does && table && onChange({ label: value.label, do: stepOf('tell', usual(table, [])) })}>
          Does
        </button>
      </div>
      {!does && (
        <>
          <label>
            <span>What it opens</span>
            <select aria-label="What it opens" value={open} onChange={(event) => opening(event.currentTarget.value)}>
              {OPENS.map((one) => (
                <option key={one.open} value={one.open} disabled={(one.open === 'file' || one.open === 'record') && openedBy(one.open, fields).length === 0}>
                  {one.says}
                </option>
              ))}
            </select>
          </label>
          {(open === 'file' || open === 'record') && (
            <label>
              <span>{open === 'file' ? 'The column that says where the file is' : 'The column that names it'}</span>
              <select aria-label="The column it goes by" value={value.field ?? ''} onChange={(event) => put({ field: event.currentTarget.value })}>
                {by.map((one) => (
                  <option key={one.name} value={one.name}>
                    {heading(one)}
                  </option>
                ))}
              </select>
            </label>
          )}
          {open === 'link' && (
            <label>
              <span>Web address, the row’s columns put in by their names in braces</span>
              <input type="url" aria-label="Web address" spellcheck={false} placeholder="https://ci.example/runs/{Run}" value={value.link ?? ''} onInput={(event) => put({ link: event.currentTarget.value })} />
            </label>
          )}
          <label>
            <span>Where it opens</span>
            <select aria-label="Where it opens" value={value.in ?? (open === 'link' ? 'new' : 'drawer')} onChange={(event) => put({ in: event.currentTarget.value })}>
              {WHERES.filter((one) => open !== 'link' || one.in !== 'drawer').map((one) => (
                <option key={one.in} value={one.in}>
                  {one.says}
                </option>
              ))}
            </select>
          </label>
        </>
      )}
      {does && table && value.do && <StepEditor step={value.do} table={table} as={as} conditions={[]} rest={1} onChange={(step) => put({ do: step })} onRemove={() => undefined} />}
      {does && <p class="faint">Done for the row, as whoever presses it, with what they may do.</p>}
    </div>
  );
}

/** What a press of a button somebody added does, changed from its column's menu and saved for everybody. */
export function ButtonEdit({ of, field, onDone }: { of: Choosing; field: Field; onDone: () => void }) {
  const [value, setValue] = useState<Button>(field.button ?? USUAL);
  const [asking, setAsking] = useState(false);
  const save = async () => {
    setAsking(true);
    const done = await attempt(() => pressButton(of.project, of.name, field.name, value));
    setAsking(false);
    if (done === undefined) return;
    tablesChangedHere(of.project);
    void refreshCollections(of.project);
    onDone();
  };
  return (
    <>
      <ButtonSettings of={of} value={value} onChange={setValue} own={field.name} />
      <div class="colform-foot">
        <span class="grow faint">For everybody who opens this table.</span>
        <button type="button" class="primary" disabled={asking} onClick={() => void save()}>
          Save
        </button>
      </div>
    </>
  );
}
