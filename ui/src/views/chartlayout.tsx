// A view laid out as a chart (`chart`, as Notion's chart views are): the
// rows the view shows drawn as it says (`chartviews.ts`), along a time where
// its x axis is one, its points coloured by a column with a legend of its
// values, each point saying its row on pointing at it and opening it when
// pressed. What it draws is the view's, kept with it, the reader's draft of
// a view everybody sees until saved for everyone like any change to a view;
// it is changed in the Layout part of the Tools panel (`ChartSettings`),
// where the range each axis is held to is set too, or kept from a box
// dragged over the chart (Keep range, card 879). Its Filter and its search are
// on the chart's own bar, its filter's chips under it, and it offers no Sort
// (card 1060): bars along words are put in an order of the chart's own.
//
// A table small enough to be read whole (`WHOLE`) is drawn from the rows
// the page holds, filtered and searched as the view is. One larger is read
// here a window at a time, as the view has it, the latest by its x axis
// first, and no more than `CHART_MOST` of them: the chart says so where it
// draws fewer than the view shows, and a table layout reads every one.

import { many } from '../util.ts';
import { useEffect, useMemo, useState } from 'preact/hooks';
import { changedChart, choiceFor, chartColumns, CHART_MOST, heldFor, keptRange, latestFirst } from '../chartviews.ts';
import { plotted } from '../charts.ts';
import { worn } from '../clock.ts';
import { coalesce } from '../events.ts';
import { rowsApi } from '../rowsapi.ts';
import type { From } from '../rowsapi.ts';
import type { Row } from '../table.ts';
import { useEvents } from '../ui.tsx';
import { Panels } from './chartbar.tsx';
import { tuneOf } from './laid.tsx';
import type { Views } from './laid.tsx';
import { FindBox } from './viewfind.tsx';
import { useTune } from './viewtune.tsx';

/** What a chart of a large table read: the rows, the latest first, and whether the view shows more than were read. */
interface Read {
  key: string;
  rows: Row[];
  capped: boolean;
}

/** How many rows one window is asked for: what one reading answers at most (`windowed::window::MOST`). */
const WINDOW = 200;

/**
 * The rows of a view too large to read whole, read for its chart a window at a time: the latest by its x axis first,
 * and at most `CHART_MOST`. Read again a little after a row of the table is added, changed or taken away.
 */
function useChartRows(on: boolean, views: Views): Read | null {
  const { project, name } = views.of;
  // What it draws where it says nothing is its first guess, which is read for as what it says is.
  const said = views.view.chart?.x ? views.view.chart : changedChart(views.view.chart, views.heads.fields, {});
  const sorts = latestFirst(said, views.heads.fields);
  // A view the table keeps is read as the reader has it, their draft too; the table's own look holds nothing back.
  const asked = { view: views.view.visibility !== undefined ? views.view.name : null, sort: sorts.length > 0 ? sorts : views.sorts, zone: worn.value.zone, find: views.find || null };
  const key = JSON.stringify([project, name, asked]);
  const [read, setRead] = useState<Read | null>(null);
  const [again, setAgain] = useState(0);
  const bump = useMemo(() => coalesce(() => setAgain((n) => n + 1), 400), []);
  useEvents(
    ['record.created', 'record.updated', 'record.removed'],
    (event) => on && event.data?.project === project && (event.data?.collection ?? event.data?.name) === name && bump(),
    [on, project, name, bump],
  );
  useEffect(() => {
    if (!on) return;
    let gone = false;
    void (async () => {
      const rows: Row[] = [];
      let from: From = { start: true };
      let more = true;
      // A short answer (the daemon looked as far as one answer looks) is read on from where it got to.
      while (rows.length < CHART_MOST) {
        const answer = await rowsApi.window(project, name, { ...asked, from, limit: Math.min(WINDOW, CHART_MOST - rows.length) });
        if (gone) return;
        rows.push(...answer.rows);
        if (!answer.after) {
          more = false;
          break;
        }
        from = { after: answer.after };
      }
      setRead({ key, rows, capped: more });
    })().catch(() => !gone && setRead({ key, rows: [], capped: false }));
    return () => {
      gone = true;
    };
  }, [on, key, again]);
  return read && read.key === key ? read : null;
}

/**
 * The view's rows as a chart. `rows` are those the page holds and the view shows, or nothing where the table is too
 * large to be read whole (`of` rows): then the chart reads its own.
 */
export function ChartLayout({ views, rows, of, what, onOpen }: { views: Views; rows: Row[] | null; of?: number | null; what: string; onOpen: (row: Row) => void }) {
  const read = useChartRows(rows === null, views);
  // Its Filter and its search on its own bar, and no Sort: a chart orders its bars itself (card 1060).
  const tune = useTune(tuneOf(views, rows, null, what), true);
  const drawn = rows ?? read?.rows ?? null;
  const said = views.view.chart ?? null;
  const fields = views.heads.fields;
  const columns = useMemo(() => (drawn ? chartColumns(fields, drawn, said) : null), [drawn, fields.map((field) => `${field.name}:${field.kind}:${field.label_chosen ?? ''}`).join(','), JSON.stringify(said)]);
  const choice = columns ? choiceFor(said, columns) : null;
  const plot = useMemo(() => (columns && choice ? plotted(columns, choice) : null), [columns, JSON.stringify(choice)]);
  if (!drawn || !columns || !choice || !plot) return <div class="empty">Reading the table</div>;
  const capped = rows === null && read?.capped === true;
  // A zoom is kept as the range the view holds its axes to, a change to the view as any made in its settings is.
  const onChart = views.menu.chart?.onChart;
  const several = what === 'record' ? 'rows' : many(what);
  const shown = plot.panels.length > 0 && plot.labels.length > 0;
  return (
    <div class="rows-page chart-layout" data-kind={choice.kind} data-time={plot.time ? '' : undefined}>
      <div class="chart-view">
        {capped && (
          <p class="faint chart-note chart-capped" role="note">
            Drawn from the {CHART_MOST.toLocaleString()} most recent of {(of ?? drawn.length).toLocaleString()} {several}
            {plot.time ? ` by ${plot.axis}` : ''}. Lay this view out as a table to read every one.
          </p>
        )}
        {shown ? (
          <>
            <Panels
              plot={plot}
              kind={choice.kind}
              log={choice.log}
              tall
              legend
              onPick={(at) => drawn[at] && onOpen(drawn[at])}
              held={heldFor(said)}
              onKeep={onChart && ((range) => onChart((was) => changedChart(was, fields, keptRange(range, plot.time === true))))}
              onLog={onChart && ((on) => onChart((was) => changedChart(was, fields, { log: on })))}
              more={
                <>
                  {tune.buttons}
                  <FindBox key={views.at} typed={views.find} onTyped={views.seek} what={what} />
                </>
              }
              under={tune.chips}
            />
          </>
        ) : (
          <p class="faint chart-none">
            {plot.labels.length === 0 ? `There are no ${several} to draw.` : 'Nothing of these rows is a number to draw. Choose what goes up the y axis, or count the rows, in the Layout of this view.'}
          </p>
        )}
      </div>
    </div>
  );
}
