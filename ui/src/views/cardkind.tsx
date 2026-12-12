// What a card's face says of what it is and what it is part of: its kind, in the colour the kind is drawn in, the
// release it goes out in (`releasing.ts`), the card it is part of by its title, and of a card that others are part of,
// how many of them are done ("1 of 2 done", by the board's finished column, its last), and of a closed card in that
// column why it was closed where it was not completed (`closing.ts`: Not planned, Duplicate of shop-3).
// Nothing where it is of no kind, goes out in no release and nothing is part of it, so that a card that says none of
// them keeps no line for it.

import { closedOf, closedSaid } from '../closing.ts';
import { cardKind, circleOf, circleSaid, parentOf, parentsOf, partsOf, progressSaid } from '../kinds.ts';
import { cardRelease, stateSaid } from '../releasing.ts';
import type { Row } from '../table.ts';

interface Card {
  id: string;
  status: string;
  title?: string;
  more?: Record<string, unknown>;
}

/** Whether a card has anything for this line to say. */
export function hasKindLine(card: Card, kinds: Row[], cards: Card[], finished: string | undefined, releases: Row[] = []): boolean {
  return cardKind(card.more, kinds) !== null || cardRelease(card.more, releases) !== null || parentOf(card.more) !== null || partsOf(card.id, cards, finished).parts.length > 0 || closedSaid(closedOf(card), card.status, finished) !== null;
}

/**
 * The line. What it says of its parts and what it is part of is worked out of `cards`, or said where they were
 * worked out once for every card of a board (`parts`, `parent`: `longcolumns.ts`, which a board drawn a window at a
 * time says of the cards it did not read).
 */
export function CardKind({ card, kinds, releases = [], cards = [], finished, parts: counted, parent: named, kindApart = false }: { card: Card; kinds: Row[]; releases?: Row[]; cards?: Card[]; finished: string | undefined; parts?: { parts: string[]; done: number }; parent?: { id: string; title?: string } | null; kindApart?: boolean }) {
  // On a board's card the kind is drawn at the top right, across from the id (`KindTag`), and this line says the rest.
  const kind = kindApart ? null : cardKind(card.more, kinds);
  const release = cardRelease(card.more, releases);
  const parts = counted ?? (named === undefined ? partsOf(card.id, cards, finished) : { parts: [], done: 0 });
  const progress = progressSaid(parts);
  // What it is part of, by its title, where that is a card of the board.
  const parent = named !== undefined ? named : cards.find((one) => one.id === parentOf(card.more));
  const closed = closedSaid(closedOf(card), card.status, finished);
  if (!kind && !release && !progress && !parent && !closed) return null;
  return (
    <span class="row card-kind">
      {closed && (
        <span class="badge plain card-closed" data-closed={closedOf(card)?.reason} title={`Closed as ${closed.toLowerCase()}`}>
          {closed}
        </span>
      )}
      {kind && (
        <span class={`tag tag-${kind.tag} tag-small`} data-kind={kind.id} title={`Of kind ${kind.title}`}>
          {kind.title}
        </span>
      )}
      {release && (
        <span class="badge plain card-release" data-release={release.id} data-state={release.state} title={`Goes out in ${release.title} (${stateSaid(release.state).toLowerCase()})`}>
          {release.title}
        </span>
      )}
      {progress && (
        <span class="badge plain card-parts" title={`${parts.parts.length === 1 ? 'One card is' : `${parts.parts.length} cards are`} part of this one: ${progress}, by the board's last column.`}>
          {progress}
        </span>
      )}
      {parent && (
        <span class="faint truncate card-parent" title={`Part of ${parent.title ?? parent.id}`}>
          Part of {parent.title ?? parent.id}
        </span>
      )}
    </span>
  );
}

/**
 * A card's kind alone, at the top right of a board's card across from its id (the owner, 2026-12-06, card 1012), in the
 * colour the kind is drawn in. Nothing where it is of no kind.
 */
export function KindTag({ card, kinds }: { card: Card; kinds: Row[] }) {
  const kind = cardKind(card.more, kinds);
  if (!kind) return null;
  return (
    <span class="card-kind card-kind-top">
      <span class={`tag tag-${kind.tag} tag-small`} data-kind={kind.id} title={`Of kind ${kind.title}`}>
        {kind.title}
      </span>
    </span>
  );
}

/**
 * A card's parts in its form, under what it holds: how many of them are done, and each by its title and the column it
 * is in, pressed to open it. Nothing where no card is part of it; what it is part of is a field of the form (Part of).
 * A card in a circle of parts, made before the daemon refused one, says so above them (card 1355).
 */
export function CardParts({ card, rows, parents, finished, onOpen }: { card: string; rows: Row[]; parents?: Record<string, string>; finished: string | undefined; onOpen: (id: string) => void }) {
  // In the order they were added, wherever each stands on the board.
  const cards = [...rows].sort((a, b) => a.number - b.number).map((row) => ({ id: row.id, status: String(row.data.status ?? ''), more: row.data, title: String(row.data.title ?? row.id) }));
  const parts = partsOf(card, cards, finished);
  const circle = circleOf(card, parents ?? parentsOf(cards, undefined));
  if (parts.parts.length === 0 && !circle) return null;
  return (
    <div class="card-parts-list" role="group" aria-label="Its parts">
      {circle && (
        <p class="card-parts-circle danger" role="note">
          {circleSaid(circle)}.
        </p>
      )}
      {parts.parts.length > 0 && (
        <span class="faint">
          Its parts: <span class="card-parts-said">{progressSaid(parts)}</span>
        </span>
      )}
      <ul>
        {parts.parts.map((id) => {
          const part = cards.find((one) => one.id === id)!;
          return (
            <li key={id} class="row">
              <button type="button" class="ghost link grow truncate" data-part={id} onClick={() => onOpen(id)}>
                {part.title}
              </button>
              <span class={part.status === finished ? 'badge ok' : 'faint'}>{part.status}</span>
            </li>
          );
        })}
      </ul>
    </div>
  );
}
