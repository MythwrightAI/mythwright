// An agent's details changed where they are shown, in a channel's Tools
// panel (`views/agentfacts.tsx`): which of its lines whoever reads them
// may change, and what is said, once, before a change is made: what it
// does, as the daemon does it. It holds nothing of the page, so that its
// tests can read it.
//
// What each sentence rests on, in the daemon:
//
// - A turn reads the slot as it begins (`Agents::run`, `turns.rs`): its
//   program, model, leave, wall and the web are what they were then for
//   the whole of it, and a change is the next turn's.
// - A conversation is carried on by its handle (`--resume`, a package's
//   `turn.session`), whatever the model; on a card whose Members name a
//   model, its turns there run on that one (`model_on`).
// - What a program remembered is its own and kept with the folder and the
//   home it was held in (`kernel::remembered`): another program, another
//   project's folder, or another home begins each conversation afresh.
// - A wall's words are `mw help wall`'s.

import type { Setup, Closed } from './agentedit.ts';
import { mayMove } from './agentmoved.ts';

/** The lines of an agent's details that may be changed where they are shown. */
export type Fact = 'runs' | 'may' | 'sees' | 'works' | 'web';

/** What runs an agent: its program's name, and its model's, or nothing where it names none. */
export interface RunsOn {
  program: string;
  model: string | null;
}

/**
 * Which of an agent's lines whoever holds `mine` may change where they are
 * shown, as the daemon would let them: each of one added by hand, but what
 * shows its program more of this device to whoever does not hold `shell`
 * (`closed.device`), and its project to whoever may move it (`mayMove`).
 * None of a fleet's (its row is its settings), of one something else brings
 * up, or where nothing of it is theirs to change.
 */
export function changeable(
  slot: { wall?: boolean; web?: boolean; held_by?: string | null; scopes: string[] },
  setup: Setup,
  closed: Closed,
  mine: string[],
): Set<Fact> {
  const open = new Set<Fact>();
  if (setup.kind !== 'hand' || closed.all) return open;
  open.add('runs');
  open.add('may');
  // Turning a wall off and the web on show it more; turning them back is anybody's who may change it.
  if (slot.wall === false || !closed.device) open.add('sees');
  if (slot.web || !closed.device) open.add('web');
  if (mayMove(slot, mine)) open.add('works');
  return open;
}

/**
 * What is said before an agent's program or model is changed: from when,
 * what of a turn in hand, and what of its conversations. `modes` is how
 * much it may do unasked before and after, where the new program cannot
 * be held to what it was; `modelless`, that the new one has no model
 * behind it (the built-in assistant).
 */
export function runsOnSaid(name: string, from: RunsOn, to: RunsOn, modes?: { from: string; to: string; means: string }, modelless = false): string[] {
  const on = modelless ? to.program : to.model ? `${to.program} on ${to.model}` : `${to.program}, naming no model: its program runs whatever it is set to use`;
  const said = [`From its next turn ${name} runs on ${on}. A turn in hand goes on as it began.`];
  if (from.program !== to.program) {
    said.push(`Its conversations begin afresh: what ${from.program} remembered of them is not handed to ${to.program}.`);
    if (modes && modes.from !== modes.to) said.push(`${to.program} cannot be held to ${modes.from}, so it may do ${modes.to}: ${modes.means}.`);
  } else {
    said.push('What it remembers of each conversation carries over: its program is handed the same conversation again.');
    said.push('On a card whose Members name a model for it, its turns there keep that model.');
  }
  return said;
}

/** What is said before how much an agent may do unasked is changed, `means` being the daemon's words for the new one. */
export function maySaid(to: string, means: string, wall: boolean): string[] {
  const said = [`From its next turn its program may do ${to}: ${means}. A turn in hand keeps what it began with.`];
  if (to === 'full') {
    said.push('It runs any command and changes any file it is shown, and asks nobody first.');
    said.push(
      wall
        ? 'Behind its wall that is its work and a home of its own: nothing else of this device is shown it.'
        : 'It has no wall, so that is this device as whoever runs the daemon sees it: their keys, the sign-in of the person at the client, the factory’s own secret, every other project.',
    );
  }
  return said;
}

/**
 * What is said before an agent's wall is put up or taken down. `held` is
 * whether this factory holds walls, where that is known: one started with
 * them off shows every program this device.
 */
export function wallSaid(on: boolean, full: boolean, held: boolean | null): string[] {
  const said = on
    ? ['From its next turn its program is started behind a wall: shown its work and a home of its own to keep what it is asked in, and nothing else of this device.']
    : [
        `From its next turn its program is started with no wall, seeing this device as whoever runs the daemon does: it could read what they can, their keys, the sign-in of the person at the client, the factory’s own secret, every other project${full ? ', and, let do anything unasked, change it' : ''}.`,
      ];
  if (on && held === false) said.push('This factory holds no walls (it was started with them off), so until it does its program sees this device still.');
  said.push('What its program remembers of a conversation is kept in the home it was held in: where its home changes with the wall, each conversation begins afresh. A turn in hand goes on as it began.');
  return said;
}

/** What is said before an agent is let use the web unasked, or not. */
export function webSaid(on: boolean, full: boolean): string[] {
  const said = [on ? 'From its next turn its program may use the web unasked: search it and fetch pages.' : 'From its next turn its program asks leave before it uses the web, and in a piece of work nobody is there to give it.'];
  if (!on && full) said.push('It may do anything unasked, so its program uses the web either way.');
  return said;
}

/**
 * What is said before an agent is moved to another project (`to`, its
 * name), or to none: where it works from its next piece of work, what of
 * its conversations, and what stays.
 */
export function worksOnSaid(from: string | null, to: string | null, active: boolean): string[] {
  const where = to
    ? `From its next piece of work its wall shows its program ${to}’s folder, and it is listed under ${to}.`
    : 'From its next piece of work its wall shows its program a home of its own and no project’s folder, and it is listed under no project.';
  const held = from ? `${from}’s folder` : 'its own folder';
  return [
    where,
    `What its program remembers of a conversation is kept with the folder it was held in, so the conversations held in ${held} begin afresh where it works now.`,
    `Nothing else of it changes: it holds what it held${active ? '' : ', and it stays stopped'}. One with work in hand is not moved until that is over.`,
  ];
}

/** Where an agent of no project works, as its facts say it. */
export const worksInCalled = (works: string | undefined): string => (works === 'asked' ? 'works where it is asked' : 'works in its own folder');

/** What changing where an agent of no project works does, said before it is changed. */
export function worksInSaid(works: string): string {
  return works === 'asked'
    ? 'From its next piece of work it works in the project of what it is asked about, as that project’s own agents do, holding no more than it holds; asked about something of no project, in its own folder.'
    : 'From its next piece of work it works in its own folder whatever it is asked about, and is given no work that hands it a project’s folder.';
}
