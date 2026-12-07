// The layers of a design canvas: which of its pages is shown, chosen at its top (`PagePick`), the frames of the page shown
// (a main component's marked ◆), and the tree of each frame's screen by its nodes' names (or ids), every
// line a button. A frame chosen here is selected on the board; a node is
// selected in its frame (`designedit.tsx`), Shift adding it to the rest. Reached by keys from the
// board (Alt+L), and each line by Tab.

import { PagePick } from './designpages.tsx';
import type { Page } from '../designscreen.ts';
import { breakpointOfKey, componentOfKey } from '../designscreen.ts';
import type { Node } from '../designtree.ts';
import type { Drawn } from '../linemarks.ts';
import { kindSign } from './signs.tsx';

export interface LayersProps {
  pages: Page[];
  page: Page | null;
  writes: boolean;
  onAddPage: () => void;
  onRenamePage: (id: string, name: string) => void;
  onRemovePage: (id: string) => void;
  /** What each frame shows, read: a screen, or a main component (by `component:<name>`). */
  screens: ReadonlyMap<string, { title?: string; root: Node } | { wrong: string }>;
  selected: string | null;
  /** The nodes selected, of one screen. */
  picked: { screen: string; nodes: string[] } | null;
  onPage: (id: string) => void;
  onFrame: (screen: string) => void;
  onNode: (screen: string, node: string, adding: boolean) => void;
}

/** What a node's line says of its kind: a drawing, but for text, which is its `T`, a letter every font has. */
const MARK: Record<Node['kind'], Drawn | 'T'> = { frame: 'frame', text: 'T', image: 'picture', instance: 'diamond', slot: 'slot', form: 'record', input: 'keys', select: 'choice', checkbox: 'form', submit: 'enter' };
const markOf = (kind: Node['kind']) => (MARK[kind] === 'T' ? 'T' : kindSign(MARK[kind], 12));

function NodeLines({ node, screen, picked, onNode }: { node: Node; screen: string; picked: LayersProps['picked']; onNode: LayersProps['onNode'] }) {
  return (
    <li>
      <button type="button" class="canvas-layer" data-node-layer={node.id} aria-pressed={picked?.screen === screen && picked.nodes.includes(node.id)} onClick={(event) => onNode(screen, node.id, event.shiftKey)}>
        <span class="canvas-layer-mark" aria-hidden="true">
          {markOf(node.kind)}
        </span>
        {node.name ?? node.id}
        {node.kind === 'instance' && <span class="faint"> {String(node.props.component ?? '')}</span>}
      </button>
      {node.children.length > 0 && (
        <ul>
          {node.children.map((child) => (
            <NodeLines key={child.id} node={child} screen={screen} picked={picked} onNode={onNode} />
          ))}
        </ul>
      )}
    </li>
  );
}

export function Layers({ pages, page, writes, onAddPage, onRenamePage, onRemovePage, screens, selected, picked, onPage, onFrame, onNode }: LayersProps) {
  return (
    <nav class="canvas-layers" aria-label="Layers">
      <PagePick pages={pages} page={page} writes={writes} onPage={onPage} onAdd={onAddPage} onRename={onRenamePage} onRemove={onRemovePage} />
      <h3>Layers</h3>
      <ul>
        {(page?.frames ?? []).map((frame) => {
          const screen = screens.get(frame.screen);
          const read = screen && !('wrong' in screen) ? screen : null;
          return (
            <li key={frame.screen}>
              <button type="button" class="canvas-layer canvas-layer-frame" data-frame-layer={frame.screen} aria-pressed={selected === frame.screen} onClick={() => onFrame(frame.screen)}>
                <span class="canvas-layer-mark" aria-hidden="true">
                  {componentOfKey(frame.screen) !== null ? kindSign('solidDiamond', 12) : '#'}
                </span>
                {read?.title ?? componentOfKey(frame.screen) ?? frame.screen}
                {breakpointOfKey(frame.screen) !== null && <span class="faint"> · {breakpointOfKey(frame.screen)}</span>}
              </button>
              {read && (
                <ul>
                  <NodeLines node={read.root} screen={frame.screen} picked={picked} onNode={onNode} />
                </ul>
              )}
            </li>
          );
        })}
      </ul>
    </nav>
  );
}
