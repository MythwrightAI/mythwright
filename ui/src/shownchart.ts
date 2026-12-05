// A relation shown on the rows it names as a small chart (card 886; the
// owner, 2026-12-03, wanting a build's resource usage as a graph in its
// Build times row): the rows that name a row, drawn in its drawer as a
// view's chart draws (`views/charted.tsx`), along one column of their table
// and up one or more of its numbers, chosen from the relation's column menu
// (`shown_chart` of the field, `typed::charted::Chart`). Plain functions with
// cases (`shownchart.test.ts`); `views/shownchart.tsx` draws and asks.

import type { Panel, Plotted } from './charts.ts';
import type { ChartSaid, Field } from './table.ts';

/** The kinds a small chart of named rows is drawn as, in the order the menu offers them. */
export const SHOWN_KINDS: { id: 'lines' | 'scatter' | 'bars'; name: string }[] = [
  { id: 'lines', name: 'Lines' },
  { id: 'scatter', name: 'Points' },
  { id: 'bars', name: 'Bars' },
];

/** How many numbers a small chart draws up at first, each a panel of its own. */
const FIRST_UP = 4;

/** What the rows of a table may be drawn along and up, of its fields, the relation itself and what names records left out. */
export function shownOffers(fields: Field[], relation: string): { along: Field[]; up: Field[] } {
  const own = fields.filter((field) => !field.stamp && field.name !== relation && field.kind !== 'record' && field.kind !== 'records' && field.kind !== 'button');
  return {
    along: own.filter((field) => field.kind === 'number' || field.kind === 'date' || field.kind === 'text' || field.kind === 'choice'),
    up: own.filter((field) => field.kind === 'number'),
  };
}

/**
 * The first guess of a small chart of the rows that name a row: lines along the first number (seconds into a build) or,
 * where there is none to spare, a day, and up the numbers after it (CPU, memory); nothing where there is no number to
 * draw up.
 */
export function shownGuess(fields: Field[], relation: string): ChartSaid | null {
  const { along, up } = shownOffers(fields, relation);
  const date = along.find((field) => field.kind === 'date');
  const x = up.length > 1 ? up[0] : (date ?? along.find((field) => field.kind !== 'number'));
  const y = up.filter((field) => field !== x).slice(0, FIRST_UP);
  if (!x || y.length === 0) return null;
  return { kind: 'lines', x: x.name, y: y.map((field) => field.name) };
}

/**
 * A chart's panels set apart, a column each: the numbers of a table say no unit, so CPU and memory drawn up one axis
 * would be read on one scale, which the dataviz rules forbid (one y axis to a chart). A column coloured by another is
 * still one panel, its parts together.
 */
export function apart(plot: Plotted): Plotted {
  const panels: Panel[] = [];
  for (const panel of plot.panels) {
    for (const one of panel.series) {
      const of = one.of ?? one.name;
      const there = panels.find((each) => (each.series[0]?.of ?? each.series[0]?.name) === of);
      if (there) there.series.push(one);
      else panels.push({ unit: panel.unit, series: [one] });
    }
  }
  return { ...plot, panels };
}
