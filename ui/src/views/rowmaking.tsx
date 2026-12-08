// A row being made where its table asks more of every row than a title (card 1131, `rowmaking.ts`): held in the
// drawer as its properties are given, each changed in place as any row's are (`PropLines`), each required one that
// says nothing said so beside it; made the moment the last is given, with no Save, and then the row itself is what
// the drawer shows. Closed before that, nothing is made.

import { useRef, useState } from 'preact/hooks';
import { api } from '../api.ts';
import { given, stillNeeded } from '../rowmaking.ts';
import { rowWords } from '../sits.ts';
import { attempt, collections, drawer } from '../store.ts';
import { columns as columnsOf, filled } from '../table.ts';
import type { Field, Row } from '../table.ts';
import { offeredFor } from '../docprops.ts';
import { PropLines } from './docprops.tsx';

/** Opens a row being made of `project`'s `name` in the drawer, given `seed` (its title, as it was typed), and tells `made` of it once it is. */
export function openMaking(project: string, name: string, seed: Record<string, unknown>, made: (row: Row) => void): void {
  const table = (collections.peek()[project] ?? []).find((one) => one.name === name);
  if (!table) return;
  drawer.value = { title: `New ${rowWords(table).one}`, body: () => <Making key={JSON.stringify(seed)} project={project} name={name} seed={seed} made={made} /> };
}

function Making({ project, name, seed, made }: { project: string; name: string; seed: Record<string, unknown>; made: (row: Row) => void }) {
  const [data, setData] = useState<Record<string, unknown>>(seed);
  // Made once: what is given while it is on its way is given to the row it becomes.
  const making = useRef(false);
  const table = (collections.value[project] ?? []).find((one) => one.name === name);
  if (!table) return <p class="faint">There is no such table here any more.</p>;
  // A button does something to a row that is there: a row being made has none to press.
  const fields = filled(columnsOf(table.fields, table.order_chosen)).filter((field) => field.kind !== 'button');
  const what = rowWords(table).one;
  const left = stillNeeded(fields, data);
  const change = async (field: Field, next: unknown) => {
    const now = { ...data, [field.name]: next };
    setData(now);
    if (making.current || stillNeeded(fields, now).length > 0) return;
    making.current = true;
    // Refused, why is said and what was given stays, to be put right; nothing was made.
    const row = await attempt(() => api.addRecord(project, name, given(now)));
    making.current = false;
    if (row) made(row);
  };
  return (
    <section class="doc-peek-props row-props row-making topic-details" aria-label="Properties">
      <p class="faint row-making-said" role="status">
        {left.length > 0 ? `This ${what} is made as soon as it says what every ${what} has to.` : `Making this ${what}…`}
      </p>
      <dl class="topic-details-list">
        <PropLines
          project={project}
          library={table}
          fields={fields}
          groups={table.groups}
          row={null}
          data={data}
          closed={null}
          kept={null}
          what={what}
          noun="row"
          offered={(field) => offeredFor(field, [])}
          onChange={(field, next) => void change(field, next)}
        />
      </dl>
    </section>
  );
}
