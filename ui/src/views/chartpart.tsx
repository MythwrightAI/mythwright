// What a view laid out as a chart draws, chosen under its layout in the
// Layout part of the Tools panel (`layouts.tsx`) as Notion's chart view
// is set up: the kind of chart, what goes along the x axis (and where that
// is a date, which text says the time of day on it), what goes up the y
// axis or that its rows are counted, what colours its points, and a log
// scale, and of bars along words their order (by the axis, or by value high
// to low: card 1060, where a chart is no longer sorted as a view is). Each change is a change to the view (`changedChart`): the
// reader's draft of a view everybody sees until saved for everyone, saved
// at once for one's own; and the range each axis is held to, so that the
// view opens zoomed (card 879). Nothing is decided here.

import { chartOffers, changedChart, choiceFor, offerColumns } from '../chartviews.ts';
import { countable, KINDS, MOST_SERIES } from '../charts.ts';
import { heading } from '../table.ts';
import type { ChartSaid, Field } from '../table.ts';

/** What the settings are drawn from: every column of the table, what the view draws now, and what changes it. */
export interface ChartOf {
  fields: Field[];
  said: ChartSaid | null;
  onChart: (change: (was: ChartSaid | null | undefined) => ChartSaid) => void;
}

/** A select of fields, with a line for none where `none` says what it is called. */
function FieldSelect({ label, value, fields, none, onPick }: { label: string; value: string | null; fields: Field[]; none?: string; onPick: (name: string | null) => void }) {
  return (
    <label class="layout-option chart-option">
      <span class="grow">{label}</span>
      <select aria-label={label} value={value ?? ''} onChange={(event) => onPick(event.currentTarget.value || null)}>
        {none !== undefined && <option value="">{none}</option>}
        {fields.map((field) => (
          <option key={field.name} value={field.name}>
            {heading(field)}
          </option>
        ))}
      </select>
    </label>
  );
}

export function ChartSettings({ fields, said, onChart }: ChartOf) {
  const columns = offerColumns(fields, said);
  const choice = choiceFor(said, columns);
  const now = changedChart(said, fields, {});
  const offers = chartOffers(fields);
  const change = (part: Partial<ChartSaid>) => onChart((was) => changedChart(was, fields, part));
  const x = fields.find((field) => field.name === now.x);
  const xColumn = columns.find((one) => one.field === now.x);
  const y = now.y ?? [];
  return (
    <div class="chart-settings" role="group" aria-label="Chart">
      <div class="layout-heading">Chart</div>
      <div class="chart-kinds" role="radiogroup" aria-label="Kind of chart">
        {KINDS.map((one) => (
          <button key={one.id} type="button" role="radio" class="ghost chart-kind" aria-checked={choice.kind === one.id} onClick={() => change({ kind: one.id })}>
            {one.name}
          </button>
        ))}
      </div>
      <FieldSelect label="X axis" value={now.x ?? null} fields={offers.x} onPick={(name) => name && change({ x: name })} />
      {/* A day is read with the time of day written beside it in a column of its own, the two one time. */}
      {x?.kind === 'date' && offers.time.length > 0 && <FieldSelect label="Time of day" value={now.time ?? null} fields={offers.time} none="None: the day alone" onPick={(name) => change({ time: name })} />}
      {countable(xColumn) && (
        <label class="layout-option chart-option">
          <span class="grow">Count {xColumn?.name ? `by ${xColumn.name}` : 'rows'}</span>
          <input type="checkbox" role="switch" class="switch" aria-label="Count rows" checked={choice.count} onChange={(event) => change({ count: event.currentTarget.checked })} />
        </label>
      )}
      {!choice.count && offers.y.length > 0 && (
        <div class="chart-series chart-ys" role="group" aria-label="Y axis">
          <span class="faint">Y axis</span>
          {offers.y.map((field) => {
            const on = y.includes(field.name);
            const most = !on && y.length >= MOST_SERIES;
            return (
              <button
                key={field.name}
                type="button"
                class="ghost chart-chip"
                aria-pressed={on}
                disabled={most || (on && y.length === 1)}
                title={most ? `At most ${MOST_SERIES} columns are drawn at once` : on ? `Leave ${heading(field)} out` : `Draw ${heading(field)}`}
                onClick={() => change({ y: on ? y.filter((name) => name !== field.name) : [...y, field.name] })}
              >
                {heading(field)}
              </button>
            );
          })}
        </div>
      )}
      {!choice.count && <FieldSelect label="Colour by" value={now.colour ?? null} fields={offers.colour.filter((field) => field.name !== now.x)} none="None" onPick={(name) => change({ colour: name })} />}
      {(choice.kind === 'bars' || choice.kind === 'stacked') && (
        // A chart is not sorted as a view is (card 1060): bars along words are put in an order of their own.
        <div class="layout-option chart-option" role="radiogroup" aria-label="Bars in order">
          <span class="grow">Bars in order</span>
          <span class="chart-kinds">
            {(['axis', 'value'] as const).map((order) => (
              <button key={order} type="button" role="radio" class="ghost chart-kind" aria-checked={(choice.order ?? 'axis') === order} title={order === 'axis' ? `As ${xColumn?.name ?? 'the x axis'} has them` : 'The highest first'} onClick={() => change({ order })}>
                {order === 'axis' ? 'Axis' : 'Value, high to low'}
              </button>
            ))}
          </span>
        </div>
      )}
      <label class="layout-option chart-option" title={choice.kind === 'stacked' ? 'Stacked bars are drawn on a scale that starts at nothing' : 'Each ruling ten times the one under it, for values far apart'}>
        <span class="grow">Log scale</span>
        <input type="checkbox" role="switch" class="switch" aria-label="Log scale" disabled={choice.kind === 'stacked'} checked={choice.log && choice.kind !== 'stacked'} onChange={(event) => change({ log: event.currentTarget.checked })} />
      </label>
      <Ranges said={now} x={x} placed={choice.kind === 'lines' || choice.kind === 'scatter'} change={change} />
    </div>
  );
}

/** One end of a range as its field holds it: a number as written, a time as its field writes one. */
const endIn = (value: number | string | null | undefined, kind: 'number' | 'date' | 'datetime-local') => (value === null || value === undefined ? '' : kind === 'date' ? String(value).slice(0, 10) : String(value).replace(' ', 'T'));

/**
 * The range each axis is held to (card 879): y from and to, and of an x axis that places its points (lines and points
 * along numbers or a time) x from and to, each end left empty where the rows take it. A field is kept as it is left
 * or Enter is pressed in it, so that typing a number is no change at each figure; Auto lets both axes go.
 */
function Ranges({ said, x, placed, change }: { said: ChartSaid; x: Field | undefined; placed: boolean; change: (part: Partial<ChartSaid>) => void }) {
  const timed = said.x === 'created' || said.x === 'edited' || x?.kind === 'date';
  const xKind = !placed ? null : timed ? (said.time || said.x === 'created' || said.x === 'edited' ? 'datetime-local' : 'date') : x?.kind === 'number' ? 'number' : null;
  const held = ['y_from', 'y_to', 'x_from', 'x_to'].some((key) => said[key as keyof ChartSaid] !== undefined);
  const end = (key: 'y_from' | 'y_to' | 'x_from' | 'x_to', kind: 'number' | 'date' | 'datetime-local', label: string) => (
    <input
      key={`${key}:${String(said[key] ?? '')}`}
      type={kind}
      class="chart-end"
      aria-label={label}
      placeholder="Auto"
      step={kind === 'number' ? 'any' : undefined}
      defaultValue={endIn(said[key], kind)}
      onInput={(event) => {
        const text = event.currentTarget.value.trim();
        const value = text === '' ? null : kind === 'number' ? Number(text) : text;
        if (value === null || (typeof value === 'number' ? Number.isFinite(value) : true)) change({ [key]: value });
      }}
    />
  );
  return (
    <div class="chart-ranges" role="group" aria-label="Range">
      <div class="chart-range-head">
        <span class="faint">Range</span>
        <span class="grow" />
        {held && (
          <button type="button" class="ghost chart-auto" title="Draw each axis over what its rows reach again" onClick={() => change({ y_from: null, y_to: null, x_from: null, x_to: null })}>
            Auto
          </button>
        )}
      </div>
      <div class="chart-range">
        <span>Y from</span>
        {end('y_from', 'number', 'Y from')}
        <span class="faint">to</span>
        {end('y_to', 'number', 'Y to')}
      </div>
      {xKind && (
        <div class="chart-range">
          <span>X from</span>
          {end('x_from', xKind, 'X from')}
          <span class="faint">to</span>
          {end('x_to', xKind, 'X to')}
        </div>
      )}
    </div>
  );
}
