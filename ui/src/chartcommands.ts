// Every action on a chart that has keys, by its name as a command: the one
// list of them, taken up in the `graph` context (`commandspecs.ts`), which
// is where the keyboard is on a workspace's graph or on a chart's plot
// (`keyed.ts`), so that each is in the palette and rebound in Settings ›
// Keys under *On a graph or a chart*. Zooming in and out and back are the
// graph's own (`graph.zoom-in`, `graph.zoom-out`, `graph.fit`), the same
// keys on either. The chart's bar (`views/chartbar.tsx`) does each by its
// name too, and says the keys bound to it.

import type { CanvasCommand } from './canvascommands.ts';

const c = (id: string, title: string, ...keys: string[]): CanvasCommand => ({ id, title, keys });

/** Zooming in, out and back, which a chart shares with the graph. */
export const CHART_ZOOMS = { in: 'graph.zoom-in', out: 'graph.zoom-out', reset: 'graph.fit' } as const;

export const CHART_COMMANDS: CanvasCommand[] = [
  c('chart.drag-zoom', 'A drag over a chart zooms into the box it draws', 'z'),
  c('chart.drag-pan', 'A drag over a chart pans it', 'p'),
  c('chart.drag-choose', 'A drag over a chart chooses the points in its box', 's'),
  c('chart.axis-x', 'Zoom a chart along its x axis alone', 'x'),
  c('chart.axis-y', 'Zoom a chart along its y axis alone', 'y'),
  c('chart.axis-both', 'Zoom a chart along both its axes', 'b'),
  c('chart.pan-left', 'Pan a zoomed chart to the left', 'shift+left'),
  c('chart.pan-right', 'Pan a zoomed chart to the right', 'shift+right'),
  c('chart.log', 'Draw a chart’s y axis on a log scale, or back on a straight one', 'shift+l'),
  c('chart.copy', 'Copy the points of a chart in its range as CSV', 'c'),
  c('chart.png', 'Save a chart as a picture (PNG)', 'shift+p'),
  c('chart.svg', 'Save a chart as a drawing (SVG)', 'shift+s'),
  c('chart.full', 'A chart in full screen, or out of it', 'f'),
];

/** The charts showing, each by its element and what does a command on it. */
const showing = new Map<Element, (id: string) => boolean>();

/** Says the chart on `element` is showing and does commands by `act`, until what is handed back is called. */
export function controlChart(element: Element, act: (id: string) => boolean): () => void {
  showing.set(element, act);
  return () => {
    if (showing.get(element) === act) showing.delete(element);
  };
}

/** Does the command `id` on the chart the keyboard is on: whether it did anything. */
export function actOnChart(at: Element | null, id: string): boolean {
  if (!at) return false;
  for (const [element, act] of showing) if (element.contains(at)) return act(id);
  return false;
}
