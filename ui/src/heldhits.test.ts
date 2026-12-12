import { strict as assert } from 'node:assert';
import { test } from 'node:test';
import type { Hit } from './api.ts';
import { answers, heldHits, markedName, merged, wordsOf } from './heldhits.ts';
import type { Held } from './heldhits.ts';

const held: Held = {
  projects: [
    { id: 'life', name: 'Life' },
    { id: 'shop', name: 'Shop front' },
  ],
  channels: [
    { id: 'c1', name: 'life-talk', project: 'life' },
    { id: 'c2', name: 'general', project: null },
    { id: 'c3', name: 'c3', project: null, title: 'Lifeboat crew', conversation: true },
  ],
  pages: [
    { id: 'p1', title: 'Life goals', project: 'life', summary: 'What the year is for' },
    { id: 'p2', title: 'Shopping list', project: null, summary: null },
  ],
};

const references = (hits: Hit[] | null) => hits?.map((hit) => hit.reference) ?? null;

test('words are read as the daemon reads them: letters and digits, in small letters', () => {
  assert.deepEqual(wordsOf('  Life-talk #2 '), ['life', 'talk', '2']);
  assert.deepEqual(wordsOf('Été'), ['été']);
});

test('something answers where each word typed begins a word of a name, the whole name best', () => {
  assert.equal(answers(['life'], ['Life']), 0);
  assert.equal(answers(['li'], ['Life']), 1);
  assert.equal(answers(['fr'], ['Shop front']), 2);
  assert.equal(answers(['if'], ['Life']), null);
  assert.equal(answers([], ['Life']), null);
});

test('the start of each word a word typed begins is marked', () => {
  assert.equal(markedName('Shop front', ['sh', 'f']), '\u{e000}Sh\u{e001}op \u{e000}f\u{e001}ront');
});

test('what is called so is found first, as the daemon ranks it, then pages, conversations never', () => {
  assert.deepEqual(references(heldHits('lif', null, held)), ['project:life', 'channel:c1', 'row:p1']);
  const [project, channel, page] = heldHits('lif', null, held);
  assert.deepEqual([project!.kind, project!.link, project!.snippet], ['project', { id: 'life' }, '\u{e000}Lif\u{e001}e · \u{e000}lif\u{e001}e']);
  assert.deepEqual([channel!.title, channel!.link, channel!.project], ['#life-talk', { channel: 'c1' }, 'life']);
  assert.deepEqual([page!.kind, page!.link, page!.snippet], ['topic', { id: 'p1' }, 'What the year is for']);
  assert.deepEqual(references(heldHits('shop', null, held)), ['project:shop', 'row:p2']);
});

test('a kind chosen holds them to it, and a kind the page holds nothing of finds nothing here', () => {
  assert.deepEqual(references(heldHits('life', 'channel', held)), ['channel:c1']);
  assert.deepEqual(references(heldHits('life', 'topic', held)), ['row:p1']);
  assert.deepEqual(heldHits('life', 'card', held), []);
});

test('filters, phrases and words left out are the daemon\'s to read: nothing is found here', () => {
  assert.deepEqual(heldHits('life kind:card', null, held), []);
  assert.deepEqual(heldHits('"life goals"', null, held), []);
  assert.deepEqual(heldHits('life -goals', null, held), []);
  assert.deepEqual(heldHits('   ', null, held), []);
});

test('the daemon\'s answer goes after what was shown, which stays where it was as the daemon says it', () => {
  const hit = (reference: string, snippet = ''): Hit => ({ reference, kind: 'topic', project: null, title: reference, snippet, link: {} });
  const shown = [hit('project:life'), hit('row:p1', 'summary')];
  assert.deepEqual(merged(shown, null), shown);
  assert.equal(merged([], null), null);
  assert.deepEqual(merged([], []), []);
  const answered = [hit('row:x'), hit('row:p1', 'what it says'), hit('project:life')];
  const both = merged(shown, answered)!;
  assert.deepEqual(references(both), ['project:life', 'row:p1', 'row:x']);
  assert.equal(both[1]!.snippet, 'what it says');
});
