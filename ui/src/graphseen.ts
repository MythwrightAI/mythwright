// Where each thing of a graph is seen on the stage, and which one a point is
// on: what the pointer is over, found by a grid of the stage's cells rather
// than by asking every thing, so that the pointer over eight thousand
// things asks a few of them. The drawing fills in where each is seen
// (`x`, `y`, `r`) when what is drawn or where it is looked at from has
// changed, and the grid is made of that once; nothing of it is the page's
// state, so a pointer moving draws the canvas again and nothing else.

/** How wide a cell of the grid is, in pixels. */
const CELL = 32;

/** How far from a dot a point may be and still be on it: its size and a few pixels, and never less than a fingertip's few. */
export function reachOf(r: number): number {
  return Math.max(r + 4, 9);
}

export class Spots {
  /** Where each is seen, and how large; a size below nought where it is not seen at all (behind whoever looks). */
  x = new Float32Array(0);
  y = new Float32Array(0);
  r = new Float32Array(0);
  n = 0;
  private cols = 0;
  private rows = 0;
  /** Of each cell, the first of what reaches into it, and of each of those the next. */
  private heads = new Int32Array(0);
  private items = new Int32Array(0);
  private links = new Int32Array(0);

  /** Room for `n` things, each not seen until it is said where it is. */
  size(n: number): void {
    if (this.x.length < n) {
      this.x = new Float32Array(n);
      this.y = new Float32Array(n);
      this.r = new Float32Array(n);
    }
    this.n = n;
    this.r.fill(-1, 0, n);
  }

  /** The grid of what is seen now, on a stage `width` by `height`: what lies wholly off it is in no cell. */
  index(width: number, height: number): void {
    this.cols = Math.max(1, Math.ceil(width / CELL));
    this.rows = Math.max(1, Math.ceil(height / CELL));
    const cells = this.cols * this.rows;
    if (this.heads.length < cells) this.heads = new Int32Array(cells);
    this.heads.fill(-1, 0, cells);
    let used = 0;
    for (let i = 0; i < this.n; i++) {
      const r = this.r[i]!;
      if (r < 0) continue;
      const reach = reachOf(r);
      const x = this.x[i]!;
      const y = this.y[i]!;
      const left = Math.max(0, Math.floor((x - reach) / CELL));
      const right = Math.min(this.cols - 1, Math.floor((x + reach) / CELL));
      const top = Math.max(0, Math.floor((y - reach) / CELL));
      const bottom = Math.min(this.rows - 1, Math.floor((y + reach) / CELL));
      for (let row = top; row <= bottom; row++)
        for (let col = left; col <= right; col++) {
          if (used === this.items.length) this.grow();
          const cell = row * this.cols + col;
          this.items[used] = i;
          this.links[used] = this.heads[cell]!;
          this.heads[cell] = used++;
        }
    }
  }

  private grow(): void {
    const size = Math.max(1024, this.items.length * 2);
    const items = new Int32Array(size);
    const links = new Int32Array(size);
    items.set(this.items);
    links.set(this.links);
    this.items = items;
    this.links = links;
  }

  /** The thing a point of the stage is on: of those whose reach holds it, the nearest. Nothing where none is, or the point is off the stage. */
  at(px: number, py: number): number | null {
    const col = Math.floor(px / CELL);
    const row = Math.floor(py / CELL);
    if (col < 0 || row < 0 || col >= this.cols || row >= this.rows) return null;
    let found: number | null = null;
    let best = Infinity;
    for (let at = this.heads[row * this.cols + col]!; at >= 0; at = this.links[at]!) {
      const i = this.items[at]!;
      const far = Math.hypot(this.x[i]! - px, this.y[i]! - py);
      if (far <= reachOf(this.r[i]!) && far < best) {
        best = far;
        found = i;
      }
    }
    return found;
  }
}
