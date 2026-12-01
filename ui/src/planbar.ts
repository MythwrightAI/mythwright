// What an agent at work is shown doing, as a bar (`views/planbar.tsx`).
//
// Where its program says a list of tasks for the turn (`agent.planned`,
// read by its package's rules), the bar has a segment for each: those done
// filled, the one being done lit, those waiting empty. A program that says
// of each task only whether it is done (one says no more) has the first
// not done taken as the one being done. Where it says none, the bar is a
// thin one that says what it last did: a tool it reached for, which its
// package writes in brackets (`[Bash]`), is said as running it.

/** One task of a turn's plan, as the daemon says it. */
export interface PlanTask {
  words: string;
  state: 'pending' | 'doing' | 'done';
}

/** A segment of the bar: a task, and where it stands, the one being done being `current`. */
export interface Segment {
  words: string;
  is: 'done' | 'current' | 'pending';
}

const STATES = ['pending', 'doing', 'done'] as const;

/** The tasks an event says, each with words; anything else in it passed over. */
export function tasksOf(said: unknown): PlanTask[] {
  if (!Array.isArray(said)) return [];
  return said.flatMap((task) => {
    const words = typeof task?.words === 'string' ? task.words.trim() : '';
    if (!words) return [];
    const state = STATES.includes(task.state) ? (task.state as PlanTask['state']) : 'pending';
    return [{ words, state }];
  });
}

/** The bar's segments: the first task being done is current, or where none is said to be, the first not done. */
export function segmentsOf(tasks: readonly PlanTask[]): Segment[] {
  const doing = tasks.findIndex((task) => task.state === 'doing');
  const current = doing >= 0 ? doing : tasks.findIndex((task) => task.state !== 'done');
  return tasks.map((task, at) => ({ words: task.words, is: at === current ? 'current' : task.state === 'done' ? 'done' : 'pending' }));
}

/** What the whole bar says: how many are done of how many, and the one being done. */
export function planSaid(segments: readonly Segment[]): string {
  const done = segments.filter((one) => one.is === 'done').length;
  const current = segments.find((one) => one.is === 'current');
  const counted = `${done} of ${segments.length} done`;
  return current ? `${counted}: ${current.words}` : counted;
}

/** What a segment says of itself, for whoever points at it or reaches it by the keyboard. */
export function segmentSaid(segment: Segment, at: number, of: number): string {
  const stands = { done: 'done', current: 'being done now', pending: 'not begun' }[segment.is];
  return `Task ${at + 1} of ${of}, ${stands}: ${segment.words}`;
}

/** What an agent at work is said to be doing in words, where there is no room for the bar: its plan as the bar says it, or else what it last did. */
export function doingSaid(plan: readonly PlanTask[] | undefined, said: string): string {
  return plan && plan.length > 0 ? planSaid(segmentsOf(plan)) : said && nowDoing(said);
}

/** What an agent with no plan is said to be doing: its last line, a tool in brackets said as running it. */
export function nowDoing(said: string): string {
  const last = said.trim().split('\n').pop()?.trim() ?? '';
  const tool = /^\[(.+)\]$/.exec(last);
  if (tool) return `Running ${tool[1]}`;
  return last || 'Working';
}
