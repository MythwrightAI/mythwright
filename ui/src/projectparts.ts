// A project's parts as pages (card 905, B3), as the daemon has them
// (`typed::parts`), held to one table of cases (`partcases.json`):
// which of a project's tables is given a row of the topics table to stand
// in its tree, by what key, and the one word that row is called by. No row
// holds a part's name: a part's row says only its kind (`home`) and is
// called by that kind's word.

/** As much of a table as which part it is depends on. */
export interface PartTable {
  name: string;
  store: string;
  model?: string | null;
  beside?: string | null;
  private?: boolean;
}

/** One part of a project: its kind, and its key. */
export type Part = [kind: string, key: string];

/** The kinds every project has a row of, whatever tables it has. */
export const FIXED: readonly string[] = ['design', 'environments', 'pipelines', 'insights', 'blueprints', 'git', 'repo', 'root'];

/** The models of a project's settings that are tables. */
const SETTINGS: readonly string[] = ['page-visuals', 'command-wall', 'automation', 'fill'];

/** The table `one` sits beside, of `all`: none where it names none that is there, or the chain comes round. */
function sitsBeside(one: PartTable, all: readonly PartTable[]): string | null {
  const beside = (table: PartTable) => all.find((other) => other.name === table.beside && other.name !== table.name);
  const first = beside(one);
  if (!first) return null;
  const passed = new Set([one.name]);
  for (let at: PartTable | undefined = first; at; at = beside(at)) {
    if (passed.has(at.name)) return null;
    passed.add(at.name);
  }
  return first.name;
}

/** The part `one` is, read among every table of its project, or none. */
export function partOf(one: PartTable, all: readonly PartTable[]): Part | null {
  if (one.private || one.store === 'documents') return null;
  if (one.name === 'board') return ['board', 'board'];
  if (one.store === 'mockups') return ['mockups', `mockups:${one.name}`];
  if (SETTINGS.includes(one.model ?? '') || sitsBeside(one, all) !== null) return null;
  return ['table', `table:${one.name}`];
}

/** Every part of a project with these tables, in the order of their keys, then of their kinds. */
export function partsOf(tables: readonly PartTable[]): Part[] {
  const listed = tables.flatMap((one): Part[] => {
    const part = partOf(one, tables);
    return part ? [part] : [];
  });
  const parts = [...listed, ...FIXED.map((kind): Part => [kind, kind])];
  const seen = new Set<string>();
  return parts
    .filter(([kind, key]) => !seen.has(`${kind} ${key}`) && seen.add(`${kind} ${key}`))
    .sort((a, b) => (a[0] < b[0] ? -1 : a[0] > b[0] ? 1 : a[1] < b[1] ? -1 : a[1] > b[1] ? 1 : 0));
}

const WORDS: Record<string, string> = {
  table: 'Table',
  mockups: 'Mockups',
  board: 'Board',
  design: 'Design',
  environments: 'Environments',
  pipelines: 'Pipelines',
  insights: 'Insights',
  blueprints: 'Blueprints',
  git: 'Git',
  repo: 'Repo',
  root: 'Home',
};

/** The word a part's row of the kind `kind` is called by, or none for a kind there is not. */
export const partWord = (kind: string): string | null => WORDS[kind] ?? null;

/** Whether a row of the topics table is a part's row: it says its kind (`home`). */
export const isPartRow = (data: { home?: unknown } | null | undefined): boolean => typeof data?.home === 'string' && data.home !== '';
