// The agent templates (card 870): where a new agent starts, since one
// made from nothing holds nothing. Those that ship and the factory's own
// are read once as the dialog that adds an agent opens
// (`GET /api/agent/templates`); choosing one fills the dialog's form, and
// nothing follows it once the agent is made. The daemon holds every rule:
// what a template may say, and that one changed since somebody vouched for
// it is not used (`shaped::templated`). This holds nothing of the page, so
// that its tests can read it.

import { call } from './api.ts';

/** A template, as the daemon lists it. */
export interface Template {
  name: string;
  title: string;
  says: string;
  /** Where its agents work: the project the door says, or none. */
  project: 'ask' | 'none';
  /** Where its agents of no project work, where it says: the project of what each is asked about, or their own folder. */
  works?: 'asked' | 'own' | null;
  offered: boolean;
  first: boolean;
  role?: string | null;
  told?: string | null;
  permission?: string | null;
  holds?: string[];
  /** The groups its agents are put in, by name (card 1065). */
  groups?: string[];
  /** What it gives, a line each. */
  gives?: string[];
  shipped: boolean;
  /** One that ships, changed here; or the factory's own. */
  changed: boolean;
  /** Whether what it says now is what somebody vouched for: shipped, saved by its routes, or vouched for since. */
  vouched: boolean;
  vouched_by?: string;
  changed_at?: number | null;
  /** Why it cannot be used as it is, where it cannot. */
  unfit?: string;
  text?: string | null;
}

/** What `GET /api/agents` says of an agent added by hand beside its slot: the template it was made from, for reading only. */
export interface MadeFrom {
  template?: string | null;
}

/** What an agent made from nothing is said to be. */
export const NONE_SAID = 'Holds nothing: it can answer what it is asked, and asks nothing of the factory.';

/** The templates the doors offer: those offered that can be read, in the order they came. */
export function offeredOf(all: readonly Template[]): Template[] {
  return all.filter((one) => one.offered !== false && !one.unfit);
}

/** The template the dialog begins on: the first offered that says `first` and may be used; else none (the empty text). */
export function beginsWith(all: readonly Template[]): string {
  return offeredOf(all).find((one) => one.first && one.vouched)?.name ?? '';
}

/** How a template stands, in a few words after its title where that is worth saying; nothing for one as it ships. */
export function standingOf(one: Template): string {
  if (!one.vouched) return 'changed since it was vouched for';
  if (one.shipped && one.changed) return 'changed since it shipped';
  if (!one.shipped) return 'this factory’s own';
  return '';
}

/** The project the dialog's select begins on for `one`: none for a template of no project and for none; else the one in view. */
export function projectFrom(one: Template | null, inView: string): string {
  return one && one.project === 'ask' ? inView : '';
}

/** What the dialog says it holds, once a template (or none) is chosen. */
export function holdsSaid(one: Template | null): string {
  const holds = one?.holds ?? [];
  const groups = one?.groups ?? [];
  const into = groups.length ? ` It is put in the groups ${groups.join(', ')}, and holds what they hold besides.` : '';
  if (holds.length === 0) return groups.length ? `Holds nothing of its own.${into}` : NONE_SAID;
  return `Holds ${holds.join(', ')}, from the template.${into} Its scopes reach every project it may read, whatever project it works in.`;
}

/** Every template, read once. */
export async function readTemplates(): Promise<Template[]> {
  const found = await call<{ templates: Template[] }>('GET', '/agent/templates');
  return found.templates;
}

/** Saves `agent`'s settings as they are as the template `name`, offered as `title`. */
export async function saveFrom(agent: string, name: string, title: string): Promise<Template> {
  const saved = await call<{ template: Template }>('PUT', `/agent/templates/${encodeURIComponent(name)}`, { from: agent, title });
  return saved.template;
}

/** Vouches for the template `name` as its file says it now. */
export async function vouchFor(name: string): Promise<Template> {
  const vouched = await call<{ template: Template }>('POST', `/agent/templates/${encodeURIComponent(name)}/vouch`, {});
  return vouched.template;
}

/** A template's name made of what it is offered as: small letters, digits and dashes. */
export function nameFor(title: string): string {
  return title
    .toLowerCase()
    .replace(/[^a-z0-9]+/g, '-')
    .replace(/^-+|-+$/g, '')
    .slice(0, 60);
}
