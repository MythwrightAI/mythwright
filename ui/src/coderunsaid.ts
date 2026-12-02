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
  /** How its hidden tests went, where it was run with some (`ran::tested::Tested`). */
  tests?: Tested;
}

/** How a block's hidden tests went: how many passed of how many, and what each that failed said (never its source). */
export interface Tested {
  name: string;
  passed: number;
  total: number;
  failed: string[];
}

/** A page's hidden tests of one name, as whoever may change the page reads them. */
export interface HiddenTests {
  name: string;
  tests: string;
  who: string;
  at: number;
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

/** The hidden tests a block's fence names (`python tests=rate`), as the daemon reads them (`ran::tested::named_in`); nothing where it names none. */
export function testsOf(params: unknown): string | null {
  if (typeof params !== 'string') return null;
  const named = params.trim().split(/\s+/).slice(1).find((word) => word.startsWith('tests='));
  const name = named?.slice('tests='.length) ?? '';
  return /^[A-Za-z0-9_-]{1,64}$/.test(name) ? name : null;
}

/** How a run's hidden tests went, in a few words. */
export function testsSaid(tested: Tested): string {
  if (tested.total === 1 && tested.passed <= 1) return tested.passed === 1 ? 'The hidden tests passed' : 'The hidden tests failed';
  return tested.passed === tested.total ? `All ${tested.total} hidden tests passed` : `${tested.passed} of ${tested.total} hidden tests passed`;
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

