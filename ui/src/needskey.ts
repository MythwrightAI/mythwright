// What needs a key (card 939): a secret something names that nobody has set, which the program that wants it will not
// start without. Read from what the owner is told of the factory's secrets (`GET /api/secrets?named=true`, the
// daemon's `names_in`), which lists such a one as not kept, with what names it. Functions of plain values, with their
// cases (`needskey.test.ts`); drawn by `views/needskey.tsx`.

import type { Secret } from './api.ts';

/** The secrets named somewhere that no value is kept for. */
export const unsetOf = (secrets: readonly Secret[]): Secret[] => secrets.filter((one) => !one.kept);

/** Of those, the ones the agent `name` is handed: what its line says it needs. */
export const unsetForAgent = (unset: readonly Secret[], name: string): Secret[] => unset.filter((one) => one.named.agents.some((agent) => agent.name === name));

/** Of those, the ones something of `project` names (an agent of it, a service it runs, an instance of it running), each with what names it there. */
export function unsetForProject(unset: readonly Secret[], project: string): { secret: Secret; by: string[] }[] {
  return unset
    .map((secret) => ({
      secret,
      by: [
        ...secret.named.agents.filter((one) => one.project === project).map((one) => `the agent ${one.name}, as ${one.variable}`),
        ...secret.named.services.filter((one) => one.project === project).map((one) => `the service ${one.name}, as ${one.variable}`),
        ...secret.named.instances.filter((one) => one.project === project).map((one) => `${one.blueprint.replace(/@[^@/]+$/, '')}, which is running`),
      ],
    }))
    .filter((one) => one.by.length > 0);
}
