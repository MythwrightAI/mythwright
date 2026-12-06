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
// Reset ends. A plain wheel scrolls the page, zoomed or not. A view may
// hold either axis to a range of its own (`held`), which the panel's head
// says.
//
// Along a time (`charttime.ts`) the x axis is ruled in hours, days, weeks
// or months as its span asks. Coloured by a column, each of its values is
// a series with a colour of its own (`toneOf`), named in the legend under
// the column's name; pointing at a point says its row, and pressing it
// opens the row (`onPick`), where the page says what opening one is.

import type { ComponentChildren } from 'preact';
import { useLayoutEffect, useMemo, useRef, useState } from 'preact/hooks';
import { extentOf, MOST_COLOURS, scaleOf, shareOf, tickSaid } from '../charts.ts';
import type { Kind, Panel, Plotted, Scale, Series } from '../charts.ts';
import { timeScale } from '../charttime.ts';
import { barAt, boundsOf, DRAGGED, draggedAlong, heldRange, heldScale, keptNumber, nearestAlong, nearestPoint, overPlot, pannedBy, panPixels, PLACE_PIXELS, placesAlong, placesAround, placesPanned, rangeSaid, timeSaid, valueAt, wheelFactor, wheelIs, wheelPixels, zoomedAround } from '../chartzoom.ts';
import type { Bar, Held, Plot, Range, Spot } from '../chartzoom.ts';
import { hueVar, isHue } from '../hues.ts';
import { classes } from '../util.ts';

/** How tall a panel is drawn where it is read among words; in full screen it takes the room there is. */
const HEIGHT = 240;
const TOP = 10;
const RIGHT = 14;
/** How wide a letter of the rulings' words is taken to be, to make room for them. */
const LETTER = 6.6;
/** The longest a place along the x axis is written under it; whole in what is said on pointing at it. */
const LONGEST = 18;

/** The shape each series' points are drawn as, in the order of the palette. */
const SHAPES = ['circle', 'square', 'triangle', 'diamond', 'down', 'plus', 'cross', 'bar'] as const;

/**
 * The colours of the values a chart's points are coloured by, in order: the palette's but its orange, which is the
 * page's own accent and would read as something chosen. Other, the rest of them, is the page's quiet colour.
 */
const TONES = [1, 3, 7, 5, 8, 6, 4];

/** A series' colour, as a property its marks are drawn with: in the order of `TONES`, the orange only for an eighth. */
export const colourOf = (slot: number) => ({ '--c': `var(--chart-${[...TONES, 2][slot % 8]})` });

/**
 * A series' colour: where its points are coloured by a column, its value's, the colour its option is drawn in where the
 * choice says one (`hues.ts`) and the palette's in order where not; else its column's.
 */
export const toneOf = (one: Pick<Series, 'slot' | 'tone' | 'hue'>) =>
  one.tone === undefined ? colourOf(one.slot) : { '--c': isHue(one.hue) ? hueVar(one.hue) : one.tone >= MOST_COLOURS ? 'var(--faint)' : `var(--chart-${TONES[one.tone % TONES.length]})` };

/** The shape a series' points are drawn as: its value's, where its points are coloured by a column, else its column's. */
const shapeOf = (one: Pick<Series, 'slot' | 'tone'>) => one.tone ?? one.slot;

/** A point of a series at `x`, `y`: its shape, filled with its colour, ringed with the page's. */
export function Mark({ slot, x, y, r = 4.5 }: { slot: number; x: number; y: number; r?: number }) {
  const shape = SHAPES[slot % SHAPES.length]!;
  const at = (points: [number, number][]) => points.map(([dx, dy]) => `${(x + dx * r).toFixed(1)},${(y + dy * r).toFixed(1)}`).join(' ');
  if (shape === 'circle') return <circle class="chart-point" cx={x} cy={y} r={r} />;
  if (shape === 'square') return <rect class="chart-point" x={x - r * 0.85} y={y - r * 0.85} width={r * 1.7} height={r * 1.7} rx={1} />;
  if (shape === 'triangle') return <polygon class="chart-point" points={at([[0, -1.15], [1.05, 0.75], [-1.05, 0.75]])} />;
  if (shape === 'down') return <polygon class="chart-point" points={at([[0, 1.15], [1.05, -0.75], [-1.05, -0.75]])} />;
  if (shape === 'diamond') return <polygon class="chart-point" points={at([[0, -1.2], [1.1, 0], [0, 1.2], [-1.1, 0]])} />;
  if (shape === 'plus') return <polygon class="chart-point" points={at([[-0.35, -1], [0.35, -1], [0.35, -0.35], [1, -0.35], [1, 0.35], [0.35, 0.35], [0.35, 1], [-0.35, 1], [-0.35, 0.35], [-1, 0.35], [-1, -0.35], [-0.35, -0.35]])} />;
  if (shape === 'cross') return <polygon class="chart-point" points={at([[-1, -0.6], [-0.6, -1], [0, -0.4], [0.6, -1], [1, -0.6], [0.4, 0], [1, 0.6], [0.6, 1], [0, 0.4], [-0.6, 1], [-1, 0.6], [-0.4, 0]])} />;
  return <rect class="chart-point" x={x - r * 1.1} y={y - r * 0.5} width={r * 2.2} height={r} rx={1} />;
}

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
function useBox(host: { current: HTMLElement | null }): { width: number; height: number } {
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

/** What a page that keeps a chart's range does with a zoom kept: of an x axis of words, nothing of x. */
export type Keep = (range: { x?: Range; y?: Range }) => void;

/** How many panels have been drawn, which names each one's clip uniquely on the page. */
let clips = 0;

/** One panel: the series of one unit, on one scale. */
function PanelChart({ plot, panel, kind, log, tall, small, onPick, held, onKeep }: { plot: Plotted; panel: Panel; kind: Kind; log: boolean; tall: boolean; small?: number; onPick?: (row: number) => void; held?: Held; onKeep?: Keep }) {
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
        return <path key={at} class="chart-bar" d={barPath(x, base, end, barW)} data-series={one.name} data-at={at} data-value={value} />;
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
        segments[nth]!.push(<path key={at} class="chart-bar" d={barPath(x, start, end, barW, last)} data-series={one.name} data-at={at} data-value={value} />);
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
      for (const point of points) {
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
          {points.map((point) => point && (kind === 'scatter' || count <= 60 || hover?.at === point.at) && <g key={point.at} data-at={point.at} data-value={point.value} class="chart-mark"><Mark slot={shapeOf(one)} x={point.x} y={point.y} /></g>)}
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
  const title = panelTitle(panel);
  const local = (event: { clientX: number; clientY: number; currentTarget: EventTarget | null }) => {
    const rect = (event.currentTarget as HTMLElement).getBoundingClientRect();
    return { x: event.clientX - rect.left, y: event.clientY - rect.top };
  };
  // A box dragged far enough along an axis zooms it to what the box took in; the other axis stays as it was drawn.
  const zoomed = (drawn: { x0: number; y0: number; x1: number; y1: number }): Zoom | null => {
    const x = xScale ? draggedAlong(drawn.x0 - left, drawn.x1 - left, plotW, (share) => valueAt(xScale, share)) : placesAlong(drawn.x0 - left, drawn.x1 - left, band, first, count);
    const y = draggedAlong(TOP + plotH - drawn.y0, TOP + plotH - drawn.y1, plotH, (share) => valueAt(scale, share));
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

  return (
    <div class="chart-panel">
      <div class="chart-panel-head">
        <div class="chart-panel-title">{title}</div>
        {parts.length > 0 && (
          <span class="chart-held faint" title={zoom ? 'Zoomed in by a box dragged over it or by Ctrl and the wheel: double-click the chart or Reset zoom to go back' : "Held to this range in the view's chart settings"}>
            {zoom ? 'Zoomed' : 'Held'}: {parts.join(' · ')}
          </span>
        )}
        <span class="grow" />
        {keeps && (
          <button type="button" class="ghost chart-keep" title="Hold this chart to this range in its view's settings, so that it opens so" onClick={() => (onKeep!({ ...(zoom.x && xs ? { x: zoom.x } : {}), ...(zoom.y ? { y: zoom.y } : {}) }), setZoom(null))}>
            Keep range
          </button>
        )}
        {zoom && (
          <button type="button" class="ghost chart-reset" onClick={() => setZoom(null)}>
            Reset zoom
          </button>
        )}
      </div>
      <div
        ref={host}
        class="chart-plot"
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
          event.currentTarget.setPointerCapture(event.pointerId);
        }}
        onPointerMove={(event) => {
          const { x, y } = local(event);
          const from = begun.current;
          if (from && (box || Math.abs(x - from.x) >= DRAGGED || Math.abs(y - from.y) >= DRAGGED)) {
            setBox({ x0: from.x, y0: from.y, x1: Math.max(left, Math.min(left + plotW, x)), y1: Math.max(TOP, Math.min(TOP + plotH, y)) });
            setHover(null);
            return;
          }
          const at = near(x, y);
          setHover(at === null ? null : { at, x, y });
        }}
        onPointerUp={() => {
          begun.current = null;
          if (!box) return;
          dragged.current = true;
          setBox(null);
          const next = zoomed(box);
          if (next) (setEased(true), setZoom(next));
        }}
        onPointerCancel={() => {
          begun.current = null;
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
            if (xs) zoomAt(wheelFactor(pixels), 0, sx, sy, 'x');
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
          } else if (event.key === 'Escape' && shown !== null) {
            event.stopPropagation();
            setHover(null);
          } else if (event.key === '0' && zoom) setZoom(null);
        }}
        onFocusOut={() => setHover(null)}
        data-picks={onPick && plot.rows ? '' : undefined}
        data-zoomed={zoom ? '' : undefined}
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

/** What is said on pointing at a place: where it is, and each series there as its cell said it. */
function Tip({ plot, series, at, x, y, width, scatter, opens }: { plot: Plotted; series: Series[]; at: number; x: number; y: number; width: number; scatter: boolean; opens: boolean }) {
  // A place that is one row says that row: what it is known by, then where it is along the x axis.
  const row = plot.rows ? at : null;
  const head = row !== null ? plot.names[at] : scatter ? `${plot.names[at] ?? ''}${plot.names[at] !== plot.labels[at] ? ` · ${plot.axis} ${plot.labels[at]}` : ''}` : plot.labels[at];
  // Coloured by a column, a row is in one series alone: the others say nothing of it.
  const said = plot.colour ? series.filter((one) => one.values[at] !== null && one.values[at] !== undefined) : series;
  const right = x > width / 2;
  return (
    <div class="chart-tip" role="status" style={{ top: `${Math.max(0, y - 12)}px`, ...(right ? { right: `${width - x + 12}px` } : { left: `${x + 12}px` }) }}>
      <div class="chart-tip-head">{head || '(none)'}</div>
      {row !== null && (
        <div class="chart-tip-line">
          <span class="grow">{plot.axis}</span>
          <strong>{plot.labels[at] || '—'}</strong>
        </div>
      )}
      {said.map((one) => (
        <div key={one.name} class="chart-tip-line" style={toneOf(one)}>
          <span class="chart-key" aria-hidden="true" />
          <span class="grow">{one.of ?? one.name}</span>
          <strong>{one.texts[at] || '—'}</strong>
        </div>
      ))}
      {(plot.told ?? []).map((one) => (
        <div key={one.name} class="chart-tip-line">
          <span class="grow">{one.name}</span>
          <strong>{one.texts[at] || '—'}</strong>
        </div>
      ))}
      {opens && <div class="chart-tip-more faint">Press to open</div>}
    </div>
  );
}

/** The series a chart draws, named beside their colour and shape: there for two or more. */
export function Legend({ plot, kind }: { plot: Plotted; kind: Kind }) {
  const all = plot.panels.flatMap((panel) => panel.series);
  // Coloured by a column, the legend says its values under its name, even one alone.
  if (all.length < 2 && !plot.colour) return null;
  return (
    <ul class="chart-legend" aria-label={plot.colour ? `Coloured by ${plot.colour}` : 'Series'}>
      {plot.colour && (
        <li class="chart-legend-head" aria-hidden="true">
          {plot.colour}
        </li>
      )}
      {all.map((one) => (
        <li key={one.name} style={toneOf(one)}>
          <svg width="22" height="12" aria-hidden="true">
            {kind === 'bars' || kind === 'stacked' ? <rect class="chart-bar" x="5" y="0.5" width="11" height="11" rx="2.5" /> : <>{kind === 'lines' && <line class="chart-line" x1="1" x2="21" y1="6" y2="6" />}<Mark slot={shapeOf(one)} x={11} y={6} r={3.6} /></>}
          </svg>
          {one.name}
        </li>
      ))}
    </ul>
  );
}

/**
 * A chart's panels, a unit each, side by side as there is room. `held` is the range its view holds each axis to, where it
 * holds one, and `onKeep` keeps a zoom as that range; `small` is how tall a panel is where it is read among other things.
 */
export function Panels({ plot, kind, log, tall, small, onPick, held, onKeep }: { plot: Plotted; kind: Kind; log: boolean; tall: boolean; small?: number; onPick?: (row: number) => void; held?: Held; onKeep?: Keep }) {
  return (
    <div class="chart-panels" data-panels={plot.panels.length}>
      {plot.panels.map((panel) => (
        <PanelChart key={`${panel.unit}:${panel.series.map((one) => one.name).join(',')}`} plot={plot} panel={panel} kind={kind} log={log} tall={tall} small={small} onPick={onPick} held={held} onKeep={onKeep} />
      ))}
    </div>
  );
}
