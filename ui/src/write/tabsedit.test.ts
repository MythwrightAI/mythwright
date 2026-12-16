// The tabs of a tabs block renamed, added, moved and taken away from its row (card 1529): each one change, undone as
// one, and the page written with its tabs so and everything else as it was.

import assert from 'node:assert/strict';
import { test } from 'node:test';
import { history, undo } from 'prosemirror-history';
import { EditorState } from 'prosemirror-state';
import type { Transaction } from 'prosemirror-state';
import { keptDoc } from './kept.ts';
import { added, headingOf, holdsWords, landsAt, movedTab, nameOf, removed, renamed } from './tabsedit.ts';

const PAGE = ['Before *it*.', '', '````tabs', '## Notes', 'A quiet day.', '## News', '', '## Tasks', '- [ ] Water', '````', '', 'After.', ''].join('\n');

/** The page opened, and where its tabs block begins. */
function opened(text = PAGE) {
  const page = keptDoc(text);
  const state = EditorState.create({ doc: page.doc, plugins: [history()] });
  let at = -1;
  state.doc.forEach((node, offset) => {
    if (node.type.name === 'layout_block') at = offset;
  });
  return { page, state, at };
}

/** What the page says once `change` is done, and that one undo takes it back. */
function done(change: (tr: Transaction, at: number) => Transaction, text = PAGE): string {
  const { page, state, at } = opened(text);
  const now = state.apply(change(state.tr, at));
  let back = now;
  undo(now, (tr) => (back = now.apply(tr)));
  if (!now.doc.eq(state.doc)) assert.equal(page.written(back.doc), text, 'one undo takes it back');
  return page.written(now.doc);
}

test('a tab renamed has another heading, and nothing else of the page is written anew', () => {
  assert.equal(done((tr, at) => renamed(tr, at, 1, 'Articles')), PAGE.replace('## News', '## Articles'));
});

test('what is typed as a name is the words typed, whatever marks they hold', () => {
  assert.equal(headingOf('Ideas'), '## Ideas');
  const body = done((tr, at) => renamed(tr, at, 0, 'a *b* # c'));
  const again = keptDoc(body).doc;
  const tabs = again.child(1);
  assert.equal(tabs.childCount, 3, body);
  assert.match(String(tabs.child(0).attrs.tab), /^## a \\\*b\\\* /);
});

test('a name is one line, and told from the other tabs by a number', () => {
  assert.equal(nameOf('  My \n ideas ', ['Notes']), 'My ideas');
  assert.equal(nameOf('Notes', ['Notes', 'News']), 'Notes 2');
  assert.equal(nameOf('Notes', ['Notes', 'Notes 2']), 'Notes 3');
  assert.equal(nameOf('   ', []), '');
});

test('a tab added stands after the last, with a line to write in', () => {
  const { state, at } = opened();
  const now = state.apply(added(state.tr, at, 'New tab'));
  const tabs = now.doc.nodeAt(at)!;
  assert.equal(tabs.childCount, 4);
  assert.equal(tabs.child(3).attrs.tab, '## New tab');
  assert.equal(tabs.child(3).childCount, 1);
  const body = done((tr, place) => added(tr, place, 'New tab'));
  assert.ok(body.includes('- [ ] Water\n') && body.includes('## New tab\n````\n\nAfter.'), body);
});

test('a tab taken away goes with what it holds, and the last there is stays', () => {
  const body = done((tr, at) => removed(tr, at, 0));
  assert.ok(!body.includes('Notes') && !body.includes('A quiet day.') && body.includes('## News') && body.includes('## Tasks\n- [ ] Water'), body);
  const one = '```tabs\n## Only\nWords.\n```\n';
  assert.equal(done((tr, at) => removed(tr, at, 0), one), one);
});

test('a tab moved keeps what it holds, to either end and nowhere past it', () => {
  const heads = (body: string) => [...body.matchAll(/^## (.*)$/gm)].map((found) => found[1]);
  assert.deepEqual(heads(done((tr, at) => movedTab(tr, at, 0, 2))), ['News', 'Tasks', 'Notes']);
  assert.deepEqual(heads(done((tr, at) => movedTab(tr, at, 2, 0))), ['Tasks', 'Notes', 'News']);
  assert.deepEqual(heads(done((tr, at) => movedTab(tr, at, 0, 1))), ['News', 'Notes', 'Tasks']);
  assert.ok(done((tr, at) => movedTab(tr, at, 0, 2)).includes('## Notes\nA quiet day.\n````'));
  assert.equal(done((tr, at) => movedTab(tr, at, 2, 3)), PAGE);
  assert.equal(done((tr, at) => movedTab(tr, at, 0, -1)), PAGE);
});

test('a tab is asked of before it goes only where it holds something', () => {
  const { state, at } = opened();
  const tabs = state.doc.nodeAt(at)!;
  assert.deepEqual([0, 1, 2].map((nth) => holdsWords(tabs, nth)), [true, false, true]);
});

test('a tab carried lands before the first whose middle is past the pointer', () => {
  const middles = [50, 150, 250];
  assert.equal(landsAt(middles, 0, 60), 0);
  assert.equal(landsAt(middles, 0, 160), 1);
  assert.equal(landsAt(middles, 0, 400), 2);
  assert.equal(landsAt(middles, 2, 20), 0);
  assert.equal(landsAt(middles, 1, 140), 1);
});
