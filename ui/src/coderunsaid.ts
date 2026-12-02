// What running a page's blocks of code says, as plain values: a runner, a run and how it went as the daemon hands
// them (`ran`), the language a block names, and how a run ended in a few words. `coderun.ts` reads and follows them.

/** A language's runner, as the daemon says it stands here. */
export interface CodeRunner {
  name: string;
  languages: string[];
  gpu: boolean;
  tool: string;
  ready: boolean;
  why: string | null;
}

/** Whether running blocks is on, and how. */
export interface CodeStatus {
  package: string;
  runners: CodeRunner[];
  wall: { held: boolean; why?: string };
  gpu: string | null;
  allowed: { open: boolean; gpu: boolean };
  may: boolean;
}

/** How a run went (`ran::Outcome`). */
export interface Outcome {
  runner: string;
  stage: 'build' | 'run';
  output: string;
  errors: string;
  exit: number | null;
  signal: number | null;
  ms: number;
  built_ms: number | null;
  stopped: string | null;
  cut: boolean;
  walled: boolean;
  gpu: string | null;
}

/** A block's last run, as its page keeps it. */
export interface BlockRun {
  page: string;
  block: number;
  by: string;
  who: string;
  at: number;
  language: string;
  code: string;
  outcome: Outcome;
}

/** What the daemon answers a run: the run, or what is to be asked first, in which case nothing ran. */
export type RunAnswer = { run: BlockRun } | { asks: 'open' | 'gpu' | 'theirs'; said: string };

/** The language a block names, as its fence says it (its first word), in small letters. */
export function languageOf(params: unknown): string {
  return typeof params === 'string' ? (params.trim().split(/\s+/)[0] ?? '').toLowerCase() : '';
}

/** The runner of a block in `language` where running blocks is on and one runs it. */
export function runnerOf(status: CodeStatus | null, language: string): CodeRunner | null {
  if (!status || !language) return null;
  return status.runners.find((runner) => runner.languages.includes(language.toLowerCase())) ?? null;
}

/** How a run ended, in a few words: its code, the signal that ended it, and how long it took. */
export function endedSaid(outcome: Outcome): string {
  const ended = outcome.exit !== null ? `Exit code ${outcome.exit}` : outcome.signal !== null ? `Ended by signal ${outcome.signal}` : 'Ended';
  const took = outcome.ms < 1000 ? `${outcome.ms} ms` : `${(outcome.ms / 1000).toFixed(outcome.ms < 10_000 ? 2 : 1)} s`;
  const built = outcome.built_ms !== null && outcome.stage === 'run' ? `, built in ${outcome.built_ms < 1000 ? `${outcome.built_ms} ms` : `${(outcome.built_ms / 1000).toFixed(1)} s`}` : '';
  return outcome.stage === 'build' ? `Did not build (${took})` : `${ended} · ${took}${built}`;
}

