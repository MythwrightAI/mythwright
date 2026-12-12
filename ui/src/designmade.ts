// Whether whoever reads a page of a project with no design library may make one
// from its Design panel (card 1221, P6; `views/designmake.tsx`), and the one
// sentence that says why not where they may not: making it applies the
// blueprint `std/design-library`, which takes running blueprints, for a page
// they may write.

import { covers } from './holds.ts';

/** The scope that applying the blueprint that makes a library takes. */
export const MAKES = 'blueprints:run';

/** Whether Make one is offered, and else the sentence said in its place. */
export function makeOffered(scopes: readonly string[], mayChange: boolean): { may: true } | { may: false; said: string } {
  if (!mayChange) return { may: false, said: 'Only someone who may write this page makes its project a design library.' };
  if (!covers([...scopes], MAKES)) return { may: false, said: `Making one takes running blueprints (\`${MAKES}\`), which you have not: ask whoever manages the factory.` };
  return { may: true };
}
