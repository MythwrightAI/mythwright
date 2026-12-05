// How a table's rows get here, the first of its Automations part
// (`tableparts.tsx`). A table a pipeline fills says that first, a line for
// each (**Fed by: Build times ›**, opening the project's Pipelines page at
// it, in the table's place under a path back, `views/sametab.tsx`), with the event it hears, when that last came and who said it, and
// how its last round went, and nothing of the blueprint that declared it,
// which may hear what fills other tables. Any other: the blueprint that
// declares it, by its name and what it says of itself, pressed to open its
// page; what it is begun for, when each last came and who said it; how its
// last run went. And that people write its rows, where they do. A
// blueprint's runs are read as reading them takes: who may not is shown its
// name and nothing more.

import { useEffect, useMemo, useState } from 'preact/hooks';
import { api } from '../api.ts';
import type { Collection, InstanceDetail } from '../api.ts';
import { nameOf } from '../behaving.ts';
import { byHand } from '../byhand.ts';
import { coalesce } from '../events.ts';
import { usePeople } from '../peopleknown.ts';
import { agents } from '../store.ts';
import { heardOf, lastRan } from '../rowsource.ts';
import type { Ran } from '../rowsource.ts';
import { useEvents } from '../ui.tsx';
import { fedBy, keptInSync, once, roundWords, saidBy, syncedWords } from '../fills.ts';
import type { Fill } from '../fills.ts';
import { showPipeline } from '../pipelinesheld.ts';
import { useFills } from './fills.tsx';
import { showConnect } from './connect.tsx';
import { ago, classes } from '../util.ts';
import { blueprintLine } from './tabledetails.tsx';
import { typeOf } from '../typesof.ts';
import { useTypeProcess } from './typeused.tsx';
import { signs } from './signs.tsx';
import { placeFrom, placing } from './sametab.tsx';

/** What runs the blueprint that declares a table, read as the part is drawn and again as a run of it ends. */
function useDeclares(owner: string | null | undefined): InstanceDetail | null {
  const [found, setFound] = useState<InstanceDetail | null>(null);
  const read = useMemo(() => coalesce(() => void (owner && api.instance(owner).then(setFound, () => setFound(null))), 300), [owner]);
  useEffect(() => {
    setFound(null);
    read();
  }, [owner]);
  useEvents('run.finished', (event) => event.source?.instance === owner && read(), [owner], read);
  return found;
}

/** The keys whoever looks may name, by the actor each is said as. */
function useKeys(): Record<string, string> {
  const [keys, setKeys] = useState<Record<string, string>>({});
  useEffect(() => {
    api.credentials().then(
      (all) => setKeys(Object.fromEntries(all.map((key) => [`key:${key.id}`, `the key ${key.name}`]))),
      () => {},
    );
  }, []);
  return keys;
}

/** A pipeline that fills the table: by its name, opening it; what it hears and when that last came; how its last round went. */
function FedBy({ table, fill, now }: { table: Collection; fill: Fill; now: number }) {
  const source = fill.steps.source;
  // A file made the table once (smart connect): where it came from, opening what connected it, and not a pipeline that feeds it.
  if (once(fill)) {
    const came = fill.contract?.source.path ?? '';
    return (
      <>
        <button type="button" class="ghost table-detail rows-source-came" data-came={came} onClick={() => fill.instance && showConnect(fill.instance)}>
          <span class="truncate">Came from: {came}</span>
          <span class="table-detail-more" aria-hidden="true">
            {signs.on()}
          </span>
        </button>
        <p class="faint tools-said" data-heard>
          Connected once{source.last !== null ? `, ${ago(source.last, now)}` : ''}: it does not sync.
        </p>
      </>
    );
  }
  const by = saidBy(source.from);
  const last = fill.rounds[0];
  return (
    <>
      <button type="button" class="ghost table-detail rows-source-fed" data-fed={fill.name} {...placing({ kind: 'pipelines', project: table.project, at: fill.name })} onClick={() => showPipeline(table.project, fill.name, placeFrom)}>
        <span class="truncate">Fed by: {fill.name}</span>
        <span class="table-detail-more" aria-hidden="true">
          {signs.on()}
        </span>
      </button>
      {keptInSync(fill) ? (
        <p class="faint tools-said rows-source-synced" data-heard>
          {fill.on ? '' : 'Paused. '}
          {syncedWords(fill)}
          {source.last !== null && ` Last synced ${ago(source.last, now)}.`}
        </p>
      ) : (
        <p class="faint tools-said" data-heard>
          {fill.on ? '' : 'Paused. '}Hears {fill.contract?.source.topic ?? '?'}
          {source.last !== null && ` · last ${ago(source.last, now)}${by ? `, said by ${by}` : ''}`}
        </p>
      )}
      {last && (
        <button type="button" class={classes('ghost automation-row rows-source-ran', last.status === 'failed' && 'automation-grave')} {...placing({ kind: 'run', id: last.run })} onClick={() => placeFrom({ kind: 'run', id: last.run })}>
          {ago(last.at, now)}: {roundWords(last)}
        </button>
      )}
    </>
  );
}

export function RowSource({ table, what }: { table: Collection; what: string }) {
  const fills = useFills(table.project);
  const fed = fedBy(fills ?? [], table.name);
  // Until the pipelines are read, nothing is said of where the rows come from: the blueprint that declared the table
  // shown for a moment and then replaced by the pipeline that fills it read as a flash of the wrong source.
  const read = fills !== null;
  // A table of a type is kept by the process under the type's key in its group, found by that key: its owner is no instance.
  const typed = typeOf(table.owner);
  const process = useTypeProcess(!read || fed.length > 0 || !typed ? null : table.project, typed);
  const declares = useDeclares(!read || fed.length > 0 ? null : typed ? process : table.owner);
  const keys = useKeys();
  const people = usePeople();
  const line = blueprintLine(table);
  const now = Date.now();
  const named = (actor: string) => keys[actor] ?? people.find((one) => one.actor === actor)?.name ?? (actor.startsWith('agent:') && agents.value.some((slot) => `agent:${slot.name}` === actor) ? actor.slice(6) : null);
  const runs = (declares?.runs ?? []) as Ran[];
  const heard = heardOf(declares?.blueprint, runs, named);
  const last = runs.length > 0 ? lastRan(runs, (at) => ago(at, now)) : null;
  const says = declares?.blueprint?.description ?? '';
  const people_write = byHand(table);
  return (
    <div class="tools-group rows-source" role="group" aria-label={`How its ${what === 'card' ? 'cards' : 'rows'} get here`} data-heading="How its rows get here">
      <div class="tools-heading" aria-hidden="true">
        How its {what === 'card' ? 'cards' : 'rows'} get here
      </div>
      <div class="table-details-lines">
        {people_write && (
          <p class="table-detail rows-source-people">
            <span class="table-detail-mark" aria-hidden="true">
              {signs.person()}
            </span>
            <span>People write its {what === 'card' ? 'cards' : 'rows'}</span>
          </p>
        )}
        {fed.map((fill) => (
          <FedBy key={fill.id} table={table} fill={fill} now={now} />
        ))}
        {!read || fed.length > 0 ? null : line ? (
          <button type="button" class="ghost table-detail rows-source-blueprint" data-source {...(line.places ? placing(line.places) : {})} onClick={line.act}>
            <span class="table-detail-mark" aria-hidden="true">
              {line.mark}
            </span>
            <span class="truncate">{typed ? line.label : declares ? nameOf(declares.instance.blueprint) : (line.hint ?? 'Its blueprint')}</span>
            <span class="table-detail-more" aria-hidden="true">
              {signs.on()}
            </span>
          </button>
        ) : (
          <p class="faint tools-said">Declared by no blueprint that is running</p>
        )}
        {fed.length === 0 && typed && declares && process && (
          <button type="button" class="ghost table-detail rows-source-kept" data-process={process} {...placing({ kind: 'instance', id: process })} onClick={() => placeFrom({ kind: 'instance', id: process })}>
            <span class="truncate">Kept by {nameOf(declares.instance.blueprint)}</span>
            <span class="table-detail-more" aria-hidden="true">
              {signs.on()}
            </span>
          </button>
        )}
        {fed.length === 0 && line && says !== '' && <p class="faint tools-said">{says}</p>}
        {(fed.length > 0 ? [] : heard).map((one) => (
          <p key={one.words} class="faint tools-said" data-heard>
            {one.words}
            {one.at !== null && ` · last ${ago(one.at, now)}${one.from ? `, said ${one.from}` : ''}`}
          </p>
        ))}
        {fed.length === 0 && last && (
          <button type="button" class={classes('ghost automation-row rows-source-ran', last.grave && 'automation-grave')} {...placing({ kind: 'run', id: last.run })} onClick={() => placeFrom({ kind: 'run', id: last.run })}>
            {last.words}
          </button>
        )}
      </div>
    </div>
  );
}
