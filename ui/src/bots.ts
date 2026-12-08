// Every bot there is, as the Members page's Bots tab and the Members line
// in the side panel list them: the factory's own first, then each
// project's conductor (the factory's bot as it is in that project's
// channels, `conductor:<project>`), then each bot of a channel whoever
// reads this reads (`GET /api/bots`, which finds them by the rule the
// daemon goes by everywhere, and hands the conductors first). What a line says of a bot, what
// pressing it does and which the panel lists of its workspace is worked
// out here, with nothing of the page in it, so that its tests can read it.

import type { Instance } from './api.ts';
import type { CouncilSettings } from './council.ts';
import { offeredOf } from './runsin.ts';
import { holdsChannel } from './workspaces.ts';
import type { Held, Workspace } from './workspaces.ts';

/** A bot of a channel, as the daemon hands it. */
export interface Bot {
  actor: string;
  name: string;
  channel: string;
  /** What its channel is called: an open one its name, a kept one its title. */
  called: string;
  kept: boolean;
  project: string | null;
  /** What brings it in: what it is named by (`@uptime`). */
  answers: string;
  /** Whether it is in its channel yet. */
  member: boolean;
  /** Its blueprint, by name and version; nothing where nothing runs it, or what is applied is not read. */
  blueprint: string | null;
  status: Instance['status'] | null;
  /** Whether what runs it runs; nothing where what is applied is not read. */
  running: boolean | null;
  instance: Instance | null;
  /** `bot`, `conductor` for a project's (the factory's bot in its channels, `std/conductor`), or `council` for several seats asked one thing (`std/council`). */
  kind?: 'bot' | 'conductor' | 'council';
  /** A council's settings, the params it runs with; nothing where what is applied is not read. */
  settings?: CouncilSettings | null;
}

/** Every bot, as the daemon hands them. */
export interface Bots {
  speaker: { name: string; actor: string; usual: string; channels: number };
  bots: Bot[];
}

/** Where a bot is, in words: `#general` or a kept channel's title, with its project after it; a conductor as its project's (`Shop's conductor · #shop`). */
export function whereSaid(bot: Pick<Bot, 'called' | 'kept' | 'project' | 'kind'>, projectName: (id: string) => string): string {
  const channel = bot.kept ? bot.called : `#${bot.called}`;
  if (bot.project && conducts(bot)) return `${projectName(bot.project)}'s conductor · ${channel}`;
  return bot.project ? `${channel} · ${projectName(bot.project)}` : channel;
}

/** Whether a bot runs, in words: nothing where that is not read. */
export function runsSaid(bot: Pick<Bot, 'running' | 'member' | 'instance' | 'status'>): string {
  if (bot.running === null) return '';
  if (bot.running) return bot.member ? 'Running' : 'Coming in';
  if (!bot.instance) return 'Nothing runs it';
  return bot.status === 'failed' ? 'Failed' : 'Not running';
}

/** Whether a bot is a project's conductor: the factory's bot as it is in that project's channels. */
export function conducts(bot: Pick<Bot, 'kind'>): boolean {
  return bot.kind === 'conductor';
}

/** What pressing a channel's bot opens: its settings where whoever reads may change them, else what runs it, else its page. */
export function pressOf(bot: Pick<Bot, 'instance'>, scopes: string[]): 'settings' | 'instance' | 'page' {
  if (!bot.instance) return 'page';
  return offeredOf(bot.instance, scopes).change ? 'settings' : 'instance';
}

/** One bot as a line of the panel's Members: the factory's own has no channel. */
export interface BotLine {
  /** What the line is known by: a bot of one name may be in many channels. */
  key: string;
  actor: string;
  name: string;
  /** The faint words beside it. */
  said: string;
  bot: Bot | null;
}

const byName = new Intl.Collator('en', { numeric: true, sensitivity: 'base' });

/**
 * The bots the panel's Members line lists under the people and agents:
 * the factory's own first, then each of a channel the workspace the panel
 * is held to has (`holdsChannel`), a project's conductor before the rest,
 * by name and then by where.
 */
export function botLines(all: Bots | null, held: Held, workspaces: Workspace[], projects: { id: string }[]): BotLine[] {
  if (!all) return [];
  const own: BotLine = { key: `${all.speaker.actor}@factory`, actor: all.speaker.actor, name: all.speaker.name, said: "the factory's bot", bot: null };
  const theirs = all.bots
    .filter((bot) => holdsChannel(held, { id: bot.channel, project: bot.project }, workspaces, projects))
    .sort((one, other) => Number(conducts(other)) - Number(conducts(one)) || byName.compare(one.name, other.name) || byName.compare(one.called, other.called))
    .map((bot): BotLine => ({ key: `${bot.actor}@${bot.channel}`, actor: bot.actor, name: bot.name, said: `${conducts(bot) ? 'conductor' : 'bot'} · ${bot.kept ? bot.called : `#${bot.called}`}`, bot }));
  return [own, ...theirs];
}

/** What said means the bots are read again: somebody coming into or leaving a channel, a channel made, kept or taken away, or something applied, changed or ended. */
export const HEARD = ['channel.joined', 'channel.left', 'channel.created', 'channel.removed', 'channel.kept', 'instance.started', 'instance.updated', 'instance.finished'];

/**
 * Whether something said means the bots are read again. A process applied may be a bot, but one changed or ended is
 * read again for only where it runs a bot `known` lists (or none are read yet): every process of every project changed
 * read them again, the conductors' own keeping of runs among them as the owner's zone was kept.
 */
export function heardOf(topic: string, instance?: string, known?: Pick<Bots, 'bots'> | null): boolean {
  if (!HEARD.includes(topic)) return false;
  if (topic !== 'instance.updated' && topic !== 'instance.finished') return true;
  return !known || !instance || known.bots.some((bot) => bot.instance?.id === instance);
}
