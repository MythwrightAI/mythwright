// What an actor is called where a page holds only its actor: kept out of
// the store, which is at its ceiling, and beside what it reads there.

import { projectName, speaker } from './store.ts';
import { actorKind, conductorName } from './util.ts';

/** What an actor is called where only its actor is known: a project's conductor by its project and the bot ("Shop conductor"); nothing for any other. */
export function actorNamed(actor: string): string | undefined {
  return actorKind(actor) === 'conductor' ? conductorName(actor, speaker.value?.name ?? 'conductor', projectName) : undefined;
}
