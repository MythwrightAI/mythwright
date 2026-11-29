// The faces on a card's face, wherever it is drawn small (its column, the
// order by what comes first): whom it is assigned to, always first and
// always there where it is assigned to somebody, and after them whoever
// else is here on it (`present.ts`: who said something on it, and who is
// answering on it now), the assignee counted once, marked as assignee and
// whatever else they are. A card assigned to nobody with nobody here has no
// faces. This holds nothing of the page, so its tests can read it.

import { marksOf } from './present.ts';
import type { Present } from './present.ts';

/** One face on a card's line: who, their name, and what they are there, in words. */
export interface Faced {
  actor: string;
  name: string;
  assignee: boolean;
  marks: string;
}

/** The faces of a card's line: its assignee first, named as `name` says, then whoever else is here, each once. */
export function facesOf(assignee: string | null | undefined, name: string, here: readonly Present[]): Faced[] {
  const faces: Faced[] = [];
  if (assignee) {
    const also = here.find((one) => one.actor === assignee);
    faces.push({ actor: assignee, name, assignee: true, marks: ['assignee', also && marksOf(also)].filter(Boolean).join(' · ') });
  }
  for (const one of here) {
    if (one.actor !== assignee) faces.push({ actor: one.actor, name: one.name, assignee: false, marks: marksOf(one) });
  }
  return faces;
}
