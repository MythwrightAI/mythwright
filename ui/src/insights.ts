// A project's Insights (card 864), as plain values with cases
// (`insights.test.ts`); `views/insights.tsx` draws the guide.
//
// An insight table is a table a pipeline fills from what the project's own
// scripts say happened: a build ran, a release went out. Adding one is a few
// steps: a starting point (one of the insights example's contracts, or a
// blank one), a key that says its topic and nothing else, and the one line
// a script runs. A starting point is its contract with its shaping left out
// (`[shape]`, a blueprint of the example's own that a project has not got):
// each row is then what the script says, a field at a time.

/** A starting point: what it is called, what it says, the topic its script says, and its contract (none for a blank one). */
export interface Start {
  id: string;
  title: string;
  says: string;
  topic: string;
  contract: string | null;
}

/** The starting points that ship, from `examples/insights`, and a blank one. */
export const STARTS: Omit<Start, 'contract'>[] = [
  { id: 'build-times', title: 'Build times', says: 'Each build: how long it took, and whether it passed.', topic: 'build.ran' },
  { id: 'deployments', title: 'Deployments', says: 'Each release put somewhere, and whether it came up.', topic: 'release.installed' },
  { id: 'merge-trains', title: 'Merge trains', says: 'Each batch of changes landed together, and how long it waited.', topic: 'train.landed' },
  { id: 'blank', title: 'Blank', says: 'Your own: a row each time your script says so.', topic: '' },
];

/** What a name of the reader's comes to as a table's name and a topic's first word: small letters, words joined by `-`. */
export function slugOf(name: string): string {
  return name
    .normalize('NFKD')
    .replace(/[\u0300-\u036f]/g, '')
    .toLowerCase()
    .replace(/[^a-z0-9]+/g, '-')
    .replace(/^-+|-+$/g, '');
}

/**
 * A contract with what shapes it left out (`[shape]`, which names a blueprint of the example's own), called `name`,
 * and a field that names rows of a table the project has not got (`tables`: a build's card, where it has no board)
 * left out too: a table is made only where each table it names is there.
 */
export function startedFrom(contract: string, name: string, tables: string[]): string {
  const kept: string[] = [];
  let shaping = false;
  for (const section of contract.split(/(?=^\[)/m)) {
    const names = /^kind = "records?"$/m.test(section) ? (/^of = "([^"]*)"/m.exec(section)?.[1] ?? '') : null;
    if (section.startsWith('[[fields]]') && names !== null && !tables.includes(names)) continue;
    for (const line of section.split('\n')) {
      if (/^\s*\[/.test(line)) shaping = line.trim() === '[shape]';
      if (!shaping) kept.push(line);
    }
  }
  const slug = slugOf(name);
  return kept
    .join('\n')
    .replace(/^name = .*$/m, `name = ${JSON.stringify(name)}`)
    .replace(/^fills = .*$/m, `fills = ${JSON.stringify(slug)}`)
    .replace(/\n{3,}/g, '\n\n');
}

/** A blank contract: a table called `name`, a row for each `<slug>.happened` its script says, its title what it says. */
export function blank(name: string): string {
  const slug = slugOf(name);
  return [
    `# A row for each time a script says ${slug}.happened.`,
    `name = ${JSON.stringify(name)}`,
    `fills = ${JSON.stringify(slug)}`,
    '',
    '[source]',
    'kind = "event"',
    `topic = "${slug}.happened"`,
    '',
    '[sync]',
    'when = "each"',
    'deletes = "trash"',
    'history = true',
    '',
    '[[fields]]',
    'from = "title"',
    'to = "title"',
    'kind = "text"',
    '',
  ].join('\n');
}

/** The topic a contract's script says (`[source] topic`). */
export function topicOf(contract: string): string {
  return /^\s*topic = "([^"]*)"/m.exec(contract)?.[1] ?? '';
}

/** A field of a contract, as far as an example of what a script says needs it: what it is read from, its kind and its options. */
export interface Said {
  from: string;
  kind: string;
  of: string[];
}

/** The fields a contract reads, each once, in order. */
export function fieldsOf(contract: string): Said[] {
  const said: Said[] = [];
  for (const block of contract.split(/^\[\[fields\]\]\s*$/m).slice(1)) {
    const value = (key: string) => new RegExp(`^${key} = "([^"]*)"`, 'm').exec(block)?.[1] ?? '';
    const of = /^of = \[([^\]]*)\]/m.exec(block)?.[1] ?? '';
    const from = value('from');
    if (!from || said.some((one) => one.from === from)) continue;
    said.push({ from, kind: value('kind'), of: [...of.matchAll(/"([^"]*)"/g)].map((one) => one[1]!) });
  }
  return said;
}

/** What a script might say, a few fields of the contract with a value each of its kind: its title first, then three more, a number and a choice before the rest. */
export function exampleOf(fields: Said[], today: string): Record<string, unknown> {
  const valueOf = (one: Said): unknown => {
    if (one.kind === 'number') return 42;
    if (one.kind === 'flag') return true;
    if (one.kind === 'date') return today;
    if (one.kind === 'choice') return one.of[0] ?? 'done';
    if (one.from === 'title') return 'what happened';
    return one.from === 'seconds' ? 42 : `the ${one.from.replace(/_/g, ' ')}`;
  };
  const usable = fields.filter((one) => one.kind !== 'record' && one.kind !== 'records');
  const title = usable.filter((one) => one.from === 'title');
  // A number and a choice say most of what happened (how long, whether it passed): those first, then the rest.
  const rank = (one: Said) => ['number', 'choice', 'date', 'flag'].indexOf(one.kind) >>> 0;
  const rest = usable
    .filter((one) => one.from !== 'title')
    .map((one, at) => ({ one, at }))
    .sort((a, b) => rank(a.one) - rank(b.one) || a.at - b.at)
    .slice(0, 3)
    .map(({ one }) => one);
  return Object.fromEntries([...title, ...rest].map((one) => [one.from, valueOf(one)]));
}

/** The one line a script runs, with its key in front (`tokenVar`, as the daemon names it): `…_TOKEN=… mw emit build.ran --data '{…}' --from build.sh`. */
export function lineOf(cli: string, tokenVar: string, key: string, topic: string, data: Record<string, unknown>, from: string): string {
  const said = JSON.stringify(data).replace(/'/g, "'\\''");
  return `${tokenVar}=${key} ${cli} emit ${topic} --data '${said}' --from ${from}`;
}

/** What a script that says `topic` is called in the line: its topic's first word and `.sh`. */
export const scriptOf = (topic: string): string => `${topic.split('.')[0] || 'script'}.sh`;
