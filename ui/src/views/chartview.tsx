// A table seen as a chart, with what the reader draws it by: the kind of
// chart, the column along the x axis, the columns drawn, whether its rows
// are counted, and a log scale; the same in full screen, changed there in
// place. What is chosen is the reader's, kept in their browser by the
// table (`charts.ts`), and written nowhere: the table is as it was for
// whoever else reads it, and for whoever wrote it.
//
// `WrittenTable` is a table written in somebody's words (`prosetable.tsx`,
// and in a document being written where it is drawn as read, `write/drawn.ts`): a
// Chart button shows on pointing at it, and the chart takes its place, a
// press from the table again. `ChartView` alone is a project's table's
// chart, in its Tools panel beside it (`tabletools.tsx`). Counted, what is
// counted may be read as a table instead, each value with a bar for its
// share of every row (`counttable.tsx`, card 946).

import type { ComponentChildren } from 'preact';
import { useMemo, useState } from 'preact/hooks';
import { KINDS, MOST_SERIES, chartKey, choiceOf, columnsOf, countable, drawnFrom, keepChart, keptChart, placeable, plotted, unplaced } from '../charts.ts';
import type { Choice, Column, Kept } from '../charts.ts';
import { classes, many } from '../util.ts';
import { Panels } from './chartbar.tsx';
import { colourOf } from './chartmarks.tsx';
import { CountTable } from './counttable.tsx';
import { FullBox, FullButton, useFullScreen } from './fullscreen.tsx';

/** A table's chart and what it is drawn by; `more` is what the page draws it by beside, `tableFirst` whether what is counted is read as a table until the reader says otherwise, `first` what it is drawn by until then. */
export function ChartView({ columns, keyed, what = 'table', more, tableFirst = false, first }: { columns: Column[]; keyed: string; what?: string; more?: ComponentChildren; tableFirst?: boolean; first?: Partial<Choice> }) {
  const [kept, setKept] = useState<Kept>(() => keptChart(keyed));
  // What the page would have it drawn by first, under whatever the reader chose.
  const choice = choiceOf({ ...first, ...kept }, columns);
  const tabled = kept.table ?? tableFirst;
  const showTable = (on: boolean) => {
    setKept((now) => ({ ...now, table: on }));
    keepChart(keyed, { table: on });
  };
  const full = useFullScreen();
  const change = (next: Partial<Choice>) => {
    const was = { ...choice, ...next };
    setKept((now) => ({ ...now, ...was }));
    keepChart(keyed, was);
  };
  const plot = useMemo(() => plotted(columns, choice), [columns, choice.kind, choice.x, choice.series.join('\u0001'), choice.count]);
  const from = drawnFrom(columns, choice);
  const offered = from.filter((one) => one.numeric && one.name !== choice.x);
  const x = columns.find((one) => one.name === choice.x);
  // Points are placed by a number or a time along, and a number up.
  const canScatter = columns.some((one) => one.numeric) && columns.filter(placeable).length >= 2;
  const away = choice.log && choice.kind !== 'stacked' ? unplaced(plot) : 0;
  const drawn = plot.panels.length > 0 && plot.labels.length > 0;
  // What is counted is read as a table where the reader says so: there is no kind of chart, nor series, nor scale to it.
  const counting = choice.count && countable(x);
  const asTable = counting && tabled;
  const shownAs = counting && (
    <div class="chart-kinds" role="radiogroup" aria-label="Shown as">
      {[false, true].map((table) => (
        <button key={String(table)} type="button" role="radio" class="ghost chart-kind" aria-checked={asTable === table} onClick={() => showTable(table)}>
          {table ? 'Table' : 'Chart'}
        </button>
      ))}
    </div>
  );
  return (
    <FullBox full={full} class="chart-full">
      <div class="chart-view" data-kind={asTable ? 'table' : choice.kind}>
        <div class="chart-controls" role="group" aria-label="How the chart is drawn">
          {more}
          {shownAs}
          {!asTable && <div class="chart-kinds" role="radiogroup" aria-label="Kind of chart">
            {KINDS.map((one) => (
              <button
                key={one.id}
                type="button"
                role="radio"
                class="ghost chart-kind"
                aria-checked={choice.kind === one.id}
                disabled={one.id === 'scatter' && !canScatter}
                title={one.id === 'scatter' && !canScatter ? 'A scatter places points by two columns of numbers, or a date and a number, and this table has fewer' : undefined}
                onClick={() => change({ kind: one.id })}
              >
                {one.name}
              </button>
            ))}
          </div>}
          <label class="chart-pick">
            <span class="faint">{asTable ? 'By' : 'X axis'}</span>
            <select value={choice.x} onChange={(event) => change({ x: (event.currentTarget as HTMLSelectElement).value, series: [] })}>
              {columns
                .filter((one) => choice.kind !== 'scatter' || placeable(one))
                .map((one) => (
                  <option key={one.name} value={one.name}>
                    {one.name}
                  </option>
                ))}
            </select>
          </label>
          {countable(x) && (
            <label class="chart-check">
              <input type="checkbox" checked={choice.count} onChange={(event) => change({ count: (event.currentTarget as HTMLInputElement).checked, series: [] })} />
              Count {what === 'table' ? 'rows' : many(what)}
            </label>
          )}
          {!asTable && <label class="chart-check" title={choice.kind === 'stacked' ? 'Stacked bars are drawn on a scale that starts at nothing' : 'Each ruling ten times the one under it, for values far apart'}>
            <input type="checkbox" checked={choice.log && choice.kind !== 'stacked'} disabled={choice.kind === 'stacked'} onChange={(event) => change({ log: (event.currentTarget as HTMLInputElement).checked })} />
            Log scale
          </label>}
          <span class="grow" />
          {!full.on && <FullButton full={full} class="ghost chart-full-enter" />}
        </div>
        {asTable ? (
          <CountTable columns={from} what={what} />
        ) : offered.length > 0 && (
          <div class="chart-series" role="group" aria-label="Series drawn">
            <span class="faint" aria-hidden="true">
              Series
            </span>
            {offered.map((one) => {
              const on = choice.series.includes(one.name);
              const most = !on && choice.series.length >= MOST_SERIES;
              return (
                <button
                  key={one.name}
                  type="button"
                  class="ghost chart-chip"
                  aria-pressed={on}
                  disabled={most}
                  title={most ? `At most ${MOST_SERIES} series are drawn at once, each its own colour` : on ? `Leave ${one.name} out` : `Draw ${one.name}`}
                  onClick={() => {
                    const series = on ? choice.series.filter((name) => name !== one.name) : [...choice.series, one.name];
                    if (series.length > 0) change({ series });
                  }}
                >
                  <span class="chart-key" style={on ? colourOf(plot.panels.flatMap((panel) => panel.series).find((each) => each.name === one.name)?.slot ?? 0) : undefined} aria-hidden="true" />
                  {one.name}
                </button>
              );
            })}
          </div>
        )}
        {asTable ? null : drawn ? (
          <>
            <Panels plot={plot} kind={choice.kind} log={choice.log} tall={full.on} legend={offered.length === 0} full={full} onLog={choice.kind === 'stacked' ? undefined : (on) => change({ log: on })} />
          </>
        ) : (
          <p class="faint chart-none">{plot.labels.length === 0 ? `There are no ${what === 'table' ? 'rows' : many(what)} to draw.` : 'No column of this table is numbers to draw. Count its rows by a column of words, or choose another x axis.'}</p>
        )}
        {!asTable && away > 0 && (
          <p class="faint chart-note">
            {away === 1 ? 'One value' : `${away} values`} of nothing or less {away === 1 ? 'is' : 'are'} not drawn on a log scale.
          </p>
        )}
      </div>
    </FullBox>
  );
}

/** A table written in somebody's words, by its headings and its cells as said, with a Chart button where it has numbers to draw. */
export function WrittenTable({ head, rows, children }: { head: string[]; rows: string[][]; children?: ComponentChildren }) {
  const keyed = chartKey(head);
  const columns = useMemo(() => columnsOf(head, rows), [head.join('\u0001'), rows.map((row) => row.join('\u0001')).join('\u0002')]);
  const [shown, setShown] = useState(() => keptChart(keyed).shown === true);
  const show = (on: boolean) => {
    setShown(on);
    keepChart(keyed, { shown: on });
  };
  const numbers = rows.length > 0 && columns.some((one) => one.numeric);
  if (!numbers) return <>{children}</>;
  // The way back to the table stands where the way to the chart stood, at the same top right, and stays in sight.
  if (shown) {
    return (
      <div class="table-charted" data-shown="chart">
        <ChartView columns={columns} keyed={keyed} />
        <button type="button" class="ghost chart-toggle" title="See this table as it was written" onClick={() => show(false)}>
          <svg width="14" height="14" viewBox="0 0 14 14" aria-hidden="true">
            <path d="M2 2.5h10v9H2zM2 5.5h10M2 8.5h10M6 5.5v6" fill="none" stroke="currentColor" stroke-width="1.4" stroke-linejoin="round" />
          </svg>
          Table
        </button>
      </div>
    );
  }
  return (
    <div class={classes('table-charted', !children && 'table-charted-under')} data-shown="table">
      {children}
      <button type="button" class="ghost chart-toggle" title="See this table as a chart: only you see it so, in this browser" onClick={() => show(true)}>
        <svg width="14" height="14" viewBox="0 0 14 14" aria-hidden="true">
          <path d="M2 12.5h10.5M3.5 10V6.5M7 10V3M10.5 10V5" fill="none" stroke="currentColor" stroke-width="1.6" stroke-linecap="round" />
        </svg>
        Chart
      </button>
    </div>
  );
}
