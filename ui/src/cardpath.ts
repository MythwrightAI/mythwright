// A card's path, as the daemon lays it out (`GET /api/board/items/{id}/path`, over `deciding::path`): where it
// has been, a stay per column it came to, and where it is expected to go from where it is, a tree of steps each
// under the one it follows with the condition of its edge. Nothing here works out where a card goes. This says
// what of a card's inputs is tried over it (so that what is expected is drawn as it would be, before it is
// saved), what a node opens, and where each node and edge of the drawing stands: down the drawer, the line the
// card takes one node under the next, with each branch beside the node it leaves where there is room, and under
// it, a little in, where there is not (a phone), where what a stage opens is given room in place under it.

import type { CostTurn } from './cardcost.ts';
import type { Doing, Now } from './cardnow.ts';
import type { Times } from './cardtimes.ts';
import { duration } from './util.ts';

/** One stay of the card in a column, oldest first; the last is where it is now. */
export interface Stay {
  column: string;
  since: number;
  until: number | null;
  /** How it came: `added`, `on`, `back`, `given`, `unread`. */
  came: string;
  by: string;
  seq: number;
  note: string;
  who: string[];
  /** How it left: `passed`, `back`, `left`, `asked`, `moved`; where it is now, `asks` or `left` or nothing. */
  went: string;
  words: string;
  decided: number;
  asked: number[];
  /** The round of what it cost that it was part of, from 1; 0 for none. */
  round: number;
  now: boolean;
  /** The agents' turns taken there, as the card's cost lays a turn out; none from a daemon before it said. */
  turns?: CostTurn[];
}

/** A step it is expected to take. */
export interface Step {
  id: string;
  /** `now`, or another step's id. */
  after: string;
  on: 'next' | 'pass' | 'fail' | 'asks' | 'person';
  when: string;
  column: string;
  kind: 'wait' | 'work' | 'review' | 'plan' | 'stage' | 'person' | 'asks' | 'left' | 'end' | 'through';
  says: string;
  also: string[];
  who: string;
  rule: string;
  here: boolean;
  again: boolean;
  main: boolean;
}

export interface CardPath {
  card: string;
  project: string;
  columns: string[];
  status: string;
  past: Stay[];
  expected: Step[];
  tried: Record<string, string>;
  /** What is being done with it now (`cardnow.ts`); none from a daemon before it said. */
  now?: Now;
  /** How long it took, read from its history (`cardtimes.ts`); none from a daemon before it said. */
  times?: Times;
}

/** The fields of a card that may be tried over its path: its own review policy, where its worker's questions go, and the stages it skips and goes through. */
export const TRIED = ['seats', 'needed', 'picks', 'seating', 'decides', 'asks_first', 'asks_wait', 'asks_then', 'asks_lead', 'skips', 'through'];

/**
 * What of the inputs changed in a card's form (`more`, only what was changed there) is tried over its path, as the
 * query the daemon is asked with: each of `TRIED` that was changed, an emptied one as nothing, so that its column's
 * is read. Nothing where none was changed, and the same query for the same inputs whatever order they were changed in.
 */
export function triedQuery(more: Record<string, unknown>): string {
  const said = (value: unknown) => (value === null || value === undefined ? '' : typeof value === 'object' ? JSON.stringify(value) : String(value));
  const pairs = TRIED.filter((name) => name in more).map((name) => `${name}=${encodeURIComponent(said(more[name]).trim())}`);
  return pairs.length ? `?${pairs.join('&')}` : '';
}

/** What a node opens: the round of what the card cost, a comment of its own, the row of the rule that says the step, or the log of a turn on it. */
export type Opens = { round: number } | { comment: number } | { rule: string } | { turn: string; slot: string } | null;

/** What a stay opens: what it asked where something was asked there, else its round of the cost where it has one. */
export function stayOpens(stay: Stay, rounds: number[]): Opens {
  if ((stay.went === 'asked' || stay.went === 'asks') && stay.decided > 0) return { comment: stay.decided };
  if (stay.round > 0 && rounds.includes(stay.round)) return { round: stay.round };
  return null;
}

/** A column as a node names it: its first letter a capital. */
export const called = (column: string) => column.charAt(0).toUpperCase() + column.slice(1);

/** How a stay ended, in a word or two, and the tone it is drawn in. */
export function wentSaid(stay: Stay): { said: string; tone: '' | 'ok' | 'bad' | 'info' } {
  switch (stay.went) {
    case 'passed':
      return { said: 'passed', tone: 'ok' };
    case 'back':
      return { said: 'sent back', tone: 'bad' };
    case 'left':
      return { said: 'left for a person', tone: 'bad' };
    case 'asked':
      return { said: 'asked', tone: 'info' };
    case 'asks':
      return { said: 'waits on an answer', tone: 'info' };
    default:
      return { said: '', tone: '' };
  }
}

/** How long a stay was, or has been so far. */
export function stayTook(stay: Stay, now: number): string {
  if (!stay.since) return '';
  const end = stay.until ?? now;
  return end >= stay.since ? duration(end - stay.since) : '';
}

/** The words on the edge into a stay: only where it came some way worth saying. */
function cameSaid(stay: Stay): string {
  switch (stay.came) {
    case 'back':
      return `sent back by ${stay.by}`;
    case 'given':
      return `given more rounds by ${stay.by}`;
    default:
      return '';
  }
}

/** How many letters of words in a font of `size` pixels fit in `width` pixels, near enough: a letter is about half a size wide. */
export function lettersIn(width: number, size: number): number {
  return Math.max(4, Math.floor(width / (size * 0.56)));
}

/** Words cut to fit one line `width` wide, with an ellipsis where they were cut. */
export function fit(words: string, width: number, size: number): string {
  const most = lettersIn(width, size);
  return words.length <= most ? words : `${words.slice(0, Math.max(1, most - 1)).trimEnd()}…`;
}

/** Words folded into at most `lines` lines `width` wide, at spaces, the last cut where they do not fit. */
export function wrap(words: string, width: number, size: number, lines = 2): string[] {
  const most = lettersIn(width, size);
  const out: string[] = [];
  let line = '';
  const rest = words.split(/\s+/).filter(Boolean);
  while (rest.length) {
    const word = rest[0]!;
    const next = line ? `${line} ${word}` : word;
    if (next.length <= most || !line) {
      line = next;
      rest.shift();
      continue;
    }
    out.push(line);
    line = '';
    if (out.length === lines - 1) break;
  }
  const last = [line, ...rest].filter(Boolean).join(' ');
  if (last) out.push(fit(last, width, size));
  return out.slice(0, lines);
}

/** A node of the drawing: where it stands, what it says, and what it opens. */
export interface PathNode {
  key: string;
  x: number;
  y: number;
  w: number;
  h: number;
  /** `past` is drawn solid, `now` marked, `ahead` dashed; `fold` stands for stays not shown. */
  tense: 'past' | 'now' | 'ahead' | 'fold';
  /** The kind of step ahead it is, or of a stay how it ended. */
  kind: string;
  title: string;
  /** At the title's right: how long it was there. */
  right: string;
  sub: string;
  mark: string;
  tone: '' | 'ok' | 'bad' | 'info';
  /** Everything it says, for whoever hovers or hears it. */
  full: string;
  opens: Opens;
  /** A step ahead that goes back where it has been. */
  again: boolean;
  /** Under its other words, a line more: of where it is now, what is being done there (`cardnow.ts`), or what is to happen there. */
  said: string;
  /** Where it is now, an agent's turn there is live: drawn with a pulse. */
  live: boolean;
}

/** An edge, as an SVG path and the words beside it. */
export interface PathEdge {
  key: string;
  d: string;
  dashed: boolean;
  label: string[];
  lx: number;
  ly: number;
}

export interface Laid {
  width: number;
  height: number;
  nodes: PathNode[];
  edges: PathEdge[];
  /** Laid out for a narrow width: every branch under the node it leaves. */
  narrow: boolean;
  /** How much larger than usual its words are, as the look wears them: where a node's lines stand. */
  size: number;
  /** Where the room asked for stands, under the node it was asked under; none where none was asked or the width is wide. */
  room: { x: number; y: number; w: number } | null;
}

/** How tall a node is where its words are of the usual size, and how far apart things stand. */
export const NODE_H = 44;
const BASE_H = NODE_H;
const PAD = 2;
const GAP = 10;
/** Below this width every branch goes under the node it leaves. */
export const NARROW = 440;
/** How many of the latest stays are drawn before the rest are folded into one node. */
export const SHOWN = 6;

interface Item {
  node: PathNode;
  /** The id of the step it is, `now` for where the card is, to find what follows it. */
  id: string;
  /** Of where the card is now, the step of what is to happen there, which it stands for too. */
  also?: string;
  /** The words on the edge into it, from the item before. */
  into: string;
}

/**
 * Where everything of a card's path stands in a drawing `width` wide: the line it takes one node under the next,
 * its stays first (the earlier of more than `SHOWN` folded into one node until `unfolded`), where it is now marked,
 * and the steps it is expected to take on that line after; each branch (on fail, while it asks, a card left) beside
 * the node it leaves, its condition over it, or under that node, a little in, where the width is narrow. `now` is
 * the time a stay that has not ended is measured to; `rounds` the rounds of what it cost there are, for what a stay opens.
 * `room` asks for room `height` tall under the node of `key` (and its branches) where the width is narrow, the nodes
 * after it moved down by that and the line going on past it: where what that stage opens is drawn in place.
 */
export function laidOut(path: CardPath, width: number, { now, unfolded = false, rounds = [], size = 1, doing = null, room = null }: { now: number; unfolded?: boolean; rounds?: number[]; size?: number; doing?: Doing | null; room?: { key: string; height: number } | null }): Laid {
  const narrow = width < NARROW;
  const NODE_H = Math.round(BASE_H * size);
  const [LINE, TITLE, SUB, LABEL] = [13 * size, 12.5 * size, 11.5 * size, 11 * size];
  const inner = Math.max(120, width - PAD * 2);
  const mainW = narrow ? inner : Math.min(260, Math.floor(inner * 0.52));
  const branchW = narrow ? inner - 22 : Math.min(220, inner - mainW - 48);
  const branchX = narrow ? PAD + 22 : PAD + inner - branchW;
  const past = path.past;
  const hidden = !unfolded && past.length > SHOWN ? past.length - (SHOWN - 1) : 0;
  const items: Item[] = [];
  const base = (key: string, w: number): PathNode => ({ key, x: 0, y: 0, w, h: NODE_H, tense: 'past', kind: '', title: '', right: '', sub: '', mark: '', tone: '', full: '', opens: null, again: false, said: '', live: false });
  // What is to happen where it is now is said by the node of where it is: the stage it is in is one node, never two.
  const last = past.at(-1);
  const here = last?.now ? path.expected.find((one) => one.main && one.here && one.after === 'now' && one.column === last.column) : undefined;
  if (hidden > 0) {
    const node = { ...base('fold', mainW), tense: 'fold' as const, title: `${hidden} earlier`, sub: 'show where it was before', full: `${hidden} earlier stays, folded: show them` };
    items.push({ node, id: '', into: '' });
  }
  past.forEach((stay, index) => {
    if (index < hidden) return;
    const went = wentSaid(stay);
    const who = stay.who.join(', ');
    const sub = [stay.now ? 'now' : '', who || (stay.came === 'added' ? `added by ${stay.by}` : '')].filter(Boolean).join(' · ');
    const took = stayTook(stay, now);
    const full = [
      `${called(stay.column)}${stay.now ? ', where it is now' : ''}`,
      who && `held by ${who}`,
      took && (stay.now ? `for ${took} so far` : `for ${took}`),
      went.said && `${went.said}${stay.words ? `: ${stay.words}` : ''}`,
      stay.round > 0 && `round ${stay.round}`,
    ]
      .filter(Boolean)
      .join('; ');
    const node = { ...base(`stay-${index}`, mainW), tense: stay.now ? ('now' as const) : ('past' as const), kind: stay.went, title: called(stay.column), right: took, sub, mark: went.said, tone: went.tone, full, opens: stayOpens(stay, rounds) };
    if (stay.now) {
      const doingHere = doing && (doing.sub || doing.said) ? doing : null;
      const opens: Opens = doingHere?.opens ?? node.opens ?? (here?.rule ? { rule: here.rule } : null);
      const said = doingHere?.said || here?.says || '';
      const more = [doingHere?.full, here && `then: ${here.says}`, ...(here?.also ?? [])].filter(Boolean).join('; ');
      const at = { ...node, sub: doingHere?.sub ?? sub, said, live: doingHere?.live ?? false, opens, full: more ? `${full}; ${more}` : full };
      if (said) at.h = NODE_H + Math.round(LINE);
      items.push({ node: at, id: 'now', also: here?.id, into: cameSaid(stay) });
      return;
    }
    items.push({ node, id: '', into: cameSaid(stay) });
  });
  const steps = path.expected;
  const stepNode = (step: Step, w: number): PathNode => {
    const title = step.again ? `↺ ${called(step.column)}` : step.kind === 'asks' ? 'Asks' : called(step.column);
    const full = [`${called(step.column)}: ${step.says}`, ...step.also, step.when && `(${step.when})`].filter(Boolean).join('; ');
    return { ...base(step.id, w), tense: 'ahead', kind: step.kind, title, sub: step.says, full, opens: step.rule ? { rule: step.rule } : null, again: step.again };
  };
  for (const step of steps.filter((one) => one.main && one !== here)) items.push({ node: stepNode(step, mainW), id: step.id, into: step.when });

  const nodes: PathNode[] = [];
  const edges: PathEdge[] = [];
  let roomAt: Laid['room'] = null;
  const trunk = PAD + (narrow ? 10 : 18);
  let y = PAD;
  // Where the node before ends, which the edge to the next leaves from, past any branches under it.
  let left = PAD;
  items.forEach((item, index) => {
    if (index > 0) {
      const before = items[index - 1]!;
      const label = item.into ? wrap(item.into, mainW - (trunk - PAD) - 10, LABEL) : [];
      const top = y;
      y += Math.max(18, label.length * LINE + 10);
      edges.push({ key: `${before.node.key}>${item.node.key}`, d: `M${trunk} ${left}V${y}`, dashed: item.node.tense === 'ahead', label, lx: trunk + 8, ly: top + LINE - 1 + (y - top - label.length * LINE - 4) / 2 });
    }
    const node = { ...item.node, x: PAD, y };
    node.title = fit(node.title, node.w - 16 - (node.right ? node.right.length * SUB * 0.56 + 8 : 0), TITLE);
    node.sub = fit(node.sub, node.w - 16 - (node.mark ? node.mark.length * SUB * 0.56 + 10 : 0), SUB);
    node.said = fit(node.said, node.w - 16, SUB);
    nodes.push(node);
    const bottom = y + node.h;
    left = bottom;
    // Its branches: steps off the line that follow it, or the step of where it is now that it stands for.
    const branches = item.id ? steps.filter((one) => !one.main && (one.after === item.id || (item.also !== undefined && one.after === item.also))) : [];
    let at = narrow ? bottom + GAP : y;
    branches.forEach((step) => {
      const label = wrap(step.when, branchW, LABEL);
      const top = at + label.length * LINE + 4;
      const branch = { ...stepNode(step, branchW), x: branchX, y: top };
      branch.title = fit(branch.title, branchW - 16, TITLE);
      branch.sub = fit(branch.sub, branchW - 16, SUB);
      nodes.push(branch);
      const mid = top + NODE_H / 2;
      const d = narrow ? `M${trunk} ${bottom}V${mid}H${branchX}` : `M${PAD + mainW} ${y + node.h / 2}H${branchX - 18}V${mid}H${branchX}`;
      edges.push({ key: `${node.key}>${step.id}`, d, dashed: true, label, lx: branchX, ly: at + LINE - 2 });
      at = top + NODE_H + GAP;
    });
    y = Math.max(bottom, branches.length ? at - GAP : bottom);
    // What a stage opens, in place on a narrow width: under it and its branches, a little in, the line going on past it.
    if (narrow && room && (node.key === room.key || branches.some((step) => step.id === room.key))) {
      roomAt = { x: branchX, y: y + GAP, w: branchW };
      y += GAP + Math.max(0, Math.ceil(room.height));
    }
  });
  return { width, height: y + PAD, nodes, edges, narrow, size, room: roomAt };
}
