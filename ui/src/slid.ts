// A card that moves to another column is seen to slide there.
//
// The cards' boxes are noted before a drawing that changes where they
// are, and read again after it; each card that is somewhere else is then
// moved by `transform` alone from where it was to where it is, in the
// drawer's time and easing (`--slide`), by the style sheet
// (`views/cardslide.ts`). The cards it leaves and those it lands among
// close up and open the same way, being cards that are somewhere else.
// What moved, and by how much, is a function of the two sets of boxes,
// with its cases (`slid.test.ts`): nothing that is not on the page both
// times (a column folded, a view held to fewer), nothing out of sight
// either time (a column scrolled far), and nothing that only closes up or
// opens in its own column under the pointer, which goes where it goes at
// once. A card that went to another column slides however the pointer
// stands: somebody else moved it (a card let go by hand is not slid, and
// is left out before this is asked), and the pointer resting where a card
// was let go, or where one comes, had the fleet's move of it, a moment
// after, drawn as a flash.
//
// A card that went to another column is flown only within what is in
// sight of the board (`flight`): where it was or where it goes is in a
// part of its column scrolled away, the copy enters or leaves at that
// column's edge in sight, faded as much as the card there is out of sight;
// where neither is in sight nothing flies. So no copy is ever drawn over
// the page's head, past the board's edge or off the window (card 1034).
//
// A card still on its way when it is moved again lands first, and goes on
// from where it landed (`goesOn`): a card put in Ready and taken to Doing
// by the fleet in the same moment is seen to come to Ready and then go on,
// each in the drawer's time.

/** A card's box on the page, as the browser says it. */
export interface Box {
  left: number;
  top: number;
  width: number;
  height: number;
}

/** A card that moved: what it is, and how far from where it is now it was. */
export interface Moved {
  id: string;
  x: number;
  y: number;
}

const meets = (one: Box, other: Box): boolean =>
  one.left < other.left + other.width && other.left < one.left + one.width && one.top < other.top + other.height && other.top < one.top + one.height;

const holds = (one: Box, at: { x: number; y: number }): boolean => at.x >= one.left && at.x < one.left + one.width && at.y >= one.top && at.y < one.top + one.height;

/**
 * The cards that moved between `before` and `after`, each by how far it
 * was from where it is now: those in both, a pixel or more away, each box
 * meeting `view` (what is in sight of the board) both times where one is
 * said, and, unless it went to another column (`elsewhere`), neither
 * holding the `pointer` where one is said.
 */
export function moved(
  before: ReadonlyMap<string, Box>,
  after: ReadonlyMap<string, Box>,
  view?: Box | null,
  pointer?: { x: number; y: number } | null,
  elsewhere?: ReadonlySet<string>,
): Moved[] {
  const all: Moved[] = [];
  for (const [id, now] of after) {
    const was = before.get(id);
    if (!was) continue;
    const x = was.left - now.left;
    const y = was.top - now.top;
    if (Math.abs(x) < 1 && Math.abs(y) < 1) continue;
    // One that went to another column is let through: where it flies, if anywhere, is `flight`'s to say.
    if (view && !elsewhere?.has(id) && !(meets(was, view) && meets(now, view))) continue;
    if (pointer && !elsewhere?.has(id) && (holds(was, pointer) || holds(now, pointer))) continue;
    all.push({ id, x: Math.round(x), y: Math.round(y) });
  }
  return all;
}

/**
 * What a drawing slides, of the cards it `moved`: each now, but for those
 * still on their way from a drawing before (`onItsWay`), which are let
 * land first and are then asked again where they are (`goesOn`).
 */
export function slidNow(all: readonly Moved[], onItsWay: ReadonlySet<string>): Moved[] {
  return all.filter((one) => !onItsWay.has(one.id));
}

/**
 * Where a card that has just landed at `landed` goes on to, being drawn at
 * `now` since it set out: by how far it is from there, or nothing where it
 * is there (a pixel or less) or either place is out of `view`.
 */
export function goesOn(id: string, landed: Box, now: Box, view?: Box | null): Moved | null {
  return moved(new Map([[id, landed]]), new Map([[id, now]]), view)[0] ?? null;
}

/** What the cards of a set of columns are, in order, as one word: a drawing that changes it may have moved some. */
export function arrangementOf(columns: readonly (readonly [string, readonly string[]])[]): string {
  return columns.map(([column, ids]) => `${column}:${ids.join(',')}`).join('\n');
}

/** Whether a card that is `now` within its column's list `within`, and was `was`, is seen on its way only out of that list: it is flown over the page. */
export function leaves(was: Box, within: Box): boolean {
  return !(was.left >= within.left - 1 && was.left + was.width <= within.left + within.width + 1 && was.top >= within.top - 1 && was.top + was.height <= within.top + within.height + 1);
}

/** What two boxes share, or nothing where they do not meet. */
export function cut(one: Box, other: Box): Box | null {
  const left = Math.max(one.left, other.left);
  const top = Math.max(one.top, other.top);
  const width = Math.min(one.left + one.width, other.left + other.width) - left;
  const height = Math.min(one.top + one.height, other.top + other.height) - top;
  return width > 0 && height > 0 ? { left, top, width, height } : null;
}

/** How much of `one` is within `sight`, from 0 (none) to 1 (all of it). */
export function shownIn(one: Box, sight: Box | null): number {
  const shared = sight && cut(one, sight);
  if (!shared || one.width <= 0 || one.height <= 0) return 0;
  const shown = (shared.width * shared.height) / (one.width * one.height);
  return shown > 0.99 ? 1 : Math.round(shown * 100) / 100;
}

/** `one` moved the least way that puts it inside `sight`: against its top or bottom edge, or a side, where it is beyond. */
function placedIn(one: Box, sight: Box): Box {
  const along = (at: number, size: number, from: number, room: number) => (size >= room ? from : Math.min(Math.max(at, from), from + room - size));
  return { ...one, left: along(one.left, one.width, sight.left, sight.width), top: along(one.top, one.height, sight.top, sight.height) };
}

/** A card's flight between two columns: from where and to where its copy is drawn, and how much of it is seen at each end. */
export interface Flight {
  from: Box;
  to: Box;
  shownFrom: number;
  shownTo: number;
}

/**
 * How a card that was at `from`, in a column of which `fromSight` is in
 * sight, and is now at `to`, in a column of which `toSight` is, is flown:
 * an end wholly in sight is where it is; one that is not is put at the
 * edge of its column's sight it is beyond, the copy faded there to as
 * much of the card as is in sight. Nothing where neither end is in sight
 * at all, or a column is out of sight altogether (scrolled sideways).
 */
export function flight(from: Box, fromSight: Box | null, to: Box, toSight: Box | null): Flight | null {
  if (!fromSight || !toSight) return null;
  const shownFrom = shownIn(from, fromSight);
  const shownTo = shownIn(to, toSight);
  if (shownFrom === 0 && shownTo === 0) return null;
  return { from: shownFrom === 1 ? from : placedIn(from, fromSight), to: shownTo === 1 ? to : placedIn(to, toSight), shownFrom, shownTo };
}
