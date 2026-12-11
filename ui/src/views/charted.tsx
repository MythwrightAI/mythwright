// A table's chart as drawn: a panel for each unit of the series chosen
// (`charts.ts`), side by side, each an SVG of its own with one scale.
//
// Marks are thin and the data the one loud thing: bars at most 24px wide
// with a rounded end at their value and a square one on their baseline,
// lines 2px, points with a ring of the page round them, each series its
// own shape of point as well as its own colour, so that identity is never
// colour alone. Rulings are faint, the baseline a step stronger. The
// colours are the eight of the palette in a fixed order, one set for
// light and one for dark (`--chart-1` … in `charts.css`), never a colour
// twice, its orange (the page's accent) last, for an eighth series alone. Pointing near a mark reads it off (`chartzoom.ts`, card 879): a
// point within a few pixels, a bar, or along a line the nearest place on
// the x axis over the plot, every series there with the value as it was
// written; nothing over empty plot. The arrows go from mark to mark too.
// A box dragged over a panel zooms it to that range, x and y, until it is
// double-clicked or Reset; Ctrl (⌘ on a Mac) and the wheel, or a pinch,
// zoom its x axis round the pointer, and Shift and the wheel, or a swipe
// sideways, pan it while it is zoomed (card 989): one zoom, which the same
// Reset ends. What a drag does (a box that zooms, a pan, a box that
// chooses points), which axes are zoomed and which series are hidden are
// the chart's bar's (`chartbar.tsx`, `Tools`), and each panel does its
// commands (`Works`). A plain wheel scrolls the page, zoomed or not. A view may
// hold either axis to a range of its own (`held`), which the panel's head
// says.
//
// Along a time (`charttime.ts`) the x axis is ruled in hours, days, weeks
// or months as its span asks. Coloured by a column, each of its values is
// a series with a colour of its own (`toneOf`), named in the legend under
// the column's name, and drawn as lines each joins its own rows, passing
// over the others' between them (`passedOver`, card 1097); pointing at a point says its row, and pressing it
// opens the row (`onPick`), where the page says what opening one is.

import type { ComponentChildren } from 'preact';
import { useEffect, useLayoutEffect, useMemo, useRef, useState } from 'preact/hooks';
import { CHART_ZOOMS } from '../chartcommands.ts';
import { levelOf, placesAt, placesLevel } from '../chartlevel.ts';
import { extentOf, passedOver, scaleOf, shareOf, tickSaid } from '../charts.ts';
import type { Kind, Panel, Plotted, Scale } from '../charts.ts';
import { timeScale } from '../charttime.ts';
import { barAt, boundsOf, DRAGGED, draggedAlong, heldRange, heldScale, keptNumber, nearestAlong, nearestPoint, overPlot, pannedBy, panPixels, PLACE_PIXELS, placesAlong, placesAround, placesPanned, rangeSaid, timeSaid, valueAt, wheelFactor, wheelIs, wheelPixels, zoomedAround } from '../chartzoom.ts';
import type { Bar, Held, Plot, Range, Spot } from '../chartzoom.ts';
import { classes } from '../util.ts';
import { Mark, shapeOf, Tip, toneOf } from './chartmarks.tsx';
import { ChartRange } from './chartrange.tsx';
import type { Ranged } from './chartrange.tsx';

/** How tall a panel is drawn where it is read among words; in full screen it takes the room there is. */
const HEIGHT = 240;
const TOP = 10;
const RIGHT = 14;
/** How wide a letter of the rulings' words is taken to be, to make room for them. */
const LETTER = 6.6;
/** The longest a place along the x axis is written under it; whole in what is said on pointing at it. */
const LONGEST = 18;

/** A bar from `base` to `end` (pixels down the panel), `width` wide at `left`, rounded at its value's end and square on its baseline. */
function barPath(left: number, base: number, end: number, width: number, round = true): string {
  const up = end <= base;
  const tall = Math.abs(base - end);
  const r = round ? Math.min(4, width / 2, tall) : 0;
  const right = left + width;
  if (up) return `M${left},${base}V${end + r}Q${left},${end} ${left + r},${end}H${right - r}Q${right},${end} ${right},${end + r}V${base}Z`;
  return `M${left},${base}V${end - r}Q${left},${end} ${left + r},${end}H${right - r}Q${right},${end} ${right},${end - r}V${base}Z`;
}

/**
 * The size its box is laid out at, as it changes. Measured before the page is painted, so that a chart is drawn whole
 * in its first frame and never as a legend over an empty box until a moment after (card 826).
 */
export function useBox(host: { current: HTMLElement | null }): { width: number; height: number } {
  const [size, setSize] = useState({ width: 0, height: 0 });
  useLayoutEffect(() => {
    const box = host.current;
    if (!box) return;
    const measure = () => setSize({ width: box.clientWidth, height: box.clientHeight });
    const observer = new ResizeObserver(measure);
    observer.observe(box);
    measure();
    return () => observer.disconnect();
  }, []);
  return size;
}

/** A place along the x axis as written under it: cut short where it is long. */
const shortened = (label: string) => (label.length > LONGEST ? `${label.slice(0, LONGEST - 1)}…` : label);

/** What a panel is headed by: its one series and the unit it is in, or its series' unit. */
export function panelTitle(panel: Panel): string {
  // Coloured by a column, the series are parts of the columns drawn: the panel is headed by those columns.
  const names = [...new Set(panel.series.map((one) => one.of ?? one.name))];
  const unit = panel.unit && !names.some((one) => one.includes(panel.unit)) ? ` (${panel.unit})` : '';
  return `${names.join(', ')}${unit}`;
}

/** What a panel is zoomed to by a box dragged over it: each axis, where it is. */
interface Zoom {
  x?: Range;
  y?: Range;
}

/** A number of a range kept with no float's dust. */
const tidied = (range: Range): Range => ({ lo: keptNumber(range.lo), hi: keptNumber(range.hi) });

/** What a page that keeps a chart's range does with a zoom kept: of an x axis of words, nothing of x. */
export type Keep = (range: { x?: Range; y?: Range }) => void;

/** What a drag over a chart does (card 990): zoom into the box it draws, pan the chart, or choose the points in the box. */
export type Dragging = 'zoom' | 'pan' | 'choose';
/** Which axes a box, a pan and the bar's zoom work on: the wheel's zoom is the x axis's, or the y axis's alone. */
export type Axes = 'x' | 'y' | 'xy';

/** What a chart's panels are worked by, from its bar (`chartbar.tsx`), the same for each. */
export interface Tools {
  dragging: Dragging;
  axes: Axes;
  /** The series not drawn, by name. */
  hidden: ReadonlySet<string>;
  /** Says what works a panel by its key, until it is gone (`null`). */
  enlist: (key: string, works: Works | null) => void;
  /** Told each time a panel is zoomed otherwise, or drawn over another range: what says the zoom follows it. */
  zoomed?: () => void;
}

/** What a panel does for its chart's bar and keys. */
export interface Works {
  /** Does a command (`chartcommands.ts`) on the panel: whether it did anything. */
  act: (id: string) => boolean;
  /** The places of each series drawn within the range it is drawn over (those chosen, where some are), by name. */
  inRange: () => Map<string, number[]>;
  /** How far an axis is zoomed, as a percentage of all it reaches (card 1060, `chartlevel.ts`). */
  level: (axis: 'x' | 'y') => number;
  /** Zoomed to `level` percent about the middle of what is drawn, of the axes the bar says (both: as the x axis's level says): whether it changed. */
  zoomTo: (level: number, axes: Axes) => boolean;
}

/** How much a press of the bar's zoom zooms: a third in, or half as much again out. */
const PRESSED = 1.5;

/** How many panels have been drawn, which names each one's clip uniquely on the page. */
let clips = 0;

/** One panel: the series of one unit, on one scale. */
export function PanelChart({ plot, panel: given, kind, log, tall, small, onPick, held, onKeep, tools }: { plot: Plotted; panel: Panel; kind: Kind; log: boolean; tall: boolean; small?: number; onPick?: (row: number) => void; held?: Held; onKeep?: Keep; tools: Tools }) {
  // A series hidden from the bar or the legend is not drawn, and the y axis is drawn over the rest.
  const panel = tools.hidden.size > 0 ? { ...given, series: given.series.filter((one) => !tools.hidden.has(one.name)) } : given;
  const host = useRef<HTMLDivElement>(null);
  const { width, height: room } = useBox(host);
  const [hover, setHover] = useState<{ at: number; x: number; y: number } | null>(null);
  const [zoom, setZoom] = useState<Zoom | null>(null);
  // Whether the marks settle in as they are drawn zoomed anew: after a box or a press, not at every turn of a wheel or
  // pixel of a pan, where they would flicker.
  const [eased, setEased] = useState(true);
  // The box being dragged, in the plot's pixels, from where it was begun to where the pointer is.
  const [box, setBox] = useState<{ x0: number; y0: number; x1: number; y1: number } | null>(null);
  const begun = useRef<{ x: number; y: number } | null>(null);
  // A drag ends in a click, which is no press of a point.
  const dragged = useRef(false);
  // The axes as they were drawn where a pan by a drag began.
  const panFrom = useRef<{ x: Range | null; y: Range; win: Range | null; zoom: Zoom | null } | null>(null);
  // The places of the points chosen by a box, where some are.
  const [chosen, setChosen] = useState<ReadonlySet<number> | null>(null);
  const clip = useMemo(() => `chart-clip-${++clips}`, []);
  const stacked = kind === 'stacked';
  const logged = log && !stacked;
  const height = tall ? Math.max(HEIGHT, room) : (small ?? HEIGHT);
  const count = plot.labels.length;
  const xs = plot.xs && plot.xs.length > 0 ? plot.xs : null;
  const lowest = xs ? xs.reduce((a, b) => Math.min(a, b)) : 0;
  const highest = xs ? xs.reduce((a, b) => Math.max(a, b)) : 0;
  // Zoomed, an axis is drawn over what the box took in; else over what the view holds it to, where it holds it.
  const xHeld = xs ? (zoom?.x ?? heldRange(held?.x, { lo: lowest, hi: highest })) : null;
  const win = xs ? null : (zoom?.x ?? { lo: 0, hi: Math.max(0, count - 1) });
  const extent = extentOf(panel, stacked, logged);
  const yWanted = zoom?.y ?? heldRange(held?.y, extent);
  // A log scale places nothing at or under nothing: a range reaching there is drawn as the rows take it.
  const yHeld = yWanted && (!logged || yWanted.lo > 0) ? yWanted : null;
  const reach = extent ?? { lo: 0, hi: logged ? 10 : 1 };
  const yCount = height > 420 ? 7 : height < 200 ? 3 : 4;
  // A held end's words want about 18 pixels of room from the next ruling's, of a plot about this tall.
  const scale: Scale = yHeld ? heldScale(yHeld.lo, yHeld.hi, { log: logged, count: yCount, clear: 18 / Math.max(60, height - TOP - 42) }) : scaleOf(reach.lo, reach.hi, { log: logged, zero: kind === 'bars' || stacked, count: yCount });
  const ticks = scale.ticks.map((tick) => tickSaid(tick, scale, panel.unit));
  const left = 12 + Math.max(...ticks.map((tick) => tick.length)) * LETTER;
  const plotW = Math.max(40, width - left - RIGHT);
  const first = win?.lo ?? 0;
  const places = win ? win.hi - win.lo + 1 : count;
  const band = plotW / Math.max(1, places);
  const inWindow = (at: number) => !win || (at >= win.lo && at <= win.hi);
  // Along a time, ruled at what a person reads (`timeScale`); each ruling's words are wider than a number's.
  const xCount = Math.max(2, Math.min(6, Math.floor(plotW / (plot.time ? 84 : 70))));
  const timed = xs && plot.time ? (xHeld ? timeScale(xHeld.lo, xHeld.hi, xCount, false) : timeScale(lowest, highest, xCount)) : null;
  const xScale = timed ?? (xs ? (xHeld ? heldScale(xHeld.lo, xHeld.hi, { count: xCount, clear: 40 / plotW }) : scaleOf(lowest, highest, { count: xCount })) : null);
  const drawnLabels = win ? plot.labels.slice(win.lo, win.hi + 1) : plot.labels;
  const longest = Math.min(LONGEST, Math.max(1, ...drawnLabels.map((label) => label.length)));
  // Places too many to be written side by side are written slanted, and every so many where even that has no room.
  const slanted = !xScale && longest * LETTER > band - 6;
  const every = slanted ? Math.max(1, Math.ceil(13 / band)) : 1;
  const bottom = 24 + (slanted ? Math.min(96, longest * LETTER * 0.72 + 12) : 18);
  const plotH = Math.max(40, height - TOP - bottom);
  const area: Plot = { left, top: TOP, width: plotW, height: plotH };
  // Held, a value past an end is drawn past it and cut off there (`clip`), never piled on the edge.
  const yOf = (value: number) => {
    const share = shareOf(scale, value);
    return share === null ? null : TOP + plotH - (yHeld ? share : Math.max(0, Math.min(1, share))) * plotH;
  };
  const xOf = (at: number) => (xScale && xs ? left + (shareOf(xScale, xs[at]!) ?? 0) * plotW : left + band * (at - first + 0.5));
  const base = logged ? TOP + plotH : Math.max(TOP, Math.min(TOP + plotH, yOf(0)!));
  const clipped = xHeld !== null || yHeld !== null;
  // What each axis reaches in all, whatever it is zoomed to: its rows, the range the view holds it to, and the scale drawn
  // over them unzoomed. Zoomed out as far as that, it is not zoomed; zoomed in, it is panned within it.
  const xBase = xs ? (plot.time ? timeScale(lowest, highest, xCount) : scaleOf(lowest, highest, { count: xCount })) : null;
  const xAll = xs && xBase ? boundsOf({ lo: lowest, hi: highest }, heldRange(held?.x, { lo: lowest, hi: highest }), { lo: xBase.min, hi: xBase.max }) : null;
  const yBase = scaleOf(reach.lo, reach.hi, { log: logged, zero: kind === 'bars' || stacked, count: yCount });
  const yAll = boundsOf(reach, heldRange(held?.y, extent), { lo: yBase.min, hi: yBase.max });
  const xNow = xScale ? { lo: xScale.min, hi: xScale.max } : null;
  const yNow = { lo: scale.min, hi: scale.max };
  /** A zoom with one axis changed: to all it reaches where `range` is nothing, which is no zoom where the view holds it to nothing narrower. */
  const withAxis = (was: Zoom | null, axis: 'x' | 'y', range: Range | null): Zoom | null => {
    const next: Zoom = { ...was };
    const all = axis === 'x' ? (xs && held?.x && heldRange(held.x, { lo: lowest, hi: highest }) ? xAll : null) : heldRange(held?.y, extent) ? yAll : null;
    if (range) next[axis] = range;
    else if (all) next[axis] = all;
    else delete next[axis];
    return next.x || next.y ? next : null;
  };
  /** Zoomed by `factor` (an axis of words by `steps` whole places) round `sx` and `sy` of the way along each axis: whether it changed. */
  const zoomAt = (factor: number, steps: number, sx: number, sy: number, axes: 'x' | 'y' | 'xy', ease = false): boolean => {
    let next = zoom;
    if (axes !== 'y') next = withAxis(next, 'x', xs ? zoomedAround(xNow!, xAll!, sx, factor) : steps === 0 ? (win ?? null) : placesAround(win!, count, sx, steps));
    if (axes !== 'x') next = withAxis(next, 'y', zoomedAround(yNow, yAll, sy, factor, logged));
    if (JSON.stringify(next) === JSON.stringify(zoom)) return false;
    setEased(ease);
    setZoom(next);
    return true;
  };
  /**
   * What `from` (the axes as they were drawn) comes to panned by `dx` and `dy` pixels the way a drag goes: the values
   * under the pointer follow it. Nothing where neither axis is zoomed past what it reaches.
   */
  const pannedFrom = (from: { x: Range | null; y: Range; win: Range | null; zoom: Zoom | null }, dx: number, dy: number, axes: 'x' | 'y' | 'xy'): Zoom | null | undefined => {
    let next = from.zoom;
    let moved = false;
    if (axes !== 'y' && dx !== 0) {
      const x = xs ? pannedBy(from.x!, xAll!, (-dx / plotW) * (from.x!.hi - from.x!.lo)) : placesPanned(from.win!, count, -dx / band);
      if (x) [next, moved] = [withAxis(next, 'x', x), true];
    }
    if (axes !== 'x' && dy !== 0) {
      const lengths = logged && from.y.lo > 0 ? Math.log10(from.y.hi) - Math.log10(from.y.lo) : from.y.hi - from.y.lo;
      const y = pannedBy(from.y, yAll, (dy / plotH) * lengths, logged);
      if (y) [next, moved] = [withAxis(next, 'y', y), true];
    }
    return moved ? next : undefined;
  };
  // A wheel's turn over an axis of words, kept until it comes to a whole place.
  const turned = useRef(0);

  // What the pointer is near: each point's middle and each bar's box, as drawn.
  const spots: Spot[] = [];
  const bars: Bar[] = [];
  const marks: ComponentChildren[] = [];
  if (kind === 'bars') {
    const many = panel.series.length;
    const barW = Math.max(1, Math.min(24, (band * 0.8 - (many - 1) * 2) / many));
    const group = many * barW + (many - 1) * 2;
    panel.series.forEach((one, nth) => {
      const drawn = one.values.map((value, at) => {
        const end = value === null ? null : yOf(value);
        if (value === null || value === 0 || end === null || !inWindow(at)) return null;
        const x = xOf(at) - group / 2 + nth * (barW + 2);
        bars.push({ at, left: x, right: x + barW, top: Math.min(base, end), bottom: Math.max(base, end) });
        return <path key={at} class={classes('chart-bar', chosen?.has(at) && 'chart-chosen')} d={barPath(x, base, end, barW)} data-series={one.name} data-at={at} data-value={value} />;
      });
      marks.push(
        <g key={one.name} style={toneOf(one)}>
          {drawn}
        </g>,
      );
    });
  } else if (stacked) {
    const barW = Math.max(1, Math.min(24, band * 0.6));
    const segments: ComponentChildren[][] = panel.series.map(() => []);
    for (let at = first; at < count && inWindow(at); at++) {
      let up = 0;
      let down = 0;
      // The last series with something on each side has the rounded end.
      const lastUp = panel.series.findLastIndex((one) => (one.values[at] ?? 0) > 0);
      const lastDown = panel.series.findLastIndex((one) => (one.values[at] ?? 0) < 0);
      panel.series.forEach((one, nth) => {
        const value = one.values[at] ?? 0;
        if (value === 0) return;
        const from = value > 0 ? up : down;
        const to = from + value;
        if (value > 0) up = to;
        else down = to;
        const last = nth === (value > 0 ? lastUp : lastDown);
        // A gap of the page between two pieces of a stack, a pixel off each, which keeps them apart without a line round either.
        const inward = value > 0 ? -1 : 1;
        const start = yOf(from)! + (from !== 0 ? inward : 0);
        let end = yOf(to)! - (last ? 0 : inward);
        if ((end - start) * inward < 0) end = start;
        const x = xOf(at) - barW / 2;
        bars.push({ at, left: x, right: x + barW, top: Math.min(start, end), bottom: Math.max(start, end) });
        segments[nth]!.push(<path key={at} class={classes('chart-bar', chosen?.has(at) && 'chart-chosen')} d={barPath(x, start, end, barW, last)} data-series={one.name} data-at={at} data-value={value} />);
      });
    }
    panel.series.forEach((one, nth) =>
      marks.push(
        <g key={one.name} style={toneOf(one)}>
          {segments[nth]}
        </g>,
      ),
    );
  } else {
    panel.series.forEach((one) => {
      const points = one.values.map((value, at) => {
        const y = value === null || !inWindow(at) ? null : yOf(value);
        return y === null ? null : { x: xOf(at), y, at, value: value! };
      });
      let path = '';
      let gone = true;
      for (const [at, point] of points.entries()) {
        // Another series' row is passed over, so a line coloured by a column joins its own rows (card 1097).
        if (passedOver(one, at)) continue;
        if (!point) {
          gone = true;
          continue;
        }
        path += `${gone ? 'M' : 'L'}${point.x.toFixed(1)},${point.y.toFixed(1)}`;
        gone = false;
        // A point held off the plot is drawn at its edge and cut off there; the pointer finds none of it.
        if (overPlot(area, point.x, point.y, 1) && (!yHeld || (point.value >= scale.min && point.value <= scale.max))) spots.push({ at: point.at, x: point.x, y: point.y });
      }
      marks.push(
        <g key={one.name} style={toneOf(one)} data-series={one.name}>
          {kind === 'lines' && path && <path class="chart-line" d={path} data-series={one.name} />}
          {points.map((point) => point && (kind === 'scatter' || count <= 60 || hover?.at === point.at) && <g key={point.at} data-at={point.at} data-value={point.value} class={classes('chart-mark', chosen?.has(point.at) && 'chart-chosen')}><Mark slot={shapeOf(one)} x={point.x} y={point.y} /></g>)}
        </g>,
      );
    });
  }

  // The pointer says a row only near a mark: on a bar, by a point, or along a line over the plot (`chartzoom.ts`).
  const near = (x: number, y: number): number | null => {
    if (kind === 'bars' || stacked) return barAt(bars, x, y);
    if (kind === 'scatter') return nearestPoint(spots, x, y);
    return overPlot(area, x, y) ? nearestAlong(spots, x) : null;
  };
  // A press opens the row of the mark it is on: along a line, of a point it is by.
  const picked = (x: number, y: number): number | null => {
    if (!onPick || !plot.rows) return null;
    return kind === 'lines' ? nearestPoint(spots, x, y) : near(x, y);
  };
  // The places the keyboard goes through, left to right, each where its first mark is.
  const stops = [...spots.map((one) => ({ at: one.at, x: one.x, y: one.y })), ...bars.map((one) => ({ at: one.at, x: (one.left + one.right) / 2, y: one.top }))]
    .sort((a, b) => a.x - b.x || a.y - b.y)
    .filter((one, nth, all) => all.findIndex((other) => other.at === one.at) === nth);
  const shown = hover && hover.at < count && inWindow(hover.at) ? hover.at : null;
  const title = panelTitle(given);
  const local = (event: { clientX: number; clientY: number; currentTarget: EventTarget | null }) => {
    const rect = (event.currentTarget as HTMLElement).getBoundingClientRect();
    return { x: event.clientX - rect.left, y: event.clientY - rect.top };
  };
  // A box dragged far enough along an axis zooms it to what the box took in; the other axis stays as it was drawn.
  const zoomed = (drawn: { x0: number; y0: number; x1: number; y1: number }): Zoom | null => {
    const x = tools.axes === 'y' ? null : xScale ? draggedAlong(drawn.x0 - left, drawn.x1 - left, plotW, (share) => valueAt(xScale, share)) : placesAlong(drawn.x0 - left, drawn.x1 - left, band, first, count);
    const y = tools.axes === 'x' ? null : draggedAlong(TOP + plotH - drawn.y0, TOP + plotH - drawn.y1, plotH, (share) => valueAt(scale, share));
    if (!x && !y) return null;
    const tidy = (range: Range | null, keep: boolean) => (range && keep ? { lo: keptNumber(range.lo), hi: keptNumber(range.hi) } : range);
    const next: Zoom = {};
    const nx = tidy(x, !!xs && !plot.time) ?? zoom?.x ?? (xHeld && xs ? xHeld : undefined);
    const ny = tidy(y, true) ?? zoom?.y ?? yHeld ?? undefined;
    if (nx) next.x = nx;
    if (ny) next.y = ny;
    return next;
  };
  const xSaid = (value: number) => (plot.time ? timeSaid(value) : xs ? tickSaid(value, xScale!) : (plot.labels[value] ?? ''));
  const parts = [yHeld && `Y ${rangeSaid(yHeld, (value) => tickSaid(value, scale, panel.unit))}`, (zoom?.x ?? xHeld) && `${plot.axis || 'X'} ${rangeSaid((zoom?.x ?? xHeld)!, xSaid)}`].filter(Boolean);
  const keeps = onKeep && zoom && (zoom.y || (zoom.x && xs));
  // The ranges typed, from the line that says what it is zoomed or held to (card 1060).
  const [ranging, setRanging] = useState(false);
  const ranged = (): { x: Ranged; y: Ranged } => ({
    x: { name: plot.axis || 'X', kind: plot.time ? 'time' : xs ? 'number' : 'words', now: xs ? xNow! : win!, all: xs ? xAll! : { lo: 0, hi: Math.max(0, count - 1) }, labels: xs ? undefined : plot.labels },
    y: { name: 'Y', kind: logged ? 'log' : 'number', now: yNow, all: yAll },
  });
  const reset = () => {
    const was = zoom !== null || chosen !== null;
    setZoom(null);
    setChosen(null);
    return was;
  };
  // What the bar and the keys do on this panel, the same as a box, the wheel and a drag do (`chartcommands.ts`).
  const act = (id: string): boolean => {
    if (id === CHART_ZOOMS.in) return zoomAt(1 / PRESSED, 1, 0.5, 0.5, tools.axes, true);
    if (id === CHART_ZOOMS.out) return zoomAt(PRESSED, -1, 0.5, 0.5, tools.axes, true);
    if (id === CHART_ZOOMS.reset) return reset();
    if (id === 'chart.pan-left' || id === 'chart.pan-right') {
      const next = pannedFrom({ x: xNow, y: yNow, win, zoom }, (id === 'chart.pan-left' ? 1 : -1) * Math.max(band, plotW / 4), 0, 'x');
      if (next === undefined) return false;
      setEased(false);
      setZoom(next);
      return true;
    }
    return false;
  };
  const inRange = (): Map<string, number[]> => {
    const places = new Map<string, number[]>();
    const along = (at: number) => (xs && xNow ? xs[at]! >= xNow.lo && xs[at]! <= xNow.hi : inWindow(at));
    for (const one of panel.series) {
      const ats = one.values.flatMap((value, at) => (value !== null && along(at) && (!yHeld || stacked || (value >= scale.min && value <= scale.max)) && (!chosen || chosen.has(at)) ? [at] : []));
      places.set(one.name, ats);
    }
    return places;
  };
  const level = (axis: 'x' | 'y'): number => {
    if (axis === 'y') return levelOf(yNow, yAll, logged);
    return xs ? levelOf(xNow!, xAll!) : placesLevel(places, count);
  };
  const zoomTo = (wanted: number, axes: Axes): boolean => {
    const factor = level(axes === 'y' ? 'y' : 'x') / wanted;
    if (xs || axes === 'y') return zoomAt(factor, 0, 0.5, 0.5, axes, true);
    // An axis of words by whole places: where that comes to the places drawn now, the y axis alone moves, as it would.
    const steps = places - placesAt(wanted, count);
    return steps === 0 ? axes === 'xy' && zoomAt(factor, 0, 0.5, 0.5, 'y', true) : zoomAt(factor, steps, 0.5, 0.5, axes, true);
  };
  const works = useRef({ act, inRange, level, zoomTo });
  works.current = { act, inRange, level, zoomTo };
  useEffect(() => {
    tools.enlist(clip, { act: (id) => works.current.act(id), inRange: () => works.current.inRange(), level: (axis) => works.current.level(axis), zoomTo: (wanted, axes) => works.current.zoomTo(wanted, axes) });
    return () => tools.enlist(clip, null);
  }, [tools.enlist]);
  // What says the zoom follows it, however it was zoomed.
  const drawnOver = JSON.stringify([xNow, yNow, win]);
  useEffect(() => tools.zoomed?.(), [drawnOver]);
  /** The box as a drag draws it: across the whole plot along an axis the box does not zoom. */
  const boxed = (from: { x: number; y: number }, x: number, y: number) => {
    const [x1, y1] = [Math.max(left, Math.min(left + plotW, x)), Math.max(TOP, Math.min(TOP + plotH, y))];
    if (tools.dragging === 'zoom' && tools.axes === 'x') return { x0: from.x, y0: TOP, x1, y1: TOP + plotH };
    if (tools.dragging === 'zoom' && tools.axes === 'y') return { x0: left, y0: from.y, x1: left + plotW, y1 };
    return { x0: from.x, y0: from.y, x1, y1 };
  };
  /** The places of the marks a box takes in: points within it, and bars it touches. */
  const within = (drawn: { x0: number; y0: number; x1: number; y1: number }): ReadonlySet<number> | null => {
    const [l, r, t, b] = [Math.min(drawn.x0, drawn.x1), Math.max(drawn.x0, drawn.x1), Math.min(drawn.y0, drawn.y1), Math.max(drawn.y0, drawn.y1)];
    const ats = new Set([...spots.filter((one) => one.x >= l && one.x <= r && one.y >= t && one.y <= b).map((one) => one.at), ...bars.filter((one) => one.right >= l && one.left <= r && one.bottom >= t && one.top <= b).map((one) => one.at)]);
    return ats.size > 0 ? ats : null;
  };

  return (
    <div class="chart-panel">
      <div class="chart-panel-head">
        <div class="chart-panel-title">{title}</div>
        {parts.length > 0 && (
          <button type="button" class="ghost chart-held faint" aria-expanded={ranging} title={`${zoom ? 'Zoomed in by a box dragged over it or by Ctrl and the wheel: double-click the chart or Reset zoom to go back' : "Held to this range in the view's chart settings"}. Press to type the range.`} onClick={() => setRanging(!ranging)}>
            {zoom ? 'Zoomed' : 'Held'}: {parts.join(' · ')}
          </button>
        )}
        {chosen && (
          <span class="chart-chosen-count faint" title="Chosen by a box: Copy as CSV copies these alone, and Escape or Reset lets them go">
            {chosen.size} chosen
          </span>
        )}
        <span class="grow" />
        {keeps && (
          <button type="button" class="ghost chart-keep" title="Hold this chart to this range in its view's settings, so that it opens so" onClick={() => (onKeep!({ ...(zoom.x && xs ? { x: plot.time ? zoom.x : tidied(zoom.x) } : {}), ...(zoom.y ? { y: tidied(zoom.y) } : {}) }), setZoom(null))}>
            Keep range
          </button>
        )}
        {(zoom || chosen) && (
          <button type="button" class="ghost chart-reset" onClick={reset}>
            Reset zoom
          </button>
        )}
      </div>
      {ranging && (
        <ChartRange
          {...ranged()}
          onZoom={(x, y) => {
            setEased(true);
            setZoom(withAxis(withAxis(zoom, 'x', x), 'y', y));
            setRanging(false);
          }}
          onClose={() => setRanging(false)}
        />
      )}
      <div
        ref={host}
        class="chart-plot"
        data-dragging={tools.dragging}
        style={tall ? undefined : { height: `${height}px` }}
        tabIndex={stops.length > 0 ? 0 : undefined}
        role="group"
        aria-roledescription="chart"
        aria-label={`${title}: the arrows go from mark to mark${onPick && plot.rows ? ', Enter opens its row' : ''}; drag a box over it to zoom in, or Ctrl and the wheel`}
        onPointerDown={(event) => {
          if (event.button !== 0 || event.pointerType === 'touch') return;
          const at = local(event);
          if (!overPlot(area, at.x, at.y)) return;
          begun.current = at;
          dragged.current = false;
          panFrom.current = tools.dragging === 'pan' ? { x: xNow, y: yNow, win, zoom } : null;
          event.currentTarget.setPointerCapture(event.pointerId);
        }}
        onPointerMove={(event) => {
          const { x, y } = local(event);
          const from = begun.current;
          if (from && panFrom.current) {
            // A pan follows the pointer from where the drag began: the values under it stay under it.
            if (Math.abs(x - from.x) >= DRAGGED || Math.abs(y - from.y) >= DRAGGED) dragged.current = true;
            const next = pannedFrom(panFrom.current, x - from.x, y - from.y, tools.axes);
            if (next !== undefined && JSON.stringify(next) !== JSON.stringify(zoom)) (setEased(false), setZoom(next));
            setHover(null);
            return;
          }
          if (from && (box || Math.abs(x - from.x) >= DRAGGED || Math.abs(y - from.y) >= DRAGGED)) {
            setBox(boxed(from, x, y));
            setHover(null);
            return;
          }
          const at = near(x, y);
          setHover(at === null ? null : { at, x, y });
        }}
        onPointerUp={() => {
          begun.current = null;
          panFrom.current = null;
          if (!box) return;
          dragged.current = true;
          setBox(null);
          if (tools.dragging === 'choose') return setChosen(within(box));
          const next = zoomed(box);
          if (next) (setEased(true), setZoom(next));
        }}
        onPointerCancel={() => {
          begun.current = null;
          panFrom.current = null;
          setBox(null);
        }}
        onPointerLeave={() => !begun.current && setHover(null)}
        onClick={(event) => {
          if (dragged.current) {
            dragged.current = false;
            return;
          }
          const { x, y } = local(event);
          const at = picked(x, y);
          if (at !== null && plot.rows) onPick?.(plot.rows[at]!);
        }}
        onWheel={(event) => {
          // A plain wheel is the page's, zoomed or not: a chart never keeps the page from scrolling.
          const is = wheelIs(event);
          if (is === 'scroll') return;
          const at = local(event);
          const sx = Math.max(0, Math.min(1, (at.x - left) / plotW));
          const sy = Math.max(0, Math.min(1, (TOP + plotH - at.y) / plotH));
          if (is === 'zoom') {
            // Ctrl and the wheel is the browser's zoom of the page anywhere else; over a chart it is the chart's alone.
            event.preventDefault();
            const pixels = wheelPixels(event.deltaY, event.deltaMode, height);
            // The wheel zooms the x axis, or the y axis where the bar says the y axis alone.
            if (xs || tools.axes === 'y') zoomAt(wheelFactor(pixels), 0, sx, sy, tools.axes === 'y' ? 'y' : 'x');
            else {
              turned.current = Math.sign(turned.current) === -Math.sign(pixels) ? pixels : turned.current + pixels;
              const steps = Math.trunc(turned.current / PLACE_PIXELS);
              turned.current -= steps * PLACE_PIXELS;
              if (steps !== 0) zoomAt(1, -steps, sx, sy, 'x');
            }
            return;
          }
          // Panned only while zoomed: else the wheel goes on to the page, which scrolls sideways where it can.
          const pixels = wheelPixels(panPixels(event), event.deltaMode, plotW);
          const from = { x: xNow, y: yNow, win, zoom };
          let next: Zoom | null | undefined;
          if (xs) next = pannedFrom(from, -pixels, 0, 'x');
          else {
            turned.current += pixels;
            const steps = Math.trunc(turned.current / PLACE_PIXELS);
            turned.current -= steps * PLACE_PIXELS;
            next = steps === 0 ? (win && (win.lo > 0 || win.hi < count - 1) ? zoom : undefined) : pannedFrom(from, -steps * band, 0, 'x');
          }
          if (next === undefined) return;
          event.preventDefault();
          if (next !== zoom) (setEased(false), setZoom(next));
        }}
        onDblClick={() => setZoom(null)}
        onKeyDown={(event) => {
          const now = shown === null ? -1 : stops.findIndex((one) => one.at === shown);
          const step = { ArrowRight: now + 1, ArrowLeft: now < 0 ? stops.length - 1 : now - 1, Home: 0, End: stops.length - 1 }[event.key];
          if (step !== undefined && stops.length > 0) {
            event.preventDefault();
            const stop = stops[Math.max(0, Math.min(stops.length - 1, step))]!;
            setHover({ at: stop.at, x: stop.x, y: stop.y });
          } else if (event.key === 'Enter' && shown !== null && onPick && plot.rows) {
            event.preventDefault();
            onPick(plot.rows[shown]!);
          } else if (event.key === 'Escape' && (shown !== null || chosen !== null)) {
            event.stopPropagation();
            if (shown !== null) setHover(null);
            else setChosen(null);
          }
        }}
        onFocusOut={() => setHover(null)}
        data-picks={onPick && plot.rows ? '' : undefined}
        data-zoomed={zoom ? '' : undefined}
        data-chosen={chosen ? '' : undefined}
        data-held={!zoom && clipped ? '' : undefined}
      >
        {width > 0 && (
          <svg width={width} height={height} role="img" aria-label={`${title}, ${kind === 'stacked' ? 'stacked bars' : kind} over ${count} ${plot.axis || 'places'}`} data-kind={kind} data-scale={scale.log ? 'log' : 'linear'}>
            <defs>
              <clipPath id={clip}>
                <rect x={left - 5} y={TOP - 5} width={plotW + 10} height={plotH + 10} />
              </clipPath>
            </defs>
            {shown !== null && !xScale && kind !== 'scatter' && <rect class="chart-band" x={left + band * (shown - first)} y={TOP} width={band} height={plotH} />}
            {scale.ticks.map((tick, nth) => {
              const y = yOf(tick);
              if (y === null) return null;
              return (
                <g key={tick}>
                  <line class={tick === 0 || ((scale.log || yHeld) && nth === 0) ? 'chart-base' : 'chart-grid'} x1={left} x2={left + plotW} y1={y} y2={y} />
                  <text class="chart-tick" x={left - 6} y={y + 4} text-anchor="end">
                    {ticks[nth]}
                  </text>
                </g>
              );
            })}
            {xScale
              ? xScale.ticks.map((tick) => {
                  const share = shareOf(xScale, tick);
                  if (share === null || share < -0.001 || share > 1.001) return null;
                  return (
                    <text key={tick} class="chart-tick chart-xtick" x={left + share * plotW} y={TOP + plotH + 16} text-anchor="middle">
                      {timed ? timed.said[timed.ticks.indexOf(tick)] : tickSaid(tick, xScale)}
                    </text>
                  );
                })
              : plot.labels.map((label, at) =>
                  !inWindow(at) || (at - first) % every !== 0 ? null : slanted ? (
                    <text key={at} class="chart-tick chart-label" x={xOf(at)} y={TOP + plotH + 12} text-anchor="end" transform={`rotate(-40 ${xOf(at)} ${TOP + plotH + 12})`}>
                      {shortened(label)}
                    </text>
                  ) : (
                    <text key={at} class="chart-tick chart-label" x={xOf(at)} y={TOP + plotH + 16} text-anchor="middle">
                      {shortened(label)}
                    </text>
                  ),
                )}
            {shown !== null && (xScale || kind === 'lines') && kind !== 'scatter' && kind !== 'bars' && !stacked && <line class="chart-cross" x1={xOf(shown)} x2={xOf(shown)} y1={TOP} y2={TOP + plotH} />}
            {/* Drawn anew as a box or a press zooms it, which settles in where motion is welcome (`charts.css`); moved by a wheel or a pan, as it is. */}
            <g key={eased ? JSON.stringify(zoom) : 'moved'} class={classes('chart-marks', zoom && eased && 'chart-zoomed')} clip-path={clipped ? `url(#${clip})` : undefined}>
              {marks}
            </g>
            {box && <rect class="chart-zoom-box" x={Math.min(box.x0, box.x1)} y={Math.min(box.y0, box.y1)} width={Math.abs(box.x1 - box.x0)} height={Math.abs(box.y1 - box.y0)} />}
            <text class="chart-axis" x={left + plotW / 2} y={height - 6} text-anchor="middle">
              {plot.axis}
            </text>
          </svg>
        )}
        {shown !== null && hover && <Tip plot={plot} series={panel.series} at={shown} x={xOf(shown)} y={hover.y} width={width} scatter={kind === 'scatter'} opens={onPick !== undefined && !!plot.rows} />}
      </div>
    </div>
  );
}

