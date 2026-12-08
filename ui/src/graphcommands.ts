// Every action on a workspace's graph, by its name as a command, with what
// it is called and the keys the client binds to it: the one list of them,
// taken up whole in the `graph` context (`commandspecs.ts`), heard where the
// keyboard is on the graph's stage (`keyed.ts`), so that each is in the
// palette and rebound in System › Hotkeys. The graph showing does each by
// its name (`views/graph.tsx`, which says it is there by `controlGraph`).

import type { CanvasCommand } from './canvascommands.ts';

const c = (id: string, title: string, ...keys: string[]): CanvasCommand => ({ id, title, keys });

export const GRAPH_COMMANDS: CanvasCommand[] = [
  c('graph.left', 'The thing linked on the left in the graph', 'left', 'h'),
  c('graph.right', 'The thing linked on the right in the graph', 'right', 'l'),
  c('graph.up', 'The thing linked above in the graph', 'up', 'k'),
  c('graph.down', 'The thing linked below in the graph', 'down', 'j'),
  c('graph.drawer', 'What the graph knows of the thing chosen, in the drawer', 'enter'),
  c('graph.page', 'Open the page of the thing chosen in the graph', 'o'),
  c('graph.clear', 'Close the graph’s drawer, or choose nothing', 'escape'),
  c('graph.filter', 'Filter the graph by title', '/'),
  c('graph.dims', 'Show the graph in 2D or in 3D', 'd'),
  c('graph.fit', 'Fit the graph to its room, or a chart to all it reaches', '0'),
  c('graph.zoom-in', 'Zoom in on the graph or a chart', 'shift+plus', 'plus', '='),
  c('graph.zoom-out', 'Zoom out of the graph or a chart', '-'),
];

/** The graph showing, and what does a command there: one at a time, for one graph is shown at a time. */
let showing: { element: Element; act: (id: string) => boolean } | null = null;

/** Says the graph on `element` is showing and does commands by `act`, until what is handed back is called. */
export function controlGraph(element: Element, act: (id: string) => boolean): () => void {
  const mine = { element, act };
  showing = mine;
  return () => {
    if (showing === mine) showing = null;
  };
}

/** Does the command `id` on the graph the keyboard is on: whether it did anything. */
export function actOnGraph(at: Element | null, id: string): boolean {
  if (!showing || !at || !showing.element.contains(at)) return false;
  return showing.act(id);
}
