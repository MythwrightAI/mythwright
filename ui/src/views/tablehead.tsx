// What a table's page hands the right of its head (`pagehead.tsx`): a
// table's own, a board's, a library's and a gallery of mockups alike,
// since each is a table underneath.
//
// When it was last changed is worked out from what the page read. What it
// cannot see is said to whoever points at it: a record that was taken
// away, which nothing that is still there says. A table kept private says
// so in a word, since nothing here shares or unshares one: its blueprint
// says who reads it.
//
// A page with a Tools panel beside it (a table, a library, a board) has no
// gear: what else is done with it is the Details tab of that panel
// (`tabledetails.tsx`), which the panel's button at the end of the head
// opens. A gallery of mockups has no panel, and keeps its gear, whose lines
// are the instance whose blueprint declared it and the tables that sit
// beside it (`sits.ts`), under a heading that says so, each with how many
// rows it has, opened in the drawer beside the page.

import type { Collection } from '../api.ts';
import type { Edited } from '../edited.ts';
import type { Tab } from '../tab.ts';
import type { Row } from '../table.ts';
import { PageActs, useEdited } from './pagehead.tsx';
import type { Lines, Tool } from './pagehead.tsx';
import { useBeside } from './sits.tsx';
import { besideOffered, BLIND, blueprintLine } from './tabledetails.tsx';

interface Props {
  /** The page it is on. */
  tab: Tab;
  table: Collection;
  /** Its records as the page read them, every one of them; `null` until they are read. */
  rows: Row[] | null;
  share?: () => Lines | Promise<Lines>;
  /** The page has no button of its own after this: no line is begun for any. */
  last?: boolean;
  /** The Tools panel beside the table, by the button at the end of the head (`tabletools.tsx`), whose Details have the gear's place. */
  tool?: Tool;
}

/** A line of a menu that is a heading over those under it. */
const heading = (words: string) => ({ said: <span class="menu-heading">{words}</span>, apart: true });

export function TableActs({ tab, table, rows, share, last, tool }: Props) {
  const edited = useEdited(table.project, table.name, table.updated, rows);
  const quiet = table.reads ? { words: 'private', more: `Kept private: read only by whoever holds ${table.reads}. What keeps it says so, and nothing here changes it.` } : null;
  // With a panel beside it, what the gear held is its Details: the head keeps its address, pin, Follow and the panel's button.
  if (tool) return <PageActs tab={tab} edited={edited} blind={BLIND} quiet={quiet} share={share} last={last} tool={tool} own />;
  return <GearActs tab={tab} table={table} edited={edited} quiet={quiet} share={share} last={last} />;
}

/** The head of a table's page with no panel beside it: its gear holds its blueprint and the tables beside it. */
function GearActs({ tab, table, edited, quiet, share, last }: Omit<Props, 'rows' | 'tool'> & { edited: Edited | null; quiet: { words: string; more: string } | null }) {
  // The tables that sit beside this one, each with its rows as they are when the gear is pressed.
  const sat = useBeside(table.project, table.name);
  const lines = (): Lines => {
    const blueprint = blueprintLine(table);
    return blueprint ? [{ ...blueprint, apart: true }] : [];
  };
  const more = (): Lines => {
    const under = besideOffered(table.project, sat);
    return under.length > 0 ? [heading('Its tables'), ...under] : [];
  };
  return <PageActs tab={tab} edited={edited} blind={BLIND} quiet={quiet} share={share} menu={lines} more={more} last={last} />;
}
