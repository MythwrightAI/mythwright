// What names a row, drawn on it (card 851, `namedhere.ts`): the relations
// turned on to show on its table, each a property of the row whose value is
// the rows that name it, a chip each that opens it, in Details of a page's
// tool window (rows of its list, `topicdrawer.tsx`) and among a row's
// properties (`peekprops.tsx`, card 1131), or drawn there as a small chart where its column says so
// (`shownchart.tsx`, card 886); and a page's Linked entries block, a small table of the
// rows of one table that name the page, its columns chosen from the block.
// Each is read once and again as rows of its project change, never polled.

import { Fragment } from 'preact';
import { useEffect, useRef, useState } from 'preact/hooks';
import { openKey } from '../linkedopen.ts';
import { api } from '../api.ts';
import { tableCalled } from '../called.ts';
import { rewrite, written } from '../drawnwords.ts';
import { linkedOf, linkedOffers, linkedText, shownCalled, shownOf, toggled } from '../namedhere.ts';
import type { Linked, Shown as ShownRelation } from '../namedhere.ts';
import { pageRows } from '../pagerows.ts';
import { collections } from '../store.ts';
import { heading, knownBy, namedBy } from '../table.ts';
import type { Field, Named, Row } from '../table.ts';
import { Twist, useEvents } from '../ui.tsx';
import { isOpenHere, OpenedHere, toggleHere } from './linkedopen.tsx';
import { openNamed, RelationLinks } from './relation.tsx';
import { Shown } from './table.tsx';
import { NamedChart } from './shownchart.tsx';
import { Cardable } from './cardable.tsx';

/** Which Linked entries block has Columns open, by its page, table and column: it is drawn anew as a column is chosen. */
let choosingIn: string | null = null;

/** What names a row, as read: each relation with the rows that name the row. */
type Read = { table: string; field: string; rows: Row[] }[];

/** What changes what names a row: a row of its project written, or a table's columns. */
const CHANGES = ['record.created', 'record.updated', 'record.removed', 'collection.fields', 'collection.ensured'];

/** What names `record` of `project`: of the relations shown on its table, or of the one `asked`; read again as the project's rows change. */
function useNamed(record: string | null, project: string | null, asked?: { table: string; by: string }): Read | null {
  const [read, setRead] = useState<Read | null>(null);
  const asking = useRef(0);
  const again = () => {
    if (!record) return;
    const at = ++asking.current;
    void api.named(record, asked).then(
      (answer) => at === asking.current && setRead(answer.named),
      () => at === asking.current && setRead([]),
    );
  };
  useEffect(again, [record, asked?.table, asked?.by]);
  useEvents(CHANGES, (event) => (event.data?.project ?? null) === project && again(), [record, project, asked?.table, asked?.by], again);
  return read;
}

const fieldsOf = (project: string, table: string): Field[] => (collections.value[project] ?? []).find((one) => one.name === table)?.fields ?? [];
const calledIn = (project: string) => (table: string) => {
  const one = (collections.value[project] ?? []).find((each) => each.name === table);
  return one ? tableCalled(one) : table;
};

/** What the `/` menu of page `page` offers of Linked entries: one for each column of its project's tables that names the row it is. */
export function linkedHere(page: string): { title: string; says: string; also: string; text: string }[] {
  const row = pageRows.peek()[page];
  if (!row) return [];
  const naming = namedBy(collections.peek()[row.project] ?? [], row.table);
  return linkedOffers(naming, calledIn(row.project), (table, field) => fieldsOf(row.project, table).find((one) => one.name === field));
}

/** The relations shown on the row `record` of `project`, each a property, as rows of a list (`dl`). Nothing where none is shown. */
export function NamedLines({ record, project }: { record: string; project: string }) {
  const read = useNamed(record, project);
  if (!read || read.length === 0) return null;
  const all: ShownRelation[] = read.map(({ table, field }) => ({ table, field }));
  const fieldOf = (table: string, field: string) => fieldsOf(project, table).find((one) => one.name === field);
  return (
    <>
      {read.map((one) => {
        const label = shownCalled(one, all, calledIn(project), fieldOf);
        const tip = `${label}: the rows of ${calledIn(project)(one.table)} whose ${heading(fieldOf(one.table, one.field) ?? { name: one.field })} is this one`;
        // Drawn as a relation of several rows is: a chip each, by what each is called, pressed to open it.
        const field = { name: one.field, kind: 'records', of: [one.table], required: false } as Field;
        const others: Named = { [one.table]: { fields: fieldsOf(project, one.table), rows: one.rows } };
        // Each opened in place under the property, as under its line in a table (card 1185): the same is open in both.
        const value = one.rows.length ? <NamedOpeners project={project} record={record} table={one.table} by={one.field} field={field} rows={one.rows} others={others} /> : <span class="doc-prop-empty">Empty</span>;
        const key = `${one.table}:${one.field}`;
        // Shown as a chart (card 886), the rows are drawn under the label the property's whole width.
        const chart = fieldOf(one.table, one.field)?.shown_chart;
        if (chart && one.rows.length > 0) {
          const drawn = <NamedChart fields={fieldsOf(project, one.table)} said={chart} rows={one.rows} label={label} onOpen={(row) => openNamed(project, one.table, row.id, one.rows)} />;
          return (
            <div key={key} class="doc-prop named-here named-charted" data-named={key}>
              {/* Its words alone say what it is on pointing at them: over the chart, only a mark says anything (card 879). */}
              <dt class="faint" title={tip}>
                {label}
              </dt>
              <dd class="named-chart-room">{drawn}</dd>
            </div>
          );
        }
        const table = (collections.value[project] ?? []).find((each) => each.name === one.table);
        const open = table ? one.rows.filter((row) => isOpenHere(openKey(record, one.table, one.field, row.id))) : [];
        return (
          <Fragment key={key}>
            <div class="doc-prop named-here" data-named={key}>
              <dt class="faint" title={tip}>
                {label}
              </dt>
              <dd>{value}</dd>
            </div>
            {open.length > 0 && (
              <div class="named-opened" data-named-opened={key}>
                {open.map((row) => (
                  <OpenedHere
                    key={row.id}
                    project={project}
                    table={table!}
                    row={row}
                    by={one.field}
                    named
                    onClose={(at) => {
                      // Escape among its properties (card 1186): the caret back on the arrow that opened it, beside its link.
                      at.closest('.row-props')?.querySelector<HTMLButtonElement>(`[data-named="${CSS.escape(key)}"] .named-opener[data-row="${CSS.escape(row.id)}"] .within-turn`)?.focus();
                      toggleHere(openKey(record, one.table, one.field, row.id));
                    }}
                  />
                ))}
              </div>
            )}
          </Fragment>
        );
      })}
    </>
  );
}

/** What names a row, a link each by what it is called, each with what opens it in place under the property. */
function NamedOpeners({ project, record, table, by, field, rows, others }: { project: string; record: string; table: string; by: string; field: Field; rows: Row[]; others: Named }) {
  const fields = fieldsOf(project, table);
  return (
    <span class="named-openers">
      {rows.map((row) => {
        const key = openKey(record, table, by, row.id);
        const open = isOpenHere(key);
        const words = knownBy(row, fields) || row.id;
        return (
          <span key={row.id} class="named-opener" data-row={row.id}>
            <button type="button" class="within-turn" aria-expanded={open} aria-label={`${open ? 'Close' : 'Open'} what is in ${words}`} title={open ? 'Close it here' : 'Open it here: its properties'} onClick={() => toggleHere(key)}>
              <Twist open={open} />
            </button>
            <RelationLinks project={project} field={field} value={[row.id]} others={others} />
          </span>
        );
      })}
    </span>
  );
}

/**
 * A page's Linked entries block (`linked`): the rows of its table that name the page, a line each, its name first
 * (pressed, it opens the row) and then the columns it shows. In a page that is written, Columns chooses which, written
 * into the block's text. `page` is the page it is drawn in: the row that page is (`pagerows.ts`) is what is named.
 */
export function LinkedEntries({ text, page }: { text: string; page: string | null }) {
  const linked = linkedOf(text);
  const own = useRef<HTMLElement>(null);
  // The page it is drawn in, where it is not told it (a document's editor names none): known once it is on the page.
  const [found, setFound] = useState<{ page: string | null; editable: boolean }>({ page: null, editable: false });
  useEffect(() => {
    const frame = requestAnimationFrame(() => {
      const next = { page: own.current?.closest('.topic-page')?.getAttribute('data-topic') ?? null, editable: written(own.current) };
      if (next.page !== found.page || next.editable !== found.editable) setFound(next);
    });
    return () => cancelAnimationFrame(frame);
  });
  const at = page ?? found.page;
  const row = at ? (pageRows.value[at] ?? null) : null;
  const asked = 'wrong' in linked ? undefined : { table: linked.table, by: linked.by };
  const read = useNamed(asked ? (row?.record ?? null) : null, row?.project ?? null, asked);
  // Columns stays open as a column is chosen, which writes the block's text and so draws it anew.
  const key = 'wrong' in linked ? '' : `${at}:${linked.table}:${linked.by}`;
  const [choosing, setChoosingHere] = useState(false);
  const setChoosing = (open: boolean) => {
    choosingIn = open ? key : null;
    setChoosingHere(open);
  };
  if (!choosing && key !== '' && choosingIn === key) setChoosingHere(true);
  const editable = found.editable;
  if ('wrong' in linked || !row) {
    const said = 'wrong' in linked ? linked.wrong : at === null ? 'Reading…' : "Linked entries list the rows that name a page that is a row of a table, as a library's document is: this page is none.";
    return (
      <section ref={own} class="linked">
        <p class="linked-wrong faint">{said}</p>
      </section>
    );
  }
  const fields = fieldsOf(row.project, linked.table);
  const by = fields.find((one) => one.name === linked.by);
  const called = calledIn(row.project)(linked.table);
  const shown = shownOf(linked, fields);
  const rows = read?.[0]?.rows ?? null;
  const choose = (next: Linked) => own.current && rewrite(own.current, linkedText(next));
  const offered = fields.filter((one) => one.name !== linked.by && one.kind !== 'button' && !one.hidden);
  return (
    <section ref={own} class="linked" data-table={linked.table} data-by={linked.by} aria-label={`Linked entries: ${called}`}>
      <header class="linked-head">
        <strong>{called}</strong>
        <span class="faint">by {by ? heading(by) : linked.by}</span>
        {rows && <span class="faint linked-count">{rows.length}</span>}
        {/* Beside what it lists, and not at its right, where a drawing's Edit as text stands (`write/drawn.ts`). */}
        {editable && (
          <button type="button" class="ghost linked-columns" aria-expanded={choosing} onClick={() => setChoosing(!choosing)}>
            Columns
          </button>
        )}
      </header>
      {choosing && (
        <div class="linked-choose" role="group" aria-label="Columns shown">
          {offered.map((field) => (
            <label key={field.name} class="linked-choice">
              <input type="checkbox" checked={linked.show.includes(field.name)} onChange={() => choose(toggled(linked, field.name))} />
              {heading(field)}
            </label>
          ))}
        </div>
      )}
      {rows === null ? (
        <p class="faint">Reading…</p>
      ) : rows.length === 0 ? (
        <p class="faint linked-none">No row of {called} names this page yet.</p>
      ) : (
        <div class="linked-scroll">
          <Cardable at={640}>
            <table class="linked-table">
              <thead>
                <tr>
                  <th scope="col">Name</th>
                  {shown.map((field) => (
                    <th key={field.name} scope="col" data-column={field.name}>
                      {heading(field)}
                    </th>
                  ))}
                </tr>
              </thead>
              <tbody>
                {rows.map((one) => (
                  <tr key={one.id} data-row={one.id}>
                    <td>
                      <button type="button" class="ghost link linked-open" title={`Open ${knownBy(one, fields)}`} onClick={() => openNamed(row.project, linked.table, one.id, rows)}>
                        {knownBy(one, fields)}
                      </button>
                    </td>
                    {shown.map((field) => (
                      <td key={field.name} data-column={field.name}>
                        <Shown field={field} value={one.data[field.name]} people={[]} />
                      </td>
                    ))}
                  </tr>
                ))}
              </tbody>
            </table>
          </Cardable>
        </div>
      )}
    </section>
  );
}
