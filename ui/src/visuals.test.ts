import assert from 'node:assert/strict';
import { test } from 'node:test';
import { costSaid, lineIn, lineOf, marksOf, ofSection, ofWords, pagesOfSection, sectionOf, standing, underOf, visualsOf } from './visuals.ts';
import type { Visual } from './visuals.ts';

const on = { quote: 'moves every point', before: 'A matrix ' };
const held = [
  { id: 'v1', kind: 'passage', on, heading: 'Linear maps', passage: 'A matrix moves every point of the plane.', file: 'visuals/maps-1.html', project: 'learn', status: 'made', made_by: 'tutor', cost: 0.042 },
  JSON.stringify({ id: 'v2', kind: 'simulation', heading: 'Linear maps', passage: '', file: 'visuals/maps-2.html', status: 'making', agent: 'scout' }),
  '{not json',
  'nothing',
  { status: 'made' },
  { id: 'v3', kind: 'film', heading: 'Other', status: 'failed', why: 'There is no tutor.' },
];
const visuals = visualsOf(held);

test("a page's visuals are read from what its topic holds, and what is no visual is passed over", () => {
  assert.deepEqual(
    visuals.map((one) => one.id),
    ['v1', 'v2', 'v3'],
  );
  assert.equal(visuals[0]!.madeBy, 'tutor');
  assert.equal(visuals[0]!.cost, 0.042);
  assert.equal(visuals[2]!.kind, 'passage', 'what is no kind is a passage');
  assert.deepEqual(visualsOf('v1'), []);
});

test('words chosen again open their visual, and a section its simulation first', () => {
  assert.equal(ofWords(visuals, { ...on })?.id, 'v1');
  assert.equal(ofWords(visuals, { quote: 'other words' }), null);
  assert.equal(ofSection(visuals, ' linear maps ')?.id, 'v2');
  assert.equal(ofSection(visuals, 'Other'), null, 'one not made is nothing to see');
  assert.equal(ofSection(visuals, ''), null);
});

test('the strip says a line of what it is of, who makes it, what it cost, and why one was not made', () => {
  assert.equal(lineOf(visuals[0]!), 'A matrix moves every point of the plane.');
  assert.equal(lineOf({ ...visuals[0]!, passage: 'word '.repeat(40) }, 20).length, 20);
  assert.equal(standing(visuals[1]!), 'scout is making a simulation of “Linear maps”.');
  assert.equal(standing(visuals[2]!), 'There is no tutor.');
  assert.equal(standing({ ...visuals[2]!, why: '' } as Visual), 'A visual was not made.');
  assert.deepEqual([costSaid(0.042), costSaid(0.004), costSaid(0), costSaid(null)], ['$0.04', 'under a cent', '', '']);
});

test('a visual is put in its page as a link to its file alone on its line', () => {
  assert.equal(lineIn(visuals[0]!), '[Visual: A matrix moves every point of the plane.](/learn/repo/visuals/maps-1.html)');
});

test("a section's words, and the project's pages it links to, are read by its heading", () => {
  const body = ['# Shop', 'Intro.', '## Load balancing', 'See [the simulator](/shop/repo/sim/index.html) and [a topic](topic:@-topics-2).', '### Queues', 'More.', '## Billing', 'Other [page](/shop/repo/billing.html).'].join('\n');
  assert.equal(sectionOf(body, 'load balancing'), 'See [the simulator](/shop/repo/sim/index.html) and [a topic](topic:@-topics-2).\n### Queues\nMore.');
  assert.equal(sectionOf(body, 'Nowhere'), '');
  assert.deepEqual(pagesOfSection(body, 'Load balancing', 'shop', 'http://127.0.0.1:7700'), [{ project: 'shop', path: 'sim/index.html', height: null }]);
  assert.deepEqual(pagesOfSection(body, 'Queues', 'shop', 'http://127.0.0.1:7700'), []);
});

test('a passage has a play mark where a visual of its words was made, and nothing else has one', () => {
  assert.deepEqual(marksOf(visuals), [{ id: 'v1', anchor: on, line: 'A matrix moves every point of the plane.' }]);
  assert.deepEqual(marksOf([{ ...visuals[0]!, status: 'making' }]), []);
});

test('a visual of a page of no project names the attachment its page keeps it as, and one of a project names none', () => {
  const [loose] = visualsOf([{ id: 'v1', kind: 'passage', passage: 'A frog leaps.', file: 'visuals/loose-1.html', project: '', attached: 'ratt_1', status: 'made' }]);
  assert.equal(loose!.attached, 'ratt_1');
  assert.equal(loose!.project, '');
  assert.equal(visuals[0]!.attached, '', 'a file of a project is no attachment');
});

test('a visual is asked under the environment chosen only where its project has several, and asks first where none is', () => {
  assert.deepEqual(underOf([], undefined), {});
  assert.deepEqual(underOf(['dev'], undefined), {}, 'the daemon takes the only one');
  assert.equal(underOf(['dev', 'prod'], undefined), null);
  assert.equal(underOf(['dev', 'prod'], 'staging'), null, 'one no longer there is chosen again');
  assert.deepEqual(underOf(['dev', 'prod'], 'prod'), { environment: 'prod' });
  const note = visualsOf([{ id: 'v4', kind: 'pick', heading: 'Visuals picked as a page is written', status: 'failed', why: 'No visuals were picked.' }]);
  assert.equal(note[0]?.kind, 'pick');
  assert.equal(lineOf(note[0]!), 'Visuals picked as a page is written');
});
