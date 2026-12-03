// A command for each workspace there is (card 783; the owner, 2026-12-02: "do we have a hotkey for switching
// workspaces?"): Switch to workspace <name>, made of the workspaces as the page has read them, beside the client's own
// list (`commandlist.ts`, `madeCommands`), so that the palette finds each by its name. Running one has the side panel be
// of that workspace as choosing it at the panel's foot does (`switchTo` in `views/chosen.tsx`, by `hold`), and the tabs
// follow as they do then (`tabsof.ts`). The one the panel is of already is not offered. Each is known by an id a keymap
// can bind (`workspace.to-<id>`, the workspace's id being a slug); `workspace.choose` opens the menu of them at the foot.
// Here is what is plain of them.

import type { CommandSpec } from './commands.ts';
import type { Workspace } from './workspaces.ts';

/** What the id of a workspace's command begins with. */
export const SWITCH_TO = 'workspace.to-';

/** The command of each workspace, as it is listed: its id, its name and where it is heard. */
export function spaceSpecs(all: Pick<Workspace, 'id' | 'name'>[]): CommandSpec[] {
  return all.filter((one) => /^[a-z0-9][a-z0-9-]*$/.test(one.id)).map((one) => ({ id: `${SWITCH_TO}${one.id}`, name: `Switch to workspace ${one.name}`, context: 'anywhere' }));
}

/** The workspace a command of one is of, by its id: nothing for any other command. */
export const spaceOf = (id: string): string | null => (id.startsWith(SWITCH_TO) ? id.slice(SWITCH_TO.length) : null);
