// What a card's review is under, as the daemon lays it out
// (`GET /api/board/items/{id}/review`, over `deciding::policy`): each field
// of its review policy, with where it came from, the card's own, its
// column's, or the default. Nothing here works out a policy; this only
// says it, and says whether there is anything to say.

/** One field of the policy a card's review is under. */
export interface ReviewCell {
  name: 'seats' | 'needed' | 'picks' | 'seating' | 'decides';
  value: number | string;
  from: 'card' | 'column' | 'default';
}

/** What the daemon says a card's review is under. */
export interface CardReview {
  card: string;
  column: string | null;
  stage: string | null;
  cells: ReviewCell[];
  says: string;
  /** Where a person who passes it moves it (its stage's `pass`), and whether that merges its branch (`merge`) or leaves it (`leave`). */
  pass?: string | null;
  by_hand?: 'merge' | 'leave';
  /** How many agents its stage's role has to look at it. */
  reviewers?: number;
  /** Whether it waits on a person where it is: in the column its stage reviews, with nobody of the role or no seat to look at it. */
  person?: boolean;
}

/** The fields of a card that are its own review policy, which its board keeps by name. */
export const POLICY = ['seats', 'needed', 'picks', 'seating', 'decides'];

/** Whether a card's review is anything but the usual, so that it is shown: a field said by the card or its column. */
export function worthSaying(review: CardReview | null): boolean {
  return !!review && review.cells.some((cell) => cell.from !== 'default');
}

/** The policy in words, as a line of the card's form: each field, and where it came from where that is not the default. */
export function reviewLine(review: CardReview): string {
  const of = (cell: ReviewCell) => (cell.from === 'card' ? ' (this card)' : cell.from === 'column' ? ' (column)' : '');
  const cell = (name: ReviewCell['name']) => review.cells.find((one) => one.name === name);
  const seats = cell('seats');
  const needed = cell('needed');
  const seating = cell('seating');
  const decides = cell('decides');
  const parts: string[] = [];
  if (seats) parts.push(`${seats.value} ${seats.value === 1 ? 'reviewer' : 'reviewers'}${of(seats)}`);
  if (needed) parts.push(`${needed.value} to approve${of(needed)}`);
  if (seating) parts.push(`${seating.value === 'each' ? 'each when ready' : 'together'}${of(seating)}`);
  if (decides) parts.push(`${decides.value === 'all' ? 'decided when all have reviewed' : 'decided when enough have'}${of(decides)}`);
  return parts.join(' · ');
}
