import assert from 'node:assert/strict';
import { test } from 'node:test';
import { aboutShown, reportable, sameAbout } from './fleetchannel.ts';

const called = (project: string) => ({ statistics: 'Statistics', 'systems-design': 'Systems design' })[project];

test('a line is shown to be of its project where the channel is not that project’s own, by what the project is called', () => {
  const cases: [string | null | undefined, string | null, string | null][] = [
    ['statistics', null, 'Statistics'],
    ['statistics', 'physics', 'Statistics'],
    ['systems-design', 'learning', 'Systems design'],
    // A project not read yet is shown by its id.
    ['physics', null, 'physics'],
    // In the project's own channel, nothing: it goes without saying.
    ['statistics', 'statistics', null],
    // What says no project (a person's, one from before) shows none.
    [null, null, null],
    [undefined, 'statistics', null],
    ['', null, null],
  ];
  for (const [about, channel, wanted] of cases) assert.equal(aboutShown({ about }, channel, called), wanted, `${about} in ${channel}`);
});

test('two lines are of the same project only where both say the same, or neither says one', () => {
  assert.equal(sameAbout({ about: 'statistics' }, { about: 'statistics' }), true);
  assert.equal(sameAbout({ about: 'statistics' }, { about: 'physics' }), false);
  assert.equal(sameAbout({}, { about: null }), true);
  assert.equal(sameAbout({ about: 'statistics' }, {}), false);
});

test('a new project’s fleet is offered the workspaces’ channels open to everybody and not archived, by name', () => {
  const channels = [
    { id: 'ch_3', name: 'self-education' },
    { id: 'ch_1', name: 'general' },
    { id: 'ch_2', name: 'ch_2', kept: true },
    { id: 'ch_4', name: 'ch_4', kept: true, conversation: true },
    { id: 'ch_5', name: 'old', archived: { at: 1, by: 'user:acc_1', name: 'Ada' } },
    { id: 'ch_6', name: 'shop', project: 'shop' },
  ];
  assert.deepEqual(
    reportable(channels).map((one) => one.name),
    ['general', 'self-education'],
  );
});
