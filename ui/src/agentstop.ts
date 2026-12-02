// What stopping an agent asks where something waits for it (card 721):
// what becomes of that, each way said in words, the slot's own way chosen
// first. With nothing waiting it is stopped at once and asks nothing.

/** The ways what waits may go, in the order they are offered. */
export const WAYS = ['fail', 'keep', 'hand_on'] as const;
export type Way = (typeof WAYS)[number];

/** What each way does, as the choice says it. */
export function waySaid(way: Way, waits: number): string {
  const them = waits === 1 ? 'it' : 'them';
  switch (way) {
    case 'fail':
      return `Fail ${them}: each says its agent was stopped`;
    case 'keep':
      return `Keep ${them}: taken when it is added back`;
    case 'hand_on':
      return `Hand ${them} to another agent of its role, kept where there is none`;
  }
}

/** The way chosen first: the slot's own, or failing where it says none a daemon knows. */
export function firstWay(onStop: string | undefined): Way {
  return (WAYS as readonly string[]).includes(onStop ?? '') ? (onStop as Way) : 'fail';
}

/** Whether stopping asks first: only where something waits for it. */
export function asksFirst(waits: number): boolean {
  return waits > 0;
}

/** What is said once it is stopped, from what the daemon answered. */
export function stoppedSaid(name: string, answer: { queue?: string; failed?: number; kept?: number; handed?: { turn: string; to: string }[] }): string {
  const handed = answer.handed ?? [];
  const parts = [`${name} has stopped`];
  if ((answer.failed ?? 0) > 0) parts.push(`${answer.failed} waiting failed`);
  if (handed.length > 0) parts.push(`${handed.length} handed to ${[...new Set(handed.map((one) => one.to))].join(', ')}`);
  if ((answer.kept ?? 0) > 0) parts.push(`${answer.kept} kept until it is back`);
  return parts.join('; ') + '.';
}
