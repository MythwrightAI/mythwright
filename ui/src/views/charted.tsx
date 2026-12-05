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
// twice. Pointing anywhere over a panel reads off the nearest place along
// the x axis, every series there with the value as it was written.
//
// Along a time (`charttime.ts`) the x axis is ruled in hours, days, weeks
// or months as its span asks. Coloured by a column, each of its values is
// a series with a colour of its own (`toneOf`), named in the legend under
// the column's name; pointing at a point says its row, and pressing it
// opens the row (`onPick`), where the page says what opening one is.

import type { ComponentChildren } from 'preact';
import { useLayoutEffect, useRef, useState } from 'preact/hooks';
import { extentOf, MOST_COLOURS, scaleOf, shareOf, tickSaid } from '../charts.ts';
import type { Kind, Panel, Plotted, Scale, Series } from '../charts.ts';
import { timeScale } from '../charttime.ts';
import { hueVar, isHue } from '../hues.ts';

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

/** A series' colour, as a property its marks are drawn with. */
export const colourOf = (slot: number) => ({ '--c': `var(--chart-${(slot % 8) + 1})` });

/**
 * The colours of the values a chart's points are coloured by, in order: the palette's but its orange, which is the
 * page's own accent and would read as something chosen. Other, the rest of them, is the page's quiet colour.
 */
const TONES = [1, 3, 7, 5, 8, 6, 4];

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

/** One panel: the series of one unit, on one scale. */
function PanelChart({ plot, panel, kind, log, tall, onPick }: { plot: Plotted; panel: Panel; kind: Kind; log: boolean; tall: boolean; onPick?: (row: number) => void }) {
  const host = useRef<HTMLDivElement>(null);
  const { width, height: room } = useBox(host);
  const [hover, setHover] = useState<{ at: number; x: number; y: number } | null>(null);
  const stacked = kind === 'stacked';
  const logged = log && !stacked;
  const height = tall ? Math.max(HEIGHT, room) : HEIGHT;
  const extent = extentOf(panel, stacked, logged) ?? { lo: 0, hi: logged ? 10 : 1 };
  const scale: Scale = scaleOf(extent.lo, extent.hi, { log: logged, zero: kind === 'bars' || stacked, count: height > 420 ? 7 : 4 });
  const ticks = scale.ticks.map((tick) => tickSaid(tick, scale, panel.unit));
  const left = 12 + Math.max(...ticks.map((tick) => tick.length)) * LETTER;
  const plotW = Math.max(40, width - left - RIGHT);
  const count = plot.labels.length;
  const band = plotW / Math.max(1, count);
  const xs = plot.xs;
  // Along a time, ruled at what a person reads (`timeScale`); each ruling's words are wider than a number's.
  const xCount = Math.max(2, Math.min(6, Math.floor(plotW / (plot.time ? 84 : 70))));
  const lowest = xs && xs.length > 0 ? xs.reduce((a, b) => Math.min(a, b)) : 0;
  const highest = xs && xs.length > 0 ? xs.reduce((a, b) => Math.max(a, b)) : 0;
  const timed = xs && xs.length > 0 && plot.time ? timeScale(lowest, highest, xCount) : null;
  const xScale = timed ?? (xs && xs.length > 0 ? scaleOf(lowest, highest, { count: xCount }) : null);
  const longest = Math.min(LONGEST, Math.max(1, ...plot.labels.map((label) => label.length)));
  // Places too many to be written side by side are written slanted, and every so many where even that has no room.
  const slanted = !xScale && longest * LETTER > band - 6;
  const every = slanted ? Math.max(1, Math.ceil(13 / band)) : 1;
  const bottom = 24 + (slanted ? Math.min(96, longest * LETTER * 0.72 + 12) : 18);
  const plotH = Math.max(40, height - TOP - bottom);
  const yOf = (value: number) => {
    const share = shareOf(scale, value);
    return share === null ? null : TOP + plotH - Math.max(0, Math.min(1, share)) * plotH;
  };
  const xOf = (at: number) => (xScale && xs ? left + (shareOf(xScale, xs[at]!) ?? 0) * plotW : left + band * (at + 0.5));
  const base = logged ? TOP + plotH : yOf(0)!;

  const marks: ComponentChildren[] = [];
  if (kind === 'bars') {
    const many = panel.series.length;
    const barW = Math.max(1, Math.min(24, (band * 0.8 - (many - 1) * 2) / many));
    const group = many * barW + (many - 1) * 2;
    panel.series.forEach((one, nth) => {
      const bars = one.values.map((value, at) => {
        const end = value === null ? null : yOf(value);
        if (value === null || value === 0 || end === null) return null;
        const x = xOf(at) - group / 2 + nth * (barW + 2);
        return <path key={at} class="chart-bar" d={barPath(x, base, end, barW)} data-series={one.name} data-at={at} data-value={value} />;
      });
      marks.push(
        <g key={one.name} style={toneOf(one)}>
          {bars}
        </g>,
      );
    });
  } else if (stacked) {
    const barW = Math.max(1, Math.min(24, band * 0.6));
    const segments: ComponentChildren[][] = panel.series.map(() => []);
    for (let at = 0; at < count; at++) {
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
        segments[nth]!.push(<path key={at} class="chart-bar" d={barPath(xOf(at) - barW / 2, start, end, barW, last)} data-series={one.name} data-at={at} data-value={value} />);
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
      const points = one.values.map((value, at) => (value === null ? null : yOf(value)) === null ? null : { x: xOf(at), y: yOf(value!)!, at, value: value! });
      let path = '';
      let gone = true;
      for (const point of points) {
        if (!point) {
          gone = true;
          continue;
        }
        path += `${gone ? 'M' : 'L'}${point.x.toFixed(1)},${point.y.toFixed(1)}`;
        gone = false;
      }
      marks.push(
        <g key={one.name} style={toneOf(one)} data-series={one.name}>
          {kind === 'lines' && path && <path class="chart-line" d={path} data-series={one.name} />}
          {points.map((point) => point && (kind === 'scatter' || count <= 60 || hover?.at === point.at) && <g key={point.at} data-at={point.at} data-value={point.value} class="chart-mark"><Mark slot={shapeOf(one)} x={point.x} y={point.y} /></g>)}
        </g>,
      );
    });
  }

  const nearest = (x: number, y: number): number | null => {
    if (count === 0) return null;
    if (kind === 'scatter') {
      let best: number | null = null;
      let far = Infinity;
      for (const one of panel.series) {
        one.values.forEach((value, at) => {
          const py = value === null ? null : yOf(value);
          if (py === null) return;
          const away = Math.hypot(xOf(at) - x, py - y);
          if (away < far) [best, far] = [at, away];
        });
      }
      return best;
    }
    if (!xScale) return Math.max(0, Math.min(count - 1, Math.floor((x - left) / band)));
    let best = 0;
    for (let at = 1; at < count; at++) if (Math.abs(xOf(at) - x) < Math.abs(xOf(best) - x)) best = at;
    return best;
  };
  const shown = hover && hover.at < count ? hover.at : null;
  const title = panelTitle(panel);
  // A point is pressed where it is near, and opens its row; anywhere else nothing is.
  const picked = (x: number, y: number): number | null => {
    if (!onPick || !plot.rows) return null;
    const at = nearest(x, y);
    if (at === null) return null;
    const near = panel.series.some((one) => {
      const value = one.values[at];
      const py = value === null || value === undefined ? null : yOf(value);
      return py !== null && Math.hypot(xOf(at) - x, py - y) <= 14;
    });
    return near ? at : null;
  };

  return (
    <div class="chart-panel">
      <div class="chart-panel-title">{title}</div>
      <div
        ref={host}
        class="chart-plot"
        style={tall ? undefined : { height: `${HEIGHT}px` }}
        onPointerMove={(event) => {
          const box = event.currentTarget.getBoundingClientRect();
          const x = event.clientX - box.left;
          const y = event.clientY - box.top;
          const at = nearest(x, y);
          setHover(at === null ? null : { at, x, y });
        }}
        onPointerLeave={() => setHover(null)}
        onClick={(event) => {
          const box = event.currentTarget.getBoundingClientRect();
          const at = picked(event.clientX - box.left, event.clientY - box.top);
          if (at !== null && plot.rows) onPick?.(plot.rows[at]!);
        }}
        data-picks={onPick && plot.rows ? '' : undefined}
      >
        {width > 0 && (
          <svg width={width} height={height} role="img" aria-label={`${title}, ${kind === 'stacked' ? 'stacked bars' : kind} over ${count} ${plot.axis || 'places'}`} data-kind={kind} data-scale={scale.log ? 'log' : 'linear'}>
            {shown !== null && !xScale && kind !== 'scatter' && <rect class="chart-band" x={left + band * shown} y={TOP} width={band} height={plotH} />}
            {scale.ticks.map((tick, nth) => {
              const y = yOf(tick);
              if (y === null) return null;
              return (
                <g key={tick}>
                  <line class={tick === 0 || (scale.log && nth === 0) ? 'chart-base' : 'chart-grid'} x1={left} x2={left + plotW} y1={y} y2={y} />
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
                  at % every !== 0 ? null : slanted ? (
                    <text key={at} class="chart-tick chart-label" x={xOf(at)} y={TOP + plotH + 12} text-anchor="end" transform={`rotate(-40 ${xOf(at)} ${TOP + plotH + 12})`}>
                      {shortened(label)}
                    </text>
                  ) : (
                    <text key={at} class="chart-tick chart-label" x={xOf(at)} y={TOP + plotH + 16} text-anchor="middle">
                      {shortened(label)}
                    </text>
                  ),
                )}
            {shown !== null && (xScale || kind === 'lines') && kind !== 'scatter' && <line class="chart-cross" x1={xOf(shown)} x2={xOf(shown)} y1={TOP} y2={TOP + plotH} />}
            {marks}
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

/** A chart's panels, a unit each, side by side as there is room. */
export function Panels({ plot, kind, log, tall, onPick }: { plot: Plotted; kind: Kind; log: boolean; tall: boolean; onPick?: (row: number) => void }) {
  return (
    <div class="chart-panels" data-panels={plot.panels.length}>
      {plot.panels.map((panel) => (
        <PanelChart key={`${panel.unit}:${panel.series.map((one) => one.name).join(',')}`} plot={plot} panel={panel} kind={kind} log={log} tall={tall} onPick={onPick} />
      ))}
    </div>
  );
}
