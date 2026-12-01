// Where each thing of a graph stands, in two dimensions or three: a force
// simulation of our own, seeded, so that the same graph is laid out the
// same way each time it is drawn, and stable, so that a graph read again
// (a page linked, a card made) moves only what changed.
//
// Every thing pushes every other away (many bodies, worked out by a tree
// of boxes, Barnes and Hut's way, so that thousands cost what a few
// hundred would one by one), each link pulls its two ends to a distance,
// and everything is drawn a little to the middle so that what is linked
// to nothing stays near. It cools as it goes (`alpha`), and is still once
// cool: nothing runs while nothing moves. As d3-force does it, with the
// same constants, and nothing of it but the arithmetic.
//
// Holds nothing of the page, so that its cases (`graphlayout.test.ts`) can
// lay a graph out and measure it.

/** How many dimensions it is laid out in. */
export type Dims = 2 | 3;

const CHARGE = -36;
const LINK_DISTANCE = 34;
const CENTRE = 0.035;
const DECAY = 0.4;
const THETA2 = 0.81;
const ALPHA_MIN = 0.001;
const ALPHA_DECAY = 1 - Math.pow(ALPHA_MIN, 1 / 300);
/** How hot a layout read again starts: what moved settles, and what stood moves little. */
export const REHEAT = 0.3;

/** A number from 0 to 1, the same each time for the same seed and words. */
function seeded(seed: number, words: string): () => number {
  let h = seed ^ 0x9e3779b9;
  for (let i = 0; i < words.length; i++) h = Math.imul(h ^ words.charCodeAt(i), 0x85ebca6b);
  let state = h >>> 0;
  return () => {
    state = (state + 0x6d2b79f5) >>> 0;
    let t = state;
    t = Math.imul(t ^ (t >>> 15), t | 1);
    t ^= t + Math.imul(t ^ (t >>> 7), t | 61);
    return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
  };
}

/** A box of the tree many bodies are worked out by: where its things weigh in, how many, and its eight (or four) boxes within. */
interface Box {
  centre: number[];
  half: number;
  mass: number;
  at: number[];
  /** The one thing in it, while it holds one; then -1, and its boxes. */
  one: number;
  /** Things that stood where the one did, which no box can part. */
  more: number[];
  inner: (Box | null)[] | null;
}

export class Layout {
  readonly dims: Dims;
  readonly ids: string[];
  readonly index: Map<string, number>;
  /** Where each stands and how it moves: `dims` numbers each, by its place in `ids`. */
  readonly pos: Float64Array;
  readonly vel: Float64Array;
  private readonly links: [number, number, number, number][];
  alpha = 1;

  /**
   * `links` are pairs of ids (an id that is no node is passed over); `was`,
   * where each stood when it was last laid out, which it stands at again,
   * anything new beside the first thing it is linked to that stood.
   */
  constructor(ids: string[], links: [string, string][], dims: Dims, seed = 1, was?: Map<string, number[]>) {
    this.dims = dims;
    this.ids = ids;
    this.index = new Map(ids.map((id, i) => [id, i]));
    this.pos = new Float64Array(ids.length * dims);
    this.vel = new Float64Array(ids.length * dims);
    const pairs: [number, number][] = [];
    for (const [from, to] of links) {
      const a = this.index.get(from);
      const b = this.index.get(to);
      if (a !== undefined && b !== undefined && a !== b) pairs.push([a, b]);
    }
    const count = new Array<number>(ids.length).fill(0);
    for (const [a, b] of pairs) {
      count[a]!++;
      count[b]!++;
    }
    // Each pulls as much as the less linked of its ends can bear, and moves the more linked end the less.
    this.links = pairs.map(([a, b]) => [a, b, 1 / Math.min(count[a]!, count[b]!), count[a]! / (count[a]! + count[b]!)]);
    const spread = 12 * Math.sqrt(ids.length + 1);
    const placed = new Array<boolean>(ids.length).fill(false);
    ids.forEach((id, i) => {
      const old = was?.get(id);
      if (old && old.length >= dims) {
        for (let d = 0; d < dims; d++) this.pos[i * dims + d] = old[d]!;
        placed[i] = true;
      }
    });
    const near = new Map<number, number>();
    for (const [a, b] of pairs) {
      if (placed[a] && !placed[b] && !near.has(b)) near.set(b, a);
      if (placed[b] && !placed[a] && !near.has(a)) near.set(a, b);
    }
    ids.forEach((id, i) => {
      if (placed[i]) return;
      const random = seeded(seed, id);
      const by = near.get(i);
      for (let d = 0; d < dims; d++) {
        const from = by === undefined ? 0 : this.pos[by * dims + d]!;
        const reach = by === undefined ? spread : LINK_DISTANCE / 2;
        this.pos[i * dims + d] = from + (random() * 2 - 1) * reach;
      }
    });
    if (was && placed.some(Boolean)) this.alpha = REHEAT;
  }

  /** Whether it has cooled: nothing moves enough to be drawn again. */
  get settled(): boolean {
    return this.alpha < ALPHA_MIN;
  }

  /** Warms it again, after something was moved by hand. */
  reheat(to = REHEAT): void {
    this.alpha = Math.max(this.alpha, to);
  }

  /** Where the thing at `i` stands. */
  at(i: number): number[] {
    return Array.from(this.pos.subarray(i * this.dims, (i + 1) * this.dims));
  }

  /** Where each stands, by its id: what a layout made again is handed (`was`). */
  where(): Map<string, number[]> {
    return new Map(this.ids.map((id, i) => [id, this.at(i)]));
  }

  /** One step of the simulation, cooling it. */
  tick(): void {
    const { dims, pos, vel, alpha } = this;
    const n = this.ids.length;
    for (const [a, b, strength, bias] of this.links) {
      let length = 0;
      const delta: number[] = [];
      for (let d = 0; d < dims; d++) {
        const one = pos[b * dims + d]! + vel[b * dims + d]! - pos[a * dims + d]! - vel[a * dims + d]!;
        delta.push(one || 1e-6);
        length += delta[d]! * delta[d]!;
      }
      length = Math.sqrt(length);
      const pull = ((length - LINK_DISTANCE) / length) * alpha * strength;
      for (let d = 0; d < dims; d++) {
        vel[b * dims + d]! -= delta[d]! * pull * bias;
        vel[a * dims + d]! += delta[d]! * pull * (1 - bias);
      }
    }
    const tree = this.tree();
    for (let i = 0; i < n; i++) if (tree) this.pushed(i, tree);
    for (let i = 0; i < n * dims; i++) {
      vel[i]! -= pos[i]! * CENTRE * alpha;
      vel[i]! *= 1 - DECAY;
      pos[i]! += vel[i]!;
    }
    this.alpha += (0 - this.alpha) * ALPHA_DECAY;
  }

  /** Steps until still, or `most` steps: what a check, or a graph drawn at once, lays it out by. */
  run(most = 400): this {
    for (let i = 0; i < most && !this.settled; i++) this.tick();
    return this;
  }

  private tree(): Box | null {
    const { dims, pos } = this;
    const n = this.ids.length;
    if (n === 0) return null;
    const low = new Array<number>(dims).fill(Infinity);
    const high = new Array<number>(dims).fill(-Infinity);
    for (let i = 0; i < n; i++)
      for (let d = 0; d < dims; d++) {
        low[d] = Math.min(low[d]!, pos[i * dims + d]!);
        high[d] = Math.max(high[d]!, pos[i * dims + d]!);
      }
    const half = Math.max(1, ...high.map((h, d) => (h - low[d]!) / 2)) * 1.01;
    const root = this.box(low.map((l, d) => (l + high[d]!) / 2), half);
    for (let i = 0; i < n; i++) this.put(root, i, 0);
    this.weigh(root);
    return root;
  }

  private box(centre: number[], half: number): Box {
    return { centre, half, mass: 0, at: new Array<number>(this.dims).fill(0), one: -1, more: [], inner: null };
  }

  private put(box: Box, i: number, depth: number): void {
    const { dims, pos } = this;
    if (box.inner === null && box.one < 0) {
      box.one = i;
      return;
    }
    if (box.inner === null) {
      const one = box.one;
      const same = [...Array(dims).keys()].every((d) => pos[one * dims + d] === pos[i * dims + d]);
      // Things that stand at one place, or a tree gone too deep, are kept together.
      if (same || depth > 40) {
        box.more.push(i);
        return;
      }
      box.inner = new Array<Box | null>(1 << dims).fill(null);
      box.one = -1;
      this.into(box, one, depth);
      for (const other of box.more) this.into(box, other, depth);
      box.more = [];
    }
    this.into(box, i, depth);
  }

  private into(box: Box, i: number, depth: number): void {
    const { dims, pos } = this;
    let which = 0;
    const centre: number[] = [];
    const half = box.half / 2;
    for (let d = 0; d < dims; d++) {
      const upper = pos[i * dims + d]! >= box.centre[d]!;
      if (upper) which |= 1 << d;
      centre.push(box.centre[d]! + (upper ? half : -half));
    }
    const inner = box.inner!;
    inner[which] ??= this.box(centre, half);
    this.put(inner[which]!, i, depth + 1);
  }

  private weigh(box: Box): void {
    const { dims, pos } = this;
    if (box.inner === null) {
      const all = box.one < 0 ? box.more : [box.one, ...box.more];
      box.mass = all.length;
      for (let d = 0; d < dims; d++) box.at[d] = all.reduce((sum, i) => sum + pos[i * dims + d]!, 0) / Math.max(1, all.length);
      return;
    }
    box.mass = 0;
    box.at.fill(0);
    for (const inner of box.inner) {
      if (!inner) continue;
      this.weigh(inner);
      box.mass += inner.mass;
      for (let d = 0; d < dims; d++) box.at[d]! += inner.at[d]! * inner.mass;
    }
    for (let d = 0; d < dims; d++) box.at[d]! /= Math.max(1, box.mass);
  }

  /** What every other thing does to the one at `i`, the far ones by the boxes they are in. */
  private pushed(i: number, box: Box): void {
    const { dims, pos, alpha } = this;
    if (box.mass === 0) return;
    const o = i * dims;
    const three = dims === 3;
    if (box.inner !== null) {
      const dx = box.at[0]! - pos[o]!;
      const dy = box.at[1]! - pos[o + 1]!;
      const dz = three ? box.at[2]! - pos[o + 2]! : 0;
      const far = dx * dx + dy * dy + dz * dz;
      const wide = box.half * 2;
      if ((wide * wide) / far < THETA2) this.push(o, dx, dy, dz, far, box.mass * CHARGE * alpha);
      else for (const inner of box.inner) if (inner) this.pushed(i, inner);
      return;
    }
    const each = (other: number) => {
      if (other === i) return;
      const p = other * dims;
      // Two at one place are moved apart a little, the same way each time.
      const dx = pos[p]! - pos[o]! || (((i * 31 + other * 17) % 7) - 3) * 1e-3;
      const dy = pos[p + 1]! - pos[o + 1]! || (((i * 13 + other * 29) % 7) - 3) * 1e-3;
      const dz = three ? pos[p + 2]! - pos[o + 2]! || (((i * 7 + other * 11) % 7) - 3) * 1e-3 : 0;
      this.push(o, dx, dy, dz, dx * dx + dy * dy + dz * dz, CHARGE * alpha);
    };
    if (box.one >= 0) each(box.one);
    for (const other of box.more) each(other);
  }

  private push(o: number, dx: number, dy: number, dz: number, far: number, strength: number): void {
    const vel = this.vel;
    // As d3 does: nearer than a unit, pushed as if at the root of the distance, so that things at one place part.
    const by = strength / (far < 1 ? Math.sqrt(Math.max(far, 1e-12)) : far);
    vel[o]! += dx * by;
    vel[o + 1]! += dy * by;
    if (this.dims === 3) vel[o + 2]! += dz * by;
  }
}
