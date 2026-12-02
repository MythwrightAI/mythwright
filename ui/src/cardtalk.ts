// A card's conversation with agents (`agents::carded`), as its Comments
// show it: who is writing an answer there just now, which agents follow
// what is said on it, and the words that tell one to stop. Who follows is
// the daemon's to say (`GET /api/board/items/{id}/talking`), worked out from
// what was said on the card; nothing here works it out again.

type Working = Record<string, { thread?: string | null; kind?: string | null }>;

/** What the daemon says of a card's conversation. */
export interface Talking {
  card: string;
  /** The agents that follow what is said on it, answering without being named. */
  following: string[];
  /** Whether its board has an agent named on a card follow it (`follows` of `std/cards`). */
  follows: boolean;
  /** Whether it is in the column a card is finished in, where nobody is asked without being named. */
  done: boolean;
}

/** The agents writing an answer on `card` just now, by name, in the order of their names. */
export function typingOn(working: Working, card: string): string[] {
  return Object.keys(working)
    .filter((name) => working[name]!.thread === `card:${card}`)
    .sort();
}

/** What is said of who follows: nothing where nobody does. */
export function followLine(talking: Talking | null): string | null {
  if (!talking || !talking.follows || talking.following.length === 0) return null;
  const names = talking.following;
  const one = names.length === 1;
  const who = one ? `${names[0]} follows` : `${names.slice(0, -1).join(', ')} and ${names[names.length - 1]} follow`;
  const answer = one ? 'answers' : 'answer';
  return talking.done ? `${who} what is said here, and ${answer} only where named while the card is finished.` : `${who} what is said here and ${answer} without being named.`;
}

/** What is said on the card to tell `agent` to stop following it: the words the daemon reads as that (`kernel::talked::says_stop`). */
export function stopping(agent: string): string {
  return `@${agent} stop`;
}
