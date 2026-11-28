// How the boxes at the head of the side panels match what was typed: every
// word typed, in any case, somewhere in what a line says of itself.

/** What was typed, as the words that are looked for: none for nothing typed. */
export function wordsOf(typed: string): string[] {
  return typed.toLowerCase().split(/\s+/).filter(Boolean);
}

/** Whether every word looked for is in one or another of what something says: the one matcher of the side panel's boxes. */
export function says(words: string[], said: (string | null | undefined)[]): boolean {
  const all = said.filter(Boolean).join('\n').toLowerCase();
  return words.every((word) => all.includes(word));
}
