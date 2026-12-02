// How long a card took, as the daemon reads it from the card's history and turns, kept for every card with
// nothing to turn on (`agents::timeline`): when it was added and done, how long in each column (and in the one it is
// in, so far), how often it was sent back and came to the last column, how many rounds it was worked in, and who
// worked it. Shown on the card, under its path in its Stages tab (`times` of its path), and for every card of a
// board on the board's Analytics (`GET /api/board/{project}/times`, a window at a time). Counted, never scored.
// Functions of plain values, with their cases (`cardtimes.test.ts`).

/** What the daemon says of a card's times. */
export interface Times {
  /** `done` where it is in the last column, `on` where it is anywhere else, `unread` where its history says nothing. */
  came: 'done' | 'on' | 'unread';
  /** Whether its history says when it was added; else it begins at the first move it says. */
  whole?: boolean;
  added?: number;
  done?: number | null;
  /** How long it was in each column it left, the board's in their order. */
  spent?: { column: string; ms: number }[];
  /** When it came where it is now. */
  since?: number | null;
  back?: number;
  reached?: number;
  rounds?: number;
  worked?: string[];
}

/** A card's times on a board's view of them. */
export interface CardTimes extends Times {
  card: string;
  number: number;
  title: string;
  status: string;
}

/** A length of time as a card's times say it: days and hours, hours and minutes, minutes, or under a minute. */
export function took(ms: number): string {
  if (!Number.isFinite(ms) || ms < 0) return '-';
  const minutes = Math.floor(ms / 60_000);
  if (minutes < 1) return '<1m';
  if (minutes < 60) return `${minutes}m`;
  const hours = Math.floor(minutes / 60);
  if (hours < 24) return `${hours}h ${String(minutes % 60).padStart(2, '0')}m`;
  return `${Math.floor(hours / 24)}d ${hours % 24}h`;
}

/** How long it was in each of the board's `columns` (and any other it was in after them), the one it is in counted so far to `now` where it is not done. */
export function inColumns(times: Times, columns: string[], status: string, now: number): { column: string; ms: number; here: boolean }[] {
  const spent = new Map((times.spent ?? []).map((one) => [one.column, one.ms]));
  const here = times.came !== 'done' && times.since != null ? status : null;
  const names = [...columns, ...[...spent.keys()].filter((one) => !columns.includes(one))];
  return names
    .map((column) => {
      const so = column === here && times.since != null ? Math.max(0, now - times.since) : 0;
      return { column, ms: (spent.get(column) ?? 0) + so, here: column === here };
    })
    .filter((one) => one.ms > 0 || one.here);
}

/** How long it took in all: from added to done, or so far. */
export function tookAll(times: Times, now: number): number | null {
  if (times.added == null) return null;
  return (times.came === 'done' && times.done != null ? times.done : now) - times.added;
}

const times = (count: number, once: string) => (count === 1 ? once : `${count} times`);

/** What its times come to in words: added, done, how long in all, sent back, rounds, who worked it; each day as `day` says it. */
export function summary(of: Times, now: number, day: (ms: number) => string): string[] {
  if (of.came === 'unread') return ['Its history says nothing of where it was.'];
  const all = tookAll(of, now);
  const lines = [
    `${of.whole === false ? 'First moved' : 'Added'} ${of.added != null ? day(of.added) : '-'}${of.came === 'done' && of.done != null ? `, done ${day(of.done)}` : ''}${all != null ? ` · ${took(all)}${of.came === 'done' ? ' in all' : ' so far'}` : ''}`,
  ];
  const back = of.back ?? 0;
  const rounds = of.rounds ?? 0;
  const counted = [back > 0 ? `sent back ${times(back, 'once')}` : 'never sent back', rounds > 0 ? `${rounds} ${rounds === 1 ? 'round' : 'rounds'}` : '', (of.reached ?? 0) > 1 ? `done ${of.reached} times` : ''].filter(Boolean);
  lines.push(counted.join(' · '));
  if ((of.worked ?? []).length > 0) lines.push(`Worked by ${of.worked!.join(', ')}`);
  return lines;
}
