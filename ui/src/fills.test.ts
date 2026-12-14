import assert from 'node:assert/strict';
import { test } from 'node:test';
import { diffOf, diffRound, fedBy, keepsWords, keptBy, keptInSync, retains, keyGuessed, midnight, once, roundWords, saidBy, shown, stepsOf, syncedWords, syncs, syncsByItself, whenOf, whenText, whenWords } from './fills.ts';
import type { Fill, Round } from './fills.ts';

const round = (more: Partial<Round>): Round => ({ run: 'r', at: 0, status: 'ok', added: 0, changed: 0, removed: 0, refused: 0, ...more });

function builds(more: Partial<Fill> = {}): Fill {
  return {
    id: 'shop-fills-1',
    name: 'Build times',
    on: true,
    runs: true,
    instance: 'in_1',
    says: '',
    version: 3,
    contract: {
      name: 'Build times',
      fills: 'build-times',
      source: { kind: 'event', topic: 'build.ran' },
      sync: { when: 'each' },
      fields: [{ from: 'a', to: 'a', kind: 'text' }, { from: 'b', to: 'b', kind: 'number' }],
      shape: { blueprint: 'insights-shaping' },
    },
    steps: {
      source: { last: 1000, today: 131, from: { who: 'Ada (with the key insights)', from: 'capped.sh', device: 'argrgic-pc' } },
      reads: { today: 131, refused: 0, none: 0 },
      shapes: { version: 3 },
      writes: { added: 129, changed: 2, removed: 0 },
    },
    failed: {},
    rounds: [],
    ...more,
  };
}

test('who said what a round was begun for is the key by its name, what it called itself and its device', () => {
  assert.equal(saidBy({ who: 'Ada (with the key insights)', from: 'capped.sh', device: 'argrgic-pc' }), 'the key insights, from capped.sh on argrgic-pc');
  assert.equal(saidBy({ who: 'Ada' }), 'Ada');
  assert.equal(saidBy({ from: 'ci', device: 'runner-1' }), 'from ci on runner-1');
  assert.equal(saidBy(null), '');
});

test('a pipeline’s four steps say where its rows came from, what was read, how they were shaped and what was written', () => {
  const steps = stepsOf(builds(), () => '2 min ago');
  assert.deepEqual(
    steps.map((one) => [one.n, one.name, one.words, one.more, one.failed]),
    [
      [1, 'Source', 'Event build.ran, said by the key insights, from capped.sh on argrgic-pc', 'Last 2 min ago · 131 today', ''],
      [2, 'Reads', '131 events', '0 values refused', ''],
      [3, 'Shapes', 'Contract v3 · 2 fields · shaped by insights-shaping', '', ''],
      [4, 'Writes', '+129 added  ~2 changed  −0 removed', '0 failed', ''],
    ],
  );
});

test('rounds whose rows are of a table not the reader’s to read are said as kept from them, never as nothing written', () => {
  const kept = builds({ steps: { ...builds().steps, writes: { added: 0, changed: 0, removed: 0, kept: 9 } } });
  assert.deepEqual([stepsOf(kept, String)[3]!.words, stepsOf(kept, String)[3]!.more], ['+0 added  ~0 changed  −0 removed', '0 failed · 9 rounds kept from you']);
});

test('a step that failed today says so in a sentence, and a contract refused is its Shapes step’s failure', () => {
  const failed = builds({ failed: { writes: { count: 2, why: '`card` is no card of the board', run: 'r9' } } });
  assert.equal(stepsOf(failed, String)[3]!.failed, '2 rounds failed today: `card` is no card of the board');
  assert.equal(stepsOf(failed, String)[3]!.more, '2 failed');
  const refused = builds({ says: 'not yet: a pipeline is filled as each event comes', steps: { ...builds().steps, source: { last: null, today: 0, from: null } } });
  const steps = stepsOf(refused, String);
  assert.equal(steps[2]!.failed, 'not yet: a pipeline is filled as each event comes');
  assert.equal(steps[0]!.more, 'Nothing heard yet · 0 today');
  assert.equal(steps[0]!.words, 'Event build.ran');
});

test('Sync now is offered only where the rows are pulled from somewhere, which an event never is, nor a file connected once', () => {
  assert.equal(syncs(builds()), false);
  assert.equal(syncs(builds({ contract: { ...builds().contract!, source: { kind: 'url' } } })), true);
  assert.equal(syncs(builds({ contract: { ...builds().contract!, source: { kind: 'file', path: 'a.csv' }, sync: { when: 'once' } } })), false);
  assert.equal(syncs(builds({ contract: { ...builds().contract!, source: { kind: 'file', path: 'a.csv' }, sync: { when: 'asked', key: 'email' } } })), true);
});

test('a file kept in sync says its file and key, its rounds and what each wrote, and plainly what a change made in its table becomes', () => {
  const file = builds({
    origin: 'connect',
    contract: { ...builds().contract!, source: { kind: 'file', path: 'data/c.csv' }, sync: { when: 'asked', key: 'email' } },
    rounds: [round({ status: 'running' }), round({ added: 1, changed: 2, rows: 4, took: 31 })],
    steps: { ...builds().steps, source: { last: 5, today: 2, from: null }, reads: { today: 2, refused: 1, none: 0 }, writes: { added: 1, changed: 2, removed: 1 } },
  });
  assert.equal(once(file), false);
  assert.equal(keptInSync(file), true);
  assert.deepEqual(
    stepsOf(file, (at) => `at ${at}`).map((one) => [one.words, one.more]),
    [
      ['File data/c.csv, kept in sync by email', 'Synced at 5 · 2 today'],
      ['4 rows', '1 value left out · took 31 ms'],
      ['Contract v3 · 2 fields', ''],
      ['+1 added  ~2 changed  −1 removed', '0 failed'],
    ],
  );
  const said = syncedWords(file);
  assert.ok(said.startsWith("Kept in sync with data/c.csv by email: its rows are the file's.") && said.includes('overwritten by the next sync'), said);
  assert.equal(roundWords(round({ added: 1, overwritten: 2, kept: 3 })), '+1 added  ~0 changed  −0 removed · 2 rows written here overwritten · 3 rows kept, as asked');
  assert.equal(roundWords(round({ came: 'declined' })), 'Declined: nothing written');
  assert.equal(keyGuessed([{ to: 'name' }, { to: 'customer_id' }]), 'customer_id');
  assert.equal(keyGuessed([{ to: 'name' }, { to: 'plan' }]), 'name');
});

test('a file connected once is drawn as where its table came from, its one round read once', () => {
  const file = builds({
    origin: 'connect',
    contract: { ...builds().contract!, source: { kind: 'file', path: 'data/c.csv' }, sync: { when: 'once' } },
    rounds: [round({ added: 3, rows: 4 })],
    steps: { ...builds().steps, source: { last: 5, today: 1, from: null }, reads: { today: 1, refused: 2, none: 0 }, writes: { added: 3, changed: 0, removed: 0 } },
  });
  assert.equal(once(file), true);
  const steps = stepsOf(file, (at) => `at ${at}`);
  assert.deepEqual(
    steps.map((one) => [one.words, one.more]),
    [
      ['File data/c.csv, connected once', 'Read at 5'],
      ['4 rows', '2 values left out'],
      ['Contract v3 · 2 fields', ''],
      ['+3 added', ''],
    ],
  );
});

test('Diff › opens the latest round that wrote something, else the latest', () => {
  assert.equal(diffRound(builds({ rounds: [round({ run: 'a', none: 'x' }), round({ run: 'b', changed: 1 })] }))?.run, 'b');
  assert.equal(diffRound(builds({ rounds: [round({ run: 'a' })] }))?.run, 'a');
  assert.equal(diffRound(builds()), null);
});

test('a table is fed by the pipelines whose contract fills it, and by no other', () => {
  const trains = builds({ name: 'Merge trains', contract: { ...builds().contract!, fills: 'merge-trains' } });
  const installs = builds({ name: 'Train installs', contract: { ...builds().contract!, fills: 'merge-trains' } });
  assert.deepEqual(fedBy([builds(), trains, installs], 'merge-trains').map((one) => one.name), ['Merge trains', 'Train installs']);
  assert.deepEqual(fedBy([builds({ contract: null })], 'build-times'), []);
});

test('a round’s diff is its rows added with their fields, changed with each field’s was and now, and removed', () => {
  const diff = diffOf({
    added: 1,
    changed: 1,
    refused: [{ field: 'result', why: '`lunch` is none of passed, failed' }],
    diff: {
      added: [{ id: 'shop-b-1', fields: { name: 'cli', cards: ['shop-1', 'shop-2'] } }],
      changed: [{ id: 'shop-b-2', fields: { seconds: { was: 201, now: 60 }, lane: { was: null, now: 'a' } } }],
      removed: [{ id: 'shop-b-3', trash: 'tr_1' }],
    },
  });
  assert.deepEqual(diff.added, [{ id: 'shop-b-1', fields: [{ name: 'name', value: 'cli' }, { name: 'cards', value: 'shop-1, shop-2' }] }]);
  assert.deepEqual(diff.changed, [{ id: 'shop-b-2', fields: [{ name: 'seconds', was: '201', now: '60' }, { name: 'lane', was: 'nothing', now: 'a' }] }]);
  assert.deepEqual(diff.removed, [{ id: 'shop-b-3', trash: 'tr_1' }]);
  assert.deepEqual(diff.refused, [{ field: 'result', why: '`lunch` is none of passed, failed' }]);
  assert.equal(diff.unkept, false);
  assert.equal(diffOf({ added: 1 }).unkept, true);
  assert.equal(diffOf({ none: 'no train of abcdef01 is kept' }).none, 'no train of abcdef01 is kept');
  assert.equal(shown(''), 'nothing');
});

test('a round in a line says what it wrote, why it wrote nothing, or why it failed', () => {
  assert.equal(roundWords(round({ added: 1, refused: 2 })), '+1 added  ~0 changed  −0 removed · 2 values refused');
  assert.equal(roundWords(round({ none: 'no train of abcdef01 is kept' })), 'Nothing written: no train of abcdef01 is kept');
  assert.equal(roundWords(round({ status: 'failed', error: 'its contract is refused' })), 'Failed: its contract is refused');
});

test('today begins at midnight where whoever looks is', () => {
  const now = new Date(2026, 11, 2, 15, 30).getTime();
  assert.equal(midnight(now), new Date(2026, 11, 2).getTime());
});

test('when a file kept in sync syncs is taken apart, put together again the same, and said in words', () => {
  const cases: [string, string, string][] = [
    ['asked', 'When you press Sync now', 'asked'],
    ['once', 'Once', 'once'],
    ['every 1h', 'Every hour', 'every'],
    ['every 30m', 'Every 30 minutes', 'every'],
    ['every 1h30m', 'Every 90 minutes', 'every'],
    ['every 2d', 'Every 2 days', 'every'],
    ['at 02:00 Europe/Zagreb', 'At 02:00', 'at'],
    ['at 02:00 UTC', 'At 02:00 (UTC)', 'at'],
    ['at mon,thu 09:30 Europe/Zagreb', 'Mondays and Thursdays at 09:30', 'at'],
    ['watch', 'When the file changes', 'watch'],
  ];
  for (const [said, words, kind] of cases) {
    const when = whenOf(said);
    assert.equal(when.kind, kind, said);
    assert.equal(whenText(when), said, said);
    assert.equal(whenWords(said, 'Europe/Zagreb'), words, said);
  }
  assert.deepEqual(whenOf('at 02:00 UTC'), { kind: 'at', every: '', at: '02:00', zone: 'UTC', days: '' });
});

test('a file synced by itself says so in plain words, and a round it began says what began it and that it was late', () => {
  const file = (when: string) => builds({ origin: 'connect', contract: { name: 'Clients', fills: 'clients', source: { kind: 'file', path: 'data/c.csv' }, sync: { when, key: 'email' }, fields: [] } });
  assert.deepEqual(['asked', 'every 1h', 'at 02:00 UTC', 'watch', 'once'].map((when) => syncsByItself(file(when))), [false, true, true, true, false]);
  assert.ok(syncedWords(file('every 1h')).endsWith('It is synced every hour, as well as each Sync now.'));
  assert.ok(!syncedWords(file('asked')).includes('as well as'));
  assert.equal(roundWords(round({ came: 'synced', added: 1, began: 'every', late: 'It was due while the factory was stopped.' })), 'On its timer, late · +1 added  ~0 changed  −0 removed');
  assert.equal(roundWords(round({ came: 'same', none: 'the file is as it was', began: 'watch' })), 'As the file changed · Nothing written: the file is as it was');
  assert.equal(roundWords(round({ came: 'synced', added: 1, began: 'asked' })), '+1 added  ~0 changed  −0 removed');
});

/** A pipeline that keeps Build times to its last 30 days, each night (card 887). */
function samples(more: Partial<Fill> = {}): Fill {
  const retain = { table: 'build-times', days: 30, field: 'date', when: 'at 03:00 UTC', deletes: 'trash' };
  return builds({
    name: 'Samples',
    origin: 'retain',
    contract: { name: 'Samples', fills: 'build-times', source: { kind: '' }, sync: { when: 'each' }, fields: [], retain },
    steps: { source: { last: 1000, today: 1, from: null }, reads: { today: 1, refused: 0, none: 0 }, shapes: { version: 1 }, writes: { added: 0, changed: 0, removed: 1200, kept: 0 } },
    ...more,
  });
}

test('a table kept to its last days says its timer, its rounds, what it keeps and what it removed, as its four steps', () => {
  const steps = stepsOf(samples(), () => '2 min ago');
  assert.deepEqual(
    steps.map((one) => [one.name, one.words, one.more]),
    [
      ['Source', 'At 03:00 (UTC)', 'Kept 2 min ago · 1 today'],
      ['Reads', '1 round today', 'Rows past 30 days, by date'],
      ['Shapes', 'Contract v3 · keeps the last 30 days', 'The rest to the Trash'],
      ['Writes', '−1200 removed', '0 failed'],
    ],
  );
  assert.equal(keepsWords(samples().contract!.retain!), 'Keeps its last 30 days by date, the rest to the Trash');
});

test('a table kept to its last days is kept by its retention and fed by its filling pipeline alone, and offers no Sync now', () => {
  const both = [builds(), samples()];
  assert.deepEqual(fedBy(both, 'build-times').map((one) => one.name), ['Build times']);
  assert.deepEqual(keptBy(both, 'build-times').map((one) => one.name), ['Samples']);
  assert.ok(retains(samples()) && !retains(builds()));
  assert.equal(syncs(samples()), false);
  assert.equal(roundWords(round({ removed: 1200, windows: 2, began: 'at' })), 'At its time of day · −1200 removed in 2 windows');
  assert.equal(roundWords(round({ removed: 0, windows: 0, began: 'every' })), 'On its timer · −0 removed');
});
