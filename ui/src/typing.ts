// The words of the line over where one writes that says who is typing
// there: only people, as each page says its own person is writing
// (`peopletyping.ts`). An agent is never said to be typing: what one is
// doing is said by the pill of the agents beside the line
// (`views/agentspill.tsx`), where a turn that writes where it was asked
// is said as answering (`writesThere`), and one on a card as at work on it.

/** Whether a turn's answer is said where it was asked: asked by a message, or going on with a channel's or a thread's conversation. */
export function writesThere(turn: { thread?: string | null; kind?: string | null }): boolean {
  return turn.kind === 'message' || /^(?:channel|thread):/.test(turn.thread ?? '');
}

/** The project a card is of, among those there are: the longest whose name and a dash begin the card's id and a number ends it. */
export function projectOfCard(card: string, projects: string[]): string | null {
  const of = projects.filter((id) => card.startsWith(`${id}-`) && /^\d+$/.test(card.slice(id.length + 1)));
  return of.sort((a, b) => b.length - a.length)[0] ?? null;
}

/** The line: everyone by name up to three, and beyond that the first two and how many more. Nothing when nobody is. */
export function typingLine(names: string[]): string | null {
  const [first, second, third] = names;
  if (first === undefined) return null;
  if (second === undefined) return `${first} is typing…`;
  if (third === undefined) return `${first} and ${second} are typing…`;
  if (names.length === 3) return `${first}, ${second} and ${third} are typing…`;
  return `${first}, ${second} and ${names.length - 2} others are typing…`;
}
