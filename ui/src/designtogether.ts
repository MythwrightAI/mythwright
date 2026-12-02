// Designing together (D8), the parts that are plain values: what two
// people's edits of one file come to, what one person's undo comes to over
// what others did since, where a pinned comment stands, and how often a
// pointer is said. The merge is the daemon's (`design::merged`, `TOGETHER`
// and `UNDOING`), held to it by `designtogethercases.json`: a tree by node
// id, a node both changed field by field, its style property by property,
// and where both changed one property the later's (a save) or what is
// there now (an undo). Where a pin stands is `design::pinned`'s.

type Json = null | boolean | number | string | Json[] | { [key: string]: Json };
type Map_ = { [key: string]: Json };

/** How what both sides changed is settled: field by field or whole, and whose wins. */
export interface Mode {
  byProperty: boolean;
  laterWins: boolean;
}
export const TOGETHER: Mode = { byProperty: true, laterWins: true };
export const UNDOING: Mode = { byProperty: true, laterWins: false };

/** A value as text whatever order its keys are in: what two values are told apart by. */
function canon(value: Json | undefined): string {
  if (value === undefined) return '\u0000';
  if (value === null || typeof value !== 'object') return JSON.stringify(value);
  if (Array.isArray(value)) return `[${value.map(canon).join(',')}]`;
  return `{${Object.keys(value).sort().map((key) => `${JSON.stringify(key)}:${canon(value[key])}`).join(',')}}`;
}
const same = (one: Json | undefined, other: Json | undefined) => canon(one) === canon(other);
const isMap = (value: Json | undefined): value is Map_ => typeof value === 'object' && value !== null && !Array.isArray(value);

const keysOf = (b: Map_ | undefined, m: Map_, t: Map_): string[] => {
  const all = Object.keys(m);
  for (const key of [...Object.keys(t), ...Object.keys(b ?? {})]) if (!all.includes(key)) all.push(key);
  return all;
};

/** What a member of a list is known by, where it says one (a page, a frame, a flow). */
function keyOf(item: Json): string | null {
  if (!isMap(item)) return null;
  for (const key of ['id', 'route', 'screen', 'component', 'name']) {
    const said = item[key];
    if (typeof said === 'string') return typeof item.breakpoint === 'string' ? `${key}:${said}@${item.breakpoint}` : `${key}:${said}`;
  }
  return null;
}

function value(b: Json | undefined, m: Json | undefined, t: Json | undefined, mode: Mode): Json | undefined {
  if (same(t, b) || same(m, t)) return m;
  if (same(m, b)) return t;
  if (isMap(m) && isMap(t) && (b === undefined || isMap(b))) {
    const out: Map_ = {};
    for (const key of keysOf(b as Map_ | undefined, m, t)) {
      const merged = value(isMap(b) ? b[key] : undefined, m[key], t[key], mode);
      if (merged !== undefined) out[key] = merged;
    }
    return out;
  }
  const keyed = (list: Json | undefined) => Array.isArray(list) && list.every((item) => keyOf(item) !== null);
  if (Array.isArray(m) && Array.isArray(t) && keyed(m) && keyed(t) && (b === undefined || keyed(b))) {
    const by = (list: Json[]) => list.map((item) => [keyOf(item)!, item] as const);
    const [bl, ml, tl] = [by(Array.isArray(b) ? b : []), by(m), by(t)];
    const find = (list: (readonly [string, Json])[], key: string) => list.find(([one]) => one === key)?.[1];
    const order = ml.map(([key]) => key);
    for (const [key] of tl) if (!order.includes(key)) order.push(key);
    return order.flatMap((key) => {
      const merged = value(find(bl, key), find(ml, key), find(tl, key), mode);
      return merged === undefined ? [] : [merged];
    });
  }
  return mode.laterWins ? t : m;
}

const idOf = (node: Json | undefined): string | null => (isMap(node) && typeof node.id === 'string' ? node.id : null);
const childrenOf = (node: Json | undefined): Json[] => (isMap(node) && Array.isArray(node.children) ? node.children : []);
const own = (node: Json): Json => (isMap(node) ? Object.fromEntries(Object.entries(node).filter(([key]) => key !== 'children')) : node);

/** The three trees of a file, each node found by its id wherever it is. */
class Trees {
  readonly base = new Map<string, Json>();
  readonly mine = new Map<string, Json>();
  readonly theirs = new Map<string, Json>();
  readonly placed = new Set<string>();
  readonly mode: Mode;
  constructor(roots: [Json | undefined, Json, Json], mode: Mode) {
    this.mode = mode;
    const index = (node: Json | undefined, into: Map<string, Json>) => {
      const id = idOf(node);
      if (id !== null && !into.has(id)) into.set(id, node!);
      for (const child of childrenOf(node)) index(child, into);
    };
    index(roots[0], this.base);
    index(roots[1], this.mine);
    index(roots[2], this.theirs);
  }

  node(base: Json | undefined, mine: Json, theirs: Json): Json {
    const id = idOf(mine) ?? '';
    this.placed.add(id);
    const [om, ot, ob] = [own(mine), own(theirs), base === undefined ? undefined : own(base)];
    let merged: Json;
    if (same(ot, ob) || same(om, ot)) merged = om;
    else if (same(om, ob)) merged = ot;
    else if (this.mode.byProperty) merged = value(ob, om, ot, this.mode) ?? om;
    else merged = this.mode.laterWins ? ot : om;
    const out: Json[] = [];
    for (const child of this.order(base, mine, theirs)) {
      if (this.placed.has(child)) continue;
      const one = this.child(child);
      if (one !== null) out.push(one);
    }
    const had = (isMap(mine) && 'children' in mine) || (isMap(theirs) && 'children' in theirs);
    if (isMap(merged) && (had || out.length > 0)) merged = { ...merged, children: out };
    return merged;
  }

  order(base: Json | undefined, mine: Json, theirs: Json): string[] {
    const ids = (node: Json | undefined) => childrenOf(node).map(idOf).filter((id): id is string => id !== null);
    const [b, m, t] = [ids(base), ids(mine), ids(theirs)];
    let out: string[];
    if (same(t, b)) out = [...m];
    else if (same(m, b)) out = [...t];
    else {
      out = [...m];
      t.forEach((id, at) => {
        if (out.includes(id) || this.base.has(id) || this.mine.has(id)) return;
        const after = t.slice(0, at).reverse().map((before) => out.indexOf(before)).find((place) => place >= 0);
        out.splice(after === undefined ? 0 : after + 1, 0, id);
      });
    }
    for (const id of [...t, ...m]) if (!out.includes(id)) out.push(id);
    return out;
  }

  child(id: string): Json | null {
    const [b, m, t] = [this.base.get(id), this.mine.get(id), this.theirs.get(id)];
    if (m !== undefined && t !== undefined) return this.node(b, m, t);
    if (t !== undefined) {
      this.placed.add(id);
      if (b === undefined) return t;
      return !same(b, t) && this.mode.laterWins ? t : null;
    }
    if (m !== undefined) {
      this.placed.add(id);
      if (b === undefined) return m;
      return !same(b, m) && !this.mode.laterWins ? m : null;
    }
    return null;
  }
}

const TREED = /^design\/(screens|components)\/[^/]+\.json$/;

/** `theirs` merged over `mine` from `base`, as `mode` settles what both changed: the text to write, none where it is to be left away. */
export function mergeAs(path: string, base: string | null, mine: string | null, theirs: string, mode: Mode): string | null {
  if (mine === base) return theirs;
  if (base === theirs || mine === theirs) return mine;
  if (mine === null) return mode.laterWins ? theirs : null;
  let now: Json;
  let made: Json;
  try {
    now = JSON.parse(mine) as Json;
    made = JSON.parse(theirs) as Json;
  } catch {
    return mode.laterWins ? theirs : mine;
  }
  let was: Json | undefined;
  try {
    was = base === null ? undefined : (JSON.parse(base) as Json);
  } catch {
    was = undefined;
  }
  let merged: Json | undefined;
  if (TREED.test(path) && isMap(now) && isMap(made)) {
    const out: Map_ = {};
    const b = isMap(was) ? was : undefined;
    for (const key of keysOf(b, now, made)) {
      const [bv, mv, tv] = [b?.[key], now[key], made[key]];
      const one = key === 'root' && mv !== undefined && tv !== undefined ? new Trees([bv, mv, tv], mode).node(bv, mv, tv) : value(bv, mv, tv, mode);
      if (one !== undefined) out[key] = one;
    }
    merged = out;
  } else merged = value(was, now, made, mode) ?? null;
  return `${JSON.stringify(merged, null, 2)}\n`;
}

/** A save of `saved`, made from `base`, over the file as it is now: what the daemon writes. */
export const together = (path: string, base: string | null, now: string | null, saved: string) => mergeAs(path, base, now, saved, TOGETHER);

/** One's edit from `before` to `after` taken back over the file as it is now (`now`): only what is still as it left it goes back. */
export const undoneOver = (path: string, now: string, before: string, after: string) => mergeAs(path, after, now, before, UNDOING) ?? now;

/** One person's edits of a screen, each what the file was before and after it, newest last; and those undone, to be done again. */
export interface Undoing {
  past: { before: string; after: string }[];
  future: { before: string; after: string }[];
}
/** The most edits one person's history of a screen keeps. */
export const KEPT = 200;

export const editedBy = (history: Undoing, before: string, after: string): Undoing => ({ past: [...history.past, { before, after }].slice(-KEPT), future: [] });

/**
 * One's last edit undone over `now`, which may hold others' edits since: the text to write and the history after, or
 * nothing where there is nothing of one's own to undo. An edit that comes to nothing now (another took it back) is
 * passed over for the one before it.
 */
export function undoMine(path: string, history: Undoing, now: string): { text: string; history: Undoing } | null {
  const past = [...history.past];
  const future = [...history.future];
  for (let edit = past.pop(); edit; edit = past.pop()) {
    const text = undoneOver(path, now, edit.before, edit.after);
    future.push(edit);
    if (text !== now) return { text, history: { past, future } };
  }
  return null;
}

/** One's last edit undone done again over `now`, as `undoMine` the other way. */
export function redoMine(path: string, history: Undoing, now: string): { text: string; history: Undoing } | null {
  const past = [...history.past];
  const future = [...history.future];
  for (let edit = future.pop(); edit; edit = future.pop()) {
    const text = undoneOver(path, now, edit.after, edit.before);
    past.push(edit);
    if (text !== now) return { text, history: { past, future } };
  }
  return null;
}

/** Where a pin stands: on its frame, on its node (in the nodes it stands in, the frame's top first), or gone with its node. */
export type Pinned = { frame: true } | { within: string[] } | { gone: true };

/** Where a pin on `node` (none: on the frame) of the tree `root` stands, as `design::pinned` says. */
export function pinned(root: unknown, node: string | null): Pinned {
  if (!node) return { frame: true };
  const ownId = node.split('/')[0]!;
  const walk = (at: unknown): string[] | null => {
    const here = isMap(at as Json) ? (at as Map_) : null;
    if (!here) return null;
    const id = typeof here.id === 'string' ? here.id : '';
    if (id === ownId) return [id];
    for (const child of childrenOf(here)) {
      const under = walk(child);
      if (under) return [id, ...under];
    }
    return null;
  };
  const within = walk(root);
  return within ? { within } : { gone: true };
}

/** Where on the board a pin is drawn: on its node's box at its offset, held inside the box where the node grew smaller. */
export function placedOn(box: { x: number; y: number; width: number; height: number }, offset: { x: number; y: number }): { x: number; y: number } {
  return { x: box.x + Math.max(0, Math.min(box.width, offset.x)), y: box.y + Math.max(0, Math.min(box.height, offset.y)) };
}

/** How often a pointer moving over the canvas is said, at most: a few times a second is enough to follow, and keeps the daemon's room quiet. */
export const POINTER_EVERY_MS = 80;

/** Whether a pointer moved at `now` is said now (one was said at `last`), or waits for the next. */
export const paced = (last: number, now: number, every = POINTER_EVERY_MS): boolean => now - last >= every;

/** A view of the board: a board point `p` is drawn at `p * zoom + (x, y)` (`canvasview.ts`). */
interface Viewed {
  x: number;
  y: number;
  zoom: number;
}

/** What a page says it looks at: the board point in the middle of what it sees, and its zoom. */
export function lookingAt(view: Viewed, size: { width: number; height: number }): Viewed {
  const round = (value: number) => Math.round(value * 100) / 100;
  return { x: round((size.width / 2 - view.x) / view.zoom), y: round((size.height / 2 - view.y) / view.zoom), zoom: round(view.zoom) };
}

/** The view of a page following one that looks at `said`: the same middle and zoom, in a board of its own size. */
export function following(said: Viewed, size: { width: number; height: number }): Viewed {
  return { x: size.width / 2 - said.x * said.zoom, y: size.height / 2 - said.y * said.zoom, zoom: said.zoom };
}

/** Somebody else on the canvas, as a face at its head: who, whether an agent, and what they are doing. */
export interface CanvasFace {
  by: string;
  name: string;
  agent: boolean;
  /** Their page that a press on the face follows: none for an agent making frames, which is followed to them. */
  client: string | null;
  said: string;
  /** The frames an agent is making, where it is one. */
  frames: string[];
}

/**
 * The faces of everybody else on the canvas, one each, in the order they came; and each agent making frames of it
 * (D6's cards being made), on the frames it makes.
 */
export function canvasFaces(others: { client: string; by: string; name: string; agent: boolean; selection: { screen: string } | null; frame: string | null }[], me: string, making: { agent: string; frames: string[] }[]): CanvasFace[] {
  const faces = new Map<string, CanvasFace>();
  for (const one of others) {
    if (one.by === me || faces.has(one.by)) continue;
    const where = one.selection?.screen ?? one.frame;
    faces.set(one.by, { by: one.by, name: one.name, agent: one.agent, client: one.client, said: `${one.name}${one.agent ? ' (an agent)' : ''}, ${where ? `on ${where}` : 'viewing'}. Press to follow.`, frames: [] });
  }
  for (const one of making) {
    const by = `agent:${one.agent}`;
    const was = faces.get(by);
    const frames = [...(was?.frames ?? []), ...one.frames];
    const on = frames.length ? `making ${frames.join(', ')}` : 'making new screens';
    faces.set(by, { by, name: one.agent, agent: true, client: was?.client ?? null, said: `${one.agent} (an agent), ${on}.`, frames });
  }
  return [...faces.values()];
}

/**
 * Whether a change of a design file the daemon told of (by `actor`) is somebody else's save, after which what this page
 * wrote of the file is no longer an echo: not this page's person's, and not one the factory found by looking at the
 * folder (`system`), which is as often this page's own save seen again as it lands (card 677).
 */
export function savedByAnother(actor: string | null | undefined, mine: string | null | undefined): boolean {
  return !!actor && actor !== mine && actor !== 'system';
}
