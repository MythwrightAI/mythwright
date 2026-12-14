// What a table not written by hand says at its head, beside how many rows it has (card 1291; the owner, 2026-12-10, of
// Bugs found's `written by what keeps it`: it said nothing a person can use). What it is for, where it says so of its
// own, and then what keeps it by name, each name a link to that pipeline's or blueprint's process: `Kept by the
// pipeline Bugs found`. Pointed at, it says plainly that nobody adds or changes a row here by hand (`byhand.ts`).
// What keeps it is read as its Automations part reads it (`rowsource.tsx`); until then the words hold their place.

import { Fragment } from 'preact';
import type { Collection } from '../api.ts';
import { hrefOf } from '../address.ts';
import { keptSaid, ownAbout } from '../byhand.ts';
import type { Keeper } from '../byhand.ts';
import type { Tab } from '../tab.ts';
import { roundOf, useFeeders } from './rowsource.tsx';
import { placeFrom, placing } from './sametab.tsx';

export function KeptBy({ table }: { table: Collection }) {
  const { reading, fed, declares, declared } = useFeeders(table);
  const keepers: (Keeper & { process: string | null })[] = reading
    ? []
    : fed.length > 0
      ? fed.map((fill) => ({ name: fill.name, pipeline: true, heard: fill.contract?.source.topic ?? null, process: fill.instance ?? roundOf(fill) }))
      : declares && declared
        ? [{ name: declared, pipeline: false, process: declares.instance.id }]
        : [];
  const kept = keptSaid(table, keepers);
  const about = ownAbout(table.description);
  if (!kept) return null;
  return (
    <>
      {about && (
        <span class="faint table-about" title={about}>
          {about}
        </span>
      )}
      <span class={reading ? 'faint table-kept held-place' : 'faint table-kept'} title={kept.more} data-held={reading ? '' : undefined}>
        {kept.words}
        {keepers.map((one, at) => (
          <Fragment key={one.name}>
            {at > 0 && (at === keepers.length - 1 ? ' and' : ',')} <Way name={one.name} process={one.process} />
          </Fragment>
        ))}
      </span>
    </>
  );
}

/** A keeper's name, a link to its process, opened in the table's place as its Automations line opens it. */
function Way({ name, process }: { name: string; process: string | null }) {
  if (!process) return <span class="table-kept-by">{name}</span>;
  const tab: Tab = { kind: 'instance', id: process };
  return (
    <a
      class="table-kept-by"
      href={hrefOf(tab)}
      {...placing(tab)}
      onClick={(event) => {
        event.preventDefault();
        placeFrom(tab);
      }}
    >
      {name}
    </a>
  );
}
