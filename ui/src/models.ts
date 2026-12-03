// What the model picker offers for one provider.
//
// A provider (an extension, usually) says which models it has, the same list
// its own tool shows, with its usual one marked. A line that shows a model's
// name runs that model: choosing it names the model by its id. Naming no
// model at all leaves it to the program, which runs whatever it is set to
// use in the agent's home (its settings, the account's), and need not be the
// model the list calls its usual one: that line says only "Default". Typing a
// name is always possible, for a model the list does not have yet.

import type { Model } from './api.ts';

export interface Choice {
  /** What the slot is given; empty for "whatever its program is set to use". */
  value: string;
  label: string;
  note: string;
}

/** The value the picker uses for "let me type one". It is never sent. */
export const TYPED = '\u0000typed';

/** The line that names no model: whatever its program is set to use. */
const LEFT_TO_IT: Choice = { value: '', label: 'Default', note: 'Whatever its program is set to use' };

/**
 * Whether a provider's usual one is listed by a word of its own
 * ("Default", "Default (recommended)") and not as a model of its own: choosing
 * it by its id would name no model either.
 */
const byAWordOfItsOwn = (usual: Model) => /^default\b/i.test(usual.label.trim()) || usual.id === 'default';

/**
 * The model a provider's usual one is, where the usual one is listed by
 * a word of its own ("Default") and names in its words another model the
 * list has: the one whose name its label or its note says, written as
 * that model is called and as words of their own (a note that says "the
 * big one" names no model called "Big"), the longest where several are
 * said. Nothing where it names none.
 */
export function namedBy(usual: Model, models: Model[]): Model | null {
  const said = `${usual.label}\n${usual.note}`;
  const says = (name: string) => new RegExp(`(^|[^\\p{L}\\p{N}])${name.replace(/[.*+?^${}()|[\]\\]/g, '\\$&')}($|[^\\p{L}\\p{N}])`, 'u').test(said);
  const named = models.filter((model) => model !== usual && model.label.trim() !== '' && says(model.label.trim()));
  return named.sort((one, other) => other.label.length - one.label.length)[0] ?? null;
}

/**
 * What the picker offers, in order: first the provider's usual one, then
 * every other model, a line each, as the program lists them.
 *
 * The usual one is said as the model it is and chosen by that model's id:
 * by its own name where it is listed as a model, and where it is listed by
 * a word of its own that names a model of the list, the two are one line,
 * called by that model's name and marked as what it is (`Big
 * (recommended)`, or `(default)` where the program says nothing more). A
 * usual one that names no model is the line that names none, called only
 * "Default". Where the first line names a model, "Default", naming none,
 * is the last line: the choice of an agent that was given none.
 */
export function choices(models: Model[]): Choice[] {
  const usual = models.find((model) => model.default);
  if (!usual) return [LEFT_TO_IT, ...models.map(line)];
  const own = byAWordOfItsOwn(usual);
  const named = own ? namedBy(usual, models) : usual;
  if (!named) return [{ ...LEFT_TO_IT, note: usual.note || LEFT_TO_IT.note }, ...models.filter((model) => model !== usual).map(line)];
  const first: Choice =
    named === usual ? line(usual) : { value: named.id, label: `${named.label} (${/recommended/i.test(usual.label) ? 'recommended' : 'default'})`, note: named.note || usual.note };
  return [first, ...models.filter((model) => model !== usual && model !== named).map(line), LEFT_TO_IT];
}

function line(model: Model): Choice {
  return { value: model.id, label: model.label || model.id, note: model.note };
}

/** Whether a model already chosen for a slot is one the list offers. */
export function offered(models: Model[], value: string): boolean {
  return choices(models).some((choice) => choice.value === value);
}

