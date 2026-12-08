// Why a closed card was closed (card 36), as issue trackers keep it: a card in its board's last column is
// closed, as completed where nothing else is said, as not planned, or as a duplicate of another card of the board
// (`closed_as`, `duplicate_of`: the daemon's `typed::closing`, which says them as a card is moved or changed and lets
// go of them as it is moved out of the last column). They are the board's own fields, which a card holds among what
// else its board keeps (`more`) and a row of the board's table as any field. This holds nothing of the page, so that
// its tests can read it.

/** The fields a card says why it was closed in. */
export const CLOSED_AS = 'closed_as';
export const DUPLICATE_OF = 'duplicate_of';
export const CLOSING = [CLOSED_AS, DUPLICATE_OF];

/** What the form calls them, and what it says under each. */
export const CLOSING_SAID: Record<string, { label: string; says: string }> = {
  [CLOSED_AS]: { label: 'Closed as', says: 'Why it was closed. Nothing said is completed.' },
  [DUPLICATE_OF]: { label: 'Duplicate of', says: 'The card of this board it duplicates.' },
};

/** Why a card was closed, as it holds it. */
export interface Closed {
  reason: string;
  of: string | null;
}

const words = (value: unknown): string | null => (typeof value === 'string' && value.trim() !== '' ? value.trim() : null);

/** What a card holds of why it was closed: from a card as the board hands it out, or a row of its table. Nothing for none said. */
export function closedOf(card: object): Closed | null {
  const held = card as { more?: Record<string, unknown>; data?: Record<string, unknown> } & Record<string, unknown>;
  const read = (name: string) => words(held[name]) ?? words(held.more?.[name]) ?? words(held.data?.[name]);
  const reason = read(CLOSED_AS);
  return reason ? { reason, of: read(DUPLICATE_OF) } : null;
}

/**
 * What a closed card's face says of why it was closed: `Not planned`, `Duplicate of shop-3`. Nothing for a card that is
 * open (not in `last`, the board's last column) or was completed, which is what closing a card means.
 */
export function closedSaid(closed: Closed | null, status: string, last: string | undefined): string | null {
  if (!closed || status !== last || closed.reason === 'completed') return null;
  if (closed.reason === 'duplicate') return closed.of ? `Duplicate of ${closed.of}` : 'Duplicate';
  const said = closed.reason.replace(/-/g, ' ');
  return said.charAt(0).toUpperCase() + said.slice(1);
}

/** Whether a card's form leaves a field out: why it was closed, while the card stands anywhere but the last column. */
export function closingHidden(field: { name: string; added?: boolean }, status: string, last: string | undefined): boolean {
  return !field.added && CLOSING.includes(field.name) && status !== last;
}

/**
 * What a card's form sends of what was written in it: why it was closed only where it is to stand in the last column,
 * so that a card opened again in the same save is not told a reason, which the daemon refuses of an open card.
 */
export function closingSent(more: Record<string, unknown>, status: string, last: string | undefined): Record<string, unknown> {
  if (status === last) return more;
  return Object.fromEntries(Object.entries(more).filter(([name]) => !CLOSING.includes(name)));
}
