// Which workspace Settings lists things of (card 1058, decision 0019): the one the side panel is of. A list of the
// current workspace's (credentials, secrets, the Trash, the record of elevated access) asks its route of it, and the
// daemon answers its things and the factory's alone: nothing is held back in the client.

import { held } from './chosen.ts';

/** The workspace the side panel is of, by its id; nothing while the workspaces are not read yet. */
export function spaceAsked(): string | null {
  const now = held.value;
  return now.kind === 'space' ? now.id : null;
}
