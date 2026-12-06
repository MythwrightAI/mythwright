// Resource types in the client (card 865, G4): a table of a type said as "Of the type <name>" where a table of an
// instance says its blueprint, and the process that keeps it found among its group's by its key (`type.<name>`), never
// asked of the daemon by the owner, which is no instance; Save as type from a table's settings; Use, from New… in the
// side panel or a type's page, and Update on a table that is behind its type, each showing what it comes to first.
//
// The dialogs are drawn once, by the frame (`TypeAsked`), as the side panel's are.

import { signal } from '@preact/signals';
import { useEffect, useMemo, useState } from 'preact/hooks';
import { api } from '../api.ts';
import type { Collection } from '../api.ts';
import { coalesce } from '../events.ts';
import { covers } from '../holds.ts';
import { me, openTab, projectName, toast } from '../store.ts';
import { typesApi, typesKept, typesOnce } from '../typeskept.ts';
import { behind, planWords, processKey, typeNamed, typeOf } from '../typesof.ts';
import type { KeptType, TypePlan } from '../typesof.ts';
import { Modal, useEvents, useFocus } from '../ui.tsx';
import { glyph } from './pagehead.tsx';
import type { Offered } from './rowmenu.tsx';
import type { ToolLine } from './tabledetails.tsx';

/** What the daemon said, as a page says it: without the marks a terminal reads commands by. */
const said = (refused: unknown) => (refused instanceof Error ? refused.message : String(refused)).replaceAll('`', '');

/** The mark a type is drawn with. */
export const TYPE_MARK = '⊡';

/** Whether whoever reads the page may keep a type: write the factory's groups, or hold it all. */
export const mayKeepTypes = (): boolean => {
  const scopes = me.value?.principal.scopes ?? [];
  return covers(scopes, 'projects:write') || covers(scopes, 'admin');
};

/** Whether whoever reads the page may use `one` in a group: make the table, and start what keeps it where something does. */
export const mayUse = (one: KeptType | undefined): boolean => {
  const scopes = me.value?.principal.scopes ?? [];
  return covers(scopes, 'projects:write') && (!one?.blueprint || covers(scopes, 'blueprints:run'));
};

type Asking = { kind: 'save'; table: Collection } | { kind: 'use'; group: string; name?: string; doing: 'use' | 'update' };

const asking = signal<Asking | null>(null);

/** Asks what a table is saved as, as a type. */
export const saveAsType = (table: Collection) => (asking.value = { kind: 'save', table });

/** Asks which type is used in `group`, or uses `name` there once what it comes to is seen. */
export const useTypeIn = (group: string, name?: string) => (asking.value = { kind: 'use', group, name, doing: 'use' });

/** Shows what updating `group`'s table of the type `name` comes to, and does it once agreed. */
export const updateTypeIn = (group: string, name: string) => (asking.value = { kind: 'use', group, name, doing: 'update' });

/** The line of a table's details that says the type it is of, opening the type; none for a table of no type. */
export function typeLine(table: Collection): ToolLine | null {
  const name = typeOf(table.owner);
  if (!name) return null;
  return { label: `Of the type ${name}`, mark: glyph(TYPE_MARK), act: () => openTab({ kind: 'type', name }) };
}

/** The line of a table's settings that saves it as a type: of a table of plain rows, for whoever may keep one. */
export function saveLine(table: Collection): ToolLine | null {
  if (!mayKeepTypes() || table.name === 'board' || table.store !== 'local') return null;
  return { label: 'Save as type…', mark: glyph(TYPE_MARK), act: () => saveAsType(table) };
}

/** The New… line of a group that uses a type there, chosen in the dialog, where any type is kept and whoever reads may make a table. */
export function newTypeLines(group: string): Offered[] {
  const kept = typesOnce();
  if (!kept || kept.length === 0 || !covers(me.value?.principal.scopes ?? [], 'projects:write')) return [];
  return [{ label: 'Table of a type…', mark: glyph(TYPE_MARK), act: () => useTypeIn(group) }];
}

/**
 * The process that keeps a table of the type `name` in `project`: found among the group's live processes by its key,
 * read as it is drawn and again as one of that key starts or ends.
 */
export function useTypeProcess(project: string | null, name: string | null): string | null {
  const [found, setFound] = useState<string | null>(null);
  const read = useMemo(
    () =>
      coalesce(() => {
        if (!project || !name) return;
        api.instances({ project, live: true }).then(
          (all) => setFound(all.find((one) => one.key === processKey(name) && one.project === project)?.id ?? null),
          () => setFound(null),
        );
      }, 300),
    [project, name],
  );
  useEffect(() => {
    setFound(null);
    read();
  }, [project, name]);
  useEvents(['instance.started', 'instance.finished'], (event) => name !== null && (event.data?.key === processKey(name) || (found !== null && event.source?.instance === found)) && read(), [project, name, found], read);
  return found;
}

/** Said over a table of a type kept at a later version than the table is at: Update, for whoever may. */
export function TypeBehind({ table }: { table: Collection }) {
  const name = typeOf(table.owner);
  const kept = name ? typesOnce() : null;
  const late = name ? behind(table, typesKept.value ?? kept) : null;
  if (!name || !late) return null;
  const one = (typesKept.value ?? []).find((type) => type.name === name);
  return (
    <span class="type-behind faint" role="status">
      Of the type {name}, at version {late.from}: the type is at {late.to}.
      {mayUse(one) && (
        <button type="button" class="ghost type-update" onClick={() => updateTypeIn(table.project, name)}>
          Update
        </button>
      )}
    </span>
  );
}

/** What is asked, while something is: drawn once, by the frame. */
export function TypeAsked() {
  // Read as somebody is signed in, so that New… offers the types the first time it is pressed.
  const signed = me.value?.actor;
  useEffect(() => void (signed && typesOnce()), [signed]);
  const now = asking.value;
  if (!now) return null;
  const close = () => (asking.value = null);
  if (now.kind === 'save') return <SaveAsType key="save" table={now.table} onClose={close} />;
  return <UseType key={`${now.doing}:${now.group}:${now.name ?? ''}`} group={now.group} named={now.name} doing={now.doing} onClose={close} />;
}

function SaveAsType({ table, onClose }: { table: Collection; onClose: () => void }) {
  const [typed, setTyped] = useState(typeOf(table.owner) ?? table.name);
  const [says, setSays] = useState('');
  const [wrong, setWrong] = useState<string | null>(null);
  const [busy, setBusy] = useState(false);
  const input = useFocus<HTMLInputElement>();
  const named = typeNamed(typed);
  const kept = (typesOnce() ?? []).find((one) => 'name' in named && one.name === named.name);
  const save = async (event: Event) => {
    event.preventDefault();
    if (!('name' in named) || busy) return;
    setBusy(true);
    try {
      const saved = await typesApi.save(named.name, { from: { group: table.project, table: table.name }, says });
      onClose();
      // What it does not keep of the table is said with it (`steers`, with no blueprint to read both: card 907, K1).
      toast([`The type ${named.name} is kept, at version ${saved.type.version}.`, ...(saved.notices ?? []).map((one) => `${one[0]?.toUpperCase() ?? ''}${one.slice(1)}.`)].join(' '));
      openTab({ kind: 'type', name: named.name });
    } catch (refused) {
      setBusy(false);
      setWrong(said(refused));
    }
  };
  return (
    <Modal onClose={onClose}>
      <h2>Save {table.name} as a type</h2>
      <form class="stack rename-form type-saved" onSubmit={save}>
        <label>
          Type name
          <input ref={input} value={typed} onInput={(event) => (setTyped(event.currentTarget.value), setWrong(null))} />
        </label>
        <label>
          What it is
          <input value={says} placeholder="A thing tried, and what came of it" onInput={(event) => setSays(event.currentTarget.value)} />
        </label>
        <p class="faint" style="margin:0;font-size:calc(12px * var(--size))">
          {'wrong' in named
            ? named.wrong
            : kept
              ? `The type ${named.name} is kept at version ${kept.version}: this is saved as version ${kept.version + 1}, and its tables are updated where somebody updates them.`
              : `Its properties and its views are saved as the type ${named.name}, to be used in any project.`}
        </p>
        {wrong && (
          <p role="alert" class="kept-wrong">
            {wrong}
          </p>
        )}
        <div class="row" style="justify-content:flex-end">
          <button type="button" onClick={onClose}>
            Cancel
          </button>
          <button class="primary" type="submit" disabled={!('name' in named) || busy}>
            {busy ? 'Saving…' : 'Save'}
          </button>
        </div>
      </form>
    </Modal>
  );
}

function UseType({ group, named, doing, onClose }: { group: string; named?: string; doing: 'use' | 'update'; onClose: () => void }) {
  const kept = typesOnce();
  const [name, setName] = useState(named ?? '');
  const [plan, setPlan] = useState<TypePlan | null>(null);
  const [wrong, setWrong] = useState<string | null>(null);
  const [busy, setBusy] = useState(false);
  useEffect(() => {
    setPlan(null);
    setWrong(null);
    if (name) typesApi.plan(name, group).then(setPlan, (refused: unknown) => setWrong(said(refused)));
  }, [name, group]);
  const go = async (event: Event) => {
    event.preventDefault();
    if (!plan || busy) return;
    setBusy(true);
    try {
      await typesApi.use(name, group, doing);
      onClose();
      toast(doing === 'use' ? `${projectName(group)} has the table ${name}, of its type.` : `${projectName(group)}'s table ${name} is updated to its type.`);
      openTab({ kind: 'table', project: group, name });
    } catch (refused) {
      setBusy(false);
      setWrong(said(refused));
    }
  };
  return (
    <Modal onClose={onClose}>
      <h2>{doing === 'use' ? `Use a type in ${projectName(group)}` : `Update ${name} in ${projectName(group)}`}</h2>
      <form class="stack rename-form type-used" onSubmit={go}>
        {named === undefined && (
          <label>
            Type
            <select value={name} onChange={(event) => setName(event.currentTarget.value)}>
              <option value="">Choose one</option>
              {(kept ?? []).map((one) => (
                <option key={one.name} value={one.name}>
                  {one.name}
                </option>
              ))}
            </select>
          </label>
        )}
        {plan && (
          <div class="type-plan" aria-label="What it comes to">
            {planWords(plan, projectName(group)).map((line) => (
              <p key={line} style="margin:0">
                {line}
              </p>
            ))}
          </div>
        )}
        {wrong && (
          <p role="alert" class="kept-wrong">
            {wrong}
          </p>
        )}
        <div class="row" style="justify-content:flex-end">
          <button type="button" onClick={onClose}>
            Cancel
          </button>
          <button class="primary" type="submit" disabled={!plan || busy}>
            {busy ? (doing === 'use' ? 'Using it…' : 'Updating…') : doing === 'use' ? 'Use it' : 'Update'}
          </button>
        </div>
      </form>
    </Modal>
  );
}
