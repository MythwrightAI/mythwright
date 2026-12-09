import assert from 'node:assert/strict';
import { test } from 'node:test';
import { MOST_BANDS, UNGROUPED, bandCalled, bands, bandsFollow, columnName, drawnBands, groupable, holding, holds, noneCalled, ordered, shown, standing } from './ordered.ts';
import type { Waits } from './ordered.ts';
import { goes, layouts, offered } from './table.ts';
import type { Field, Named, Row, View } from './table.ts';

const waits = (id: string, after: string[] = [], done = false): Waits => ({ id, after, done });
const field = (name: string, kind: string, of: string[] = []): Field => ({ name, kind, of, required: false });
const row = (number: number, data: Record<string, unknown>, id = `r-${number}`): Row => ({ id, number, data, position: number, created: 0, updated: 0 });

// What a table comes to, by what its records wait on: each case a table, the columns it stands in, and what is said beside.
const CASES: { of: string; rows: Waits[]; columns: string[][]; done?: string[]; ring?: string[]; turning?: string[]; missing?: Record<string, string[]> }[] = [
  { of: 'nothing', rows: [], columns: [] },
  { of: 'none waiting: all side by side', rows: [waits('a'), waits('b'), waits('c')], columns: [['a', 'b', 'c']] },
  { of: 'a chain: one a column', rows: [waits('c', ['b']), waits('a'), waits('b', ['a'])], columns: [['a'], ['b'], ['c']] },
  { of: 'a diamond: the two in the middle side by side', rows: [waits('a'), waits('b', ['a']), waits('c', ['a']), waits('d', ['b', 'c'])], columns: [['a'], ['b', 'c'], ['d']] },
  { of: 'two apart: each chain from the first column', rows: [waits('a'), waits('b', ['a']), waits('x'), waits('y', ['x'])], columns: [['a', 'x'], ['b', 'y']] },
  { of: 'one that waits on two of different depth stands after the deeper', rows: [waits('a'), waits('b', ['a']), waits('c', ['a', 'b'])], columns: [['a'], ['b'], ['c']] },
  { of: 'one waiting on something gone is placed by the rest, and says so', rows: [waits('a'), waits('b', ['a', 'z']), waits('c', ['q'])], columns: [['a', 'c'], ['b']], missing: { b: ['z'], c: ['q'] } },
  { of: 'something done in the middle holds nothing up', rows: [waits('a', [], true), waits('b', ['a']), waits('c', ['b'])], columns: [['b'], ['c']], done: ['a'] },
  { of: 'what is done is done, whatever it waits on', rows: [waits('a'), waits('b', ['a'], true), waits('c', ['b', 'a'])], columns: [['a'], ['c']], done: ['b'] },
  { of: 'everything done', rows: [waits('a', [], true), waits('b', ['a'], true)], columns: [], done: ['a', 'b'] },
  { of: 'a ring of two', rows: [waits('a', ['b']), waits('b', ['a']), waits('c')], columns: [['c']], ring: ['a', 'b'], turning: ['a', 'b'] },
  { of: 'one that waits on itself', rows: [waits('a', ['a']), waits('b')], columns: [['b']], ring: ['a'], turning: ['a'] },
  { of: 'a ring of three, and one behind it that is in none', rows: [waits('a', ['c']), waits('b', ['a']), waits('c', ['b']), waits('d', ['c']), waits('e')], columns: [['e']], ring: ['a', 'b', 'c', 'd'], turning: ['a', 'b', 'c'] },
  { of: 'a ring one of which is done is no ring', rows: [waits('a', ['b'], true), waits('b', ['a'])], columns: [['b']], done: ['a'] },
  { of: 'the same one named twice is waited on once', rows: [waits('a'), waits('b', ['a', 'a'])], columns: [['a'], ['b']] },
];

for (const one of CASES) {
  test(`records by what comes first: ${one.of}`, () => {
    const found = ordered(one.rows);
    assert.deepEqual(found.columns, one.columns);
    assert.deepEqual(found.done, one.done ?? []);
    assert.deepEqual(found.ring, one.ring ?? []);
    assert.deepEqual(found.turning, one.turning ?? []);
    for (const row of one.rows) assert.deepEqual(found.missing[row.id], one.missing?.[row.id] ?? [], `what ${row.id} waits on that is not there`);
    // Every record is somewhere, once.
    assert.deepEqual([...found.done, ...found.columns.flat(), ...found.ring].sort(), one.rows.map((row) => row.id).sort());
    // And nothing stands beside, or before, what it still waits on.
    const at = new Map(found.columns.flatMap((ids, nth) => ids.map((id): [string, number] => [id, nth])));
    for (const [id, nth] of at) for (const before of found.after[id]!) assert.ok(found.done.includes(before) || (at.get(before) ?? Infinity) < nth, `${id} after ${before}`);
  });
}

test('what a record waits on and what waits on it are each said, done or not', () => {
  const found = ordered([waits('a', [], true), waits('b', ['a']), waits('c', ['a', 'b'])]);
  assert.deepEqual(found.after, { a: [], b: ['a'], c: ['a', 'b'] });
  assert.deepEqual(found.before, { a: ['b', 'c'], b: ['c'], c: [] });
});

test('a thousand in a chain are put in order without going round for ever', () => {
  const chain = Array.from({ length: 1000 }, (_, nth) => waits(`n${nth}`, nth === 0 ? [] : [`n${nth - 1}`]));
  assert.equal(ordered(chain).columns.length, 1000);
});

test('a record is done at the last of what can be chosen, and begun anywhere past the first', () => {
  const status = field('status', 'choice', ['backlog', 'ready', 'doing', 'done']);
  assert.deepEqual(standing(status, 'backlog'), { done: false, begun: false, at: 'backlog' });
  assert.deepEqual(standing(status, 'ready'), { done: false, begun: true, at: 'ready' });
  assert.deepEqual(standing(status, 'doing'), { done: false, begun: true, at: 'doing' });
  assert.deepEqual(standing(status, 'done'), { done: true, begun: false, at: 'done' });
  assert.deepEqual(standing(status, null), { done: false, begun: false, at: '' });
  assert.deepEqual(standing(status, 'elsewhere'), { done: false, begun: false, at: 'elsewhere' });
  assert.equal(standing(undefined, 'done').done, false, 'a table with no such choice has nothing that is done');
  assert.equal(standing(field('only', 'choice', ['one']), 'one').done, false, 'a choice of one thing says nothing of being done');
});

test('columns are headed by their place', () => {
  assert.deepEqual([0, 1, 2, 3, 4].map(columnName), ['Can begin now', 'Then', 'After that', 'Step 4', 'Step 5']);
});

const features: Named = {
  features: {
    fields: [field('title', 'text')],
    rows: [row(1, { title: 'Checkout' }, 'shop-features-1'), row(2, { title: 'Search' }, 'shop-features-2')],
  },
};

test('records are gathered by the record a field names, called what that one is, with those that name nothing last', () => {
  const part = field('part_of', 'record', ['features']);
  const rows = [row(1, { part_of: 'shop-features-2' }), row(2, {}), row(3, { part_of: 'shop-features-1' }), row(4, { part_of: 'shop-features-2' }), row(5, { part_of: '' }), row(6, { part_of: 'shop-features-9' })];
  assert.deepEqual(
    bands(rows, part, features).map((band) => [band.name, band.gone, band.rows.map((one) => one.id)]),
    [
      ['Checkout', false, ['r-3']],
      ['Search', false, ['r-1', 'r-4']],
      ['shop-features-9', true, ['r-6']],
      [UNGROUPED, false, ['r-2', 'r-5']],
    ],
  );
});

test('a text that is the id of a record somebody looked up is called what that one is, and any other what it says', () => {
  const part = field('part_of', 'text');
  const rows = [row(1, { part_of: 'shop-features-2' }), row(2, { part_of: 'loose words' }), row(3, { part_of: 'shop-features-2' })];
  assert.deepEqual(
    bands(rows, part, {}, { 'shop-features-2': 'Search' }).map((band) => [band.key, band.name, band.rows.length]),
    [
      ['loose words', 'loose words', 1],
      ['shop-features-2', 'Search', 2],
    ],
  );
  assert.deepEqual(bands([], part, {}), [], 'nothing to gather is no band at all');
  // Those that say nothing in words are No and the column, as Notion says it (card 1094).
  assert.deepEqual(bands([row(1, {})], part, {}).map((band) => band.name), ['No Part of']);
});

test('a choice comes in the order of what can be chosen, and who by their name', () => {
  const size = field('size', 'choice', ['small', 'large']);
  const sized = [row(1, { size: 'large' }), row(2, { size: 'small' }), row(3, { size: 'odd' })];
  assert.deepEqual(bands(sized, size, {}).map((band) => band.name), ['small', 'large', 'odd']);
  const who = field('assignee', 'actor');
  assert.deepEqual(bands([row(1, { assignee: 'agent:worker-1' }), row(2, { assignee: 'user:ada' })], who, {}).map((band) => band.name), ['worker-1', 'ada']);
});

const card = [field('after', 'list'), field('assignee', 'actor'), field('labels', 'list'), field('part_of', 'record', ['features']), field('status', 'choice', ['backlog', 'doing', 'done']), field('title', 'text'), field('size', 'choice', ['s', 'l'])];

test('a view is offered to be gathered by what names a record of another table, a choice its columns do not come from, or who', () => {
  assert.deepEqual(groupable(card, 'board', 'status').map((one) => one.name), ['assignee', 'part_of', 'size']);
  assert.deepEqual(groupable([field('title', 'text'), field('parent', 'record', ['notes'])], 'notes', null), [], 'a table that names itself has nothing to be gathered by');
  assert.deepEqual(groupable(card, 'board', 'status', 'title').map((one) => one.name), ['assignee', 'part_of', 'title', 'size'], 'and what it is gathered by now, whatever kind that is');
  // Any text but the title is offered, each of its words a band (card 1094); the title where two records share it.
  const kept = [...card, field('piece', 'text'), { ...field('note', 'text'), hidden: true }];
  const shared = [row(1, { title: 'One', piece: 'f-1', note: 'x' }), row(2, { title: 'Two', piece: 'f-1', note: 'x' }), row(3, { title: 'Two', piece: '' }), row(4, { piece: '' })];
  assert.deepEqual(groupable(kept, 'board', 'status', null, shared).map((one) => one.name), ['assignee', 'part_of', 'title', 'size', 'piece'], 'two called alike share their title; what is left out of a view is not offered');
  assert.deepEqual(groupable(kept, 'board', 'status', null, shared.slice(0, 1)).map((one) => one.name), ['assignee', 'part_of', 'size', 'piece']);
  assert.deepEqual(groupable(kept, 'board', 'status').map((one) => one.name), ['assignee', 'part_of', 'size', 'piece'], 'with no rows in hand, as a table read a window at a time has none');
});

test("a board is gathered by the card its cards are part of, where two cards share one", () => {
  const fields = [field('kind', 'record', ['kinds']), field('part_of', 'record', ['board']), field('status', 'choice', ['backlog', 'done']), field('title', 'text')];
  const cards = [row(1, { title: 'Cart', kind: 'shop-kinds-1' }, 'shop-1'), row(2, { title: 'Model', kind: 'shop-kinds-2', part_of: 'shop-1' }, 'shop-2'), row(3, { title: 'Page', kind: 'shop-kinds-2', part_of: 'shop-1' }, 'shop-3')];
  assert.deepEqual(groupable(fields, 'board', 'status', null, cards).map((one) => one.name), ['kind', 'part_of']);
  assert.deepEqual(groupable(fields, 'board', 'status', null, cards.slice(0, 2)).map((one) => one.name), ['kind'], 'no two of these are part of one card');
  // The swimlanes are a band for each parent, called by its title, and those that are part of nothing.
  const named: Named = { board: { fields, rows: cards } };
  assert.deepEqual(bands(cards, fields[1]!, named).map((band) => [band.name, band.rows.map((one) => one.id)]), [['Cart', ['shop-2', 'shop-3']], [UNGROUPED, ['shop-1']]]);
});

test('an order is offered where a field names records, or a view of the table already is one', () => {
  const kinds = (fields: Field[], views?: { kind: string }[]) => layouts(fields, views, true).map((one) => one.kind);
  assert.ok(!kinds(card, []).includes('order'));
  assert.ok(kinds(card, [{ kind: 'board' }, { kind: 'order' }]).includes('order'));
  assert.deepEqual(kinds(card, [{ kind: 'order' }]), ['table', 'board', 'list', 'gallery', 'calendar', 'chart', 'graph', 'study', 'order'], 'offered last');
  assert.ok(kinds([field('title', 'text'), field('before', 'records', ['steps'])]).includes('order'));
});

test('an order is not offered for now, as a view or as a way to lay one out, unless the browser was told so', () => {
  const views = [{ kind: 'board' }, { kind: 'order' }, { kind: 'table' }];
  // With nothing said (and where there is no browser to have been told), it is not.
  assert.deepEqual(offered(views).map((one) => one.kind), ['board', 'table']);
  assert.deepEqual(offered(views, true), views, 'told so, every view is offered as it was');
  assert.deepEqual(offered([{ kind: 'order' }]), [], 'a table whose one view is an order is shown as one with none');
  assert.ok(!layouts(card, views).map((one) => one.kind).includes('order'));
  assert.ok(!layouts([field('title', 'text'), field('before', 'records', ['steps'])]).map((one) => one.kind).includes('order'));
});

test('what a view is saved with goes with it where its kind still has a use for it', () => {
  const view = (kind: string, more: Partial<View> = {}): View => ({ name: 'v', kind, by: null, ...more });
  const order = view('order', { by: 'after', done: 'status', group: 'part_of' });
  // Nothing was said of its columns, so nothing of them goes anywhere.
  const columns = { filter: null, sorts: null, sort: null, stamps: null, columns: null, freezes: null, figures: null, widths: null, chart: null, colours: null };
  assert.deepEqual(goes('order', card, order), { by: 'after', group: 'part_of', done: 'status', only: null, ...columns });
  // Laid out as a board it keeps its bands, and goes by a choice; as a table or a list its rows are gathered by the
  // same. A table, a list and a gallery go by nothing, and keep what it went by for when it is laid out so again.
  assert.deepEqual(goes('board', card, order), { by: 'status', group: 'part_of', done: null, only: null, ...columns });
  assert.deepEqual(goes('table', card, order), { by: 'after', group: 'part_of', done: null, only: null, ...columns });
  assert.deepEqual(goes('list', card, order), { by: 'after', group: 'part_of', done: null, only: null, ...columns });
  assert.deepEqual(goes('gallery', card, order), { by: 'after', group: null, done: null, only: null, ...columns });
  // So a board laid out as a table and back goes by the choice it went by, and not the first there is.
  const byPriority = [...card, field('priority', 'choice')].sort((a, b) => (a.name === 'priority' ? -1 : b.name === 'priority' ? 1 : 0));
  const tabled = goes('table', byPriority, view('board', { by: 'status' }));
  assert.equal(goes('board', byPriority, view('table', { by: tabled.by })).by, 'status');
  // A table made an order takes what another order of the table goes by.
  assert.deepEqual(goes('order', card, view('table'), [view('board', { by: 'status' }), order]), { by: 'after', group: null, done: 'status', only: null, ...columns });
  // What names a field that is gone, or of another kind, is not carried.
  assert.deepEqual(goes('order', card, view('order', { by: 'title', done: 'labels', group: 'nowhere' })), { by: null, group: null, done: null, only: null, ...columns });
});

// A board whose cards are marked with labels: one holds two, some hold none.
const labels = field('labels', 'list');
const marked = [
  row(1, { title: 'Floor', labels: ['landed'], status: 'done' }),
  row(2, { title: 'Shelves', labels: ['before-preview', 'in-progress'], status: 'doing' }),
  row(3, { title: 'Doors', labels: ['before-preview'], status: 'backlog' }),
  row(4, { title: 'Lights', labels: [], status: 'backlog' }),
  row(5, { title: 'Signs', status: 'backlog' }),
];
const ids = (rows: Row[]) => rows.map((one) => one.id);

test('a record holds the one thing a field of one says, each of what a field of several holds, and nothing where it says nothing', () => {
  assert.deepEqual(holds(marked[1]!, labels), ['before-preview', 'in-progress']);
  assert.deepEqual(holds(marked[3]!, labels), []);
  assert.deepEqual(holds(marked[4]!, labels), []);
  assert.deepEqual(holds(row(9, { labels: ['a', ' a ', '', 'b'] }), labels), ['a', 'b'], 'each thing once, and no empty one');
  assert.deepEqual(holds(marked[0]!, field('status', 'choice', ['backlog', 'doing', 'done'])), ['done']);
  assert.deepEqual(holds(row(9, { spans: ['y-1', 'y-2'] }), field('spans', 'records', ['years'])), ['y-1', 'y-2']);
});

test('records are gathered by what a list holds: a band for each thing, by name, one that holds two in both, and those that hold none last', () => {
  assert.deepEqual(
    bands(marked, labels, {}).map((band) => [band.name, ids(band.rows)]),
    [
      ['before-preview', ['r-2', 'r-3']],
      ['in-progress', ['r-2']],
      ['landed', ['r-1']],
      [UNGROUPED, ['r-4', 'r-5']],
    ],
  );
  // The bands stay where they were whichever record comes first.
  assert.deepEqual(bands([...marked].reverse(), labels, {}).map((band) => band.name), ['before-preview', 'in-progress', 'landed', UNGROUPED]);
  // Several records named are called what each is, and one that is gone says so.
  const spans = field('spans', 'records', ['features']);
  const spanning = [row(1, { spans: ['shop-features-2', 'shop-features-1'] }), row(2, { spans: ['shop-features-9'] })];
  assert.deepEqual(
    bands(spanning, spans, features).map((band) => [band.name, band.gone, ids(band.rows)]),
    [
      ['Checkout', false, ['r-1']],
      ['Search', false, ['r-1']],
      ['shop-features-9', true, ['r-2']],
    ],
  );
});

test('a list is offered to gather by where two records share a thing of it', () => {
  const fields = [field('title', 'text'), labels, field('after', 'list'), { ...field('again', 'list'), hidden: true }];
  assert.deepEqual(groupable(fields, 'board', null, null, marked).map((one) => one.name), ['labels']);
  assert.deepEqual(groupable(fields, 'board', null, null, marked.slice(0, 2)).map((one) => one.name), [], 'no two of these share a label');
});

// What a view held to something shows: each case what it is held to, and the records left.
const status = field('status', 'choice', ['backlog', 'doing', 'done']);
const table = [field('title', 'text'), labels, status];
const HELD: { of: string; only: Record<string, string[]> | null; shows: string[] }[] = [
  { of: 'nothing: every record', only: null, shows: ['r-1', 'r-2', 'r-3', 'r-4', 'r-5'] },
  { of: 'an empty map: every record', only: {}, shows: ['r-1', 'r-2', 'r-3', 'r-4', 'r-5'] },
  { of: 'one label', only: { labels: ['before-preview'] }, shows: ['r-2', 'r-3'] },
  { of: 'two labels: those that hold either', only: { labels: ['landed', 'in-progress'] }, shows: ['r-1', 'r-2'] },
  { of: 'a label nothing holds: none', only: { labels: ['someday'] }, shows: [] },
  { of: 'a choice', only: { status: ['backlog'] }, shows: ['r-3', 'r-4', 'r-5'] },
  { of: 'two fields: those that are held by both', only: { labels: ['before-preview'], status: ['backlog'] }, shows: ['r-3'] },
  { of: 'a field the table no longer has holds nothing back', only: { size: ['large'], labels: ['landed'] }, shows: ['r-1'] },
  { of: 'a field with nothing said holds nothing back', only: { labels: [] }, shows: ['r-1', 'r-2', 'r-3', 'r-4', 'r-5'] },
];
for (const one of HELD) {
  test(`a view held to ${one.of}`, () => assert.deepEqual(ids(shown(marked, one.only, table)), one.shows));
}

test('a thing turned on or off holds a view to more or less, and to nothing when none is left', () => {
  assert.deepEqual(holding(null, 'labels', 'landed', true), { labels: ['landed'] });
  assert.deepEqual(holding({ labels: ['landed'] }, 'labels', 'soon', true), { labels: ['landed', 'soon'] });
  assert.deepEqual(holding({ labels: ['landed'] }, 'labels', 'landed', true), { labels: ['landed'] }, 'on twice is on once');
  assert.deepEqual(holding({ labels: ['landed', 'soon'], status: ['doing'] }, 'labels', 'landed', false), { labels: ['soon'], status: ['doing'] });
  assert.deepEqual(holding({ labels: ['landed'], status: ['doing'] }, 'labels', 'landed', false), { status: ['doing'] });
  assert.equal(holding({ labels: ['landed'] }, 'labels', 'landed', false), null);
});

test('what a view is held to goes with it however it is laid out, as the conditions it comes to, less what names a field that is gone', () => {
  const view: View = { name: 'v', kind: 'board', by: 'status', only: { labels: ['landed'], nowhere: ['x'], part_of: [] }, filter: [{ field: 'title', is: 'contains', value: 'door' }] };
  for (const kind of ['board', 'order', 'table', 'gallery']) {
    assert.deepEqual(goes(kind, card, view).filter, [{ field: 'title', is: 'contains', value: 'door' }, { field: 'labels', is: 'any', value: ['landed'] }], kind);
    assert.equal(goes(kind, card, view).only, null, `${kind}: written as a filter`);
  }
  assert.equal(goes('table', card, { name: 'v', kind: 'table', by: null }).filter, null);
  // And a view is gathered by a list as by anything else that names something.
  assert.equal(goes('board', card, { name: 'v', kind: 'board', by: 'status', group: 'labels' }).group, 'labels');
});

test('what a band the daemon counted is called: a record by what it is known by, somebody by their name, a looked-up id by what it is, anything else as it is, and nothing Ungrouped', () => {
  const rec: Field = { name: 'part_of', kind: 'record', of: ['features'], required: false };
  const others: Named = { features: { fields: [{ name: 'title', kind: 'text', of: [], required: true }], rows: [{ id: 'f-1', number: 1, data: { title: 'Checkout' }, position: 1, created: 0, updated: 0 }] } };
  assert.deepEqual(bandCalled('f-1', rec, others), { name: 'Checkout', gone: false });
  assert.deepEqual(bandCalled('f-9', rec, others), { name: 'f-9', gone: true });
  assert.deepEqual(bandCalled('agent:shop-worker-1', { name: 'who', kind: 'actor', of: [], required: false }, {}), { name: 'shop-worker-1', gone: false });
  // A project's conductor's band by what the page calls it, not by its project's id.
  const who: Parameters<typeof bandCalled>[1] = { name: 'who', kind: 'actor', of: [], required: false };
  const named = (actor: string) => (actor === 'conductor:shop' ? 'Shop conductor' : undefined);
  assert.deepEqual(bandCalled('conductor:shop', who, {}, {}, named), { name: 'Shop conductor', gone: false });
  assert.deepEqual(bandCalled('agent:shop-worker-1', who, {}, {}, named), { name: 'shop-worker-1', gone: false });
  assert.deepEqual(bandCalled('ab-3', { name: 'note', kind: 'text', of: [], required: false }, {}, { 'ab-3': 'Looked up' }), { name: 'Looked up', gone: false });
  assert.deepEqual(bandCalled('ready', { name: 'status', kind: 'choice', of: ['ready'], required: false }, {}), { name: 'ready', gone: false });
  assert.deepEqual(bandCalled('', { name: 'status', kind: 'choice', of: ['ready'], required: false }, {}), { name: UNGROUPED, gone: false });
  assert.deepEqual(bandCalled('', { name: 'branch', kind: 'text', of: [], required: false }, {}), { name: 'No Branch', gone: false });
});

test('the band of rows that say nothing is No and the column for words, and Ungrouped for anything else', () => {
  assert.equal(noneCalled({ name: 'branch', kind: 'text', of: [], required: false }), 'No Branch');
  assert.equal(noneCalled({ name: 'kind', kind: 'choice', of: ['build'], required: false }), UNGROUPED);
});

test('a table draws its first bands up to a hundred and the band of none, and counts the rest', () => {
  const many = (n: number) => [...Array.from({ length: n }, (_, at) => ({ key: `r-${at}` })), { key: '' }];
  assert.deepEqual(drawnBands(many(3)), { drawn: many(3), more: 0 });
  const drawn = drawnBands(many(MOST_BANDS + 5));
  assert.deepEqual([drawn.drawn.length, drawn.drawn.at(-2)?.key, drawn.drawn.at(-1)?.key, drawn.more], [MOST_BANDS + 1, `r-${MOST_BANDS - 1}`, '', 5]);
  assert.deepEqual(drawnBands(many(MOST_BANDS).slice(0, -1)).more, 0, 'a hundred exactly are all drawn');
});

test('a text gathered in a sorted view has each band where its first row stands under the sort, and by its words where the view is not sorted', () => {
  const trace = field('trace', 'text');
  // Sorted by when, the newest first: the trace whose id comes last has the newest span.
  const newestFirst = [row(3, { trace: 'c3', start: 30 }), row(1, { trace: 'a1', start: 20 }), row(4, { trace: '', start: 15 }), row(2, { trace: 'c3', start: 10 }), row(5, { trace: 'b2', start: 5 })];
  assert.deepEqual(bands(newestFirst, trace, {}, {}, true).map((band) => [band.key, band.rows.map((one) => one.number)]), [['c3', [3, 2]], ['a1', [1]], ['b2', [5]], ['', [4]]]);
  assert.deepEqual(bands(newestFirst, trace, {}).map((band) => band.key), ['a1', 'b2', 'c3', ''], 'not sorted, by the words');
  const status = field('status', 'choice', ['backlog', 'doing', 'done']);
  const choices = [row(1, { status: 'done' }), row(2, { status: 'backlog' })];
  assert.deepEqual(bands(choices, status, {}, {}, true).map((band) => band.key), ['backlog', 'done'], 'a choice keeps its options’ order');
  assert.deepEqual([bandsFollow(trace, true), bandsFollow(trace, false), bandsFollow(status, true), bandsFollow(field('labels', 'list'), true)], [true, false, false, false]);
});
