// A card moved, as the word that it moved says, drawn before the board is
// read again.
//
// A board is read again a moment after any word of one of its cards (the
// reading is gathered, `coalesce`), and a card put in Ready and taken on
// to Doing by the fleet within that moment was read once, in Doing: it was
// never drawn in Ready, and went there from where it was in one go. So
// each word that a card went to another column is taken in as it comes,
// the card put at the foot of that column (where a move puts it) and drawn
// there, each word its own drawing (`views/cardslide.ts` has the second
// wait for the first to land); the reading that follows says the same. A
// reading asked before a word that has come since is older than that word:
// the card it moved is put where the word says until a reading asked after
// it comes, which every word asks for. This holds nothing of the page, so
// that its tests can read it.

/** As much of a card as where it is. */
export interface Placed {
  id: string;
  status: string;
  position: number;
}

/** `items` with `id` at the foot of `to`; the same, where it is in `to` already or is not among them. */
export function movedTo<T extends Placed>(items: T[], id: string, to: string): T[] {
  const card = items.find((item) => item.id === id);
  if (!card || card.status === to) return items;
  const below = items.filter((item) => item.status === to).reduce((most, item) => Math.max(most, item.position), Number.NEGATIVE_INFINITY);
  const position = below === Number.NEGATIVE_INFINITY ? 1 : below + 1;
  return items.map((item) => (item.id === id ? { ...item, status: to, position } : item));
}

/** The words that cards moved, counted, for what a reading asked before one of them shows. */
export class Moves {
  private count = 0;
  private since = new Map<string, { to: string; at: number }>();

  /** A word that `id` went to `to`. */
  took(id: string, to: string): void {
    this.count += 1;
    this.since.set(id, { to, at: this.count });
  }

  /** Where the words stand as a reading is asked: what it is asked at. */
  asked(): number {
    return this.count;
  }

  /**
   * `items` with each card a word has moved since the last reading that heard it put where that word says, leaving
   * the words be: a card drawn before any reading had it (one just added, drawn from what adding answered, once it
   * has been seen there) is put where the fleet already took it on to. The same `items` where nothing moves.
   */
  placed<T extends Placed>(items: T[]): T[] {
    let shown = items;
    for (const [id, move] of this.since) shown = movedTo(shown, id, move.to);
    return shown;
  }

  /**
   * One card as a reading of it alone asked at `asked` says it, among `items`, but put where a word that moved it
   * since says: the words of other cards stay, which only a reading of every card has heard.
   */
  one<T extends Placed>(card: T, asked: number, items: T[]): T {
    const move = this.since.get(card.id);
    if (!move || move.at <= asked) return card;
    return movedTo([...items.filter((item) => item.id !== card.id), card], card.id, move.to).find((item) => item.id === card.id) ?? card;
  }

  /** The cards as a reading asked at `asked` says them, but for each moved by a word since, put where that word says. */
  over<T extends Placed>(items: T[], asked: number): T[] {
    let shown = items;
    for (const [id, move] of this.since) {
      if (move.at <= asked) this.since.delete(id);
      else shown = movedTo(shown, id, move.to);
    }
    return shown;
  }
}
