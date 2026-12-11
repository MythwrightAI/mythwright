// What a table is looked at as, for Chat about this… (card 1105, `chatabout.ts`): read from the page as it stands, its
// title as its tab says it, where it opens at the view looked at, and the view's filter as its chips say it.

import { viewLink } from '../address.ts';
import type { Looked } from '../chatabout.ts';
import { conditionSaid } from '../filtering.ts';
import { tableCalled } from '../called.ts';
import { projects } from '../store.ts';
import { heading } from '../table.ts';
import type { View } from '../table.ts';
import type { Tuned } from './viewtune.tsx';

/** `table` as it is looked at in `view`, filtered as `tuned` says now. */
export function lookedAt(table: { project: string; name: string; title?: string | null; title_chosen?: string | null }, view: View, tuned: Tuned): Looked {
  const project = projects.value.find((one) => one.id === table.project)?.name ?? table.project;
  const link = viewLink(table.project, table.name, view.name);
  const path = link.startsWith(location.origin) ? link.slice(location.origin.length) : link;
  const filter = tuned.filter.map((condition) => {
    const field = tuned.fields.find((one) => one.name === condition.field);
    return `${heading(field ?? { name: condition.field })} ${conditionSaid(field?.kind ?? 'text', condition, (thing) => tuned.say(condition.field, thing))}`;
  });
  return { project: table.project, name: table.name, title: `${project} ${tableCalled(table)}`, path, view: view.name, filter };
}
