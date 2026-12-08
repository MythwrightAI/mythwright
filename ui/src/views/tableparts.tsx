// The parts of the Tools panel's list that are about the table itself
// (`tabletools.tsx`, the lines in `tabledetails.tsx`):
//
// - **Edit properties**: the table's columns, each opening what its head's
//   menu offers for it (`shaping.tsx`: its name in place, its type, what a
//   choice offers, what filling it takes, a copy beside it, and deleting
//   it behind a question), with a line to add one. The same lines for the
//   same people: `added.ts` says which.
// - **Automations**: how the table's rows get here (the blueprint that
//   declares it, what it hears and how its last run went, or people,
//   `rowsource.tsx`), and what acts on them by itself: its automations, each made and changed here (`automations.tsx`). For a
//   board, after them, the rules of its columns as the daemon says them
//   (`rules.ts`, what the factory's bot does with each column's cards) and
//   the rows of the project's `triggers` that run a pipeline when a card
//   comes to a column.
// - **Archived rows**: what of the table is in the Trash, each given back
//   from here where whoever looks may, and the Trash.

import type { ComponentChildren } from 'preact';
import { useEffect, useRef, useState } from 'preact/hooks';
import { api } from '../api.ts';
import type { Collection } from '../api.ts';
import { kindCalled, placing, shapes, whose } from '../added.ts';
import { nameOf } from '../behaving.ts';
import { staged } from '../columnset.ts';
import { mayChoose } from '../icons.ts';
import { folderOf } from '../library.ts';
import { titled as columnCalled } from '../rules.ts';
import { attempt, me, openTab, toast } from '../store.ts';
import { tabKey } from '../tab.ts';
import { placeFrom } from './sametab.tsx';
import { columns as columnsOf, heading, titleField } from '../table.ts';
import type { Row, View } from '../table.ts';
import { restore, trashed } from '../trash.ts';
import type { Trashed } from '../trash.ts';
import { useEvents } from '../ui.tsx';
import { ago } from '../util.ts';
import { useRules } from './columnmenu.tsx';
import type { Choosing } from './iconpicker.tsx';
import { FieldMark } from './mark.tsx';
import { openRow } from './records.tsx';
import { whatIs } from './running.tsx';
import { typeOf } from '../typesof.ts';
import { AddColumn, duplicate, Gone, huesBy, Kinds, NameBox, Options, ShapeMark, Takes, useColumnsChanged, useShaping } from './shaping.tsx';
import { AutomationEditor, AutomationShown, AutomationsListed } from './automations.tsx';
import { RowSourceLines } from './rowsource.tsx';
import { signs } from './signs.tsx';
import { useBeside } from './sits.tsx';
import { useCarrying } from './carrylines.tsx';
import type { Tuned } from './viewtune.tsx';

/** A line of a part that opens another part, or does something, drawn as the list's lines are. */
function Line({ mark, label, hint, opens, look, onPress }: { mark: ComponentChildren; label: string; hint?: string; opens?: string; look?: 'grave'; onPress: () => void }) {
  return (
    <button type="button" class={look === 'grave' ? 'ghost table-detail grave' : 'ghost table-detail'} data-line={opens} onClick={onPress}>
      <span class="table-detail-mark" aria-hidden="true">
        {mark}
      </span>
      <span class="truncate">{label}</span>
      {hint && <span class="hint">{hint}</span>}
      {opens !== undefined && (
        <span class="table-detail-more" aria-hidden="true">
          {signs.on()}
        </span>
      )}
    </button>
  );
}

interface EditProps {
  at: string;
  table: Collection;
  /** The view looked at, which a column added from here stands at the end of. */
  view: View;
  rows: Row[] | null;
  open: (at: string) => void;
  /** Read again once the table's columns change, where the page does not follow them by itself. */
  then?: () => void;
}

/** The table's columns, each opening what can be done with it, and a line to add one. */
export function EditPart({ at, table, view, rows, open, then }: EditProps) {
  const of: Choosing = { project: table.project, name: table.name, then };
  const shaping = useShaping(of);
  const changed = useColumnsChanged(of);
  // A library's and mockups' properties are their files', and are not changed here at all.
  const files = table.store === 'documents' || table.store === 'mockups';
  const may = !files && mayChoose(me.value?.principal.scopes ?? [], table);
  const adding = useRef<HTMLButtonElement>(null);
  const [add, setAdd] = useState(false);
  // Each line carried by its grip to another place puts its column there for everybody (card 1138); what a record is
  // known by stays first. A hook, so asked before what is drawn is chosen.
  const listed = columnsOf(table.fields, table.order_chosen).filter((one) => !one.stamp);
  const known = titleField(table.fields)?.name;
  const movable = listed.filter((one) => one.name !== known).map((one) => one.name);
  const carrying = useCarrying(table, movable, listed.map((one) => one.name), mayChoose(me.value?.principal.scopes ?? [], table));
  const [, name, step] = at.split('/');
  const field = name ? table.fields.find((one) => one.name === name && !one.stamp) : undefined;
  if (field) {
    const back = () => open(`edit/${field.name}`);
    if (step === 'type') return <Kinds of={of} field={field} bare onBack={back} onDone={back} />;
    if (step === 'options') return <Options of={of} field={field} shapes={shaping} bare onBack={back} />;
    if (step === 'takes') return <Takes of={of} field={field} bare onBack={back} />;
    if (step === 'delete') return <Gone of={of} field={field} rows={rows ?? []} bare onBack={back} onDone={() => open('edit')} />;
    const known = titleField(table.fields)?.name === field.name;
    const shaped = shapes({ may: may && changed, shapes: shaping && may, added: field.added === true, kind: field.kind, known });
    // A choice's options are given colours by whoever may change the columns, of a table not written by hand too.
    if (field.kind === 'choice' && !shaped.includes('options') && huesBy(of)) shaped.unshift('options');
    const typed = typeOf(table.owner);
    const owner = table.owner && !typed ? whatIs(table.owner) : undefined;
    const its = whose(field, owner && owner !== 'gone' ? nameOf(owner.blueprint) : null, typed);
    return (
      <div class="tools-part-lines tools-column" aria-label={heading(field)}>
        <div class="tools-column-head">
          <span class="table-detail-mark" aria-hidden="true">
            <FieldMark field={field} />
          </span>
          {may && changed ? <NameBox key={field.name} of={of} field={field} fields={table.fields} onDone={() => undefined} /> : <strong class="grow truncate">{heading(field)}</strong>}
        </div>
        {shaped.includes('type') ? <Line mark={<ShapeMark of="type" />} label="Change type" hint={kindCalled(field.kind)} opens={`edit/${field.name}/type`} onPress={() => open(`edit/${field.name}/type`)} /> : <p class="faint tools-said">Holds {kindCalled(field.kind).toLowerCase()}</p>}
        {shaped.includes('options') && <Line mark={<ShapeMark of="options" />} label="Options" hint={String(field.of.length)} opens={`edit/${field.name}/options`} onPress={() => open(`edit/${field.name}/options`)} />}
        {shaped.includes('duplicate') && <Line mark={<ShapeMark of="duplicate" />} label="Duplicate property" onPress={() => duplicate(of, field, placing(table, view, field.name, 1))} />}
        <Line mark={<ShapeMark of="takes" />} label="What filling it takes" opens={`edit/${field.name}/takes`} onPress={() => open(`edit/${field.name}/takes`)} />
        {shaped.includes('delete') && <Line mark={<ShapeMark of="delete" />} label="Delete property" look="grave" opens={`edit/${field.name}/delete`} onPress={() => open(`edit/${field.name}/delete`)} />}
        <p class="faint tools-said">
          {its.words}. {its.more}
        </p>
      </div>
    );
  }
  const why = !changed
    ? 'Its rows are written by what keeps it: its properties are not changed here.'
    : files
      ? 'Its properties are what its blueprint declares, and what its documents hold is kept in their files.'
      : shaping
        ? 'A property added here is for everybody who opens the table, and stands at the end of this view.'
        : 'Adding, changing the type of and deleting a property take the scope columns.';
  return (
    <div class="tools-part-lines" data-carry-list>
      {[...listed.filter((one) => one.name === known), ...carrying.order.map((name) => listed.find((one) => one.name === name)!)].map((one) => (
        <div key={one.name} class={carrying.carried === one.name ? 'tools-carry carried' : 'tools-carry'} data-carry={one.name === known ? undefined : one.name}>
          {one.name !== known && carrying.grip(one.name, heading(one))}
          <Line mark={<FieldMark field={one} />} label={heading(one)} hint={kindCalled(one.kind)} opens={`edit/${one.name}`} onPress={() => open(`edit/${one.name}`)} />
        </div>
      ))}
      {shaping && (
        <button ref={adding} type="button" class="ghost table-detail" aria-haspopup="dialog" aria-expanded={add} onClick={() => setAdd(!add)}>
          <span class="table-detail-mark" aria-hidden="true">
            {signs.plus()}
          </span>
          <span class="truncate">Add a property</span>
        </button>
      )}
      {add && <AddColumn of={of} fields={table.fields} groups={table.groups} chosen={table.order_chosen} view={view} beside={null} side={1} opener={adding} onClose={() => setAdd(false)} />}
      <p class="faint tools-said">{why}</p>
    </div>
  );
}

/** What acts on the table by itself, as one list: what fills it and its automations, each opening its controls (`automations/<id>`, its editor at `automations/<id>/edit`); and for a board its columns' rules and the triggers of its columns. */
export function AutomationsPart({ at, table, board, tune, what, open }: { at: string; table: Collection; board: boolean; tune: Tuned; what: string; open: (at: string) => void }) {
  const [, which, step] = at.split('/');
  if (which === 'new' || step === 'edit') return <AutomationEditor which={which!} table={table} tune={tune} what={what} open={open} />;
  if (which !== undefined) return <AutomationShown which={which} table={table} tune={tune} what={what} open={open} />;
  return (
    <div class="tools-part-lines automations-part">
      <AutomationsListed table={table} what={what} open={open}>
        <RowSourceLines table={table} what={what} />
      </AutomationsListed>
      <RulesPart table={table} board={board} />
    </div>
  );
}

/** What else acts on a table's rows: of a board, its columns' rules and the pipelines its columns set off. */
function RulesPart({ table, board }: { table: Collection; board: boolean }) {
  const project = table.project;
  const rules = useRules(project, board);
  const sat = useBeside(project, table.name);
  const stages = sat.find(({ table }) => staged(table));
  const [triggers, setTriggers] = useState<Row[] | null>(null);
  const read = () => void api.records(project, 'triggers').then(setTriggers, () => setTriggers([]));
  useEffect(read, [project]);
  useEvents(['record.created', 'record.updated', 'record.removed'], (event) => event.data?.project === project && event.data?.collection === 'triggers' && read(), [project]);
  if (!board) return null;
  // Opened in the board's place, under a path back to it (card 1081), as what else its tools open about it is.
  const pipelinesFrom = tabKey({ kind: 'board', project });
  const pipelines = <Line mark={signs.play()} label="Pipelines and their triggers" hint={triggers ? `${triggers.length} ${triggers.length === 1 ? 'trigger' : 'triggers'}` : undefined} onPress={() => placeFrom({ kind: 'pipelines', project }, pipelinesFrom)} />;
  const ruled = rules.columns.filter((column) => column.rules.length > 0 || column.brings.length > 0);
  const columned = (triggers ?? []).filter((row) => row.data.on === 'column');
  return (
    <div class="tools-part-lines">
      {ruled.length === 0 && <p class="faint tools-said">{rules.bot || 'The bot'} does nothing with the cards of any column by itself.</p>}
      {ruled.map((column) => (
        <div key={column.column} class="tools-group" role="group" aria-label={columnCalled(column.column)} data-heading={columnCalled(column.column)}>
          <div class="tools-heading" aria-hidden="true">
            {columnCalled(column.column)}
          </div>
          <div class="table-details-lines">
            {column.rules.map((rule) => {
              const row = stages?.rows?.find((one) => one.id === rule.row);
              const under = [rule.paused ? 'Paused' : '', rule.state ?? ''].filter(Boolean).join(' · ');
              return row && stages ? (
                <Line key={rule.row} mark={rule.paused ? signs.pause() : signs.bolt()} label={rule.says} hint={under || undefined} onPress={() => openRow(project, stages.table.name, row)} />
              ) : (
                <p key={rule.row} class="tools-said">
                  {rule.says}
                </p>
              );
            })}
            {column.brings.map((words) => (
              <p key={words} class="faint tools-said">
                {words}
              </p>
            ))}
          </div>
        </div>
      ))}
      {columned.length > 0 && (
        <div class="tools-group" role="group" aria-label="Pipelines" data-heading="Pipelines">
          <div class="tools-heading" aria-hidden="true">
            Pipelines
          </div>
          <div class="table-details-lines">
            {columned.map((row) => (
              <Line key={row.id} mark={signs.play()} label={`${String(row.data.pipeline ?? '')} when a card comes to ${columnCalled(String(row.data.column ?? ''))}`} onPress={() => placeFrom({ kind: 'pipelines', project }, pipelinesFrom)} />
            ))}
          </div>
        </div>
      )}
      {pipelines}
    </div>
  );
}

/** Whether something in the Trash was of this table: a row of it, or a document of a library's folder. */
function ofTable(one: Trashed, table: Collection): boolean {
  if (one.project !== table.project) return false;
  if (one.kind === 'record') return one.table === table.name;
  if (one.kind !== 'file' || table.store !== 'documents') return false;
  const folder = folderOf(table);
  return folder === '' || one.thing.startsWith(`${folder}/`);
}

/** What of the table is in the Trash, each given back from here, and the Trash. */
export function ArchivedPart({ table, what }: { table: Collection; what: string }) {
  const [all, setAll] = useState<Trashed[] | null>(null);
  const read = () => void trashed().then((read) => setAll(read.trash), () => setAll([]));
  useEffect(read, [table.project, table.name]);
  useEvents(['trash.put', 'trash.restored', 'trash.gone'], read, []);
  const mine = (all ?? []).filter((one) => ofTable(one, table));
  const now = Date.now();
  const give = async (one: Trashed) => {
    const back = await attempt(() => restore(one.id));
    if (!back) return;
    toast(back.said ?? `${one.called} is back.`);
    read();
  };
  return (
    <div class="tools-part-lines">
      {all === null && <p class="faint tools-said">Reading the Trash</p>}
      {all !== null && mine.length === 0 && <p class="faint tools-said">No {what} of this is in the Trash.</p>}
      {mine.map((one) => (
        <div key={one.id} class="tools-archived" data-trash={one.id}>
          <span class="tools-archived-what">
            <span class="truncate">{one.called}</span>
            <span class="faint">
              deleted by {one.who || one.by} {ago(one.at, now)}
            </span>
          </span>
          {one.may && (
            <button type="button" class="ghost tools-archived-back" aria-label={`Restore ${one.called}`} onClick={() => void give(one)}>
              Restore
            </button>
          )}
        </div>
      ))}
      <Line mark={signs.bin()} label="Open the Trash" onPress={() => openTab({ kind: 'trash' })} />
    </div>
  );
}
