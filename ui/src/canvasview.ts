// Where a design canvas is looked at from, as plain values: a board
// point (x, y) is drawn at (x * zoom + view.x, y * zoom + view.y) of the
// board's box. Zooming at a point keeps what is under it where it is;
// fitting puts every frame in sight; the minimap is the same rectangles
// smaller. Each with its cases (`canvasview.test.ts`); what draws and
// handles the pointer is `views/designcanvas.tsx`.

export interface View {
  x: number;
  y: number;
  zoom: number;
}
export interface Point {
  x: number;
  y: number;
}
export interface Rect {
  x: number;
  y: number;
  width: number;
  height: number;
}
export interface Size {
  width: number;
  height: number;
}

export const MIN_ZOOM = 0.02;
export const MAX_ZOOM = 8;
/** The zooms the keys and buttons step through. */
export const STEPS = [0.02, 0.05, 0.1, 0.15, 0.25, 0.33, 0.5, 0.67, 0.75, 1, 1.25, 1.5, 2, 3, 4, 6, 8];
/** The room left round what is fitted, in pixels of the screen. */
export const MARGIN = 48;
/** The gap left between a frame added and the one before it, on the board. */
export const GAP = 80;

export const clampZoom = (zoom: number): number => Math.min(MAX_ZOOM, Math.max(MIN_ZOOM, zoom));

export const toScreen = (view: View, point: Point): Point => ({ x: point.x * view.zoom + view.x, y: point.y * view.zoom + view.y });
export const toBoard = (view: View, point: Point): Point => ({ x: (point.x - view.x) / view.zoom, y: (point.y - view.y) / view.zoom });

/** `view` zoomed to `zoom` with the board point under `at` (of the board's box) where it was. */
export function zoomTo(view: View, zoom: number, at: Point): View {
  const next = clampZoom(zoom);
  const under = toBoard(view, at);
  return { zoom: next, x: at.x - under.x * next, y: at.y - under.y * next };
}

/** `view` zoomed by `factor` about `at`. */
export const zoomAt = (view: View, factor: number, at: Point): View => zoomTo(view, view.zoom * factor, at);

/** The next step in or out from `zoom`. */
export function stepped(zoom: number, inward: boolean): number {
  const next = inward ? STEPS.find((step) => step > zoom * 1.001) : [...STEPS].reverse().find((step) => step < zoom * 0.999);
  return next ?? (inward ? MAX_ZOOM : MIN_ZOOM);
}

export const panBy = (view: View, dx: number, dy: number): View => ({ ...view, x: view.x + dx, y: view.y + dy });

/** The smallest rectangle round all of `rects`: none where there are none. */
export function bounds(rects: readonly Rect[]): Rect | null {
  if (!rects.length) return null;
  const left = Math.min(...rects.map((one) => one.x));
  const top = Math.min(...rects.map((one) => one.y));
  const right = Math.max(...rects.map((one) => one.x + one.width));
  const bottom = Math.max(...rects.map((one) => one.y + one.height));
  return { x: left, y: top, width: right - left, height: bottom - top };
}

/** The view that shows all of `rect` in a box of `size`, in the middle, never closer than `most`. */
export function fit(rect: Rect | null, size: Size, most = 1): View {
  if (!rect || size.width <= 0 || size.height <= 0) return { x: MARGIN, y: MARGIN, zoom: 1 };
  const room = { width: Math.max(1, size.width - MARGIN * 2), height: Math.max(1, size.height - MARGIN * 2) };
  const zoom = clampZoom(Math.min(most, room.width / Math.max(1, rect.width), room.height / Math.max(1, rect.height)));
  return { zoom, x: (size.width - rect.width * zoom) / 2 - rect.x * zoom, y: (size.height - rect.height * zoom) / 2 - rect.y * zoom };
}

/** What of the board a box of `size` shows from `view`. */
export const seen = (view: View, size: Size): Rect => ({ x: -view.x / view.zoom, y: -view.y / view.zoom, width: size.width / view.zoom, height: size.height / view.zoom });

/** Where a frame goes on a page whose frames are `rects`: after the last on the right, level with the highest. */
export function placeNew(rects: readonly Rect[]): Point {
  const all = bounds(rects);
  return all ? { x: Math.round(all.x + all.width + GAP), y: Math.round(all.y) } : { x: 0, y: 0 };
}

/** The minimap: what it shows (the frames and what is seen, together) at what scale, in a box of `size`. */
export interface Mapped {
  scale: number;
  /** Where the board's point (0, 0) is in the minimap. */
  x: number;
  y: number;
}

export function mapped(frames: readonly Rect[], view: View, board: Size, size: Size): Mapped {
  const all = bounds([...frames, seen(view, board)])!;
  const pad = 6;
  const scale = Math.min((size.width - pad * 2) / Math.max(1, all.width), (size.height - pad * 2) / Math.max(1, all.height));
  return { scale, x: pad + ((size.width - pad * 2) - all.width * scale) / 2 - all.x * scale, y: pad + ((size.height - pad * 2) - all.height * scale) / 2 - all.y * scale };
}

export const onMap = (map: Mapped, rect: Rect): Rect => ({ x: map.x + rect.x * map.scale, y: map.y + rect.y * map.scale, width: rect.width * map.scale, height: rect.height * map.scale });

/** The view that puts the board point under the minimap's point `at` in the middle of a box of `board`. */
export function centredOn(view: View, map: Mapped, at: Point, board: Size): View {
  const point = { x: (at.x - map.x) / map.scale, y: (at.y - map.y) / map.scale };
  return { ...view, x: board.width / 2 - point.x * view.zoom, y: board.height / 2 - point.y * view.zoom };
}
