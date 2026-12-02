// A board's rules as the daemon says them (`GET /api/board/{project}/rules`,
// `agents::rules`): for each column, what the factory's bot does with its
// cards, each rule a sentence with the bot's name, and what a rule that
// moves cards into the column says there. The client says them as they
// come and works nothing of them out: `mw board rules` says the same.
// What the column's one button and head say of them and of what the
// column is held to is here, so that its tests can read it.

import { filtering } from './lanes.ts';
import type { Lane } from './table.ts';

/** One rule of a column, as the daemon says it. */
export interface RuleSaid {
  /** The row of `stages` it is, and what the row is called. */
  row: string;
  title: string;
  says: string;
  /** How it stands, where something holds it up: paused, or nobody to do it. */
  state?: string | null;
  /** What waits in the column because of how it goes. */
  waits: string[];
  /** Who moves its cards on (`bot`, `person`, `agent:<name>`), whether it is paused, and who a card it takes is given to. */
  driven: string;
  paused: boolean;
  gives: string;
  /** Whether it takes cards from its column, and so may be paused: where cards are worked. */
  takes: boolean;
  wrong?: string | null;
}

/** What is said of one column. */
export interface ColumnSaid {
  column: string;
  rules: RuleSaid[];
  brings: string[];
  head?: string | null;
  marked: boolean;
}

/** A board's rules. */
export interface BoardRules {
  project: string;
  bot: string;
  columns: ColumnSaid[];
}

/** No rules: what a board is said to have before they are read. */
export const NO_RULES: BoardRules = { project: '', bot: '', columns: [] };

/** What is said of `column`, where anything is. */
export function saidOf(rules: BoardRules, column: string): ColumnSaid | undefined {
  return rules.columns.find((one) => one.column === column);
}

/** Whether a column's button is marked: a rule of it is paused, or it is held to some of its cards. */
export function marked(said: ColumnSaid | undefined, lane: Lane, holds = false): boolean {
  return (said?.marked ?? false) || filtering(lane) || holds;
}

/** What a column's button is said to be, for whoever reads the page out and points at it: what it opens, and why it is marked. */
export function buttonSays(column: string, said: ColumnSaid | undefined, lane: Lane, shown: number, total: number, holds = false): string {
  const why = [said?.marked ? 'a rule of it is paused' : '', holds ? 'something holds its cards until it is pressed' : '', filtering(lane) ? `showing ${shown} of ${total} cards` : ''].filter(Boolean);
  return `${column}: its rules, filter and sort${why.length > 0 ? ` (${why.join('; ')})` : ''}`;
}

/** The line that opens a rule's row to change it, naming the row. */
export function changeSays(rule: RuleSaid): string {
  return `Change this rule (${rule.title || rule.row})…`;
}

/** The words under a rule in the menu: how it stands, what waits because of it, and what is wrong with it. */
export function ruleUnder(rule: RuleSaid): string {
  return [rule.state ?? '', ...rule.waits, rule.wrong ?? ''].filter(Boolean).join(' · ');
}

/** The line that pauses a rule, or resumes it, as its menu says it. */
export function pauseSays(rule: RuleSaid, column: string): string {
  const name = rule.title && rule.title !== column ? ` (${rule.title})` : '';
  return rule.paused ? `Resume the rule for ${titled(column)}${name}` : `Pause the rule for ${titled(column)}${name}`;
}

/** A column as a sentence names it, its first letter a capital: `Ready`. */
export function titled(column: string): string {
  return column.charAt(0).toUpperCase() + column.slice(1);
}

/** The events after which a board's rules are read again: its cards moving or changing, its agents' turns, its fleet's rows. */
export const REREAD = ['board.item.**', 'agent.turn.queued', 'agent.turn.started', 'agent.turn.finished', 'fleet.arranged', 'record.**'];

/** Whether an event is one after which `project`'s rules are read again. */
export function rereads(event: { topic: string; data?: Record<string, unknown> | null }, project: string): boolean {
  if (event.topic.startsWith('agent.turn.')) return true;
  if (event.data?.project !== project) return false;
  return !event.topic.startsWith('record.') || ['stages', 'agents'].includes(String(event.data?.collection ?? ''));
}
