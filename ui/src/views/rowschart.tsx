// A project's table as a chart, in the Chart tab of the Tools panel beside
// it (`tabletools.tsx`): the rows its view shows, filtered as the view is
// filtered and in the order it is sorted in, each column it
// shows a column of the chart (`rowcharts.ts`). Drawn again as the rows
// are read again, so a row changed beside it is a bar changed.
//
// Its rows may be held to those added in the last 7, 30 or 90 days, kept
// with the chart in the reader's browser; a field naming records or
// somebody is counted by what each is called, and a list by each of its
// values. Counted, each value's rows and its share of all of them are read
// as a table with a bar for the share, or drawn as a chart: a board's
// insights, by label, kind or status (card 946), and any table's alike.

import { many } from '../util.ts';
import { useMemo, useState } from 'preact/hooks';
import { keepChart, keptChart } from '../charts.ts';
import { filtered, readerNow } from '../filtering.ts';
import type { FilterPart } from '../filtering.ts';
import { rowColumns } from '../rowcharts.ts';
import type { Say } from '../rowcharts.ts';
import { WHOLE } from '../rowsread.ts';
import { REACHES } from '../stamps.ts';
import { sorted } from '../table.ts';
import type { Field, Row, Sort } from '../table.ts';
import type { Person } from './table.tsx';
import { ChartView } from './chartview.tsx';
import { accounts, namer } from './stamped.tsx';
import type { Views } from './laid.tsx';

/** How far back the rows a chart counts were added, by the reaches a view's filter has (`stamps.ts`): all of them, or those of the last 7, 30 or 90 days. */
const SPANS: { word: string; says: string }[] = [{ word: '', says: 'All time' }, ...['week', 'month', 'quarter'].map((word) => ({ word, says: `Last ${Math.round(REACHES.find((one) => one.word === word)!.ms / 86_400_000)} days` }))];

/** What a chart of rows is drawn from, where the page has its view's parts as they are. */
export interface Charted {
  /** The columns the view shows, and every field a filter and sort may name. */
  fields: Field[];
  every: Field[];
  filter: FilterPart[];
  sorts: Sort[];
  /** What the chart is kept by in the reader's browser. */
  keyed: string;
  /** What a thing a field names is called; somebody by name, as their cell says them (`stamped.tsx` `namer`), of `people` and the accounts. */
  say?: Say;
  people?: Person[];
  /** The field its rows are counted by until the reader chooses another: a board's columns. */
  by?: string;
}

/** A table's view as a chart. */
export function RowsChart({ views, rows, what, say, people }: { views: Views; rows: Row[] | null; what: string; say?: Say; people?: Person[] }) {
  const fields = views.heads.fields.filter((field) => !views.hides.includes(field.name) && !field.stamp);
  return <ChartOfRows of={{ fields, every: views.fields, filter: views.filter, sorts: views.sorts, keyed: `client.chart.table:${views.of.project}/${views.of.name}/${views.view.name}`, say, people }} rows={rows} what={what} sorting={views.heads.fields} />;
}

/** Rows as a chart, held to how long ago they were added where the reader says. */
export function ChartOfRows({ of, rows, what, sorting = of.every, tableFirst = false }: { of: Charted; rows: Row[] | null; what: string; sorting?: Field[]; tableFirst?: boolean }) {
  const [span, setSpan] = useState(() => keptChart(of.keyed).since ?? '');
  const reach = REACHES.find((one) => one.word === span);
  const who = namer(of.people ?? []);
  const say: Say | undefined = of.say && ((field, thing) => (of.fields.find((one) => one.name === field)?.kind === 'actor' ? who(thing) : of.say!(field, thing)));
  const columns = useMemo(() => {
    if (!rows) return null;
    const since = reach ? readerNow().now - reach.ms : null;
    const held = filtered(rows, of.filter, of.every, readerNow()).filter((row) => since === null || row.created >= since);
    return rowColumns(of.fields, sorted(held, sorting, of.sorts), say);
  }, [rows, JSON.stringify(of.filter), of.every, of.fields.map((field) => field.name).join(','), JSON.stringify(of.sorts), span, of.say, accounts.value]);
  const by = columns?.find((one) => one.field !== undefined && one.field === of.by)?.name;
  if (!columns) return <p class="faint">A chart is drawn of a table of {WHOLE.toLocaleString()} {many(what)} or fewer, every one of which is read; this one has more, or is still being read.</p>;
  const since = (
    <label class="chart-pick">
      <span class="faint">Added</span>
      <select
        value={span}
        onChange={(event) => {
          const word = (event.currentTarget as HTMLSelectElement).value;
          setSpan(word);
          keepChart(of.keyed, { since: word });
        }}
      >
        {SPANS.map((one) => (
          <option key={one.word} value={one.word}>
            {one.says}
          </option>
        ))}
      </select>
    </label>
  );
  return (
    <section class="table-tools-part" aria-label="Chart">
      <ChartView columns={columns} keyed={of.keyed} what={what} more={since} tableFirst={tableFirst} first={by ? { x: by, count: true } : undefined} />
    </section>
  );
}
