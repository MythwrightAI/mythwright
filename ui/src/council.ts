// A council in a channel (`std/council`): several seats asked one thing,
// what they said counted. What its settings say in plain words, and what
// adding one asks the daemon to apply, are worked out here from plain
// values, so that the tests can read them. The daemon checks the settings
// (`council.seated`) and refuses, in a sentence, what makes no sense.

import type { Bot } from './bots.ts';

/** The blueprint that ships for a council. */
export const COUNCIL = 'std/council';

/** What adding a council needs of whoever adds it: to apply a blueprint, in a channel. */
export const COUNCIL_TAKES = ['blueprints:run', 'channels'];

/** A council's settings, as it was applied with them (`settings` of `GET /api/bots`). */
export interface CouncilSettings {
  seats?: string[];
  mode?: string;
  outcome?: string;
  needed?: number;
  yes?: string;
  no?: string;
  scale?: number;
  turns?: number;
}

/** What is asked of whoever adds one. */
export interface CouncilForm {
  name: string;
  /** The agents who sit on it, by name. */
  agents: string[];
  mode: 'independent' | 'discuss';
  outcome: 'verdict' | 'score' | 'summary';
}

/** Names as a sentence lists them: `a`, `a and b`, `a, b and c`. */
export function listedSaid(names: string[]): string {
  if (names.length < 2) return names.join('');
  return `${names.slice(0, -1).join(', ')} and ${names.at(-1)}`;
}

/** A seat as people read it: an agent by its name, a person by their handle, a bot by its command. */
export function seatSaid(seat: string): string {
  const at = seat.indexOf(':');
  const [kind, who] = at < 0 ? ['', seat] : [seat.slice(0, at), seat.slice(at + 1)];
  if (kind === 'person') return `@${who.replace(/^@/, '')}`;
  if (kind === 'bot') return `the command ${who}`;
  return who;
}

/** What a council's settings say, a line each, in plain words. */
export function settingsSaid(settings: CouncilSettings): string[] {
  const seats = settings.seats ?? [];
  const lines = [`${seats.length === 1 ? 'One seat' : `${seats.length} seats`}: ${listedSaid(seats.map(seatSaid))}.`];
  lines.push(settings.mode === 'discuss' ? `They talk it over in the thread first, ${settings.turns ?? 6} turns at most, then each answers.` : 'Each answers for itself.');
  const needed = settings.needed && settings.needed > 0 ? `${settings.needed} of ${seats.length}` : 'more than half';
  if ((settings.outcome ?? 'verdict') === 'verdict') {
    lines.push(`A verdict: approved when ${needed} choose ${settings.yes ?? 'approve'}, not when one says ${settings.no ?? 'reject'}.`);
  } else if (settings.outcome === 'score') {
    lines.push(`A score from 0 to ${settings.scale ?? 10}: the mean, the middle and the spread of what they gave.`);
  } else {
    lines.push('A summary of what each said.');
  }
  return lines;
}

/** What adding a council applies: one instance for each council of each channel, so adding it again changes that one. */
export function appliedOf(form: CouncilForm, channel: { name: string; project?: string | null }, handle: string) {
  return {
    blueprint: COUNCIL,
    key: `council-${channel.name}-${handle}`,
    project: channel.project ?? undefined,
    params: { channel: channel.name, name: form.name.trim(), seats: form.agents.map((one) => `agent:${one}`), mode: form.mode, outcome: form.outcome },
  };
}

/** Why the form may not be sent yet, in a sentence; nothing where it may. */
export function lacks(form: CouncilForm, handle: string, taken: boolean): string | null {
  if (!handle) return 'Give it a name.';
  if (taken) return `There is already an @${handle} in this channel.`;
  if (form.agents.length === 0) return 'Choose who sits on it.';
  if (form.mode === 'discuss' && form.agents.length < 2) return 'Talking it over takes two agents at least.';
  return null;
}

/**
 * The tables a council keeps in its channel's project: a row a session, and a row a seat's answer. Of every council of
 * the project, from `std/council` 3 (card 962), each with a view of its rows alone (`view`, `@<name>`); its own before.
 */
export interface CouncilTables {
  project: string;
  sessions: string;
  seats: string;
  view?: string;
}

/** The tables a council keeps, as what runs it remembers them; none where it keeps none, or what runs it is not read. */
export function tablesOf(bot: Pick<Bot, 'instance'> | null | undefined): CouncilTables | null {
  const kept = bot?.instance?.state?.tables as Partial<CouncilTables> | null | undefined;
  return kept && typeof kept.project === 'string' && typeof kept.sessions === 'string' && typeof kept.seats === 'string' && kept.project && kept.sessions
    ? { project: kept.project, sessions: kept.sessions, seats: kept.seats, ...(typeof kept.view === 'string' && kept.view ? { view: kept.view } : {}) }
    : null;
}
