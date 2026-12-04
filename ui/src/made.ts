// What a step of a run made, as the Made column of a run's page says it
// (`steprows.ts`, `views/pipelinerun.tsx`): from what the daemon handed
// with the run (each step's `output` and `error`) and nothing else.
//
// A step whose output is a row of a table (`record.add`, `record.update`,
// `record.keep`, anything that hands back the row it wrote) made that
// row: added where the row was made once the step began, changed where it
// was written then, else only named. Of any other output, what it holds
// in a line, each part by its name, nothing said of what is empty. A call
// is said by what the blueprint it called answered. Nothing here knows
// one action from another: only what the output is.
//
// Functions of plain values, with their cases in `made.test.ts`.

import { hasContent } from './util.ts';

/** A row a step wrote or named, as its output says it. */
export interface MadeRow {
  id: string;
  project: string;
  /** The table it is a row of, by its name. */
  collection: string;
  /** What the step did to it: made it, wrote it, or only named it. */
  did: 'added' | 'changed' | 'named';
}

/** What a step made, as its row says it. */
export interface Made {
  /** In a line: what the cell says, and what it is sorted, filtered and searched by. */
  words: string;
  /** The row it wrote or named, where its output is one. */
  row: MadeRow | null;
  /** It is why the step failed. */
  failed: boolean;
  /** There is more of it than the line: the whole is shown in the step's row once it is opened. */
  more: boolean;
}

/** No more of it than this is said in a line. */
export const MOST = 140;

const cut = (text: string) => (text.length > MOST ? `${text.slice(0, MOST - 1)}…` : text);

/** Whether `value` is a row as the daemon hands one back: its id, project, table and fields, and when it was made and written. */
export function rowOf(value: unknown, began: number): MadeRow | null {
  if (typeof value !== 'object' || value === null || Array.isArray(value)) return null;
  const one = value as Record<string, unknown>;
  const words = (name: string) => (typeof one[name] === 'string' && one[name] !== '' ? (one[name] as string) : null);
  const [id, project, collection] = [words('id'), words('project'), words('collection')];
  if (!id || !project || !collection) return null;
  if (typeof one.data !== 'object' || one.data === null || typeof one.created !== 'number') return null;
  const written = typeof one.updated === 'number' ? one.updated : one.created;
  const did = one.created >= began ? 'added' : written >= began ? 'changed' : 'named';
  return { id, project, collection, did };
}

/** What is said of a row a step made: `Added row shop-builds-4`. */
export function rowSaid(row: MadeRow): string {
  return `${row.did === 'added' ? 'Added row' : row.did === 'changed' ? 'Changed row' : 'Row'} ${row.id}`;
}

/** One value in a few words: words as their first line, a list or a mapping of plain values whole, anything deeper by how much of it there is. */
function word(value: unknown, depth: number): string {
  if (value === null || value === undefined) return '';
  if (typeof value === 'string') {
    const lines = value.split('\n').filter((line) => line.trim() !== '');
    return lines.length > 1 ? `${lines[0]!.trim()} …` : (lines[0] ?? '').trim();
  }
  if (typeof value !== 'object') return String(value);
  const plain = (one: unknown) => one === null || typeof one !== 'object';
  if (Array.isArray(value)) {
    if (value.length === 0) return '';
    if (value.every(plain) && depth < 2) return value.map((one) => word(one, depth + 1)).join(', ');
    return value.length === 1 ? '1 thing' : `${value.length} things`;
  }
  const entries = Object.entries(value as Record<string, unknown>).filter(([, one]) => hasContent(one));
  if (entries.length === 0) return '';
  if (depth >= 2 || (depth === 1 && !entries.every(([, one]) => plain(one)))) return entries.length === 1 ? `${entries[0]![0]}: …` : `${entries.length} things`;
  const said = entries.map(([name, one]) => `${name}: ${word(one, depth + 1)}`);
  return depth === 0 ? said.join('; ') : `(${said.join(', ')})`;
}

/** What an output holds, in a line: each part by its name, a mapping of plain values whole in brackets, nothing of what is empty. */
export function outputSaid(output: unknown): string {
  // An output that is one mapping of plain values beside nothing else is said as that mapping, without its brackets: the shaped fields.
  if (typeof output === 'object' && output !== null && !Array.isArray(output)) {
    const entries = Object.entries(output as Record<string, unknown>).filter(([, one]) => hasContent(one));
    if (entries.length === 1 && typeof entries[0]![1] === 'object' && !Array.isArray(entries[0]![1])) {
      const inner = word(entries[0]![1], 1);
      if (inner.startsWith('(')) return `${entries[0]![0]}: ${inner.slice(1, -1)}`;
    }
  }
  return word(output, 0);
}

/** Whether `outputSaid` says all of a value at this depth, as `word` says it: nothing cut short by how much of it there is, and no word of more than one line. */
function saidWhole(value: unknown, depth: number): boolean {
  if (value === null || value === undefined) return true;
  if (typeof value === 'string') return value.split('\n').filter((line) => line.trim() !== '').length <= 1;
  if (typeof value !== 'object') return true;
  const plain = (one: unknown) => one === null || typeof one !== 'object';
  if (Array.isArray(value)) return value.length === 0 || (value.every(plain) && depth < 2 && value.every((one) => saidWhole(one, depth + 1)));
  const entries = Object.values(value as Record<string, unknown>).filter(hasContent);
  if (entries.length === 0) return true;
  if (depth >= 2 || (depth === 1 && !entries.every(plain))) return false;
  return entries.every((one) => saidWhole(one, depth + 1));
}

/**
 * What a step made, from how it stands, what it gave and why it failed:
 * why, where it failed; the row, where it gave one; what the blueprint it
 * called answered, for a call (`instance` is the one it started, said by
 * the call's row itself); else what it gave, in a line.
 */
export function madeOf(step: { status: string; started: number; output: unknown; error: string | null; tolerated?: boolean }, call = false): Made {
  if (step.error) {
    const first = step.error.split('\n')[0] ?? step.error;
    return { words: cut(step.tolerated ? `Let fail: ${first}` : first), row: null, failed: true, more: first !== step.error || first.length > MOST };
  }
  const row = rowOf(step.output, step.started);
  if (row) return { words: rowSaid(row), row, failed: false, more: true };
  let output = step.output;
  if (call && typeof output === 'object' && output !== null && !Array.isArray(output)) {
    const { instance: _started, ...answered } = output as Record<string, unknown>;
    output = answered;
    if (!hasContent(answered)) return { words: step.status === 'ok' ? 'Answered nothing' : '', row: null, failed: false, more: false };
  }
  if (!hasContent(output)) return { words: '', row: null, failed: false, more: false };
  const said = outputSaid(output);
  return { words: cut(said), row: null, failed: false, more: said.length > MOST || !saidWhole(output, 0) };
}

/** The rows a run's steps wrote, each once, in the order they were written: what its head names. Rows only named are not. */
export function rowsWritten(made: readonly Made[]): MadeRow[] {
  const seen = new Map<string, MadeRow>();
  for (const one of made) if (one.row && one.row.did !== 'named' && !seen.has(one.row.id)) seen.set(one.row.id, one.row);
  return [...seen.values()];
}

/**
 * The whole of what a step gave, as its opened row shows it: each part on a line of its own by its name, words of
 * several lines as they are written (a command's output read as it printed it), anything else as JSON.
 */
export function outputWhole(output: unknown): string {
  if (typeof output === 'string') return output;
  if (typeof output !== 'object' || output === null || Array.isArray(output)) return JSON.stringify(output, null, 2);
  return Object.entries(output as Record<string, unknown>)
    .map(([name, one]) => {
      if (typeof one === 'string') return one.includes('\n') ? `${name}:\n${one.replace(/\n$/, '').replace(/^/gm, '  ')}` : `${name}: ${one}`;
      if (one === null || typeof one !== 'object') return `${name}: ${String(one)}`;
      return `${name}: ${JSON.stringify(one, null, 2).replace(/\n/g, '\n  ')}`;
    })
    .join('\n');
}
