// A chart's panels with a bar of the ways to work them (card 990; the
// owner, 2026-12-05: a bar "at the top centre of a chart with more advanced
// ways to work the graph"), shown while the pointer is over the chart or the
// keyboard is in it, in a row of its own over the panels so that it never
// covers a point. Each is a small button with a tooltip that says its keys,
// a command of its own (`chartcommands.ts`), heard where the keyboard is on
// a plot: what a drag does (zoom into a box, pan, choose points), which axes
// are zoomed (x, y or both), zoom in, out and Reset, the same zoom a box and
// the wheel make (`charted.tsx`); a log scale, kept with the view where the
// page keeps one (`onLog`); each series shown or hidden, as the legend's
// buttons do too; the points in range copied as CSV, the chart saved as a
// picture or a drawing (`chartsaved.ts`); and full screen. Narrower than
// `FOLDS`, as on a phone, zooming stays in the bar and the rest are in a
// menu under More. Beside zoom out, the zoom as a percentage, typed or turned
// with the wheel (card 1060, `chartlevel.tsx`).

import { toClipboard } from '../clipboard.ts';
import { useCallback, useEffect, useRef, useState } from 'preact/hooks';
import { Fragment } from 'preact';
import type { ComponentChildren } from 'preact';
import { CHART_ZOOMS, controlChart } from '../chartcommands.ts';
import type { Kind, Plotted } from '../charts.ts';
import { chartSvg, fileNamed, pictureOf, pointsCsv, saved } from '../chartsaved.ts';
import type { Held } from '../chartzoom.ts';
import { keysShown } from '../commands.ts';
import { keymap, mac } from '../keymapkept.ts';
import { classes } from '../util.ts';
import { PanelChart, panelTitle, useBox } from './charted.tsx';
import type { Axes, Dragging, Keep, Tools, Works } from './charted.tsx';
import { ZoomLevel } from './chartlevel.tsx';
import { Legend } from './chartmarks.tsx';
import { FullBox, useFullScreen } from './fullscreen.tsx';
import type { FullScreen } from './fullscreen.tsx';

/** How wide a chart is, in pixels, under which its bar folds all but zooming into a menu. */
const FOLDS = 560;

/** The keys a command is bound to where the keyboard is on a chart, as they are shown (`Shift+L`): a key alone first. */
function keysOf(id: string): string | null {
  const all = keymap.value.bindings.filter((one) => one.command === id && one.context === 'graph');
  const bound = all.find((one) => !one.keys.includes('+') && !one.keys.includes(' ')) ?? all[0];
  return bound ? keysShown(bound.keys, mac).map((press) => press.join('+')).join(' ') : null;
}

/** A command's tooltip: what it does, and its keys. */
function said(words: string, id: string): string {
  const keys = keysOf(id);
  return keys ? `${words} (${keys})` : words;
}

/** The small drawings of the bar's buttons, 16 pixels square, drawn in the button's colour. */
const ICONS: Record<string, ComponentChildren> = {
  zoom: <><rect x="2" y="2" width="9" height="9" rx="1" stroke-dasharray="2 1.6" /><path d="M10 10l4 4" /></>,
  pan: <path d="M8 1.5v13M1.5 8h13M8 1.5l-2 2M8 1.5l2 2M8 14.5l-2-2M8 14.5l2-2M1.5 8l2-2M1.5 8l2 2M14.5 8l-2-2M14.5 8l-2 2" />,
  choose: <><rect x="1.5" y="1.5" width="13" height="13" rx="1.5" stroke-dasharray="2 1.8" /><circle cx="6" cy="9" r="1.2" fill="currentColor" /><circle cx="10" cy="6" r="1.2" fill="currentColor" /></>,
  x: <path d="M1.5 8h13M1.5 8l3-3M1.5 8l3 3M14.5 8l-3-3M14.5 8l-3 3" />,
  y: <path d="M8 1.5v13M8 1.5l-3 3M8 1.5l3 3M8 14.5l-3-3M8 14.5l3-3" />,
  xy: <path d="M2 14V2M2 14h12M5 11l7-7M12 4H8.5M12 4v3.5" />,
  in: <><circle cx="7" cy="7" r="4.8" /><path d="M10.5 10.5L14.5 14.5M5 7h4M7 5v4" /></>,
  out: <><circle cx="7" cy="7" r="4.8" /><path d="M10.5 10.5L14.5 14.5M5 7h4" /></>,
  reset: <><path d="M2.5 8a5.5 5.5 0 1 0 1.6-3.9" /><path d="M2.2 2.2v3.4h3.4" /></>,
  log: <path d="M2 14h12M2 14V2M4 12.5c2-.5 3.2-2.6 4.2-5.2C9.2 4.8 11 3 14 2.5" />,
  series: <><circle cx="4" cy="4" r="1.6" /><circle cx="4" cy="8" r="1.6" fill="currentColor" /><circle cx="4" cy="12" r="1.6" /><path d="M8 4h6M8 8h6M8 12h6" /></>,
  copy: <><rect x="5" y="5" width="9" height="9" rx="1.5" /><path d="M11 5V3a1 1 0 0 0-1-1H3a1 1 0 0 0-1 1v7a1 1 0 0 0 1 1h2" /></>,
  png: <><rect x="1.5" y="2.5" width="13" height="11" rx="1.5" /><circle cx="5.5" cy="6.5" r="1.3" /><path d="M14.5 11l-4-4-7 6.5" /></>,
  svg: <><path d="M3 13l3-9 4 6 3-7" /><circle cx="3" cy="13" r="1.3" /><circle cx="13" cy="3" r="1.3" /></>,
  full: <path d="M2 6V2h4M10 2h4v4M14 10v4h-4M6 14H2v-4" />,
  more: <><circle cx="3.5" cy="8" r="1.2" fill="currentColor" /><circle cx="8" cy="8" r="1.2" fill="currentColor" /><circle cx="12.5" cy="8" r="1.2" fill="currentColor" /></>,
};

/** One of the bar's buttons: a drawing, its words for whoever cannot see it and in its tooltip, with its keys. */
function Tool({ icon, words, id, pressed, onPress, menu, open }: { icon: string; words: string; id?: string; pressed?: boolean; onPress: () => void; menu?: boolean; open?: boolean }) {
  return (
    <button
      type="button"
      class="ghost chart-tool"
      aria-label={words}
      title={id ? said(words, id) : words}
      aria-pressed={pressed}
      aria-haspopup={menu ? 'menu' : undefined}
      aria-expanded={menu ? open : undefined}
      data-tool={icon}
      onClick={onPress}
    >
      <svg width="16" height="16" viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="1.4" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
        {ICONS[icon]}
      </svg>
    </button>
  );
}

/** What a chart is drawn by, from the page that shows it, beside what `PanelChart` is. */
interface Charted {
  plot: Plotted;
  kind: Kind;
  log: boolean;
  tall: boolean;
  small?: number;
  onPick?: (row: number) => void;
  held?: Held;
  onKeep?: Keep;
  /** Whether a legend of its series is drawn over the panels. */
  legend?: boolean;
  /** Draws its y axis on a log scale or a straight one, where the page keeps which; else the bar offers neither. */
  onLog?: (on: boolean) => void;
  /** The full screen the page puts it in, where the page has one round more than the chart; else its own. */
  full?: FullScreen;
  /** Whether the bar is drawn: not over a small chart read among a row's properties, whose marks alone say anything; its keys work there all the same. */
  bar?: boolean;
  /** What the page puts at the bar's end, as a chart view's Filter and Search (card 1060), and under the bar, its filter's chips. */
  more?: ComponentChildren;
  under?: ComponentChildren;
}

/**
 * A chart's panels, a unit each, side by side as there is room, under its bar. `held` is the range its view holds each
 * axis to, where it holds one, and `onKeep` keeps a zoom as that range; `small` is how tall a panel is where it is read
 * among other things.
 */
export function Panels({ plot, kind, log, tall, small, onPick, held, onKeep, legend = false, onLog, full: given, bar = true, more, under }: Charted) {
  const [dragging, setDragging] = useState<Dragging>('zoom');
  const [axes, setAxes] = useState<Axes>('xy');
  const [hidden, setHidden] = useState<ReadonlySet<string>>(new Set());
  const [menu, setMenu] = useState<'series' | 'more' | null>(null);
  // What the last copy or save came to, said once in the bar's row.
  const [told, setTold] = useState<string | null>(null);
  const panels = useRef(new Map<string, Works>());
  const enlist = useCallback((key: string, works: Works | null) => (works ? panels.current.set(key, works) : panels.current.delete(key)), []);
  const root = useRef<HTMLDivElement>(null);
  const drawn = useRef<HTMLDivElement>(null);
  const { width } = useBox(root);
  const own = useFullScreen();
  const full = given ?? own;
  const folded = width > 0 && width < FOLDS;
  const all = plot.panels.flatMap((panel) => panel.series);
  const title = plot.panels.map(panelTitle).join(', ');
  const logs = !!onLog && kind !== 'stacked';
  const fullScreens = typeof document !== 'undefined' && document.fullscreenEnabled;

  const toggle = (name: string) =>
    setHidden((was) => {
      const next = new Set(was);
      if (!next.delete(name)) next.add(name);
      // One series is always drawn: a chart of none says nothing.
      return next.size >= all.length ? was : next;
    });
  const copy = async () => {
    const places = new Map<string, number[]>();
    for (const works of panels.current.values()) for (const [name, ats] of works.inRange()) places.set(name, ats);
    const csv = pointsCsv(plot, all.filter((one) => !hidden.has(one.name)), places);
    const lines = csv.split('\r\n').length - 2;
    try {
      await toClipboard(csv);
      setTold(`Copied ${lines === 1 ? 'one point' : `${lines} points`} as CSV`);
    } catch {
      setTold('The browser would not let the points be copied: allow this page to use the clipboard and copy again.');
    }
  };
  const save = async (as: 'png' | 'svg') => {
    if (!drawn.current) return;
    const { svg, width: wide, height: tall } = chartSvg(drawn.current);
    try {
      saved(as === 'svg' ? new Blob([svg], { type: 'image/svg+xml' }) : await pictureOf(svg, wide, tall), fileNamed(title, as));
      setTold(`Saved as ${fileNamed(title, as)}`);
    } catch (err) {
      setTold(err instanceof Error ? err.message : String(err));
    }
  };
  const act = (id: string): boolean => {
    const chosen: Partial<Record<string, () => void>> = {
      'chart.drag-zoom': () => setDragging('zoom'),
      'chart.drag-pan': () => setDragging('pan'),
      'chart.drag-choose': () => setDragging('choose'),
      'chart.axis-x': () => setAxes('x'),
      'chart.axis-y': () => setAxes('y'),
      'chart.axis-both': () => setAxes('xy'),
      'chart.copy': () => void copy(),
      'chart.png': () => void save('png'),
      'chart.svg': () => void save('svg'),
      ...(logs ? { 'chart.log': () => onLog!(!log) } : {}),
      ...(fullScreens ? { 'chart.full': () => (full.on ? full.leave() : full.enter()) } : {}),
    };
    const doing = chosen[id];
    if (doing) {
      doing();
      setMenu(null);
      return true;
    }
    // Zooming and panning are each panel's own, all at once.
    let any = false;
    for (const works of panels.current.values()) any = works.act(id) || any;
    return any;
  };
  const acting = useRef(act);
  acting.current = act;
  useEffect(() => (root.current ? controlChart(root.current, (id) => acting.current(id)) : undefined), []);
  // An open menu closes on a press anywhere else, as any menu does.
  useEffect(() => {
    if (!menu) return;
    const away = (event: PointerEvent) => !root.current?.querySelector('.chart-tools')?.contains(event.target as Node) && setMenu(null);
    document.addEventListener('pointerdown', away);
    return () => document.removeEventListener('pointerdown', away);
  }, [menu]);

  // Drawn again as any panel is zoomed or drawn over another range, so that the zoom's box says it (card 1060).
  const [, zoomedNow] = useState(0);
  const zoomed = useCallback(() => zoomedNow((now) => now + 1), []);
  const tools: Tools = { dragging, axes, hidden, enlist, zoomed };
  // The zoom said of the axis the bar zooms (both: the x axis's), as the first panel is: they are zoomed alike.
  const first = panels.current.values().next().value as Works | undefined;
  const level = first ? first.level(axes === 'y' ? 'y' : 'x') : 100;
  const press = (id: string) => () => act(id);
  const zooms = (
    <>
      <Tool icon="in" words="Zoom in" id={CHART_ZOOMS.in} onPress={press(CHART_ZOOMS.in)} />
      <Tool icon="out" words="Zoom out" id={CHART_ZOOMS.out} onPress={press(CHART_ZOOMS.out)} />
      <ZoomLevel level={level} onLevel={(wanted) => panels.current.forEach((works) => works.zoomTo(wanted, axes))} onPress={(zoomIn) => act(zoomIn ? CHART_ZOOMS.in : CHART_ZOOMS.out)} />
      <Tool icon="reset" words="Reset" id={CHART_ZOOMS.reset} onPress={press(CHART_ZOOMS.reset)} />
    </>
  );
  // The rest of the bar, as buttons, or as the lines of the More menu where it is folded.
  const rest: { icon: string; words: string; id: string; pressed?: boolean; group: string }[] = [
    { icon: 'zoom', words: 'Drag to zoom into a box', id: 'chart.drag-zoom', pressed: dragging === 'zoom', group: 'drag' },
    { icon: 'pan', words: 'Drag to pan', id: 'chart.drag-pan', pressed: dragging === 'pan', group: 'drag' },
    { icon: 'choose', words: 'Drag to choose points', id: 'chart.drag-choose', pressed: dragging === 'choose', group: 'drag' },
    { icon: 'x', words: 'Zoom the x axis alone', id: 'chart.axis-x', pressed: axes === 'x', group: 'axes' },
    { icon: 'y', words: 'Zoom the y axis alone', id: 'chart.axis-y', pressed: axes === 'y', group: 'axes' },
    { icon: 'xy', words: 'Zoom both axes', id: 'chart.axis-both', pressed: axes === 'xy', group: 'axes' },
    ...(logs ? [{ icon: 'log', words: 'Logarithmic y axis', id: 'chart.log', pressed: log, group: 'scale' }] : []),
    { icon: 'copy', words: 'Copy the points in range as CSV', id: 'chart.copy', group: 'out' },
    { icon: 'png', words: 'Save as a picture (PNG)', id: 'chart.png', group: 'out' },
    { icon: 'svg', words: 'Save as a drawing (SVG)', id: 'chart.svg', group: 'out' },
    ...(fullScreens ? [{ icon: 'full', words: full.on ? 'Leave full screen' : 'Full screen', id: 'chart.full', pressed: full.on, group: 'full' }] : []),
  ];
  const seriesMenu = all.length >= 2 && (
    <div class="chart-tools-menu" role="menu" aria-label="Series shown">
      {all.map((one) => (
        <button key={one.name} type="button" role="menuitemcheckbox" class="chart-tools-line" aria-checked={!hidden.has(one.name)} onClick={() => toggle(one.name)}>
          <span class="chart-tools-tick" aria-hidden="true">{!hidden.has(one.name) && '✓'}</span>
          {one.of && one.of !== one.name ? `${one.of}: ${one.name}` : one.name}
        </button>
      ))}
    </div>
  );

  const body = (
    <div ref={root} class="chart-charted" data-folded={folded ? '' : undefined} onKeyDown={(event) => event.key === 'Escape' && menu && (event.stopPropagation(), setMenu(null))}>
      {bar && <div class="chart-tools-row">
        <div class={classes('chart-tools', menu && 'chart-tools-open')} role="toolbar" aria-label="Chart tools">
          {zooms}
          {folded ? (
            <span class="chart-tools-more">
              <Tool icon="more" words="More ways to work the chart" menu open={menu === 'more'} onPress={() => setMenu(menu === 'more' ? null : 'more')} />
              {menu === 'more' && (
                <div class="chart-tools-menu" role="menu" aria-label="More ways to work the chart">
                  {rest.map((one) => (
                    <button key={one.id} type="button" role={one.pressed === undefined ? 'menuitem' : 'menuitemcheckbox'} aria-checked={one.pressed} class="chart-tools-line" title={said(one.words, one.id)} onClick={press(one.id)}>
                      <span class="chart-tools-tick" aria-hidden="true">{one.pressed && '✓'}</span>
                      {one.words}
                    </button>
                  ))}
                  {all.length >= 2 && <div class="chart-tools-head">Series</div>}
                  {all.length >= 2 && seriesMenu}
                </div>
              )}
            </span>
          ) : (
            rest.map((one, nth) => (
              <Fragment key={one.id}>
                {(nth === 0 || rest[nth - 1]!.group !== one.group) && <span class="chart-tools-gap" aria-hidden="true" />}
                <Tool icon={one.icon} words={one.words} id={one.id} pressed={one.pressed} onPress={press(one.id)} />
              </Fragment>
            ))
          )}
          {!folded && all.length >= 2 && (
            <span class="chart-tools-more">
              <span class="chart-tools-gap" aria-hidden="true" />
              <Tool icon="series" words="Show or hide series" menu open={menu === 'series'} onPress={() => setMenu(menu === 'series' ? null : 'series')} />
              {menu === 'series' && seriesMenu}
            </span>
          )}
          {more && (
            <span class="chart-tools-extra">
              <span class="chart-tools-gap" aria-hidden="true" />
              {more}
            </span>
          )}
        </div>
        {told && (
          <span class="chart-told faint" role="status">
            {told}
          </span>
        )}
      </div>}
      {under}
      <div ref={drawn} class="chart-drawn">
        {legend && <Legend plot={plot} kind={kind} hidden={hidden} onToggle={toggle} />}
        <div class="chart-panels" data-panels={plot.panels.length}>
          {plot.panels.map((panel) => (
            <PanelChart key={`${panel.unit}:${panel.series.map((one) => one.name).join(',')}`} plot={plot} panel={panel} kind={kind} log={log} tall={tall || full.on} small={small} onPick={onPick} held={held} onKeep={onKeep} tools={tools} />
          ))}
        </div>
      </div>
    </div>
  );
  return given ? body : <FullBox full={own} class="chart-full chart-own-full">{body}</FullBox>;
}
