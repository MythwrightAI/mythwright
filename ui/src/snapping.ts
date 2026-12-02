// Snapping and alignment guides for what is moved or resized on a frame,
// as plain values: the edges and middles of what moves are brought onto
// those of what is beside it where they come within a few pixels, and the
// lines they meet on and the room left to the nearest neighbour are said
// to be drawn, as Figma draws them. All in the frame's own pixels. With its
// cases (`snapping.test.ts`).

export interface Box {
  x: number;
  y: number;
  width: number;
  height: number;
}

/** Which of a box's edges move: both (it is moved), or one (it is resized from that side). */
export interface Moving {
  x: 'both' | 'start' | 'end' | 'none';
  y: 'both' | 'start' | 'end' | 'none';
}

/** A line drawn where edges meet: across `axis` at `at`, from `from` to `to` along the other. */
export interface Guide {
  axis: 'x' | 'y';
  at: number;
  from: number;
  to: number;
}

/** The room between the box and a neighbour: along `axis`, from `from` to `to`, drawn at `at` across it. */
export interface Gap {
  axis: 'x' | 'y';
  from: number;
  to: number;
  at: number;
}

const lines = (box: Box, axis: 'x' | 'y'): number[] =>
  axis === 'x' ? [box.x, box.x + box.width / 2, box.x + box.width] : [box.y, box.y + box.height / 2, box.y + box.height];

/** How far one axis of `box` is to be moved, and onto which line of which neighbour: none where nothing is near enough. */
function nearest(box: Box, axis: 'x' | 'y', moving: Moving['x'], others: readonly Box[], within: number): { by: number; at: number; other: Box } | null {
  if (moving === 'none') return null;
  const own = lines(box, axis);
  const which = moving === 'both' ? [0, 1, 2] : moving === 'start' ? [0] : [2];
  let best: { by: number; at: number; other: Box } | null = null;
  for (const other of others) {
    for (const line of lines(other, axis)) {
      for (const at of which) {
        const by = line - own[at]!;
        if (Math.abs(by) <= within && (!best || Math.abs(by) < Math.abs(best.by))) best = { by, at: line, other };
      }
    }
  }
  return best;
}

/** `box` with what moves brought onto what is near, and the guides of where it met. */
export function snapped(box: Box, moving: Moving, others: readonly Box[], within: number): { box: Box; guides: Guide[] } {
  const next = { ...box };
  const guides: Guide[] = [];
  for (const axis of ['x', 'y'] as const) {
    const how = moving[axis];
    const met = nearest(box, axis, how, others, within);
    if (!met) continue;
    const [start, size] = axis === 'x' ? (['x', 'width'] as const) : (['y', 'height'] as const);
    if (how === 'both') next[start] += met.by;
    else if (how === 'start') {
      next[start] += met.by;
      next[size] -= met.by;
    } else next[size] += met.by;
    const across = axis === 'x' ? ([next.y, next.y + next.height, met.other.y, met.other.y + met.other.height] as const) : ([next.x, next.x + next.width, met.other.x, met.other.x + met.other.width] as const);
    guides.push({ axis, at: met.at, from: Math.min(...across), to: Math.max(...across) });
  }
  return { box: next, guides };
}

/** The room between `box` and the nearest neighbour on each side it overlaps along the other axis. */
export function gaps(box: Box, others: readonly Box[]): Gap[] {
  const found: Gap[] = [];
  const overlapsY = (other: Box) => other.y < box.y + box.height && box.y < other.y + other.height;
  const overlapsX = (other: Box) => other.x < box.x + box.width && box.x < other.x + other.width;
  const left = others.filter((one) => overlapsY(one) && one.x + one.width <= box.x).sort((a, b) => b.x + b.width - (a.x + a.width))[0];
  const right = others.filter((one) => overlapsY(one) && one.x >= box.x + box.width).sort((a, b) => a.x - b.x)[0];
  const above = others.filter((one) => overlapsX(one) && one.y + one.height <= box.y).sort((a, b) => b.y + b.height - (a.y + a.height))[0];
  const below = others.filter((one) => overlapsX(one) && one.y >= box.y + box.height).sort((a, b) => a.y - b.y)[0];
  const middleY = box.y + box.height / 2;
  const middleX = box.x + box.width / 2;
  if (left) found.push({ axis: 'x', from: left.x + left.width, to: box.x, at: middleY });
  if (right) found.push({ axis: 'x', from: box.x + box.width, to: right.x, at: middleY });
  if (above) found.push({ axis: 'y', from: above.y + above.height, to: box.y, at: middleX });
  if (below) found.push({ axis: 'y', from: box.y + box.height, to: below.y, at: middleX });
  return found;
}

/**
 * Where something dragged among `siblings` (laid out along `axis`, in
 * their order) goes, by where the pointer is: before the first whose
 * middle it has not passed. Counted with the dragged one taken out.
 */
export function placeAmong(pointer: number, siblings: readonly Box[], axis: 'x' | 'y', dragged: number): number {
  let at = 0;
  siblings.forEach((one, index) => {
    if (index === dragged) return;
    const middle = axis === 'x' ? one.x + one.width / 2 : one.y + one.height / 2;
    if (pointer > middle) at += 1;
  });
  return at;
}
