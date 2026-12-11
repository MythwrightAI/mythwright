// A card's path, drawn at the top of its Stages tab: where it has been (solid), where it is now (marked, with who
// has it), and where it is expected to go (dashed), each branch's condition on its edge. It is the daemon's laying
// out (`GET /api/board/items/{id}/path`), read when the tab opens, again when a line of the card's history is
// written or a row of its project's tables changes, and again at once as an input of how it is worked is changed
// in the form below it, with what was changed tried over the card, so that what is expected is redrawn before it
// is saved; the reading asked for last is the one kept. Plain SVG, laid out by `cardpath.ts` to the width it has,
// in the theme's colours. Its stages are a list of tabs: one pressed opens what happened there, or what is to happen,
// under the drawing (`cardstage.tsx`: the turns there with their cost and logs, the round of what it cost, the
// question asked in Comments, the lines of its History, the row of the rule that says a step ahead). Where the card
// is now says what is being done there (`cardnow.ts`): an agent's turn in hand, how long so far and the last step it
// said, followed as it comes and pulsing while live, its log a press away in what the stage opens (`turnlog.tsx`);
// the agents it waits for; or who holds it and the last they said on it.

import type { ComponentChildren, RefObject } from 'preact';
import { useEffect, useLayoutEffect, useMemo, useRef, useState } from 'preact/hooks';
import { call } from '../api.ts';
import type { HistoryLine } from '../api.ts';
import { doingOf, heardStep, turnsNow } from '../cardnow.ts';
import type { Reported } from '../cardnow.ts';
import { NARROW, laidOut } from '../cardpath.ts';
import type { CardPath as Laid, PathNode } from '../cardpath.ts';
import { coalesce } from '../events.ts';
import { replying } from '../replyingkept.ts';
import { doingSaid } from '../planbar.ts';
import { working } from '../store.ts';
import { useEvents } from '../ui.tsx';
import { classes } from '../util.ts';
import { StageDetail } from './cardstage.tsx';
import { useAwayRef } from '../away.ts';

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

/** Each drawing's own name for its arrowheads and its stages' list: a card may be drawn in the drawer and the Tools panel at once. */
let drawn = 0;

/** The key a press moves the keyboard by in the stages' list: to the stage after, before, the first or the last. */
const MOVES: Readonly<Record<string, (at: number, of: number) => number>> = {
  ArrowDown: (at, of) => Math.min(of - 1, at + 1),
  ArrowRight: (at, of) => Math.min(of - 1, at + 1),
  ArrowUp: (at) => Math.max(0, at - 1),
  ArrowLeft: (at) => Math.max(0, at - 1),
  Home: () => 0,
  End: (_, of) => of - 1,
};

/**
 * A card's path drawn, each of its stages a tab of one list: pressed (or Enter or Space on it, the arrow keys moving
 * between them), it opens what happened there (`cardstage.tsx`) under the drawing, or in place under the stage where
 * the drawing is narrow; pressed again, or Escape, closes it. The fold of earlier stays unfolds. `rounds` are the
 * rounds of what it cost there are; `onRound` shows one of them. `lines` is the card's history, for what was said and
 * what happened in each stage. `children` stand between the drawing and what a stage opens (its key). Drawn as soon as
 * there is room to know its width.
 */
export function PathGraph({ path, rounds, onRound, lines, children }: { path: Laid; rounds: number[]; onRound: (round: number) => void; lines: HistoryLine[] | null; children?: ComponentChildren }) {
  const [holder, width, size] = useWidth();
  const [unfolded, setUnfolded] = useState(false);
  const [now, setNow] = useState(() => Date.now());
  // How long it has been where it is is measured to when the path was last read.
  useEffect(() => setNow(Date.now()), [path]);
  // The last step each of its turns' programs said since, as it comes.
  const [heard, setHeard] = useState<Readonly<Record<string, Reported>>>({});
  useEvents(['agent.output'], (event) => setHeard((was) => heardStep(was, event, path.card)), [path.card]);
  const turns = turnsNow(path.now?.turns ?? [], replying.value, path.card);
  const found = doingOf(turns, path.now?.holder ?? null, heard, now);
  // What the agent in hand is doing, as its line among a channel's members says it (`planbar.ts`): its plan where it said one.
  const doing = found?.live && found.opens ? { ...found, said: doingSaid(working.value[found.opens.slot]?.plan, found.said) } : found;
  // How long a turn has been in hand is said again each second while it is: a clock of the page's own, which asks nothing.
  const live = doing?.live === true;
  const awayRef = useAwayRef();
  useEffect(() => {
    if (!live) return;
    const tick = window.setInterval(() => awayRef.current || setNow(Date.now()), 1000);
    return () => window.clearInterval(tick);
  }, [live]);
  const own = useMemo(() => (drawn += 1), []);
  const marker = `path-arrow-${own}`;
  const panel = `path-stage-${own}`;
  // The stage opened, and the one the keyboard is on in the list, by their keys.
  const [chosen, setChosen] = useState<string | null>(null);
  const [focused, setFocused] = useState<string | null>(null);
  const [roomFor, setRoomFor] = useState(0);
  const narrowNow = width > 0 && width < NARROW;
  const room = chosen && narrowNow ? { key: chosen, height: roomFor } : null;
  const laid = width > 0 ? laidOut(path, width, { now, unfolded, rounds, size, doing, room }) : null;
  const keys = laid ? laid.nodes.map((node) => node.key) : [];
  // A stage no longer drawn (what is expected, read again) is no longer open.
  const open = chosen && keys.includes(chosen) ? chosen : null;
  const current = focused && keys.includes(focused) ? focused : (open ?? laid?.nodes.find((node) => node.tense === 'now')?.key ?? keys[0] ?? null);
  const focus = (key: string) => {
    setFocused(key);
    // At once where the stage is drawn; one unfolded only now, once it is.
    const find = () => holder.current?.querySelector<SVGGElement>(`.path-node[data-node="${CSS.escape(key)}"]`);
    const there = find();
    if (there) there.focus();
    else requestAnimationFrame(() => find()?.focus());
  };
  const press = (node: PathNode) => {
    setFocused(node.key);
    if (node.tense === 'fold') {
      setUnfolded(true);
      // The keyboard goes on to the first stay that was folded away.
      return focus('stay-0');
    }
    setChosen((was) => (was === node.key ? null : node.key));
  };
  const close = () => {
    if (open) focus(open);
    setChosen(null);
  };
  const onKey = (event: KeyboardEvent, node: PathNode) => {
    const move = MOVES[event.key];
    if (move) {
      event.preventDefault();
      const to = keys[move(keys.indexOf(node.key), keys.length)];
      if (to) focus(to);
    } else if (event.key === 'Enter' || event.key === ' ') {
      event.preventDefault();
      press(node);
    } else if (event.key === 'Escape' && open) {
      event.preventDefault();
      event.stopPropagation();
      close();
    }
  };
  // Escape in what a stage opens (on a phone, inside the drawing's holder; else beside it) closes it, and not the drawer.
  const closedFrom = (event: KeyboardEvent) => {
    if (event.key !== 'Escape' || !open || !(event.target instanceof Element) || !event.target.closest('.stage-detail')) return;
    event.stopPropagation();
    close();
  };
  const detail = laid && open && (
    <StageDetail
      id={panel}
      path={path}
      chosen={open}
      lines={lines}
      now={now}
      doing={doing}
      rounds={rounds}
      onRound={onRound}
      onClose={close}
      place={laid.narrow ? laid.room : null}
      onHeight={setRoomFor}
    />
  );
  return (
    <>
      <div class="card-path" ref={holder} aria-label="Its path" onKeyDown={closedFrom}>
        {laid && (
          <svg class={classes('card-path-drawn', laid.narrow && 'narrow')} width={laid.width} height={laid.height} viewBox={`0 0 ${laid.width} ${laid.height}`} role="group" aria-label={`Where ${path.card} has been, where it is and where it is expected to go`}>
            <defs>
              <marker id={marker} viewBox="0 0 8 8" refX="7" refY="4" markerWidth="7" markerHeight="7" orient="auto-start-reverse">
                <path class="path-arrow" d="M0 0L8 4L0 8z" />
              </marker>
            </defs>
            {laid.edges.map((edge) => (
              <g key={edge.key} class={classes('path-edge', edge.dashed && 'ahead')} data-edge={edge.key} aria-hidden="true">
                <path d={edge.d} marker-end={`url(#${marker})`} />
                {edge.label.map((line, at) => (
                  <text key={at} x={edge.lx} y={edge.ly + at * 13 * laid.size} class="path-when">
                    {line}
                  </text>
                ))}
              </g>
            ))}
            <g role="tablist" aria-orientation="vertical" aria-label="Its stages">
              {laid.nodes.map((node) => (
                <g
                  key={node.key}
                  class={classes('path-node', node.tense, node.again && 'again', 'opens', node.tone && `tone-${node.tone}`, node.live && 'live', node.key === open && 'chosen')}
                  data-node={node.key}
                  data-tense={node.tense}
                  data-kind={node.kind}
                  transform={`translate(${node.x} ${node.y})`}
                  role="tab"
                  aria-selected={node.key === open}
                  aria-controls={node.key === open ? panel : undefined}
                  aria-expanded={node.tense === 'fold' ? false : undefined}
                  tabindex={node.key === current ? 0 : -1}
                  aria-label={node.full || node.title}
                  onClick={() => press(node)}
                  onFocus={() => setFocused(node.key)}
                  onKeyDown={(event) => onKey(event, node)}
                >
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
                  {node.said && (
                    <text x="8" y={51 * laid.size} class="path-said">
                      {node.said}
                    </text>
                  )}
                  {node.live && <circle class="path-pulse" cx={node.w - 9} cy={node.h - 9} r={3.5 * laid.size} />}
                </g>
              ))}
            </g>
          </svg>
        )}
        {laid?.narrow && detail}
      </div>
      {children}
      {laid && !laid.narrow && <div onKeyDown={closedFrom}>{detail}</div>}
      {laid && !open && <p class="faint card-path-press">Press a stage for what happened there.</p>}
    </>
  );
}
