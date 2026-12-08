// A prototype's connections on the canvas (D5), drawn while the Prototype
// tab is on: an arrow from each node that goes to or opens a screen to that
// screen's frame on the page, and each flow's start marked on its frame. An
// arrow said in the frame's own file (on a node of it, or as an override of
// a node inside an instance) ends in a handle that is dragged onto another
// frame to go there instead; one a component gives every instance of it is
// drawn dashed, and changed on the component's frame.

import { useState } from 'preact/hooks';
import type { Point, Rect } from '../canvasview.ts';
import { interactionsAt } from '../designinteract.ts';
import { boundIn } from '../designplay.ts';
import type { Library } from '../designrender.ts';
import { nodeElement } from '../designrender.ts';
import type { Page } from '../designscreen.ts';
import { componentOfKey } from '../designscreen.ts';
import { isMapping } from '../designvalues.ts';

export interface Link {
  /** The frame it starts on, the node it is said of (its key), and which of the node's interactions. */
  screen: string;
  key: string;
  index: number;
  to: string;
  overlay: boolean;
  /** Whether it is said in the frame's own file, and so is changed by dragging its end. */
  own: boolean;
  from: Rect;
  target: Rect;
}

/** What names a connection from one drawing to the next: the frame, the node and which of its interactions. */
export const linkKey = (link: Pick<Link, 'screen' | 'key' | 'index'>): string => `${link.screen}:${link.key}:${link.index}`;

/** Every connection of the page's frames to another frame of it. */
export function linksOf(page: Page | null, texts: Record<string, string>, library: Library, rectOf: (screen: string) => Rect | null, frameOf: (screen: string) => HTMLIFrameElement | null): Link[] {
  const links: Link[] = [];
  for (const frame of page?.frames ?? []) {
    let raw: unknown;
    try {
      raw = JSON.parse(texts[frame.screen] ?? '');
    } catch {
      continue;
    }
    const place = rectOf(frame.screen);
    const doc = frameOf(frame.screen)?.contentDocument;
    if (!isMapping(raw) || !place || !doc) continue;
    for (const bound of boundIn(raw.root, library.components)) {
      const own = interactionsAt(raw, bound.key);
      bound.interactions.forEach((one, index) => {
        if ((one.do !== 'navigate' && one.do !== 'overlay') || !one.to) return;
        const target = rectOf(one.to);
        const element = nodeElement(doc, bound.key);
        if (!target || !element) return;
        const box = element.getBoundingClientRect();
        links.push({
          screen: frame.screen,
          key: bound.key,
          index,
          to: one.to,
          overlay: one.do === 'overlay',
          own: JSON.stringify(own[index]) === JSON.stringify(one),
          from: { x: place.x + box.x, y: place.y + box.y, width: box.width, height: box.height },
          target,
        });
      });
    }
  }
  return links;
}

/** Where an arrow starts and ends: from the side of the node towards its target, to the near side of the target's frame. */
export function ends(link: Pick<Link, 'from' | 'target'>, at?: Point): { start: Point; end: Point } {
  const middle = { x: link.from.x + link.from.width / 2, y: link.from.y + link.from.height / 2 };
  const goal = at ?? { x: link.target.x + link.target.width / 2 < middle.x ? link.target.x + link.target.width : link.target.x, y: link.target.y + Math.min(link.target.height / 2, 120) };
  const right = goal.x >= middle.x;
  return { start: { x: right ? link.from.x + link.from.width : link.from.x, y: middle.y }, end: goal };
}

const curve = ({ start, end }: { start: Point; end: Point }): string => {
  const bend = Math.max(40, Math.abs(end.x - start.x) / 2) * (end.x >= start.x ? 1 : -1);
  return `M ${start.x} ${start.y} C ${start.x + bend} ${start.y}, ${end.x - bend} ${end.y}, ${end.x} ${end.y}`;
};

export interface LinksProps {
  page: Page | null;
  links: Link[];
  writes: boolean;
  /** A point of the board, from one of the screen. */
  toBoard: (event: { clientX: number; clientY: number }) => Point;
  rectOf: (screen: string) => Rect | null;
  onRetarget: (link: Link, to: string) => void;
}

/** The arrows and the flows' starts, in the board's pixels, over the frames. */
export function Links({ page, links, writes, toBoard, rectOf, onRetarget }: LinksProps) {
  // The connection whose end is being dragged, by what names it: the canvas draws its links anew each time it is drawn
  // (a file saved, somebody else's pointer), and a drag held to the link as it was drawn when it began was let go of
  // by the first drawing after, its drop on another frame doing nothing (card 985).
  const [dragging, setDragging] = useState<{ link: string; at: Point } | null>(null);
  const frameAt = (at: Point): string | null =>
    (page?.frames ?? []).find((frame) => {
      const rect = rectOf(frame.screen);
      return componentOfKey(frame.screen) === null && rect && at.x >= rect.x && at.y >= rect.y && at.x <= rect.x + rect.width && at.y <= rect.y + rect.height;
    })?.screen ?? null;
  return (
    <>
      <svg class="canvas-links" aria-hidden="true" width="1" height="1">
        <defs>
          <marker id="canvas-link-head" viewBox="0 0 10 10" refX="9" refY="5" markerWidth="8" markerHeight="8" orient="auto-start-reverse" markerUnits="userSpaceOnUse">
            <path d="M 0 0 L 10 5 L 0 10 z" />
          </marker>
        </defs>
        {links.map((link) => {
          const moving = dragging?.link === linkKey(link);
          const shape = ends(link, moving ? dragging!.at : undefined);
          return (
            <g key={linkKey(link)} class="canvas-link" data-link={linkKey(link)} data-to={link.to} data-own={link.own ? 'true' : 'false'} data-overlay={link.overlay ? 'true' : undefined}>
              <path d={curve(shape)} marker-end="url(#canvas-link-head)" />
              <circle class="canvas-link-start" cx={shape.start.x} cy={shape.start.y} r="4" />
              {link.own && writes && (
                <circle
                  class="canvas-link-end"
                  data-link-end
                  cx={shape.end.x}
                  cy={shape.end.y}
                  r="9"
                  onPointerDown={(event) => {
                    if (event.button !== 0) return;
                    event.stopPropagation();
                    (event.currentTarget as Element).setPointerCapture(event.pointerId);
                    setDragging({ link: linkKey(link), at: toBoard(event) });
                  }}
                  onPointerMove={(event) => moving && setDragging({ link: linkKey(link), at: toBoard(event) })}
                  onPointerUp={(event) => {
                    if (!moving) return;
                    setDragging(null);
                    const to = frameAt(toBoard(event));
                    if (to && to !== link.to) onRetarget(link, to);
                  }}
                />
              )}
            </g>
          );
        })}
      </svg>
      {(page?.flows ?? []).map((flow) => {
        const rect = rectOf(flow.start);
        return rect ? (
          <div key={flow.name} class="canvas-flow-start" data-flow-start={flow.name} style={{ left: `${rect.x}px`, top: `${rect.y + rect.height}px` }}>
            ▶ {flow.name}
          </div>
        ) : null;
      })}
    </>
  );
}
