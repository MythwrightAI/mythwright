// Where each thing of a graph stands, in two dimensions or three: a force
// simulation of our own, seeded, so that the same graph is laid out the
// same way each time it is drawn, and stable, so that a graph read again
// (a page linked, a card made) moves only what changed.
//
// Every thing pushes every other away (many bodies, worked out by a tree
// of boxes, Barnes and Hut's way, so that thousands cost what a few
// hundred would one by one; the tree is typed arrays, made nothing of
// each step), each link pulls its two ends to a distance,
// and everything is drawn a little to the middle so that what is linked
// to nothing stays near. It cools as it goes (`alpha`), and is still once
// cool: nothing runs while nothing moves. As d3-force does it, with the
// same constants, and nothing of it but the arithmetic.
//
// Holds nothing of the page, so that its cases (`graphlayout.test.ts`) can
// lay a graph out and measure it, and the page lays it out in a worker
// (`graphwork.ts`).

/** How many dimensions it is laid out in. */
export type Dims = 2 | 3;

const CHARGE = -36;
const LINK_DISTANCE = 34;
const CENTRE = 0.035;
const DECAY = 0.4;
const THETA2 = 0.81;
/** How cool a layout is once still. */
export const ALPHA_MIN = 0.001;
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

export class Layout {
  readonly dims: Dims;
  readonly ids: string[];
  readonly index: Map<string, number>;
  /** Where each stands and how it moves: `dims` numbers each, by its place in `ids`. */
  readonly pos: Float64Array;
  readonly vel: Float64Array;
  /** Each link as four numbers: its two ends, how strongly it pulls, and how much of the pull moves its second end. */
  private readonly links: Float64Array;
  private readonly tree: Tree;
  alpha = 1;

  /**
   * `links` are pairs of ids (an id that is no node is passed over); `was`,
   * where each stood when it was last laid out, which it stands at again,
   * anything new beside the first thing it is linked to that stood.
   */
  constructor(ids: string[], links: [string, string][], dims: Dims, seed = 1, was?: Map<string, ArrayLike<number>>) {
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
    this.links = new Float64Array(pairs.length * 4);
    pairs.forEach(([a, b], l) => this.links.set([a, b, 1 / Math.min(count[a]!, count[b]!), count[a]! / (count[a]! + count[b]!)], l * 4));
    this.tree = new Tree(dims);
    const spread = 12 * Math.sqrt(ids.length + 1);
    const placed = new Array<boolean>(ids.length).fill(false);
    ids.forEach((id, i) => {
      const old = was?.get(id);
      if (old && old.length >= dims && Array.prototype.every.call(old, Number.isFinite)) {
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
    const { dims, pos, vel, alpha, links } = this;
    const n = this.ids.length;
    const three = dims === 3;
    for (let l = 0; l < links.length; l += 4) {
      const a = links[l]!;
      const b = links[l + 1]!;
      const strength = links[l + 2]!;
      const bias = links[l + 3]!;
      const oa = a * dims;
      const ob = b * dims;
      const dx = pos[ob]! + vel[ob]! - pos[oa]! - vel[oa]! || 1e-6;
      const dy = pos[ob + 1]! + vel[ob + 1]! - pos[oa + 1]! - vel[oa + 1]! || 1e-6;
      const dz = three ? pos[ob + 2]! + vel[ob + 2]! - pos[oa + 2]! - vel[oa + 2]! || 1e-6 : 0;
      const length = Math.sqrt(dx * dx + dy * dy + dz * dz);
      const pull = ((length - LINK_DISTANCE) / length) * alpha * strength;
      vel[ob]! -= dx * pull * bias;
      vel[ob + 1]! -= dy * pull * bias;
      vel[oa]! += dx * pull * (1 - bias);
      vel[oa + 1]! += dy * pull * (1 - bias);
      if (three) {
        vel[ob + 2]! -= dz * pull * bias;
        vel[oa + 2]! += dz * pull * (1 - bias);
      }
    }
    if (n > 0) {
      this.tree.build(pos, n);
      for (let i = 0; i < n; i++) this.tree.push(i, pos, vel, CHARGE * alpha);
    }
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
}

/**
 * The tree of boxes many bodies are worked out by (four boxes within each
 * flat, eight in three dimensions), made again each step. It is held in
 * typed arrays, a box by its number, and grown as needed but never made
 * anew, so that a step makes nothing for the collector: eight thousand
 * things took 70 ms a step as a tree of objects, and take a few here.
 */
class Tree {
  private readonly dims: Dims;
  private readonly ways: number;
  /** Of each box: its middle (`dims` numbers), half its width, its weight and where it weighs in (`dims`), its first box within (or -1, a leaf), and the first thing in it (or -1). */
  private middle = new Float64Array(0);
  private half = new Float64Array(0);
  private mass = new Float64Array(0);
  private at = new Float64Array(0);
  private inner = new Int32Array(0);
  private first = new Int32Array(0);
  private boxes = 0;
  /** Of each thing, the next in its box: things at one place, which no box can part, kept together. */
  private next = new Int32Array(0);
  private depth = new Int32Array(0);
  private stack = new Int32Array(64);

  constructor(dims: Dims) {
    this.dims = dims;
    this.ways = 1 << dims;
  }

  private room(boxes: number): void {
    if (boxes <= this.half.length) return;
    const size = Math.max(boxes, this.half.length * 2, 64);
    const grown = <T extends Float64Array | Int32Array>(was: T, each: number): T => {
      const made = new (was.constructor as { new (n: number): T })(size * each);
      made.set(was);
      return made;
    };
    this.middle = grown(this.middle, this.dims);
    this.at = grown(this.at, this.dims);
    this.half = grown(this.half, 1);
    this.mass = grown(this.mass, 1);
    this.inner = grown(this.inner, 1);
    this.first = grown(this.first, 1);
    this.depth = grown(this.depth, 1);
  }

  private made(depth: number): number {
    this.room(this.boxes + 1);
    const box = this.boxes++;
    this.inner[box] = -1;
    this.first[box] = -1;
    this.mass[box] = 0;
    this.depth[box] = depth;
    return box;
  }

  /** The tree of the `n` things where they stand. */
  build(pos: Float64Array, n: number): void {
    const { dims } = this;
    if (this.next.length < n) this.next = new Int32Array(n);
    this.boxes = 0;
    let widest = 1;
    const root = this.made(0);
    for (let d = 0; d < dims; d++) {
      let low = Infinity;
      let high = -Infinity;
      for (let i = 0; i < n; i++) {
        const v = pos[i * dims + d]!;
        if (v < low) low = v;
        if (v > high) high = v;
      }
      this.middle[root * dims + d] = (low + high) / 2;
      widest = Math.max(widest, (high - low) / 2);
    }
    this.half[root] = widest * 1.01;
    for (let i = 0; i < n; i++) this.put(i, pos);
    this.weigh(pos);
  }

  /** Which of a box's boxes within the thing `i` falls in. */
  private way(box: number, i: number, pos: Float64Array): number {
    const { dims } = this;
    let which = 0;
    for (let d = 0; d < dims; d++) if (pos[i * dims + d]! >= this.middle[box * dims + d]!) which |= 1 << d;
    return which;
  }

  private put(i: number, pos: Float64Array): void {
    const { dims } = this;
    let box = 0;
    for (;;) {
      if (this.inner[box]! >= 0) {
        box = this.inner[box]! + this.way(box, i, pos);
        continue;
      }
      const one = this.first[box]!;
      if (one < 0) {
        this.first[box] = i;
        this.next[i] = -1;
        return;
      }
      let same = true;
      for (let d = 0; d < dims; d++) same &&= pos[one * dims + d] === pos[i * dims + d];
      // Things that stand at one place, or a tree gone too deep, are kept together.
      if (same || this.depth[box]! > 40) {
        this.next[i] = one;
        this.first[box] = i;
        return;
      }
      // Parted: its boxes made, and what it held (all at one place) put in the one it falls in.
      const depth = this.depth[box]! + 1;
      const half = this.half[box]! / 2;
      const within = this.boxes;
      for (let w = 0; w < this.ways; w++) {
        const made = this.made(depth);
        this.half[made] = half;
        for (let d = 0; d < dims; d++) this.middle[made * dims + d] = this.middle[box * dims + d]! + (w & (1 << d) ? half : -half);
      }
      this.inner[box] = within;
      this.first[box] = -1;
      this.first[within + this.way(box, one, pos)] = one;
    }
  }

  /** Each box's weight and where it weighs in: the boxes within each are made after it, so each is weighed before the box it is in. */
  private weigh(pos: Float64Array): void {
    const { dims } = this;
    for (let box = this.boxes - 1; box >= 0; box--) {
      for (let d = 0; d < dims; d++) this.at[box * dims + d] = 0;
      let mass = 0;
      if (this.inner[box]! < 0) {
        for (let i = this.first[box]!; i >= 0; i = this.next[i]!) {
          mass += 1;
          for (let d = 0; d < dims; d++) this.at[box * dims + d]! += pos[i * dims + d]!;
        }
      } else {
        for (let w = 0, inner = this.inner[box]!; w < this.ways; w++, inner++) {
          const m = this.mass[inner]!;
          if (m === 0) continue;
          mass += m;
          for (let d = 0; d < dims; d++) this.at[box * dims + d]! += this.at[inner * dims + d]! * m;
        }
      }
      this.mass[box] = mass;
      if (mass > 0) for (let d = 0; d < dims; d++) this.at[box * dims + d]! /= mass;
    }
  }

  /** What every other thing does to the one at `i`, the far ones by the boxes they are in. */
  push(i: number, pos: Float64Array, vel: Float64Array, strength: number): void {
    const { dims, ways, at, half, mass, inner, first, next } = this;
    const three = dims === 3;
    const o = i * dims;
    const x = pos[o]!;
    const y = pos[o + 1]!;
    const z = three ? pos[o + 2]! : 0;
    let vx = 0;
    let vy = 0;
    let vz = 0;
    let stack = this.stack;
    let top = 0;
    stack[top++] = 0;
    while (top > 0) {
      const box = stack[--top]!;
      const weight = mass[box]!;
      if (weight === 0) continue;
      const within = inner[box]!;
      if (within >= 0) {
        const b = box * dims;
        const dx = at[b]! - x;
        const dy = at[b + 1]! - y;
        const dz = three ? at[b + 2]! - z : 0;
        const far = dx * dx + dy * dy + dz * dz;
        const wide = half[box]! * 2;
        if (wide * wide < THETA2 * far) {
          const by = (weight * strength) / (far < 1 ? Math.sqrt(Math.max(far, 1e-12)) : far);
          vx += dx * by;
          vy += dy * by;
          vz += dz * by;
          continue;
        }
        if (top + ways > stack.length) {
          const grown = new Int32Array(stack.length * 2);
          grown.set(stack);
          stack = this.stack = grown;
        }
        for (let w = 0; w < ways; w++) stack[top++] = within + w;
        continue;
      }
      for (let other = first[box]!; other >= 0; other = next[other]!) {
        if (other === i) continue;
        const p = other * dims;
        // Two at one place are moved apart a little, the same way each time.
        const dx = pos[p]! - x || (((i * 31 + other * 17) % 7) - 3) * 1e-3;
        const dy = pos[p + 1]! - y || (((i * 13 + other * 29) % 7) - 3) * 1e-3;
        const dz = three ? pos[p + 2]! - z || (((i * 7 + other * 11) % 7) - 3) * 1e-3 : 0;
        const far = dx * dx + dy * dy + dz * dz;
        // As d3 does: nearer than a unit, pushed as if at the root of the distance, so that things at one place part.
        const by = strength / (far < 1 ? Math.sqrt(Math.max(far, 1e-12)) : far);
        vx += dx * by;
        vy += dy * by;
        vz += dz * by;
      }
    }
    vel[o]! += vx;
    vel[o + 1]! += vy;
    if (three) vel[o + 2]! += vz;
  }
}
