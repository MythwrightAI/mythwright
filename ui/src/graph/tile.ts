// What a step says it is for, in a few words.
//
// A step is known by its key, which says nothing of what it is for. Most
// steps of what ships say that themselves, in a `description`, and a run's
// line says a step by as much of that as its first sentence, with its key
// beside it, smaller (`runsaid.ts`, `staged.ts`). Nothing is renamed: the
// key is still what the runs and the logs call the step. The daemon cuts a
// description the same way, held to one table of cases (`says.json`).

/**
 * What a step says of itself, as far as its first full stop: the rest is
 * read where the step is opened. One that says nothing says nothing.
 */
export function says(description: string | null | undefined): string {
  const text = (description ?? '').replace(/\s+/g, ' ').trim();
  const end = /[.!?](?=\s)/.exec(text);
  return end ? text.slice(0, end.index + 1) : text;
}
