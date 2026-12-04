// What a press of a button does, said where a column is added (Add a
// property, kind Button) and in a button's column menu (What a press does):
// the words on it; Open (the file a column says, the row or page a column
// names, a web address made from the row, or the row itself, each in the
// drawer, in this tab or in a new tab) or Do (one of the things an
// automation does, by its own editor, `StepEditor`, done for the row as
// whoever presses it). It keeps nothing: each change is handed over whole.
// The daemon checks what is saved and says what it refuses in a sentence.
//
// A column may hold several buttons side by side (card 882): its menu's What
// a press does lists them in the order they stand, each pressed to say what
// it does under the list, moved up or down, or removed, with Add a button
// at the foot; and each is drawn as its words, its icon, or both.

import { useRef, useState } from 'preact/hooks';
import type { Collection } from '../api.ts';
import { stepOf } from '../automations.ts';
import { buttonsOf, keptAs, MOST, OPENS, openedBy, SHOWN, shownAs, USUAL, WHERES } from '../buttons.ts';
import type { Button } from '../buttons.ts';
import { classes } from '../util.ts';
import { IconPicker } from './iconpicker.tsx';
import { ButtonIcon } from './pressed.tsx';
import { signs } from './signs.tsx';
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
      <Drawn value={value} put={put} />
      <div class="pills buttonform-ways" role="group" aria-label="A press">
        <button type="button" aria-pressed={!does} onClick={() => does && onChange({ label: value.label, ...USUAL })}>
          Opens
        </button>
        <button type="button" aria-pressed={does} onClick={() => !does && table && onChange({ label: value.label, do: stepOf('tell', usual(table, [])) })}>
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

/** How a button is drawn: its words, its icon, or both, and the icon, chosen from the set as a column's is. */
function Drawn({ value, put }: { value: Button; put: (next: Partial<Button>) => void }) {
  const [picking, setPicking] = useState(false);
  const opener = useRef<HTMLButtonElement>(null);
  const shows = value.icon ? shownAs(value) : 'words';
  return (
    <>
      <div class="buttonform-drawn">
        <span>Shown as</span>
        <div class="pills buttonform-ways" role="group" aria-label="Shown as">
          {SHOWN.map((one) => (
            <button
              key={one.shows}
              type="button"
              aria-pressed={shows === one.shows}
              // An icon is chosen first where there is none to show: the picker opens.
              onClick={() => (one.shows !== 'words' && !value.icon ? setPicking(true) : put({ shows: one.shows === 'words' ? undefined : one.shows }))}
            >
              {one.says}
            </button>
          ))}
        </div>
      </div>
      <div class="buttonform-icon">
        <span>Icon</span>
        <button ref={opener} type="button" class="ghost buttonform-icon-pick" aria-haspopup="dialog" aria-expanded={picking} onClick={() => setPicking(!picking)}>
          {value.icon ? <ButtonIcon name={value.icon} /> : <span class="faint">None</span>}
          <span class="grow truncate">{value.icon ?? 'Choose an icon'}</span>
        </button>
      </div>
      {picking && (
        <IconPicker
          opener={opener}
          called={value.label?.trim() || 'the button'}
          chosen={value.icon ?? null}
          removeSays="Remove the icon: the button is its words"
          onChoose={(icon) => {
            setPicking(false);
            // Chosen, an icon is shown, alone unless both were asked for; taken away, the words are.
            put(icon ? { icon, shows: value.shows === 'both' ? 'both' : 'icon' } : { icon: undefined, shows: undefined });
          }}
          onClose={() => setPicking(false)}
        />
      )}
    </>
  );
}

/** What a button is called in the list of its column's: its words, else which it is. */
const listedAs = (button: Button, at: number) => button.label?.trim() || `Button ${at + 1}`;

/**
 * What the presses of a button column somebody added do, changed from its column's menu and saved for everybody: its
 * buttons in the order they stand, the one pressed said under them; one added, moved or removed.
 */
export function ButtonEdit({ of, field, onDone }: { of: Choosing; field: Field; onDone: () => void }) {
  const [all, setAll] = useState<Button[]>(() => buttonsOf(field));
  const [open, setOpen] = useState(0);
  const [asking, setAsking] = useState(false);
  const at = Math.min(open, all.length - 1);
  const change = (next: Button[], now = at) => {
    setAll(next);
    setOpen(Math.max(0, Math.min(now, next.length - 1)));
  };
  const moved = (from: number, by: number) => {
    const to = from + by;
    if (to < 0 || to >= all.length) return;
    const next = [...all];
    [next[from], next[to]] = [next[to]!, next[from]!];
    change(next, to);
  };
  const save = async () => {
    setAsking(true);
    const done = await attempt(() => pressButton(of.project, of.name, field.name, keptAs(all)));
    setAsking(false);
    if (done === undefined) return;
    tablesChangedHere(of.project);
    void refreshCollections(of.project);
    onDone();
  };
  return (
    <>
      <div class="buttonlist" role="list" aria-label={`The buttons of ${heading(field)}`}>
        {all.map((button, nth) => (
          <div key={nth} role="listitem" class={classes('buttonlist-line', nth === at && 'chosen')}>
            <button type="button" class="ghost buttonlist-name" aria-pressed={nth === at} title="Say what this button does, under the list" onClick={() => setOpen(nth)}>
              {button.icon ? <ButtonIcon name={button.icon} /> : <span class="buttonlist-words-mark" aria-hidden="true">Aa</span>}
              <span class="grow truncate">{listedAs(button, nth)}</span>
            </button>
            {all.length > 1 && (
              <>
                <button type="button" class="ghost icon" aria-label={`Move ${listedAs(button, nth)} up`} title="Stand it before the one before it in each cell" disabled={nth === 0} onClick={() => moved(nth, -1)}>
                  {signs.raise()}
                </button>
                <button type="button" class="ghost icon" aria-label={`Move ${listedAs(button, nth)} down`} title="Stand it after the one after it in each cell" disabled={nth === all.length - 1} onClick={() => moved(nth, 1)}>
                  {signs.lower()}
                </button>
                <button type="button" class="ghost icon" aria-label={`Remove ${listedAs(button, nth)}`} title="Remove this button from the column" onClick={() => change(all.filter((_, one) => one !== nth))}>
                  {signs.cross()}
                </button>
              </>
            )}
          </div>
        ))}
        {all.length < MOST && (
          <button type="button" class="ghost buttonlist-add" onClick={() => change([...all, { ...USUAL, label: `Button ${all.length + 1}` }], all.length)}>
            {signs.plus()}
            <span>Add a button</span>
          </button>
        )}
      </div>
      <ButtonSettings key={at} of={of} value={all[at] ?? USUAL} onChange={(next) => change(all.map((one, nth) => (nth === at ? next : one)))} own={field.name} />
      <div class="colform-foot">
        <span class="grow faint">For everybody who opens this table.</span>
        <button type="button" class="primary" disabled={asking} onClick={() => void save()}>
          Save
        </button>
      </div>
    </>
  );
}
