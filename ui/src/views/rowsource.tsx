// How a table's rows get here, the first lines of its Automations part's
// one list (`tableparts.tsx`): that people write them, where they do, and a line for
// each process that feeds it, by its name and nothing else (card 904):
// **Build times ›**, opening that process's page on its runs, in the
// table's place under a path back (`views/sametab.tsx`). What it hears,
// when it last ran and what it wrote are read there. A table a pipeline
// fills is fed by that pipeline's process, and nothing is said of the
// blueprint that declared it, which may hear what fills other tables; any
// other by the process of the blueprint that declared it. After them, each
// pipeline that keeps it to its last days (card 887), by what it keeps and
// its name, and, to whoever may set pipelines, Keep its last days… to make
// one for this table.

import { useEffect, useMemo, useState } from 'preact/hooks';
import { api } from '../api.ts';
import type { Collection, InstanceDetail } from '../api.ts';
import { nameOf } from '../behaving.ts';
import { byHand } from '../byhand.ts';
import { coalesce } from '../events.ts';
import { useEvents } from '../ui.tsx';
import { fedBy, keepsWords, keptBy } from '../fills.ts';
import { covers } from '../holds.ts';
import { me } from '../store.ts';
import { editContract } from './fills.tsx';
import type { Fill } from '../fills.ts';
import type { Tab } from '../tab.ts';
import { useFills } from './fills.tsx';
import { blueprintLine } from './tabledetails.tsx';
import { typeOf } from '../typesof.ts';
import { useTypeProcess } from './typeused.tsx';
import { signs } from './signs.tsx';
import { placeFrom, placing } from './sametab.tsx';

/** What runs the blueprint that declares a table, read as the part is drawn and again as a run of it ends: `undefined` until it is read. */
function useDeclares(owner: string | null | undefined): InstanceDetail | null | undefined {
  const [found, setFound] = useState<InstanceDetail | null | undefined>(undefined);
  const read = useMemo(() => coalesce(() => void (owner ? api.instance(owner).then(setFound, () => setFound(null)) : setFound(null)), 300), [owner]);
  useEffect(() => {
    setFound(undefined);
    read();
  }, [owner]);
  useEvents('run.finished', (event) => event.source?.instance === owner && read(), [owner], read);
  return found;
}

/** A line naming a process that feeds the table, and nothing else: pressed, its page opens, on its runs (card 904). */
function Feeds({ name, process, mark, data }: { name: string; process: string | null; mark?: string; data: Record<string, string> }) {
  const places: Tab | null = process ? { kind: 'instance', id: process } : null;
  return (
    <button type="button" class="ghost table-detail rows-source-fed" data-process={process ?? ''} {...data} {...(places ? placing(places) : {})} disabled={!places} onClick={() => places && placeFrom(places)}>
      {mark && (
        <span class="table-detail-mark" aria-hidden="true">
          {mark}
        </span>
      )}
      <span class="truncate">{name}</span>
      <span class="table-detail-more" aria-hidden="true">
        {signs.on()}
      </span>
    </button>
  );
}

/**
 * How a table's rows get here, as the first lines of its Automations part's one list (card 970): that people write
 * them, where they do, and each process that feeds it, by its name and
 * nothing else (card 904, the owner's word: "just show the pipeline"). What it hears, when it last ran and what it
 * wrote are read on the process's page, which its line opens. A pipeline that fills the table is read from the
 * project's pipelines until processes say which tables they feed; any other table is fed by what declared it.
 */
/**
 * What feeds a table, as its Automations part and its head (`keptby.tsx`) name it: the pipelines that fill it, or else
 * the process of the blueprint that declared it, and whether that is still being read.
 */
export function useFeeders(table: Collection): { reading: boolean; fed: Fill[]; declares: InstanceDetail | null | undefined; declared: string | null } {
  const fills = useFills(table.project);
  const fed = fedBy(fills ?? [], table.name);
  // Until the pipelines are read, nothing is said of where the rows come from: the blueprint that declared the table
  // shown for a moment and then replaced by the pipeline that fills it read as a flash of the wrong source.
  const read = fills !== null;
  // A table of a type is kept by the process under the type's key in its group, found by that key: its owner is no instance.
  const typed = typeOf(table.owner);
  const process = useTypeProcess(!read || fed.length > 0 || !typed ? null : table.project, typed);
  const declares = useDeclares(!read || fed.length > 0 ? null : typed ? process : table.owner);
  const declared = declares ? declares.instance.process_name || nameOf(declares.instance.blueprint) : null;
  const reading = !read || (fed.length === 0 && declares === undefined && (typed ? process !== null : !!table.owner));
  return { reading, fed, declares, declared };
}

export function RowSourceLines({ table, what }: { table: Collection; what: string }) {
  const { reading, fed, declares, declared } = useFeeders(table);
  const fills = useFills(table.project);
  const kept = keptBy(fills ?? [], table.name);
  // Only a table of the factory's own database, and none of a model it reads, is kept to its last days.
  const keepable = table.store === 'local' && table.name !== 'board' && !(table as { model?: string | null }).model;
  const applies = covers(me.value?.principal.scopes ?? [], 'blueprints:run');
  const line = blueprintLine(table);
  const people_write = byHand(table);
  // Until what feeds it is read, a line of the size one takes, held quietly (card 912): nothing moves as it comes.
  return (
    <>
      {people_write && (
        <p class="table-detail rows-source-people">
          <span class="table-detail-mark" aria-hidden="true">
            {signs.person()}
          </span>
          <span>People write its {what === 'card' ? 'cards' : 'rows'}</span>
        </p>
      )}
      {reading && <HeldLine />}
      {fed.map((fill) => (
        // A file kept in sync has its rounds as processes of their own: its line opens the latest, whose runs gather them all.
        <Feeds key={fill.id} name={fill.name} process={fill.instance ?? roundOf(fill)} data={{ 'data-fed': fill.name }} />
      ))}
      {reading || fed.length > 0 ? null : declares ? (
        <Feeds name={declared ?? ''} process={declares.instance.id} mark={line?.mark as string | undefined} data={{ 'data-source': '' }} />
      ) : line ? (
        <Feeds name={line.hint ?? line.label} process={null} mark={line.mark as string | undefined} data={{ 'data-source': '' }} />
      ) : (
        <p class="faint tools-said">Declared by no blueprint that is running</p>
      )}
      {/* Offered from the first, so nothing moves as what feeds it is read (card 912). */}
      {kept.map((fill) => (
        // A retention: what it keeps, and its name; its line opens its process on its rounds.
        <Feeds key={fill.id} name={`${keepsWords(fill.contract!.retain!)}: ${fill.name}`} process={fill.instance} data={{ 'data-kept': fill.name }} />
      ))}
      {applies && keepable && (
        <button type="button" class="ghost table-detail rows-source-keep" onClick={() => editContract(table.project, null, { kind: 'retain', table: table.name })}>
          <span class="table-detail-mark" aria-hidden="true">
            {signs.plus()}
          </span>
          <span class="truncate">Keep its last days…</span>
        </button>
      )}
    </>
  );
}

/** A line held in the place the line of what feeds a table takes, its words hidden and a quiet bar over them (`held.css`). */
export function HeldLine() {
  return (
    <p class="table-detail held-place" data-held aria-hidden="true">
      <span class="truncate">Build times</span>
    </p>
  );
}

/** The process of a pipeline's latest round, where it names none of its own: a file kept in sync, whose rounds are each one. */
export function roundOf(fill: Fill): string | null {
  return fill.rounds[0]?.instance ?? null;
}
