// What runs where, as the side panel draws it: which blueprints have an instance alive in each project (`uses.ts`), read
// with two fields of each process (card 1296: whole, it was 571 kB, and read again as each conductor woke), and the
// other devices of the fleet, by name. It came out of `store.ts` at its ceiling, which offers each under its old name.

import { signal } from '@preact/signals';
import { api } from './api.ts';
import { usesOf } from './uses.ts';
import type { Uses } from './uses.ts';

/** The other devices of this fleet, by name. */
export const deviceNames = signal<string[]>([]);

/** What runs in each project, as last read: what its lines in the side panel are. */
export const used = signal<Record<string, Uses>>({});

/** How many live instances are read to say what runs where: more than any factory here has. */
const LIVE = 5000;

/** Reads what runs in each project, two fields of each process (card 1296: 571 kB whole). Asked again as instances come and go. */
export async function learnUsed(): Promise<void> {
  try {
    used.value = usesOf(await api.instances({ live: true, limit: LIVE, fields: 'project,blueprint' }));
  } catch {
    /* the lists stay as they were */
  }
}

/** Something this page asked to have applied for a project was answered as alive there: the project runs it from now, before the reading that follows what its instance said is in. */
export function nowUses(project: string, blueprint: string): void {
  const uses = used.value[project] ?? { applied: [] };
  if (!uses.applied.includes(blueprint)) used.value = { ...used.value, [project]: { applied: [...uses.applied, blueprint] } };
}

/** Reads which devices there are, for an editor that offers them by name. */
export async function learnDevices(): Promise<void> {
  try {
    deviceNames.value = (await api.devices()).devices.map((device) => device.name);
  } catch {
    /* not everyone may see the devices; none are offered */
  }
}
