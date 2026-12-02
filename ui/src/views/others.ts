// What the records of a table name: the rows of the other tables its
// fields name, read so that a cell can say what it names by what that is
// called.
//
// Never a named table whole: a table of cards may have thousands, and a
// cell names a few. A row is asked for by its id as it is first named
// (`want`, which `named` in `table.ts` calls), the ids named in a moment
// in one asking (`/rows?ids=`, as a table's own window asks about rows it
// heard of), and kept; one the daemon says is not there is `gone`. A row
// kept is asked for again when it is changed or taken away, and all of
// them when the table is declared again or its files change. Pages are
// named from the pages the client has whole already (`pagerelation.ts`).

import { useEffect, useMemo, useRef, useState } from 'preact/hooks';
import { coalesce } from '../events.ts';
import { PAGES, namesPages, pagesNamed } from '../pagerelation.ts';
import { rowsApi } from '../rowsapi.ts';
import { collections } from '../store.ts';
import { topics, wantTopics } from '../topicsread.ts';
import { RENAMING, names, renames } from '../table.ts';
import type { Field, Named, Row } from '../table.ts';
import { useEvents } from '../ui.tsx';

/** The most ids one asking says (`windowed::window::MOST`). */
const MOST = 200;

/** What is known of one named table: each row read by its id, `null` for one that is not there. */
type Known = Map<string, Row | null>;

/**
 * The rows the fields of the table `own` name, by the table each is of, each read as it is first named; its own are
 * left to whoever has them. `own` is `''` where every table named is to be read so (a document's properties).
 */
export function useNamed(project: string, fields: Field[], own: string): Named {
  const naming = [...new Set(fields.filter((field) => names(field) && !namesPages(field) && field.of[0] !== own).map((field) => field.of[0]!))].sort().join(' ');
  const pages = usePagesNamed(fields);
  const known = useRef<Record<string, Known>>({});
  // Ids named and not yet asked for, by table; and those asked for and not yet answered, not to be asked for twice.
  const wanted = useRef<Record<string, Set<string>>>({});
  const asking = useRef<Set<string>>(new Set());
  const [turn, setTurn] = useState(0);
  // A project or what it names changed: nothing read for the one before is kept.
  const was = useRef(`${project} ${naming}`);
  if (was.current !== `${project} ${naming}`) {
    was.current = `${project} ${naming}`;
    known.current = {};
    wanted.current = {};
    asking.current = new Set();
  }

  const ask = useMemo(
    () =>
      coalesce(() => {
        const now = wanted.current;
        wanted.current = {};
        for (const [table, ids] of Object.entries(now)) {
          const all = [...ids];
          for (let at = 0; at < all.length; at += MOST) {
            const some = all.slice(at, at + MOST);
            for (const id of some) asking.current.add(`${table} ${id}`);
            const done = () => some.forEach((id) => asking.current.delete(`${table} ${id}`));
            void rowsApi.seen(project, table, {}, some).then(
              (answer) => {
                done();
                const into = (known.current[table] ??= new Map());
                for (const one of answer.rows) into.set(one.id, one.row);
                setTurn((was) => was + 1);
              },
              // Not answered: asked again as it is next named.
              done,
            );
          }
        }
      }, 30),
    [project, naming],
  );
  const want = useMemo(() => {
    const each: Record<string, (id: string) => void> = {};
    for (const table of naming === '' ? [] : naming.split(' ')) {
      each[table] = (id) => {
        if (known.current[table]?.has(id) || asking.current.has(`${table} ${id}`) || wanted.current[table]?.has(id)) return;
        (wanted.current[table] ??= new Set()).add(id);
        ask();
      };
    }
    return each;
  }, [naming, ask]);

  // A row kept that was changed or taken away is asked for again; everything kept, where a table was declared again or its files changed.
  useEvents(
    RENAMING,
    (event) => {
      if (!renames(event, project, naming.split(' '))) return;
      const table = String(event.data?.collection ?? '');
      const id = String(event.data?.id ?? '');
      const again = event.topic.startsWith('record.') && id !== '' ? { [table]: [id] } : Object.fromEntries(Object.entries(known.current).map(([one, rows]) => [one, [...rows.keys()]]));
      // What is kept stays drawn until the answer replaces it.
      for (const [one, ids] of Object.entries(again)) {
        const fresh = ids.filter((each) => known.current[one]?.has(each));
        if (fresh.length === 0) continue;
        for (const each of fresh) (wanted.current[one] ??= new Set()).add(each);
        ask();
      }
    },
    [project, naming, ask],
  );

  return useMemo(() => {
    const all = collections.value[project] ?? [];
    const out: Named = {};
    for (const table of naming === '' ? [] : naming.split(' ')) {
      const of = all.find((each) => each.name === table);
      if (!of) continue;
      const rows = known.current[table] ?? new Map<string, Row | null>();
      out[table] = {
        fields: of.fields,
        rows: [...rows.values()].filter((row): row is Row => row !== null),
        gone: new Set([...rows.entries()].filter(([, row]) => row === null).map(([id]) => id)),
        want: want[table],
      };
    }
    return pages ? { ...out, ...pages } : out;
  }, [project, naming, want, turn, collections.value, pages]);
}

/**
 * What fields that name pages name, from the pages the client has whole already, as the Pages panel lists them
 * (`pagerelation.ts`), read once where they are not yet; nothing where no field names pages.
 */
export function usePagesNamed(fields: Field[]): Named | null {
  const pages = fields.some(namesPages);
  useEffect(() => {
    if (pages) wantTopics();
  }, [pages]);
  const lines = topics.value;
  return useMemo(() => (pages ? { [PAGES]: pagesNamed(lines) } : null), [pages, lines]);
}
