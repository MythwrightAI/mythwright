// Resource types (card 865, G4) as the client reads them: a type is a table with a shape, kept by the factory under its
// name (`/api/types`), used in a project as a table of its name owned by it (`type:<name>`), and kept there by
// its blueprint's process under the key `type.<name>`. Holds nothing of the page, so that its tests can read it.
//
// A table owned by a type has no instance for an owner: what declares it is said as the type, and its process is
// found among the group's by its key, never by asking the daemon for an instance of that owner.

import type { Collection } from './api.ts';
import { slugOf } from './tablemade.ts';

/** What a table owned by a type has for its owner, before the type's name. */
export const OWNED = 'type:';

/** A kept type, as `GET /api/types` answers it. */
export interface KeptType {
  name: string;
  version: number;
  says?: string;
  icon?: string;
  /** What keeps its table, pinned as `name@version`. */
  blueprint?: string;
  /** What changing and reading its table's records take, and the table they steer (card 907, K1). */
  takes?: string;
  reads?: string;
  steers?: string;
  fields: Record<string, Record<string, unknown>>;
  views?: Record<string, Record<string, unknown>>;
  actions?: Record<string, Record<string, unknown>>;
}

/** What using or updating a type in a group comes to, as `GET /api/types/{type}/plan` answers it, with nothing written. */
export interface TypePlan {
  group: string;
  type: string;
  table: string;
  made: boolean;
  version: { from: number | null; to: number };
  fields: { added: string[]; hidden: string[] };
  blueprint: { from: string | null; to: string | null };
  /** What changing, reading and steering its records take, from and to (card 907, K1). */
  permissions?: {
    takes: { from: string | null; to: string | null };
    reads: { from: string | null; to: string | null };
    steers: { from: string | null; to: string | null; takes_admin: boolean };
  };
}

/** What a plan says of what changing, reading and steering a table's records take, a sentence for each that changes. */
export function permissionWords(permissions: TypePlan['permissions']): string[] {
  if (!permissions) return [];
  const lines: string[] = [];
  const scoped = (doing: string, { from, to }: { from: string | null; to: string | null }, closed: string) => {
    if (from === to) return;
    if (from === null) lines.push(`${doing} its records takes ${to}${closed}.`);
    else if (to === null) lines.push(`${doing} its records took ${from}, and takes nothing more of its own.`);
    else lines.push(`${doing} its records takes ${to}, not ${from}.`);
  };
  scoped('Reading', permissions.reads, ': it is kept private');
  scoped('Changing', permissions.takes, '');
  const { from, to, takes_admin: admin } = permissions.steers;
  const asks = admin ? ', which takes admin' : '';
  if (from === to) return lines;
  if (from === null) lines.push(`Its records steer those of ${to}.`);
  else if (to === null) lines.push(`Its records steer those of ${from} no more${asks}.`);
  else lines.push(`Its records steer those of ${to}, not ${from}${asks}.`);
  return lines;
}

/** The type a table's owner names, where it is a type: nothing where it is an instance or none. */
export function typeOf(owner: string | null | undefined): string | null {
  return owner?.startsWith(OWNED) ? owner.slice(OWNED.length) || null : null;
}

/** The key the process that keeps a type's table runs under in its group. */
export function processKey(name: string): string {
  return `type.${name}`;
}

/** A table as the daemon says it, with the type it is of and at which version, where a type made it (card 865, G4). */
export type Typed = Pick<Collection, 'owner'> & { type?: string; type_version?: number };

/** Where a table of a type is behind the version kept of it: from and to; nothing where it is not, or is of no type. */
export function behind(table: Typed, kept: readonly KeptType[] | null): { from: number; to: number } | null {
  const name = typeOf(table.owner);
  const one = name ? kept?.find((type) => type.name === name) : undefined;
  if (!one) return null;
  const from = table.type_version ?? 0;
  return from < one.version ? { from, to: one.version } : null;
}

/** What using or updating comes to, a sentence a line, the group said as it is `called` for people where that is known. */
export function planWords(plan: TypePlan, called = plan.group): string[] {
  const list = (all: string[]) => (all.length === 0 ? 'none' : all.join(', '));
  const lines = [
    plan.made
      ? `${called} is given the table ${plan.table}, of the type ${plan.type} version ${plan.version.to}.`
      : plan.version.from === plan.version.to
        ? `${called}'s table ${plan.table} is at version ${plan.version.to} of its type already, and is declared again as it says.`
        : `${called}'s table ${plan.table} goes from version ${plan.version.from ?? 'none'} of its type to ${plan.version.to}.`,
    `Fields added: ${list(plan.fields.added)}. Hidden: ${list(plan.fields.hidden)}.`,
    ...permissionWords(plan.permissions),
  ];
  const { from, to } = plan.blueprint;
  if (to === null) lines.push(from === null ? 'Nothing keeps it.' : `What kept it (${from}) is stopped.`);
  else if (from === to) lines.push(`It is kept by ${to}, as it is now.`);
  else if (from !== null) lines.push(`What keeps it goes from ${from} to ${to}, run as you.`);
  else lines.push(`It is kept by ${to}, run as you.`);
  return lines;
}

/** What a type saved from a table is to be called, or why it cannot be: a slug, as the daemon will have it. */
export function typeNamed(typed: string): { name: string } | { wrong: string } {
  const name = slugOf(typed);
  if (name === '') return { wrong: 'A type is called something with a letter or a digit in it.' };
  return { name };
}

/** The fields of a type in the order its file says them, each with what it holds. */
export function fieldsOf(one: KeptType): { name: string; kind: string; required: boolean }[] {
  return Object.entries(one.fields).map(([name, about]) => ({ name, kind: typeof about.type === 'string' ? about.type : 'text', required: about.required === true }));
}
