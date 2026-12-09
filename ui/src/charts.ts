// A table drawn as a chart: what its cells say as numbers, which of its
// columns are numbers, the reader's choice of how it is drawn, and the
// series, panels and scales that choice comes to. Plain functions with
// cases (`charts.test.ts`); `views/charted.tsx` draws what they say.
//
// A table is anybody's (a Markdown table in a document, a topic, a comment
// or a message, written by a person or an agent) or a project's rows
// (`rowcharts.ts`): both come here as columns of cells as they are said.
// Nothing is written into the text: how a reader draws a table is theirs,
// kept in their browser by the table (`chartKey`).
//
// A cell is a number as people write one: `179,632`, `0.52%`, `958 ms`,
// `1,303 / s`, `$12.50`, `1.2k`. A column is numbers where every cell that
// says something is one, in one unit or in units of one kind (`ms` and `s`,
// `MB` and `GB`, which are brought to the one most of its cells use).
// Columns in different units are drawn as small charts side by side, a
// panel each, never one chart with two scales.
//
// A column of days, or of days with the time of day (`charttime.ts`), is
// placed by its time where points and lines are drawn, on an axis ruled in
// hours, days, weeks or months; and a chart's points may be coloured by
// the values of a column of words, a series of each (`colour`).

import { momentSaid } from './charttime.ts';

/** How a table is drawn: bars side by side, lines, points, or bars stacked. */
export type Kind = 'bars' | 'lines' | 'scatter' | 'stacked';

export const KINDS: { id: Kind; name: string }[] = [
  { id: 'bars', name: 'Bars' },
  { id: 'lines', name: 'Lines' },
  { id: 'scatter', name: 'Scatter' },
  { id: 'stacked', name: 'Stacked' },
];

/** How many series one chart draws: each its own colour of the palette, in a fixed order, never a colour twice. */
export const MOST_SERIES = 8;

/** A cell read as a number: its value, and the unit written with it (`''` where none). */
export interface Read {
  value: number;
  unit: string;
}

/** A column of a table: its cells as said, and as numbers where it is a column of numbers. */
export interface Column {
  name: string;
  texts: string[];
  /** Each cell in the column's unit; `null` where it says nothing, or is no number. */
  values: (number | null)[];
  numeric: boolean;
  unit: string;
  /** What a project's field holds (`rowcharts.ts`): a choice's cells are counted, a date's are in order, a list's each of its values. */
  kind?: 'choice' | 'date' | 'text' | 'number' | 'list';
  /** Of rows counted, the column that says each one's share of every row: drawn only where it is chosen. */
  share?: boolean;
  /** Of a list (a card's labels), each cell's values: counted, a row is counted under each it holds (card 946). */
  lists?: string[][];
  /** A choice's values, in the order its table declares them, so that each is a bar even where nothing has chosen it. */
  order?: string[];
  /** Of a choice, the colour each of its values is drawn in, by the value, where one is said (`hues.ts`): a chart coloured by it draws each in its own. */
  hues?: Record<string, string>;
  /** Of a choice, what each of its values says of itself (its longer name and what it means) and its longer name, by the value, where said (`described.ts`): the legend says them. */
  about?: Record<string, string>;
  labels?: Record<string, string>;
  /** Of a column of days, or days with the time of day: each cell's time (`charttime.ts`), which places it along a time axis. */
  times?: (number | null)[];
  /** Its times say the time of day, not the day alone. */
  clocked?: boolean;
  /** The field of a project's table it is, by name, where it is one (`rowcharts.ts`). */
  field?: string;
  /** It is what a row is known by: what a point says first on pointing at it. */
  title?: boolean;
}

/** What says nothing in a cell: empty, a dash, or not applicable. */
const BLANK = /^(?:|[-–—?]|n\/?a|none|null|tbd)$/i;

/** A number as written: a sign, a currency, digits grouped by commas or not, a fraction, and what follows. */
const NUMBER = /^([-+]?)([$€£¥]?)((?:\d{1,3}(?:,\d{3})+|\d+)(?:\.\d+)?|\.\d+)(.*)$/;

/** A multiple written straight after the digits: `1.2k`, `3M`. */
const MULTIPLE = /^([kKM])(?![A-Za-z])/;
const MULTIPLES: Record<string, number> = { k: 1e3, K: 1e3, M: 1e6 };

/** Units of one kind, each by how many of the smallest it is: a column in `ms` and `s` is one column of times. */
const FAMILIES: Record<string, number>[] = [
  { ns: 1e-9, µs: 1e-6, us: 1e-6, ms: 1e-3, s: 1, sec: 1, secs: 1, min: 60, mins: 60, h: 3600, hr: 3600, hrs: 3600 },
  { B: 1, kB: 1e3, KB: 1e3, MB: 1e6, GB: 1e9, TB: 1e12, KiB: 1024, MiB: 1024 ** 2, GiB: 1024 ** 3, TiB: 1024 ** 4 },
];

/** Whether a cell says nothing. */
export function blank(text: string): boolean {
  return BLANK.test(text.trim());
}

/** A unit as compared: `/s` and `/ s` are one. */
function unitKey(unit: string): string {
  return unit.replace(/\s*\/\s*/g, '/').replace(/\s+/g, ' ').trim();
}

/** A cell as a number with its unit, a range as its middle (`10–20` is 15), or nothing where it is no number (`2026-11-30`, `v1.2`, `three`). */
export function numberOf(text: string): Read | null {
  // A range of two numbers is its middle (`20–100 µs`, `~80–150 ms`, `5 to 10 GB`), its unit the one said: by an en or em
  // dash, a hyphen with room either side, or `to`. A hyphen between digits alone is a date or a version, never a range.
  const ranged = /^\s*[~≈]?\s*(.+?)\s*(?:[–—]|\s-\s|\sto\s)\s*(.+?)\s*$/.exec(text);
  if (ranged) {
    const high = single(ranged[2]!);
    const low = high && single(/^[-+]?[$€£¥]?[\d.,]+[kKM]?$/.test(ranged[1]!.trim()) ? `${ranged[1]!.trim()}${high.unit ? ` ${high.unit}` : ''}` : ranged[1]!);
    if (low && high && unitKey(low.unit) === unitKey(high.unit)) return { value: (low.value + high.value) / 2, unit: high.unit };
  }
  return single(text);
}

/** One number as written, with its unit. */
function single(text: string): Read | null {
  const said = text
    .trim()
    .replace(/^[~≈]\s*/, '')
    .replace(/−/g, '-')
    .replace(/(\d)[   ](?=\d{3}\b)/g, '$1');
  const found = NUMBER.exec(said);
  if (!found) return null;
  const [, sign, currency, digits, after] = found as unknown as [string, string, string, string, string];
  let value = Number(digits.replace(/,/g, ''));
  let rest = after;
  const multiple = MULTIPLE.exec(rest);
  if (multiple) {
    value *= MULTIPLES[multiple[1]!]!;
    rest = rest.slice(1);
  }
  rest = rest.trim();
  // Words that go on, or another number, make it no number: a range, a date, a version, a sentence.
  if (/\d/.test(rest) || rest.length > 14 || /^[.,]/.test(rest)) return null;
  if (sign === '-') value = -value;
  if (!Number.isFinite(value)) return null;
  const unit = currency ? (rest ? `${currency} ${rest}` : currency) : rest.replace(/\s+/g, ' ');
  return { value, unit };
}

/** The unit a column's heading says its numbers are in: `Latency (ms)`, `Size [MB]`, `Dropped %`. */
export function headingUnit(heading: string): string {
  const bracketed = /[([]\s*([^)\]]{1,12}?)\s*[)\]]\s*$/.exec(heading);
  if (bracketed) return bracketed[1]!;
  return /(?:^|\s)%$/.test(heading.trim()) ? '%' : '';
}

/** The family a unit is of, and how many of its smallest the unit is. */
function familyOf(unit: string): { family: number; size: number } | null {
  const at = FAMILIES.findIndex((family) => unit in family);
  return at < 0 ? null : { family: at, size: FAMILIES[at]![unit]! };
}

/** A column of cells as said: numbers where every cell that says something is one, in one unit or one kind of unit. */
export function columnOf(name: string, texts: string[]): Column {
  const reads = texts.map((text) => (blank(text) ? undefined : numberOf(text)));
  const said = reads.filter((read) => read !== undefined);
  const none = { name, texts, values: texts.map(() => null), numeric: false, unit: '' };
  if (said.length === 0 || said.some((read) => read === null)) return none;
  const numbers = said as Read[];
  const units = new Map<string, { unit: string; count: number }>();
  for (const { unit } of numbers) {
    if (!unit) continue;
    const key = unitKey(unit);
    const had = units.get(key);
    units.set(key, { unit: had?.unit ?? unit, count: (had?.count ?? 0) + 1 });
  }
  const values = reads.map((read) => (read ? read.value : null));
  if (units.size === 0) return { name, texts, values, numeric: true, unit: headingUnit(name) };
  const most = [...units.values()].sort((a, b) => b.count - a.count)[0]!;
  if (units.size === 1) return { name, texts, values, numeric: true, unit: most.unit };
  // Units of one kind are brought to the one most cells use; units of different kinds are words, not one measure.
  const to = familyOf(most.unit);
  const all = [...units.values()].map(({ unit }) => familyOf(unit));
  if (!to || all.some((one) => one === null || one.family !== to.family)) return none;
  const brought = reads.map((read) => (read ? (read.unit ? (read.value * familyOf(read.unit)!.size) / to.size : read.value) : null));
  return { name, texts, values: brought, numeric: true, unit: most.unit };
}

/** A table's columns, from its headings and its rows of cells as said. */
export function columnsOf(head: string[], rows: string[][]): Column[] {
  return head.map((name, at) => columnOf(name || `Column ${at + 1}`, rows.map((row) => (row[at] ?? '').trim())));
}

/** What a reader chose of how a table is drawn, by its columns' names. */
export interface Choice {
  kind: Kind;
  x: string;
  series: string[];
  log: boolean;
  /** Its rows counted by the value of the x axis, a bar for each value. */
  count: boolean;
  /** The column of words whose values colour its points, a series of each; nothing where none does. */
  colour?: string | null;
  /** Bars along words in the order of their value, the highest first (card 1060); else as the x axis has its places. */
  order?: 'axis' | 'value';
}

/** How many values of the column a chart's points are coloured by have a colour of their own: past that, the rest are one, Other. */
export const MOST_COLOURS = 7;

/** Whether a column places what is drawn along an axis: numbers, or times. */
export function placeable(column: Column | undefined): boolean {
  return column !== undefined && (column.numeric || column.times !== undefined);
}

/** Whether a chart's points can be coloured by a column: one of words that are not its x axis. */
export function colourable(column: Column | undefined, x: string): boolean {
  return column !== undefined && !column.numeric && column.name !== x && !column.title;
}

/** Whether rows can be counted by a column: a choice or a date, or words that some rows share; never a measure. */
export function countable(column: Column | undefined): boolean {
  if (column === undefined || column.numeric) return false;
  if (column.kind === 'choice' || column.kind === 'date' || column.kind === 'list') return true;
  const said = column.texts.filter((text) => !blank(text));
  return new Set(said).size < said.length;
}

/** What the column of rows counted that says each one's share of every row is called. */
export const SHARE = 'Share';

/** The rows of a table counted by the values of one column: how many say each, the sums of its other numbers, and each one's share of every row. */
export function counted(columns: Column[], by: string): Column[] {
  const column = columns.find((one) => one.name === by);
  if (!column) return columns;
  const keys: string[] = [...(column.order ?? [])];
  const at = new Map(keys.map((key, nth) => [key, nth]));
  const rowsOf: number[][] = keys.map(() => []);
  const under = (key: string, row: number) => {
    if (!at.has(key)) {
      at.set(key, keys.length);
      keys.push(key);
      rowsOf.push([]);
    }
    rowsOf[at.get(key)!]!.push(row);
  };
  column.texts.forEach((text, row) => {
    // A row of a list is counted under each value it holds, and under none where it holds none.
    const values = column.lists?.[row]?.filter((one) => !blank(one));
    if (values && values.length > 0) for (const one of new Set(values)) under(one, row);
    else under(blank(text) || values !== undefined ? '' : text, row);
  });
  // Dates are counted in the order of the days they say; anything else in the order its values first come.
  let order = keys.map((_, nth) => nth);
  if (column.kind === 'date') order = order.sort((a, b) => (keys[a]! === '' ? 1 : keys[b]! === '' ? -1 : keys[a]!.localeCompare(keys[b]!)));
  const labels = order.map((nth) => keys[nth] || '(none)');
  const rows = order.map((nth) => rowsOf[nth]!);
  const counts = rows.map((all) => all.length);
  const sums = columns
    .filter((one) => one.numeric && one.name !== by)
    .map((one): Column => {
      const values = rows.map((all) => all.reduce((sum, row) => sum + (one.values[row] ?? 0), 0));
      return { name: `Sum of ${one.name}`, texts: values.map((value) => said(value, one.unit)), values, numeric: true, unit: one.unit };
    });
  // What share of every row each is (card 946): of a list, a row under several counts in each, so they come to more.
  const all = column.texts.length;
  const shares = counts.map((count) => (all === 0 ? 0 : Math.round((count / all) * 1000) / 10));
  return [
    { name: column.name, texts: labels, values: labels.map(() => null), numeric: false, unit: '', kind: column.kind === 'list' ? 'choice' : column.kind },
    { name: 'Rows', texts: counts.map(String), values: counts, numeric: true, unit: '' },
    ...sums,
    { name: SHARE, texts: shares.map((share) => said(share, '%')), values: shares, numeric: true, unit: '%', share: true },
  ];
}

/** The columns a choice is drawn from: its rows counted by its x axis where it says so. */
export function drawnFrom(columns: Column[], choice: Choice): Column[] {
  return choice.count && countable(columns.find((one) => one.name === choice.x)) ? counted(columns, choice.x) : columns;
}

/** Whether a column's numbers go up from row to row, as a measure over time does. */
function ascending(column: Column): boolean {
  const values = column.values.filter((value) => value !== null);
  return values.length > 1 && values.every((value, at) => at === 0 || value > values[at - 1]!);
}

/** The series a choice draws at first: every column of numbers but its x axis, as many as there are colours. */
function seriesFor(columns: Column[], x: string): string[] {
  return columns
    .filter((one) => one.numeric && one.name !== x && !one.share)
    .slice(0, MOST_SERIES)
    .map((one) => one.name);
}

/**
 * The first guess of how a table is drawn: its first column of words along
 * the x axis (a project's first choice, counted), every column of numbers a
 * series; bars, or lines where the x axis is numbers that go up, or points
 * where they do not.
 */
export function guessed(columns: Column[]): Choice {
  const choice = columns.find((one) => one.kind === 'choice');
  const x = choice ?? columns.find((one) => !one.numeric) ?? columns[0];
  const name = x?.name ?? '';
  const count = choice !== undefined;
  const kind: Kind = x?.numeric ? (ascending(x) ? 'lines' : 'scatter') : 'bars';
  const from = count ? counted(columns, name) : columns;
  return { kind, x: name, series: count ? ['Rows'] : seriesFor(from, name), log: false, count };
}

/** A choice kept for a table, held to what its columns are now: anything that names no column is guessed again. */
export function choiceOf(kept: unknown, columns: Column[]): Choice {
  const guess = guessed(columns);
  if (typeof kept !== 'object' || kept === null) return guess;
  const was = kept as Partial<Record<keyof Choice, unknown>>;
  const kind = KINDS.some((one) => one.id === was.kind) ? (was.kind as Kind) : guess.kind;
  let x = typeof was.x === 'string' && columns.some((one) => one.name === was.x) ? was.x : guess.x;
  // Points are placed by two numbers, or a time and a number: the x axis of a scatter is a column of either.
  if (kind === 'scatter' && !placeable(columns.find((one) => one.name === x))) x = columns.find((one) => one.times !== undefined)?.name ?? columns.find((one) => one.numeric)?.name ?? x;
  const count = typeof was.count === 'boolean' ? was.count && countable(columns.find((one) => one.name === x)) : guess.count && x === guess.x;
  const log = was.log === true;
  const from = count ? counted(columns, x) : columns;
  const numbers = new Set(from.filter((one) => one.numeric && one.name !== x).map((one) => one.name));
  const series = Array.isArray(was.series) ? was.series.filter((name): name is string => typeof name === 'string' && numbers.has(name)).slice(0, MOST_SERIES) : null;
  const first = x === guess.x && count === guess.count ? guess.series : seriesFor(from, x);
  // Coloured by a column of words that is still one, and not the x axis; counted rows are no points to colour.
  const colour = typeof was.colour === 'string' && !count && colourable(columns.find((one) => one.name === was.colour), x) ? was.colour : null;
  return { kind, x, series: series && series.length > 0 ? series : first, log, count, ...(colour ? { colour } : {}) };
}

/** One series as drawn: its column's name, its colour's place in the palette, and its values and what each said. */
export interface Series {
  name: string;
  slot: number;
  values: (number | null)[];
  texts: string[];
  /** Of a chart coloured by a column: which of that column's values it is, in their order; `MOST_COLOURS` for the rest, Other. */
  tone?: number;
  /** Of a chart coloured by a column: the column whose values it is the part of. */
  of?: string;
  /** Of a chart coloured by a choice: the colour its value is drawn in, where the choice says one (`hues.ts`); else its tone's. */
  hue?: string;
  /** Of a chart coloured by a choice: what its value says of itself, and its longer name, where the choice says them (`described.ts`). */
  about?: string;
  label?: string;
  /**
   * Of a chart coloured by a column: which places along the x axis are its own rows. A line of it passes over the
   * places of the others' rows and is broken only where a row of its own says nothing (`passedOver`, card 1097): rows
   * of several series come between each other along a time, and broken at each it would be no line at all.
   */
  own?: boolean[];
}

/** Whether a line of `one` passes over its place `at`, which is another series' row (`Series.own`), rather than break there. */
export function passedOver(one: Pick<Series, 'own'>, at: number): boolean {
  return one.own !== undefined && one.own[at] === false;
}

/** One chart of several side by side: the series of one unit. */
export interface Panel {
  unit: string;
  series: Series[];
}

/** What a choice comes to: what is along the x axis, and a panel for each unit of the series drawn. */
export interface Plotted {
  /** The x axis's name, and each place along it as said. */
  axis: string;
  labels: string[];
  /** Where each place is, where the x axis is numbers that place it (lines over numbers, a scatter); none where places are evenly apart. */
  xs: number[] | null;
  /** Of a scatter, what each point is called: its row's first words. */
  names: string[];
  panels: Panel[];
  /** The x axis is time (`charttime.ts`): `xs` are times, ruled in hours, days or months. */
  time?: boolean;
  /** The row of the columns each place is, where a place is one row (not rows counted): what pressing a point opens. */
  rows?: number[] | null;
  /** What else a point says of its row on pointing at it: the column its points are coloured by. */
  told?: { name: string; texts: string[] }[];
  /** The column its points are coloured by, which heads its legend. */
  colour?: string | null;
}

/** The places along the x axis in the order they are drawn: by their numbers where they place it, as written otherwise. */
/** Places along words in the order of their value, the highest first, where `order` says so: by all the series drawn at a place together, a place of none last, those alike as they were. */
export function barsOrdered(rows: number[], order: 'axis' | 'value', series: Pick<Column, 'values'>[]): number[] {
  if (order !== 'value' || series.length === 0) return rows;
  const total = (row: number) => {
    const values = series.map((one) => one.values[row]).filter((value): value is number => value !== null && value !== undefined);
    return values.length === 0 ? -Infinity : values.reduce((all, value) => all + value, 0);
  };
  return rows.map((row, at) => ({ row, at, total: total(row) })).sort((a, b) => b.total - a.total || a.at - b.at).map((one) => one.row);
}

function placesOf(x: Column, byValue: boolean): number[] {
  const rows = x.texts.map((_, row) => row);
  if (!byValue) return rows;
  const at = x.times ?? x.values;
  return rows.filter((row) => at[row] !== null && at[row] !== undefined).sort((a, b) => at[a]! - at[b]!);
}

/** Words in one order wherever they are read: by a collation of no reader's language, numbers by their value (`t2` before `t10`), then by their characters. */
const WORDS = new Intl.Collator('en', { numeric: true });
const byWords = (a: string, b: string) => WORDS.compare(a, b) || (a < b ? -1 : a > b ? 1 : 0);

/**
 * The values of a column a chart's points are coloured by, each a series: in the order its table declares them, then
 * the rest in the order of their words, what says nothing last, those no row says left out. A value's place, and so its
 * colour and its shape, is the same however the rows came (card 1198: a line per service swapped colours from one look
 * to the next, as the newest row did). Past `MOST_COLOURS` the last of them is Other, for the rest (`other`). `of` is
 * which of `names` a row is. Only the rows drawn (`rows`, every one where not said) have their values named.
 */
export function tonesOf(column: Column, rows: number[] = column.texts.map((_, row) => row)): { names: string[]; other: boolean; of: (row: number) => number } {
  const said = (row: number) => (blank(column.texts[row] ?? '') ? '' : column.texts[row]!);
  const present = new Set(rows.map(said));
  const declared = [...new Set(column.order ?? [])].filter((one) => present.has(one));
  const rest = [...present].filter((one) => one !== '' && !declared.includes(one)).sort(byWords);
  const all = [...declared, ...rest, ...(present.has('') && !declared.includes('') ? [''] : [])];
  const other = all.length > MOST_COLOURS;
  const named = other ? all.slice(0, MOST_COLOURS - 1) : all;
  const names = [...named.map((one) => one || '(none)'), ...(other ? ['Other'] : [])];
  return { names, other, of: (row) => (named.includes(said(row)) ? named.indexOf(said(row)) : named.length) };
}

/** What a choice of how to draw a table comes to. */
export function plotted(columns: Column[], choice: Choice): Plotted {
  const from = drawnFrom(columns, choice);
  const x = from.find((one) => one.name === choice.x) ?? from[0];
  if (!x) return { axis: '', labels: [], xs: null, names: [], panels: [] };
  const byValue = placeable(x) && (choice.kind === 'lines' || choice.kind === 'scatter');
  const words = from.find((one) => !one.numeric && one !== x);
  const numbers = from.filter((one) => one.numeric);
  const chosen = choice.series.map((name) => from.find((one) => one.name === name && one.numeric && one !== x)).filter((one) => one !== undefined);
  const rows = barsOrdered(placesOf(x, byValue), byValue ? 'axis' : (choice.order ?? 'axis'), chosen.slice(0, MOST_SERIES));
  // A colour follows its column: a series left out does not change the colour of the others.
  const slotOf = (column: Column) => (numbers.length <= MOST_SERIES ? numbers.indexOf(column) : chosen.indexOf(column));
  const panels: Panel[] = [];
  // Coloured by a column, each series is split by its values: a series of each, its colour the value's.
  const colour = choice.colour && !choice.count ? from.find((one) => one.name === choice.colour && colourable(one, x.name)) : undefined;
  const tones = colour ? tonesOf(colour, rows) : null;
  for (const column of chosen.slice(0, MOST_SERIES)) {
    const whole: Series = { name: column.name, slot: slotOf(column), values: rows.map((row) => column.values[row] ?? null), texts: rows.map((row) => column.texts[row] ?? '') };
    const split = tones
      ? tones.names.map((name, nth): Series => {
          // Other has no colour of its own: it is the page's quiet one (`toneOf` in `charted.tsx`).
          const tone = tones.other && nth === tones.names.length - 1 ? MOST_COLOURS : nth;
          const mine = rows.map((row) => tones.of(row) === nth);
          const hue = tone === MOST_COLOURS ? undefined : colour?.hues?.[name];
          const about = tone === MOST_COLOURS ? undefined : colour?.about?.[name];
          const label = tone === MOST_COLOURS ? undefined : colour?.labels?.[name];
          return { name: chosen.length > 1 ? `${column.name} · ${name}` : name, of: column.name, slot: slotOf(column), tone, ...(hue ? { hue } : {}), ...(about ? { about } : {}), ...(label ? { label } : {}), values: whole.values.map((value, at) => (mine[at] ? value : null)), texts: whole.texts.map((text, at) => (mine[at] ? text : '')), own: mine };
        })
      : [whole];
    const key = unitKey(column.unit);
    const panel = panels.find((one) => unitKey(one.unit) === key);
    if (panel) panel.series.push(...split);
    else panels.push({ unit: column.unit, series: split });
  }
  // What is told apart by: the columns that are neither the x axis nor drawn, words before numbers.
  const others = [...from.filter((one) => !one.numeric && one !== x), ...from.filter((one) => one.numeric && one !== x && !chosen.includes(one))];
  const time = byValue && x.times !== undefined;
  const title = from.find((one) => one.title && one !== x) ?? words;
  return {
    axis: x.name,
    labels: time ? rows.map((row) => momentSaid(x.times![row]!, x.clocked === true)) : byValue ? rows.map((row) => x.texts[row] ?? '') : toldApart(rows.map((row) => x.texts[row] ?? ''), rows, others),
    xs: byValue ? rows.map((row) => (x.times ?? x.values)[row]!) : null,
    names: rows.map((row) => (title ? title.texts[row] : x.texts[row]) ?? ''),
    panels,
    time,
    // Counted, a place is many rows; else each is the row it was drawn from.
    rows: from === columns ? rows : null,
    told: colour ? [{ name: colour.name, texts: rows.map((row) => colour.texts[row] || '(none)') }] : [],
    colour: colour?.name ?? null,
  };
}

/**
 * Labels of the x axis that repeat, each told apart by the first other column whose cells make every one different
 * ("Round robin · 16", "Round robin · 10"); as they are where none does, or where none repeats.
 */
export function toldApart(labels: string[], rows: number[], others: Column[]): string[] {
  if (new Set(labels).size === labels.length) return labels;
  for (const other of others) {
    const joined = labels.map((label, nth) => {
      const more = other.texts[rows[nth]!] ?? '';
      return more ? `${label} · ${more}` : label;
    });
    if (new Set(joined).size === joined.length) return joined;
  }
  return labels;
}

/** The least and the most a panel draws: each value, or each stack's sums where it is stacked; only what is above nothing on a log scale. */
export function extentOf(panel: Panel, stacked: boolean, log: boolean): { lo: number; hi: number } | null {
  const all: number[] = [];
  if (stacked) {
    const places = Math.max(0, ...panel.series.map((one) => one.values.length));
    for (let at = 0; at < places; at++) {
      let up = 0;
      let down = 0;
      for (const one of panel.series) {
        const value = one.values[at] ?? 0;
        if (value >= 0) up += value;
        else down += value;
      }
      all.push(up, down);
    }
  } else for (const one of panel.series) for (const value of one.values) if (value !== null) all.push(value);
  const kept = log ? all.filter((value) => value > 0) : all;
  if (kept.length === 0) return null;
  return { lo: Math.min(...kept), hi: Math.max(...kept) };
}

/** A scale: where it starts and ends, the values ruled across it, and whether it goes by powers of ten. */
export interface Scale {
  min: number;
  max: number;
  ticks: number[];
  log: boolean;
}

/** A round step near `raw`: 1, 2 or 5 of a power of ten. */
function niceStep(raw: number): number {
  const power = 10 ** Math.floor(Math.log10(raw));
  const share = raw / power;
  return (share <= 1 ? 1 : share <= 2 ? 2 : share <= 5 ? 5 : 10) * power;
}

/** A value with no more digits than a step of `step` needs, so that 0.1 + 0.2 is ruled at 0.3. */
function rounded(value: number, step: number): number {
  const digits = Math.max(0, -Math.floor(Math.log10(step)) + 1);
  return Number(value.toFixed(Math.min(12, digits)));
}

/**
 * A scale from `lo` to `hi`, ruled at round values, about `count` of them.
 * Bars stand on nothing, so their scale takes in zero (`zero`). On a log
 * scale it goes from a power of ten to a power of ten, ruled at each, and
 * at 2 and 5 of each where it spans few of them.
 */
export function scaleOf(lo: number, hi: number, { log = false, zero = false, count = 4 } = {}): Scale {
  if (log && hi > 0) {
    const low = Math.floor(Math.log10(lo > 0 ? lo : hi));
    let high = Math.ceil(Math.log10(hi));
    if (high <= low) high = low + 1;
    const ticks: number[] = [];
    for (let power = low; power <= high; power++) {
      const at = 10 ** power;
      ticks.push(rounded(at, at));
      if (high - low <= 2 && power < high) ticks.push(rounded(2 * at, at), rounded(5 * at, at));
    }
    return { min: 10 ** low, max: 10 ** high, ticks, log: true };
  }
  let low = zero ? Math.min(lo, 0) : lo;
  let high = zero ? Math.max(hi, 0) : hi;
  if (high === low) {
    if (high === 0) high = 1;
    else if (zero || low > 0) [low, high] = [Math.min(0, low), Math.max(0, high)];
    else [low, high] = [low - Math.abs(low) / 2, high + Math.abs(high) / 2];
    if (high === low) high = low + 1;
  }
  const step = niceStep((high - low) / count);
  const min = rounded(Math.floor(low / step + 1e-9) * step, step);
  const max = rounded(Math.ceil(high / step - 1e-9) * step, step);
  const ticks: number[] = [];
  for (let at = min; at <= max + step / 2; at += step) ticks.push(rounded(at, step));
  return { min, max, ticks, log: false };
}

/** Where a value is along a scale, from 0 at its start to 1 at its end; nothing for what a log scale cannot place (zero or less). */
export function shareOf(scale: Scale, value: number): number | null {
  if (scale.log) return value > 0 ? (Math.log10(value) - Math.log10(scale.min)) / (Math.log10(scale.max) - Math.log10(scale.min)) : null;
  return scale.max === scale.min ? 0 : (value - scale.min) / (scale.max - scale.min);
}

/** Digits grouped by commas, as the tables these are read from write them. */
function grouped(value: number, decimals: number): string {
  return value.toLocaleString('en-US', { minimumFractionDigits: decimals, maximumFractionDigits: decimals });
}

/** A value as a scale's ruling says it: in full under ten thousand, shortened past that (12K, 1.5M), with a percent sign where its unit is one. */
export function tickSaid(value: number, scale: Scale, unit = ''): string {
  const size = Math.abs(value);
  let said: string;
  if (size >= 10_000) {
    const [by, mark] = size >= 1e9 ? [1e9, 'B'] : size >= 1e6 ? [1e6, 'M'] : [1e3, 'K'];
    said = `${Number((value / by).toFixed(1))}${mark}`;
  } else {
    const step = scale.log ? size || 1 : scale.ticks.length > 1 ? scale.ticks[1]! - scale.ticks[0]! : size || 1;
    const decimals = Math.max(0, Math.min(6, -Math.floor(Math.log10(step) + 1e-9)));
    said = grouped(value, value === 0 ? 0 : decimals);
  }
  return unit === '%' ? `${said}%` : said;
}

/** A number in a unit, as a cell of a counted table says it. */
export function said(value: number, unit: string): string {
  const number = Math.abs(value) >= 1 || value === 0 ? value.toLocaleString('en-US', { maximumFractionDigits: 2 }) : value.toLocaleString('en-US', { maximumSignificantDigits: 3 });
  return unit === '%' ? `${number}%` : unit ? `${number} ${unit}` : number;
}

/** How many of a plot's values a log scale does not draw: zero or less. */
export function unplaced(plot: Plotted): number {
  return plot.panels.reduce((sum, panel) => sum + panel.series.reduce((more, one) => more + one.values.filter((value) => value !== null && value <= 0).length, 0), 0);
}

/** What a reader keeps of a table's chart in their browser: whether it shows as one, and how it is drawn. */
export interface Kept extends Partial<Choice> {
  shown?: boolean;
  /** Counted, its counts are read as a table, each with a bar for its share, and not drawn as a chart (card 946). */
  table?: boolean;
  /** How far back the rows it counts were added (`stamps.ts` `REACHES`), or every row where it says none. */
  since?: string;
}

/** What is kept of a table's chart, read back: nothing where it makes no sense. */
export function keptOf(text: string | null): Kept {
  if (!text) return {};
  try {
    const kept: unknown = JSON.parse(text);
    return typeof kept === 'object' && kept !== null && !Array.isArray(kept) ? (kept as Kept) : {};
  } catch {
    return {};
  }
}

/** What a written table's chart is kept by: its headings, so that the same table is drawn the same way wherever it is read. */
export function chartKey(head: string[]): string {
  let hash = 5381;
  for (const char of head.join('\u0001')) hash = ((hash * 33) ^ char.codePointAt(0)!) >>> 0;
  return `client.chart.${hash.toString(36)}`;
}

/** What is kept of a table's chart in this browser; nothing where the browser keeps nothing. */
export function keptChart(key: string): Kept {
  try {
    return keptOf(localStorage.getItem(key));
  } catch {
    return {};
  }
}

/** Keeps what is changed of a table's chart with what was kept of it. */
export function keepChart(key: string, change: Kept): void {
  try {
    localStorage.setItem(key, JSON.stringify({ ...keptChart(key), ...change }));
  } catch {
    // A browser that keeps nothing draws the table its first way each time.
  }
}
