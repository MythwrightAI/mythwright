import assert from 'node:assert/strict';
import { test } from 'node:test';
import { answerTo, paneOfPart, panesOf, paneShown, showingOf } from './topicdrawer.ts';

test("an article's drawer has Details, Comments and History, and a thread's Details and History, its replies being the page", () => {
  assert.deepEqual(panesOf(true), ['details', 'comments', 'history']);
  assert.deepEqual(panesOf(false), ['details', 'history']);
  assert.deepEqual(panesOf(true, true), ['details', 'comments', 'history', 'visual'], 'Visual where the article has visuals');
  assert.deepEqual(panesOf(false, true), ['details', 'history'], 'and never on a thread');
});

test('the drawer shows the tab last chosen where it has it, and Details where it has not', () => {
  assert.equal(paneShown('page' as never, true), 'details', 'a drawer kept at Page, which is in Details now');
  assert.equal(paneShown('comments', true), 'comments');
  assert.equal(paneShown('history', false), 'history');
  assert.equal(paneShown('comments', false), 'details', 'a thread has no Comments');
  assert.equal(paneShown('visual', true), 'details', 'no Visual where there is none');
  assert.equal(paneShown('visual', true, true), 'visual');
});

test("what an address says after the `#` is a tab of the drawer: comments, read from talk as they were called, history and details", () => {
  assert.equal(paneOfPart('comments'), 'comments');
  assert.equal(paneOfPart('talk'), 'comments');
  assert.equal(paneOfPart('history'), 'history');
  assert.equal(paneOfPart('details'), 'details');
  assert.equal(paneOfPart('page'), 'details', 'the Page tab is in Details now');
  for (const none of [undefined, '', 'article', 'replies', 'Comments']) assert.equal(paneOfPart(none), null, String(none));
});

test("a reply asked for opens an article's drawer at Comments, marked; a thread's is on the page, the drawer put away", () => {
  assert.deepEqual(answerTo({ pane: 'comments', seq: 42 }, true), { drawer: 'comments', reply: 42 });
  assert.deepEqual(answerTo({ pane: 'comments', seq: 42 }, false), { drawer: null, reply: 42 });
  // Comments asked for alone mark nothing, and leave the reply marked before as it was.
  assert.deepEqual(answerTo({ pane: 'comments', seq: null }, true), { drawer: 'comments' });
  assert.deepEqual(answerTo({ pane: 'comments', seq: null }, false), { drawer: null });
});

test('a revision asked for opens the drawer at History at it, and History alone at its list; Details at Details', () => {
  assert.deepEqual(answerTo({ pane: 'history', seq: 3 }, true), { drawer: 'history', revision: 3 });
  assert.deepEqual(answerTo({ pane: 'history', seq: 3 }, false), { drawer: 'history', revision: 3 });
  assert.deepEqual(answerTo({ pane: 'history', seq: null }, true), { drawer: 'history', revision: null });
  assert.deepEqual(answerTo({ pane: 'details', seq: null }, false), { drawer: 'details' });
});

test('the topic asked for alone is its page, with the drawer put away and nothing marked changed', () => {
  assert.deepEqual(answerTo({ pane: null, seq: null }, true), { drawer: null });
  assert.deepEqual(answerTo({ pane: null, seq: null }, false), { drawer: null });
});

test('the address bar says the tab the drawer is open at, the revision History shows, and otherwise the heading the article was taken to', () => {
  assert.deepEqual(showingOf('comments', null, undefined), { part: 'comments' });
  assert.deepEqual(showingOf('comments', 4, 'how-it-began'), { part: 'comments' }, 'a revision is said only on History, and a heading only with the drawer away');
  assert.deepEqual(showingOf('history', 4, undefined), { part: 'history', at: 4 });
  assert.deepEqual(showingOf('history', null, undefined), { part: 'history' });
  assert.deepEqual(showingOf('details', null, undefined), { part: 'details' });
  assert.deepEqual(showingOf(null, 4, 'how-it-began'), { part: '', section: 'how-it-began' });
  assert.deepEqual(showingOf(null, null, undefined), { part: '' });
});


test("the Design panel is the drawer of any page, no tab of it, and an address says it", () => {
  assert.ok(!panesOf(true, true).includes('design'), 'no tab among the others');
  assert.equal(paneShown('design', true), 'design');
  assert.equal(paneShown('design', false), 'design', 'a thread is designed too');
  assert.equal(paneOfPart('design'), 'design');
  assert.deepEqual(answerTo({ pane: 'design', seq: null }, true), { drawer: 'design' });
  assert.deepEqual(showingOf('design', null, undefined), { part: 'design' });
});
