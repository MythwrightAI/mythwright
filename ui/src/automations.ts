// A table's automations (`/api/projects/{id}/automations`): when a row is
// added, changed or comes to match, and meets conditions, what is done. The
// Automations part of the Tools panel draws them (`views/automations.tsx`),
// and the bot's page its own (`views/botautomations.tsx`). What each says in a
// sentence, what a new one starts as and what is sent of it are here, as
// functions of plain values with their cases. Conditions are a view's filter's
// (`filtering.ts`); the daemon judges a row by the same.

import { call } from './api.ts';
import { conditionCalled, kindIn, valueSaid } from './filtering.ts';
import type { Condition } from './filtering.ts';
import { heading } from './table.ts';
import type { Field } from './table.ts';

/** What sets one off. */
export type When = 'matches' | 'added' | 'changed';

/** One thing it does, as its row says it. */
export type Step =
  | { do: 'tell' | 'ring'; to: string[]; says: string }
  | { do: 'say'; channel: string; says: string }
  | { do: 'set'; field: string; to: unknown }
  | { do: 'ask'; agent: string; says: string };

/** When one last acted, or was held back, as the daemon says it. */
export interface Acted {
  at: number;
  record: string;
  title: string;
  /** What could not be done; empty where everything was; nothing while it is being done. Of one held back, why: `limit` or `chain`. */
  came: string | null;
  /** How many times it was held back. */
  count: number;
}

/** An automation as the daemon hands it. */
export interface Automation {
  id: string;
  project: string;
  title: string;
  table: string;
  table_called: string;
  when: When | null;
  if?: Condition[];
  then?: Step[];
  on: boolean;
  limit: number | null;
  by?: string;
  by_called?: string;
  /** Why it would do nothing now. */
  wrong: string | null;
  last?: Acted;
  held?: Acted;
  /** The table's columns it names. */
  fields?: Field[];
  /** Of every project's, what its project is called. */
  project_called?: string;
}

/** One as it is being made or changed. */
export interface Making {
  title: string;
  when: When;
  conditions: Condition[];
  steps: Step[];
  limit: number | null;
}

/** What trying one on a row comes to. */
export interface Tried {
  row: { id: string; title: string } | null;
  rows: { id: string; title: string }[];
  matches: boolean;
  says: { do: Step; says: string }[];
}

/** How often one acts in an hour where it does not say, as the daemon has it. */
export const USUAL_LIMIT = 60;

/** When one may act, the usual first, each as it is offered. */
export const WHENS: { when: When; says: string; more: string }[] = [
  { when: 'matches', says: 'A row comes to match', more: 'Once for each row, as it starts to meet the conditions.' },
  { when: 'added', says: 'A row is added', more: 'Once for each new row that meets the conditions.' },
  { when: 'changed', says: 'A row is added or changed', more: 'Every time a row that meets the conditions changes.' },
];

/** What one may do, in the order it is offered, each as it is offered. */
export const DOINGS: { do: Step['do']; says: string }[] = [
  { do: 'tell', says: 'Send an inbox message' },
  { do: 'ring', says: 'Ring a bell' },
  { do: 'say', says: 'Say it in a channel' },
  { do: 'set', says: 'Set a property' },
  { do: 'ask', says: 'Ask an agent' },
];

const at = (project: string) => `/projects/${encodeURIComponent(project)}/automations`;

export const automationsOf = (project: string, table: string) =>
  call<{ automations: Automation[]; running: boolean }>('GET', `${at(project)}?table=${encodeURIComponent(table)}`);
export const automationsEverywhere = () => call<{ automations: Automation[] }>('GET', '/automations');
export const makeAutomation = (project: string, table: string, made: Making) => call<{ id: string }>('POST', at(project), sent(table, made));
export const changeAutomation = (id: string, fields: Record<string, unknown>) => call<{ id: string }>('PATCH', `/automations/${encodeURIComponent(id)}`, fields);
export const tryAutomation = (project: string, table: string, made: Making, record: string | null) => call<Tried>('POST', `${at(project)}/try`, { ...sent(table, made), record });

/** What is sent of one, as its row keeps it: its conditions and what it does as JSON. */
export function sent(table: string, made: Making): Record<string, unknown> {
  return {
    title: made.title.trim(),
    table,
    when: made.when,
    if: made.conditions.length > 0 ? JSON.stringify(made.conditions) : '',
    then: JSON.stringify(made.steps),
    limit: made.limit,
  };
}

/** One there is, as it is changed; nothing where its row says what cannot be read. */
export function making(one: Automation): Making | null {
  if (!one.then || !one.if) return null;
  return { title: one.title, when: one.when ?? 'matches', conditions: one.if, steps: one.then, limit: one.limit };
}

/** What a row of the table is called: a text it must have, else its title. */
function calledBy(fields: Field[]): Field | undefined {
  return fields.find((field) => field.name === 'title') ?? fields.find((field) => field.kind === 'text' && field.required) ?? fields.find((field) => field.kind === 'text');
}

/** The words a new one says: what the row is called, and what it holds of each column its conditions are of. */
export function usualWords(fields: Field[], conditions: Condition[]): string {
  const title = calledBy(fields);
  const named = [...new Set(conditions.map((one) => one.field))].flatMap((name) => {
    const field = fields.find((one) => one.name === name);
    return field && field.name !== title?.name ? [`${heading(field)} {${heading(field)}}`] : [];
  });
  return [title ? `{${heading(title)}}` : 'A row', ...named].join(', ');
}

/** What a new one starts as: a row that comes to match, told to whoever makes it. */
export function begunFor(me: string, fields: Field[]): Making {
  return { title: '', when: 'matches', conditions: [], steps: [{ do: 'tell', to: [me], says: usualWords(fields, []) }], limit: null };
}

/** A thing to do as it is added, with what its kind starts with. */
export function stepOf(doing: Step['do'], has: { me: string; says: string; channel: string; agent: string; field: string }): Step {
  if (doing === 'say') return { do: 'say', channel: has.channel, says: has.says };
  if (doing === 'set') return { do: 'set', field: has.field, to: null };
  if (doing === 'ask') return { do: 'ask', agent: has.agent, says: has.says };
  return { do: doing, to: [has.me], says: has.says };
}

/**
 * One with other conditions: words nobody changed follow them, so that what is said names the columns it is about;
 * words somebody wrote are theirs.
 */
export function withConditions(made: Making, conditions: Condition[], fields: Field[]): Making {
  const was = usualWords(fields, made.conditions);
  const now = usualWords(fields, conditions);
  return { ...made, conditions, steps: made.steps.map((step) => ('says' in step && step.says === was ? { ...step, says: now } : step)) };
}

/** The words for a comparison of a number, read aloud: a filter's chip says `>`. */
const SPOKEN: Record<string, string> = { eq: 'is', ne: 'is not', gt: 'is greater than', lt: 'is less than', ge: 'is at least', le: 'is at most' };

/** One condition in words: `Seconds is greater than 1200`. */
export function conditionWords(condition: Condition, fields: Field[], say: (field: string, thing: string) => string): string {
  const kind = kindIn(fields, condition.field) ?? 'text';
  const column = heading(fields.find((field) => field.name === condition.field) ?? { name: condition.field });
  const is = kind === 'number' ? (SPOKEN[condition.is] ?? conditionCalled(kind, condition.is)?.says) : conditionCalled(kind, condition.is)?.says;
  const value = valueSaid(kind, condition, (thing) => say(condition.field, thing));
  return [column, is ?? condition.is, value].filter((word) => word !== '').join(' ');
}

const and = (words: string[]): string => (words.length < 2 ? words.join('') : `${words.slice(0, -1).join(', ')} and ${words[words.length - 1]}`);

/** What saying one in a sentence asks of the page: how a value is said, who an actor is, what a channel is called, what a row is. */
export interface Saying {
  fields: Field[];
  say: (field: string, thing: string) => string;
  who: (actor: string) => string;
  channel: (name: string) => string;
  /** `row`, or `card` of a board. */
  what: string;
}

/** One thing it does, in words, as its sentence ends. */
export function stepWords(step: Step, as: Saying): string {
  if (step.do === 'set') {
    const field = as.fields.find((one) => one.name === step.field);
    const to = step.to === null || step.to === undefined || step.to === '' ? 'nothing' : typeof step.to === 'boolean' ? (step.to ? 'checked' : 'unchecked') : Array.isArray(step.to) ? step.to.join(', ') : as.say(step.field, String(step.to));
    return `set ${field ? heading(field) : step.field || 'a property'} to ${to}`;
  }
  if (step.do === 'tell') return `send ${and(step.to.map(as.who)) || 'nobody'} an inbox message`;
  if (step.do === 'ring') return `ring ${whose(and(step.to.map(as.who)) || 'nobody')} bell`;
  if (step.do === 'say') return `say it in #${as.channel(step.channel) || '…'}`;
  return `ask ${(step.do === 'ask' && step.agent) || 'an agent'}`;
}

function whose(who: string): string {
  return who === 'you' ? 'your' : `${who}’s`;
}

/** What it does in a sentence: `When a row comes to match Seconds is greater than 1200, send you an inbox message.` */
export function sentence(made: Pick<Making, 'when' | 'conditions' | 'steps'>, as: Saying): string {
  const conditions = and(made.conditions.map((one) => conditionWords(one, as.fields, as.say)));
  const set = `a ${as.what}`;
  const when =
    made.when === 'added'
      ? `${set} is added${conditions ? ` and ${conditions}` : ''}`
      : made.when === 'changed'
        ? `${set} is added or changed${conditions ? ` and ${conditions}` : ''}`
        : conditions
          ? `${set} comes to match ${conditions}`
          : `${set} is added`;
  return `When ${when}, ${and(made.steps.map((step) => stepWords(step, as))) || 'do nothing'}.`;
}

/** What is still to be filled in before it can be saved, in a few words; nothing where it can be. */
export function unfilled(made: Making, fields: Field[]): string | null {
  for (const condition of made.conditions) {
    const kind = kindIn(fields, condition.field);
    const takes = kind ? conditionCalled(kind, condition.is)?.takes : undefined;
    const value = condition.value;
    const nothing = value === undefined || value === null || value === '' || (Array.isArray(value) && value.length === 0);
    if (takes && nothing) return `Fill in what ${heading(fields.find((field) => field.name === condition.field) ?? { name: condition.field })} is compared with`;
  }
  if (made.steps.length === 0) return 'Add something to do';
  for (const step of made.steps) {
    if ((step.do === 'tell' || step.do === 'ring') && step.to.length === 0) return 'Choose whom to tell';
    if (step.do === 'say' && !step.channel) return 'Choose a channel';
    if (step.do === 'set' && !step.field) return 'Choose a property to set';
    if (step.do === 'ask' && !step.agent) return 'Choose an agent';
    if ('says' in step && step.says.trim() === '') return 'Write what it says';
  }
  return null;
}

/** What is said under one, of when it last acted: what it did, what went wrong, whether it was held back. */
export function lastSaid(one: Automation, ago: (at: number) => string): { words: string; record: string | null; grave: boolean }[] {
  const lines: { words: string; record: string | null; grave: boolean }[] = [];
  if (one.wrong) lines.push({ words: one.wrong, record: null, grave: true });
  if (one.held) {
    const often = one.held.count === 1 ? 'once' : `${one.held.count} times`;
    const why = one.held.came === 'chain' ? 'set off by automations set off by others' : `past ${one.limit ?? USUAL_LIMIT} an hour`;
    lines.push({ words: `Held back ${often} in the last hour: ${why}`, record: null, grave: true });
  }
  if (one.last) {
    const came = one.last.came;
    const words = came === null ? `Acting on ${one.last.title}` : came === '' ? `Last acted ${ago(one.last.at)} on ${one.last.title}` : `Could not act ${ago(one.last.at)} on ${one.last.title}: ${came}`;
    // What is wrong with it now is said once.
    if (!(one.wrong && came && one.wrong === came)) lines.push({ words, record: one.last.record, grave: !!came });
  }
  if (lines.length === 0) lines.push({ words: 'Not acted yet', record: null, grave: false });
  return lines;
}

/** A property named between braces put into words written: where the cursor is, with a space where it would run on. */
export function putIn(words: string, name: string, start: number, end: number): { words: string; at: number } {
  const before = words.slice(0, start);
  const gap = before === '' || /\s$/.test(before) ? '' : ' ';
  const put = `${before}${gap}{${name}}`;
  return { words: put + words.slice(end), at: put.length };
}
