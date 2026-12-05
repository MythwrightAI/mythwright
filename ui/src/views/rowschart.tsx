// A project's table as a chart, in the Chart tab of the Tools panel beside
// it (`tabletools.tsx`): the rows its view shows, filtered as the view is
// filtered and in the order it is sorted in, each column it
// shows a column of the chart (`rowcharts.ts`). Drawn again as the rows
// are read again, so a row changed beside it is a bar changed.

import { many } from '../util.ts';
import { useMemo } from 'preact/hooks';
import { filtered, readerNow } from '../filtering.ts';
import { rowColumns } from '../rowcharts.ts';
import { WHOLE } from '../rowsread.ts';
import { sorted } from '../table.ts';
import type { Row } from '../table.ts';
import { ChartView } from './chartview.tsx';
import type { Views } from './laid.tsx';

export function RowsChart({ views, rows, what }: { views: Views; rows: Row[] | null; what: string }) {
  const fields = views.heads.fields.filter((field) => !views.hides.includes(field.name) && !field.stamp);
  const columns = useMemo(() => {
    if (!rows) return null;
    const held = filtered(rows, views.filter, views.fields, readerNow());
    return rowColumns(fields, sorted(held, views.heads.fields, views.sorts));
  }, [rows, JSON.stringify(views.filter), views.fields, fields.map((field) => field.name).join(','), JSON.stringify(views.sorts)]);
  if (!columns) return <p class="faint">A chart is drawn of a table of {WHOLE.toLocaleString()} {many(what)} or fewer, every one of which is read; this one has more, or is still being read.</p>;
  return (
    <section class="table-tools-part" aria-label="Chart">
      <ChartView columns={columns} keyed={`client.chart.table:${views.of.project}/${views.of.name}/${views.view.name}`} what={what} />
    </section>
  );
}
