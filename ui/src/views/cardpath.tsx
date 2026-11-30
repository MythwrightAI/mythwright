// A card's path, drawn at the top of its Process tab: where it has been (solid), where it is now (marked, with who
// has it), and where it is expected to go (dashed), each branch's condition on its edge. It is the daemon's laying
// out (`GET /api/board/items/{id}/path`), read when the tab opens, again when a line of the card's history is
// written or a row of its project's tables changes, and again at once as an input of how it is worked is changed
// in the form below it, with what was changed tried over the card, so that what is expected is redrawn before it
// is saved; the reading asked for last is the one kept. Plain SVG, laid out by `cardpath.ts` to the width it has,
// in the theme's colours. A node opens what it stands for: the round of what the card cost, under the drawing; the
// question it asked, in Comments; the row of the rule that says a step ahead.

import type { RefObject } from 'preact';
import { useEffect, useLayoutEffect, useMemo, useRef, useState } from 'preact/hooks';
import { api, call } from '../api.ts';
import { commentIn } from '../cardasked.ts';
import { laidOut } from '../cardpath.ts';
import type { CardPath as Laid, Opens, PathNode } from '../cardpath.ts';
import { coalesce } from '../events.ts';
import { drawer } from '../store.ts';
import { useEvents } from '../ui.tsx';
import { classes } from '../util.ts';
import { openRow } from './records.tsx';

/** The card's path, with `tried` (a query of `triedQuery`) tried over it: read at once as that changes. */
export function usePath(id: string, project: string, tried: string): Laid | null {
  const [laid, setLaid] = useState<Laid | null>(null);
  const asked = useRef(0);
  const query = useRef(tried);
  query.current = tried;
  const read = useMemo(() => {
    const now = () => {
      const mine = (asked.current += 1);
      void call<Laid>('GET', `/board/items/${encodeURIComponent(id)}/path${query.current}`).then(
        (got) => mine === asked.current && setLaid(got),
        () => mine === asked.current && setLaid((before) => before),
      );
    };
    return { now, soon: coalesce(now, 200) };
  }, [id]);
  useEffect(() => read.now(), [read, tried]);
  useEvents(
    ['collection.history', 'record.updated', 'agent.turn.*'],
    (event) => (event.data?.record === id || event.data?.project === project || String(event.data?.thread ?? '').includes(`:${id}`)) && read.soon(),
    [id, project, read],
  );
  return laid;
}

/** The width the drawing has: what holds it, as it is now and as it changes. */
function useWidth(): [RefObject<HTMLDivElement | null>, number, number] {
  const holder = useRef<HTMLDivElement>(null);
  const [width, setWidth] = useState(0);
  // How large the look has its words (`--size`), which is how far apart a node's lines stand.
  const [size, setSize] = useState(1);
  useLayoutEffect(() => {
    const at = holder.current;
    if (!at) return;
    const measure = () => {
      setWidth(Math.floor(at.clientWidth));
      setSize(parseFloat(getComputedStyle(at).getPropertyValue('--size')) || 1);
    };
    measure();
    if (typeof ResizeObserver === 'undefined') return;
    const seen = new ResizeObserver(measure);
    seen.observe(at);
    return () => seen.disconnect();
  }, []);
  return [holder, width, size];
}

/** Each drawing's own name for its arrowheads: a card may be drawn in the drawer and the Tools panel at once. */
let drawn = 0;

/**
 * A card's path drawn. `rounds` are the rounds of what it cost there are; `onRound` shows one of them. Drawn as
 * soon as there is room to know its width.
 */
export function PathGraph({ path, rounds, onRound }: { path: Laid; rounds: number[]; onRound: (round: number) => void }) {
  const [holder, width, size] = useWidth();
  const [unfolded, setUnfolded] = useState(false);
  const [now, setNow] = useState(() => Date.now());
  // How long it has been where it is is measured to when the path was last read.
  useEffect(() => setNow(Date.now()), [path]);
  const marker = useMemo(() => `path-arrow-${(drawn += 1)}`, []);
  const laid = width > 0 ? laidOut(path, width, { now, unfolded, rounds, size }) : null;
  const open = (node: PathNode) => {
    if (node.tense === 'fold') return setUnfolded(true);
    const opens: Opens = node.opens;
    if (!opens) return;
    if ('round' in opens) onRound(opens.round);
    else if ('comment' in opens) commentIn(path.card, opens.comment);
    else {
      const was = drawer.value;
      void api.record(opens.rule).then(
        (row) => openRow(path.project, 'stages', row, was ? () => (drawer.value = was) : undefined),
        () => undefined,
      );
    }
  };
  return (
    <div class="card-path" ref={holder} aria-label="Its path">
      {laid && (
        <svg class={classes('card-path-drawn', laid.narrow && 'narrow')} width={laid.width} height={laid.height} viewBox={`0 0 ${laid.width} ${laid.height}`} role="group" aria-label={`Where ${path.card} has been, where it is and where it is expected to go`}>
          <defs>
            <marker id={marker} viewBox="0 0 8 8" refX="7" refY="4" markerWidth="7" markerHeight="7" orient="auto-start-reverse">
              <path class="path-arrow" d="M0 0L8 4L0 8z" />
            </marker>
          </defs>
          {laid.edges.map((edge) => (
            <g key={edge.key} class={classes('path-edge', edge.dashed && 'ahead')} data-edge={edge.key}>
              <path d={edge.d} marker-end={`url(#${marker})`} />
              {edge.label.map((line, at) => (
                <text key={at} x={edge.lx} y={edge.ly + at * 13 * laid.size} class="path-when">
                  {line}
                </text>
              ))}
            </g>
          ))}
          {laid.nodes.map((node) => {
            const opens = node.tense === 'fold' || !!node.opens;
            return (
              <g
                key={node.key}
                class={classes('path-node', node.tense, node.again && 'again', opens && 'opens', node.tone && `tone-${node.tone}`)}
                data-node={node.key}
                data-tense={node.tense}
                data-kind={node.kind}
                transform={`translate(${node.x} ${node.y})`}
                role={opens ? 'button' : 'img'}
                tabIndex={opens ? 0 : undefined}
                aria-label={node.full || node.title}
                onClick={() => open(node)}
                onKeyDown={(event) => {
                  if (opens && (event.key === 'Enter' || event.key === ' ')) {
                    event.preventDefault();
                    open(node);
                  }
                }}
              >
                <title>{node.full || node.title}</title>
                <rect width={node.w} height={node.h} />
                <text x="8" y={17 * laid.size} class="path-title">
                  {node.title}
                </text>
                {node.right && (
                  <text x={node.w - 8} y={17 * laid.size} class="path-took" text-anchor="end">
                    {node.right}
                  </text>
                )}
                <text x="8" y={34 * laid.size} class="path-sub">
                  {node.sub}
                  {node.mark && (
                    <tspan class="path-mark" dx={node.sub ? 6 : 0}>
                      {node.mark}
                    </tspan>
                  )}
                </text>
              </g>
            );
          })}
        </svg>
      )}
    </div>
  );
}
