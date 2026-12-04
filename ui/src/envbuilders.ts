// An environment's Source and Builder, as the drawer shows them
// (`views/envbuilder.tsx`): the builders there are (the project's blueprints
// that take a branch, as the daemon lists them), the shapes New offers and
// what each asks, and what Run would do, in words. Worked out from what the
// daemon answers and nothing else; what a builder does is its blueprint's.

/** A blueprint Run can hand a branch, as the daemon lists it. */
export interface Builder {
  name: string;
  description?: string | null;
  /** Whether it is the project's own, rather than the factory's. */
  own: boolean;
}

/** One thing a shape asks, as the daemon says it. */
export interface Field {
  name: string;
  label: string;
  sentence: string;
  kind: 'text' | 'number';
  required: boolean;
  default: string | number;
  placeholder: string;
}

/** A shape New offers: its word, how it is offered and what it asks. */
export interface Shape {
  shape: string;
  title: string;
  sentence: string;
  fields: Field[];
}

/** What the daemon answers of a project's builders. */
export interface Builders {
  builders: Builder[];
  shapes: Shape[];
}

/** What the environment says of its builder, against those there are. */
export type Chosen = { kind: 'none' } | { kind: 'missing'; name: string } | { kind: 'there'; builder: Builder };

export function chosenOf(deploy: string | null | undefined, builders: Builder[] | null): Chosen {
  if (!deploy) return { kind: 'none' };
  const builder = builders?.find((one) => one.name === deploy);
  // Before the list is read it is taken to be there, so nothing is said missing that is not.
  if (!builders) return { kind: 'there', builder: { name: deploy, own: false } };
  return builder ? { kind: 'there', builder } : { kind: 'missing', name: deploy };
}

/** A builder as its line in the picker says it: its name and what it does. */
export function builderSaid(builder: Builder): string {
  const what = (builder.description ?? '').trim();
  return what ? `${builder.name} · ${what}` : builder.name;
}

/** What Run would do, in a sentence, or why it would do nothing. */
export function runSaid(chosen: Chosen, branch: string): string {
  switch (chosen.kind) {
    case 'none':
      return 'Choose a builder first: Run hands it the branch, and it builds and runs it. New… makes one.';
    case 'missing':
      return `There is no builder ${chosen.name} here: no blueprint of that name takes a branch. Make one with New…, or choose another.`;
    case 'there': {
      const what = (chosen.builder.description ?? '').trim();
      const from = branch ? `checks out ${branch} and runs ${chosen.builder.name}` : `runs ${chosen.builder.name} for the branch chosen`;
      return what ? `Run ${from}: ${what}` : `Run ${from}.`;
    }
  }
}

/** What New's form holds for `shape` before anything is typed: each field's default. */
export function draftOf(shape: Shape): Record<string, string> {
  return Object.fromEntries(shape.fields.map((field) => [field.name, String(field.default ?? '') === '0' && field.kind === 'number' ? '' : String(field.default ?? '')]));
}

/** A name New may give a builder, as the daemon holds it: why not, where it may not. */
export function nameRefused(name: string, builders: Builder[]): string | null {
  if (name === '') return 'Name it: lowercase letters, digits and -, such as site.';
  if (!/^[a-z][a-z0-9-]{0,59}$/.test(name) || name === 'std') return 'A name is lowercase letters, digits and -, beginning with a letter.';
  if (builders.some((one) => one.own && one.name === name)) return `${name} is a builder of the resource group's already: choose another name.`;
  return null;
}

/** Why New's form cannot be sent as it is, where it cannot: the first field it needs that is empty, or a port that is none. */
export function formRefused(shape: Shape, said: Record<string, string>): string | null {
  for (const field of shape.fields) {
    const value = (said[field.name] ?? '').trim();
    if (field.required && value === '') return `${field.label} is needed.`;
    if (field.kind === 'number' && value !== '' && !(/^\d+$/.test(value) && Number(value) <= 65535)) return `${field.label} is a number from 0 to 65535.`;
  }
  return null;
}

/** A name for a new builder of `shape`, one the project has not got: the shape's word, then with a number. */
export function nameFor(shape: Shape, builders: Builder[]): string {
  const taken = new Set(builders.filter((one) => one.own).map((one) => one.name));
  if (!taken.has(shape.shape)) return shape.shape;
  for (let n = 2; ; n += 1) if (!taken.has(`${shape.shape}-${n}`)) return `${shape.shape}-${n}`;
}
