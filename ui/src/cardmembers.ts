// Everyone on a card and what each does there, as its Members in its Details show it
// (`views/cardmembers.tsx`): what the daemon lays out (`GET
// /api/board/items/{id}/members`), put into words people read. Who is on
// the card and what applies to each is the daemon's to say; nothing here
// works it out again. This holds nothing of the page, so its tests can
// read it.

import { isBot } from './util.ts';

/** One setting as it applies: what it is, and where that comes from. */
export interface Applies {
  value: string | boolean | null;
  from: string | null;
}

/** Somebody on the card, as the daemon lays them out. */
export interface OnCard {
  actor: string;
  name: string;
  /**
   * A bot is the factory's own, on a card it moved or gave to somebody, and a conductor that bot as it is in the
   * card's project: neither has anything to set there.
   */
  kind: 'agent' | 'person' | 'bot' | 'conductor';
  /** What counts them: `assignee`, `holding`, `seated`, `answering`, `reviewer`, `commented`, `following`, `member`, and of the bot `moved`, `assigned`. */
  marks: string[];
  /** What the card itself says of them, each setting by its name, nothing where unsaid. */
  own: Record<string, string | number | boolean | null>;
  applies: {
    role?: Applies;
    follows?: Applies;
    may?: Applies & { holds?: boolean };
    model?: Applies;
    notify?: Applies;
    spend?: { turns: number | null; cost: number | null; had: number; spent: number; stopped: string | null };
    program?: string | null;
  };
  /** The models its program offers, where its package has said; nothing where not known. */
  models: { id: string; label: string }[] | null;
}

export interface Members {
  card: string;
  members: OnCard[];
  /** Whether whoever reads may change who is on it: whoever may change the card. */
  may_change: boolean;
  /** Whether the board has agents follow what is said on its cards. */
  follows: boolean;
}

/** What each mark is called, in the order they are shown. */
export const MARKS: [string, string][] = [
  ['assignee', 'Assignee'],
  ['holding', 'Has it now'],
  ['answering', 'Answering now'],
  ['seated', 'In its review'],
  ['reviewer', 'Reviewer'],
  ['following', 'Following'],
  ['commented', 'Commented'],
  ['member', 'Added'],
  ['moved', 'Moved it'],
  ['assigned', 'Gave it to somebody'],
];

/** What counts somebody here, in words, in the order they are shown. */
export function marksSaid(marks: readonly string[]): string[] {
  return MARKS.filter(([mark]) => marks.includes(mark)).map(([, said]) => said);
}

/** The roles somebody may have on a card, as written and as called. */
export const ROLES: [string, string][] = [
  ['worker', 'Worker'],
  ['reviewer', 'Reviewer'],
  ['watcher', 'Watcher'],
  ['asked', 'Answers when asked'],
];

/** What a role is called. */
export function roleCalled(role: string | null | undefined): string {
  return ROLES.find(([one]) => one === role)?.[1] ?? 'None';
}

/** Where a setting comes from, in words. */
export function fromSaid(from: string | null | undefined): string {
  switch (from) {
    case 'card':
      return 'this card';
    case 'role':
      return 'its role here';
    case 'board':
      return 'the board';
    case 'assignee':
      return 'the card is given to them';
    case 'fleet':
      return 'the fleet';
    default:
      return 'their own';
  }
}

/** A choice of a setting: what is sent (`''` leaves it unsaid), and what it is called. */
export interface Choice {
  value: string;
  label: string;
}

/** What is offered as a choice of `setting` for `one`, the first leaving it to what applies otherwise, said with what that is. */
export function choicesOf(setting: 'role' | 'follows' | 'may' | 'notify' | 'model', one: OnCard): Choice[] {
  const unsaid = (said: string) => ({ value: '', label: said });
  switch (setting) {
    case 'role':
      return [unsaid('No role of its own'), ...ROLES.map(([value, label]) => ({ value, label }))];
    case 'follows': {
      const usual = one.applies.follows;
      const now = usual && usual.from !== 'card' ? `${usual.value ? 'Answers without being named' : 'Only when named'}, as ${fromSaid(usual.from)} says` : 'As the board says';
      return [unsaid(now), { value: 'on', label: 'Answers without being named' }, { value: 'off', label: 'Only when named' }];
    }
    case 'may': {
      const holds = one.applies.may?.holds !== false;
      const own = holds ? 'What it holds: move, set and split it' : 'What it holds: read and comment only';
      const choices = [unsaid(own), { value: 'read', label: 'Read and comment only' }];
      // Never more than it holds.
      if (holds) choices.push({ value: 'change', label: 'Also move, set and split it' });
      return choices;
    }
    case 'notify':
      return [
        unsaid(one.applies.notify?.from === 'role' ? 'Every comment, as a watcher' : 'Mentions, as they are told'),
        { value: 'all', label: 'Every comment' },
        { value: 'mentions', label: 'Mentions only' },
        { value: 'none', label: 'Nothing' },
      ];
    case 'model': {
      const own = one.own.model ? null : (one.applies.model?.value as string | null);
      const choices = [unsaid(own ? `Its own: ${own}` : 'Its own model')];
      for (const model of one.models ?? []) choices.push({ value: model.id, label: model.label || model.id });
      const set = one.own.model;
      if (typeof set === 'string' && !choices.some((choice) => choice.value === set)) choices.push({ value: set, label: set });
      return choices;
    }
  }
}

/** What is chosen of `setting` now: what the card says, `''` where it says nothing. */
export function chosenOf(setting: string, one: OnCard): string {
  const own = one.own[setting];
  if (setting === 'role' && one.applies.role?.from === 'assignee') return 'worker';
  if (own === null || own === undefined) return '';
  if (typeof own === 'boolean') return own ? 'on' : 'off';
  return String(own);
}

/** What a spend limit says, and what was spent against it: nothing where there is none. */
export function spendSaid(one: OnCard): string | null {
  const spend = one.applies.spend;
  if (!spend) return null;
  const most: string[] = [];
  if (spend.turns) most.push(spend.turns === 1 ? '1 turn' : `${spend.turns} turns`);
  if (spend.cost) most.push(`$${spend.cost.toFixed(2)}`);
  const had = spend.had === 1 ? '1 turn' : `${spend.had} turns`;
  const spent = spend.spent > 0 ? `, $${spend.spent.toFixed(2)}` : '';
  return most.length === 0 ? `No limit here; ${had}${spent} so far` : `At most ${most.join(' or ')} here; ${had}${spent} so far`;
}

/** What is said of somebody in a few words under their name: what they are and what counts them here. */
export function kindSaid(one: OnCard, me: string | null): string {
  const what = one.kind === 'agent' || isBot(one.kind) ? one.kind : one.actor === me ? 'human · you' : 'human';
  return [what, ...marksSaid(one.marks)].join(' · ');
}

/** Whom the box to add somebody offers: agents and people by name, those on the card already left out, the nearest first. */
export function addable(typed: string, agents: readonly string[], people: readonly { actor: string; name: string }[], on: readonly OnCard[]): { who: string; name: string; kind: 'agent' | 'person' }[] {
  const here = new Set(on.filter((one) => one.marks.includes('member')).map((one) => one.actor));
  const word = typed.trim().toLowerCase();
  const all = [
    ...agents.map((name) => ({ who: name, actor: `agent:${name}`, name, kind: 'agent' as const })),
    ...people.map((one) => ({ who: one.actor, actor: one.actor, name: one.name, kind: 'person' as const })),
  ].filter((one) => !here.has(one.actor) && (word === '' || one.name.toLowerCase().includes(word)));
  const starts = (one: { name: string }) => (one.name.toLowerCase().startsWith(word) ? 0 : 1);
  return all.sort((a, b) => starts(a) - starts(b) || a.name.localeCompare(b.name)).map(({ who, name, kind }) => ({ who, name, kind }));
}
