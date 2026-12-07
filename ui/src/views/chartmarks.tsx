// What a chart's marks are drawn as, and what is said of them beside the
// plot (`charted.tsx`): each series its own colour and its own shape of
// point, so that identity is never colour alone; the tip said on pointing
// at a place; and the legend, each series of which is a button that shows
// or hides it (card 990), as the chart's bar does too (`chartbar.tsx`).

import { MOST_COLOURS } from '../charts.ts';
import type { Kind, Plotted, Series } from '../charts.ts';
import { hueVar, isHue } from '../hues.ts';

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
export const shapeOf = (one: Pick<Series, 'slot' | 'tone'>) => one.tone ?? one.slot;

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

/** What is said on pointing at a place: where it is, and each series there as its cell said it. */
export function Tip({ plot, series, at, x, y, width, scatter, opens }: { plot: Plotted; series: Series[]; at: number; x: number; y: number; width: number; scatter: boolean; opens: boolean }) {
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

/**
 * The series a chart draws, named beside their colour and shape: there for two or more. Where `onToggle` is given each
 * is a button that hides it, or shows it again; a hidden one is drawn faint here, and not at all on the plot.
 */
export function Legend({ plot, kind, hidden, onToggle }: { plot: Plotted; kind: Kind; hidden?: ReadonlySet<string>; onToggle?: (name: string) => void }) {
  const all = plot.panels.flatMap((panel) => panel.series);
  // Coloured by a column, the legend says its values under its name, even one alone.
  if (all.length < 2 && !plot.colour) return null;
  const key = (one: Series) => (
    <svg width="22" height="12" aria-hidden="true">
      {kind === 'bars' || kind === 'stacked' ? <rect class="chart-bar" x="5" y="0.5" width="11" height="11" rx="2.5" /> : <>{kind === 'lines' && <line class="chart-line" x1="1" x2="21" y1="6" y2="6" />}<Mark slot={shapeOf(one)} x={11} y={6} r={3.6} /></>}
    </svg>
  );
  return (
    <ul class="chart-legend" aria-label={plot.colour ? `Coloured by ${plot.colour}` : 'Series'}>
      {plot.colour && (
        <li class="chart-legend-head" aria-hidden="true">
          {plot.colour}
        </li>
      )}
      {all.map((one) => {
        const off = hidden?.has(one.name) ?? false;
        return (
          <li key={one.name} style={toneOf(one)} data-hidden={off ? '' : undefined} title={one.about}>
            {onToggle ? (
              <button type="button" class="ghost chart-legend-key" aria-pressed={!off} title={off ? `Show ${one.name}` : `Hide ${one.name}`} onClick={() => onToggle(one.name)}>
                {key(one)}
                {one.name}
                {/* A value's longer name beside it, where its choice says one; hovered, what it means (`described.ts`, card 999). */}
                {one.label && <span class="chart-legend-label">{one.label}</span>}
              </button>
            ) : (
              <>
                {key(one)}
                {one.name}
                {/* A value's longer name beside it, where its choice says one; hovered, what it means (`described.ts`, card 999). */}
                {one.label && <span class="chart-legend-label">{one.label}</span>}
              </>
            )}
          </li>
        );
      })}
    </ul>
  );
}
