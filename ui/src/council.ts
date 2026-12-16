// A council in a channel (`std/council`): several seats asked one thing,
// what they said counted. What its settings say in plain words, and what
// adding one asks the daemon to apply, are worked out here from plain
// values, so that the tests can read them. The daemon checks the settings
// (`council.seated`) and refuses, in a sentence, what makes no sense.

import type { Bot } from './bots.ts';
import { isExternal } from './external.ts';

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
  /** `yes`: each agent seat in a channel of its own; `no`: the room; empty: blind where every seat can be kept apart. */
  blind?: string;
  /** How long an agent's seat has to answer, as `30m`; as long as it takes, if empty. */
  within?: string;
  /** The blueprint each session runs (`std/council` 9): the one that ships, or one of the factory's own. */
  procedure?: string;
  /** What a seat is handed of the round before: `own` (its usual), `fresh`, `all`. */
  memory?: string;
  /** Of a score: the least mean that passes it, none where 0; how many scores it takes. */
  pass?: number;
  least?: number;
  /** How it talks it over (`std/council` 10): `none`, `asked`, `always`; empty, as `mode` says. */
  discussion?: string;
  /** Who words its report (`std/council` 11): `bot`, or `agent:<name>`, a captain; how it is handed the ballots; what the thread is told. */
  reporter?: string;
  captain_sees?: string;
  report?: string;
  /** How a seat of a role or a list is drawn each session (`std/council` 12). */
  pick?: string;
}

/** The procedure a council's sessions run unless it says another. */
export const SHIPPED_PROCEDURE = 'std/council-session';

/** What is asked of whoever adds one. */
export interface CouncilForm {
  name: string;
  /** The agents who sit on it, by name. */
  agents: string[];
  /** Seats drawn each session, as the settings say them (card 1334): `role:<word>`, any agent of a role; `among:<name> …`, one of a list. */
  drawn?: string[];
  /** How a drawn seat is chosen among those left (`std/council` 12): `random`, its usual, `first`, `turn`, `least` or `rank`. */
  pick?: string;
  /** Each on their own, after talking it over, or asked first whether to talk it over (`discussion = asked`). */
  mode: 'independent' | 'discuss' | 'asked';
  outcome: 'verdict' | 'score' | 'summary';
  /** Where each seat answers: its usual (empty), a channel of its own (`yes`), or the council's room (`no`). */
  blind?: '' | 'yes' | 'no';
  /** A captain who words its report, by the agent's name; none, if empty: its count alone. */
  captain?: string;
  /** Of a verdict, how many must approve: more than half (its usual, `half`), every seat (`all`) or `some` of them, `needed`. */
  approve?: 'half' | 'all' | 'some';
  needed?: number;
  /** How long each agent's seat has to answer, as the daemon reads a time (`30m`); as long as it takes, if empty. */
  within?: string;
}

/** How long a seat may be given to answer, each as the daemon reads it and in words: the first, none, is its usual. */
export const WITHIN: [string, string][] = [
  ['', 'As long as it takes (usual)'],
  ['10m', '10 minutes'],
  ['30m', '30 minutes'],
  ['1h', 'An hour'],
  ['4h', '4 hours'],
  ['1d', 'A day'],
];

/** How many seats the form has, named and drawn: what `all` comes to, and the most `some` may be. */
export function seatsOf(form: CouncilForm): number {
  return form.agents.length + (form.drawn ?? []).length;
}

/** How many must approve, as the daemon reads `needed`: none for more than half, its usual, and for what is not a verdict. */
export function neededOf(form: CouncilForm): number | null {
  if (form.outcome !== 'verdict') return null;
  if (form.approve === 'all') return seatsOf(form);
  if (form.approve === 'some') return form.needed ?? null;
  return null;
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
  // Drawn each session (`std/council` 12): any agent of a role, or one of a list.
  if (kind === 'role') return `any ${who}`;
  if (kind === 'among') return `one of ${listedSaid(who.split(/\s+/).filter(Boolean))}`;
  return who;
}

/** What a council's settings say, a line each, in plain words. */
export function settingsSaid(settings: CouncilSettings): string[] {
  const seats = settings.seats ?? [];
  const lines = [`${seats.length === 1 ? 'One seat' : `${seats.length} seats`}: ${listedSaid(seats.map(seatSaid))}.`];
  const talks = settings.discussion || (settings.mode === 'discuss' ? 'always' : 'none');
  lines.push(
    talks === 'always'
      ? `They talk it over first, ${settings.turns ?? 6} turns at most, then each answers.`
      : talks === 'asked'
        ? `Each is asked first whether to talk it over; where more than half say so, they do, ${settings.turns ?? 6} turns at most, then each answers.`
        : 'Each answers for itself.',
  );
  if (settings.within) lines.push(`Each agent’s seat has ${withinSaid(settings.within)} to answer; past it, it has not answered.`);
  if (settings.blind === 'yes') lines.push('Blind: each agent answers in a channel of its own, and reads no other seat’s answer.');
  if (settings.blind === 'no') lines.push('Open: every seat answers in the council’s room, which anybody who reads channels reads.');
  if (settings.procedure && settings.procedure !== SHIPPED_PROCEDURE) lines.push(`Its sessions run the procedure ${settings.procedure}.`);
  if (settings.memory === 'fresh') lines.push('Each seat is handed nothing of the round before.');
  if (settings.memory === 'all') lines.push('Each seat is handed every seat’s reasons of the round before, named by nobody.');
  const captain = settings.reporter?.startsWith('agent:') ? settings.reporter.slice('agent:'.length) : '';
  if (captain) {
    const sees = settings.captain_sees === 'numbered' ? 'each seat by its number' : 'each seat by its name';
    lines.push(`A captain, ${captain}, words its report under the count, handed every ballot (${sees}); it does not vote.`);
  }
  if (settings.report === 'count') lines.push('The asking thread is told each seat’s word, its reasons left in the ballots.');
  if (seats.some((seat) => seat.startsWith('role:') || seat.startsWith('among:'))) {
    const how: Record<string, string> = { first: 'the one brought up first', turn: 'each in turn', least: 'the one given the least so far', rank: 'the one ranked highest' };
    lines.push(`Who sits in a seat of a role or a list is drawn each session (${how[settings.pick ?? ''] ?? 'at random'}), never the same agent twice.`);
  }
  const needed = settings.needed && settings.needed > 0 ? `${settings.needed} of ${seats.length}` : 'more than half';
  if ((settings.outcome ?? 'verdict') === 'verdict') {
    lines.push(`A verdict: approved when ${needed} choose ${settings.yes ?? 'approve'}, not when one says ${settings.no ?? 'reject'}.`);
  } else if (settings.outcome === 'score') {
    const pass = settings.pass && settings.pass > 0 ? ` It passes at a mean of ${settings.pass}${settings.least ? `, ${settings.least} scores at least` : ''}.` : '';
    lines.push(`A score from 0 to ${settings.scale ?? 10}: the mean, the middle and the spread of what they gave.${pass}`);
  } else {
    lines.push('A summary of what each said.');
  }
  return lines;
}

/** A time a seat is given, in words where it is one the window offers (`30 minutes`), else as it is written (`45m`). */
export function withinSaid(within: string): string {
  const offered = WITHIN.find(([written]) => written && written === within.trim());
  return offered ? offered[1].toLowerCase() : within.trim();
}

/** What adding a council applies: one instance for each council of each channel, so adding it again changes that one. */
export function appliedOf(form: CouncilForm, channel: { name: string; project?: string | null }, handle: string, environment?: string) {
  return {
    blueprint: COUNCIL,
    key: `council-${channel.name}-${handle}`,
    project: channel.project ?? undefined,
    // Said only where the project has several: the daemon takes an only one by itself.
    ...(environment ? { environment } : {}),
    params: {
      channel: channel.name,
      name: form.name.trim(),
      seats: [...form.agents.map((one) => `agent:${one}`), ...(form.drawn ?? [])],
      mode: form.mode === 'asked' ? 'independent' : form.mode,
      outcome: form.outcome,
      ...(form.mode === 'asked' ? { discussion: 'asked' } : {}),
      ...(form.captain ? { reporter: `agent:${form.captain}` } : {}),
      // How a drawn seat is chosen, where there is one: its usual is `random`.
      ...((form.drawn ?? []).length > 0 && form.pick && form.pick !== 'random' ? { pick: form.pick } : {}),
      // Said only where somebody chose: its usual is the daemon's to work out, from the walls its seats have.
      ...(form.blind ? { blind: form.blind } : {}),
      // Each only where it is not its usual: more than half approving, and as long as a seat takes.
      ...(neededOf(form) !== null ? { needed: neededOf(form) } : {}),
      ...(form.within ? { within: form.within } : {}),
    },
  };
}

/** How a drawn seat may be chosen, each with what it means, as the daemon reads `pick`. */
export const PICKS: [string, string][] = [
  ['random', 'At random'],
  ['first', 'The one brought up first'],
  ['turn', 'Each in turn'],
  ['least', 'The one given the least so far'],
  ['rank', 'The one ranked highest'],
];

/** The roles the agents a council may seat are in, each once, in order: what a seat of a role may name. */
export function rolesOf(slots: { name: string; role?: string }[], seatable: string[]): string[] {
  const roles = slots.filter((slot) => seatable.includes(slot.name) && slot.role).map((slot) => slot.role as string);
  return [...new Set(roles)].sort();
}

/** A seat of any agent of `role`, added to what is drawn; the same role twice is two seats, never the same agent twice. */
export function withRole(form: CouncilForm, role: string): CouncilForm {
  return role ? { ...form, drawn: [...(form.drawn ?? []), `role:${role}`] } : form;
}

/**
 * The agents checked as seats made one seat drawn among them each session (`among:`): they no longer sit each in a
 * seat of their own. Two at least, or nothing changes: one of one is that one.
 */
export function amongChecked(form: CouncilForm): CouncilForm {
  if (form.agents.length < 2) return form;
  return { ...form, agents: [], drawn: [...(form.drawn ?? []), `among:${form.agents.join(' ')}`] };
}

/** Why the form may not be sent yet, in a sentence; nothing where it may. */
export function lacks(form: CouncilForm, handle: string, taken: boolean): string | null {
  if (!handle) return 'Give it a name.';
  if (taken) return `There is already an @${handle} in this channel.`;
  const seats = form.agents.length + (form.drawn ?? []).length;
  if (seats === 0) return 'Choose who sits on it.';
  if (form.mode !== 'independent' && seats < 2) return 'Talking it over takes two agents at least.';
  const needed = neededOf(form);
  if (form.outcome === 'verdict' && form.approve === 'some' && (needed === null || !Number.isInteger(needed) || needed < 1 || needed > seats)) {
    return seats === 1 ? 'Only 1 can approve, with one seat.' : `How many must approve is a number from 1 to ${seats}.`;
  }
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

/** The tables of `std/council` 7 (card 1076, P2): sessions and ballots kept to whoever holds `private:councils`. */
export const KEPT_PRIVATE = ['council-sessions', 'council-ballots'];

/**
 * Which of a council's tables its card offers to open, and what each is called: each the reader is listed (one kept
 * private is listed only to whoever may read it); where the project's tables are not read yet, those not kept
 * private. The seats' answers are its Ballots from `std/council` 7.
 */
export function tablesOffered(tables: CouncilTables, listed: { name: string }[] | undefined): { name: string; said: string; kind: 'sessions' | 'seats' }[] {
  const there = (name: string) => (listed ? listed.some((one) => one.name === name) : !KEPT_PRIVATE.includes(name));
  const all: { name: string; said: string; kind: 'sessions' | 'seats' }[] = [
    { name: tables.sessions, said: 'Sessions', kind: 'sessions' },
    { name: tables.seats, said: tables.seats === 'council-ballots' ? 'Ballots' : 'Seats', kind: 'seats' },
  ];
  return all.filter((one) => one.name && there(one.name));
}

/** A council's room (`std/council` 6, card 1076): the open channel where its seats are handed their ballots and answer. */
export interface CouncilRoom {
  id: string;
  name: string;
}

/** A council's room, as what runs it remembers it; none for a council applied before it had one, or what runs it is not read. */
export function roomOf(bot: Pick<Bot, 'instance'> | null | undefined): CouncilRoom | null {
  const kept = bot?.instance?.state?.room as Partial<CouncilRoom> | null | undefined;
  return kept && typeof kept.id === 'string' && kept.id && typeof kept.name === 'string' ? { id: kept.id, name: kept.name } : null;
}

/**
 * Whether a council's seats are kept apart, as what runs it remembers it (`std/council` 8, card 1076 P3): blind, each
 * agent answering in a channel of its own; open, and why where blind was in reach of its usual; nothing where it
 * says neither (open, from before).
 */
export function apartOf(bot: Pick<Bot, 'instance'> | null | undefined): { blind: boolean; because?: string } | null {
  const state = bot?.instance?.state;
  if (state?.blind === true) return { blind: true };
  const because = state?.open_because;
  return typeof because === 'string' && because ? { blind: false, because } : null;
}

/** The agents that are members of a channel from before and sit on its council: each was brought in to answer there. */
export function seatsIn(members: { actor: string }[], seats: string[] | undefined): string[] {
  const sitting = new Set(seats ?? []);
  return members.filter((one) => one.actor.startsWith('agent:') && sitting.has(one.actor)).map((one) => one.actor.slice('agent:'.length));
}

/**
 * What a council said as it came to something, folded: what it came to, and each seat's word and reason after it, a
 * line each (`- ann (approve): …`), which the client shows when asked. Nothing for what is not so said.
 */
export function foldOf(body: string): { head: string; seats: string; count: number } | null {
  const at = body.indexOf('\n\n- ');
  if (at < 0) return null;
  const seats = body.slice(at + 2);
  const count = seats.split('\n').filter((line) => line.startsWith('- ')).length;
  return { head: body.slice(0, at), seats, count };
}

/** The agents a council of a channel of `project` may seat: its project's, and those of no project, which work where they are asked; never one from outside, whose turns this factory does not start. */
export function seatableOf(slots: { name: string; project: string | null; adapter: string; active: boolean; works?: string }[], project: string | null | undefined): string[] {
  return slots
    .filter((slot) => slot.active && !isExternal(slot))
    .filter((slot) => (project && slot.project === project) || (!slot.project && slot.works !== 'own'))
    .map((slot) => slot.name);
}

/** An agent as what lets it see past its seat is worked out from: its slot as the daemon lists it. */
export interface SeatSlot {
  name: string;
  role?: string;
  scopes: string[];
  wall?: boolean;
  sees?: { walled: boolean };
}

/**
 * Per seat, what lets the agent sitting in it see past its seat (card 1334, §2.3 of the design): it reads the
 * asking channel, where the council's last report is said; it holds `private:councils`, which reads every ballot
 * and session; it has no wall, which shows its program the whole device. Worked out from the slot as the daemon
 * lists it (`sees`, `agents::allowed::seen`), for each agent that may sit there: the one named, each of a list, or
 * each of the role. A person or a command sits as itself, and is not said.
 */
export function pastSeats(
  seats: string[],
  slots: SeatSlot[],
  asking: { name: string; kept?: boolean; members: { actor: string }[] },
): { seat: string; agents: { name: string; sees: string[] }[] }[] {
  const of = (name: string) => slots.find((slot) => slot.name === name);
  const past = (slot: SeatSlot): string[] => {
    const said: string[] = [];
    const member = asking.members.some((one) => one.actor === `agent:${slot.name}`);
    const reads = slot.scopes.some((scope) => scope === '*' || scope === 'channels' || scope === 'channels:read');
    if (member || (!asking.kept && reads)) said.push(`reads #${asking.name}, where the council’s last report is said`);
    if (slot.scopes.includes('private:councils')) said.push('holds private:councils, which reads every ballot');
    const walled = slot.sees ? slot.sees.walled : slot.wall !== false;
    if (!walled) said.push('has no wall, so its program sees the whole device');
    return said;
  };
  return seats.flatMap((seat) => {
    const at = seat.indexOf(':');
    const [kind, who] = at < 0 ? ['agent', seat] : [seat.slice(0, at), seat.slice(at + 1)];
    const names =
      kind === 'agent'
        ? [who]
        : kind === 'among'
          ? who.split(/\s+/).filter(Boolean)
          : kind === 'role'
            ? slots.filter((slot) => slot.role === who).map((slot) => slot.name)
            : null;
    if (!names) return [];
    const agents = names.map((name) => of(name)).filter((slot): slot is SeatSlot => !!slot).map((slot) => ({ name: slot.name, sees: past(slot) }));
    return [{ seat: seatSaid(seat), agents }];
  });
}
