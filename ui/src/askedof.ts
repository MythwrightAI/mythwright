// Whom Ask on the bar over words chosen names in the comment it begins (a
// topic's article, `views/topicwords.tsx`): the agent asked last, where it is
// still there; else the tutor of the page's project, an agent in the role
// `tutor`, as Visualise asks it; else a tutor of no project; else the
// first agent of the project; else nobody, and the comment begins with `@`
// for whoever writes it to name one. Whoever is named can be changed by `@`
// in the box, as in any comment, and an agent named there answers under it.
//
// Functions of plain values, with their cases (`askedof.test.ts`).

/** An agent as it is known for asking: its name, its project and its role. */
export interface Askable {
  name: string;
  project: string | null;
  role?: string;
}

/** The agent to ask about words of a page of `project`, `last` the one asked last: by its name, or nothing. */
export function whoToAsk(agents: readonly Askable[], project: string | null, last: string | null): string | null {
  if (last && agents.some((one) => one.name === last)) return last;
  const own = agents.filter((one) => one.project === project);
  const tutor = own.find((one) => one.role === 'tutor') ?? agents.find((one) => one.role === 'tutor' && one.project === null);
  return (tutor ?? own[0])?.name ?? null;
}

/** What the comment that asks begins with: the agent named, and a space after it to go on writing. */
export const askWords = (name: string | null): string => (name ? `@${name} ` : '@');
