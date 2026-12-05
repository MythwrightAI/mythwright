import assert from 'node:assert/strict';
import { test } from 'node:test';
import { appliedOf, lacks, listedSaid, seatSaid, settingsSaid } from './council.ts';
import { kindOf, listed } from './members.ts';

test('a council says what it is set to in plain words, a line each', () => {
  const cases: [string, Parameters<typeof settingsSaid>[0], string[]][] = [
    [
      'two agents, each for itself, for a verdict',
      { seats: ['agent:ann', 'agent:bo'] },
      ['2 seats: ann and bo.', 'Each answers for itself.', 'A verdict: approved when more than half choose approve, not when one says reject.'],
    ],
    [
      'talking it over first, two of three needed',
      { seats: ['agent:ann', 'agent:bo', 'person:ada'], mode: 'discuss', turns: 4, needed: 2, yes: 'ship', no: 'hold' },
      ['3 seats: ann, bo and @ada.', 'They talk it over in the thread first, 4 turns at most, then each answers.', 'A verdict: approved when 2 of 3 choose ship, not when one says hold.'],
    ],
    ['a score', { seats: ['agent:ann'], outcome: 'score', scale: 5 }, ['One seat: ann.', 'Each answers for itself.', 'A score from 0 to 5: the mean, the middle and the spread of what they gave.']],
    ['a summary, with a bot', { seats: ['bot:./check'], outcome: 'summary' }, ['One seat: the command ./check.', 'Each answers for itself.', 'A summary of what each said.']],
  ];
  for (const [what, settings, said] of cases) assert.deepEqual(settingsSaid(settings), said, what);
  assert.equal(listedSaid([]), '');
  assert.equal(seatSaid('person:@ada'), '@ada');
});

test('adding a council applies the blueprint once for each name in a channel, with the agents as seats', () => {
  const form = { name: ' Review ', agents: ['ann', 'bo'], mode: 'independent' as const, outcome: 'verdict' as const };
  assert.deepEqual(appliedOf(form, { name: 'shop', project: 'shop' }, 'review'), {
    blueprint: 'std/council',
    key: 'council-shop-review',
    project: 'shop',
    params: { channel: 'shop', name: 'Review', seats: ['agent:ann', 'agent:bo'], mode: 'independent', outcome: 'verdict' },
  });
  const cases: [string, Parameters<typeof lacks>, string | null][] = [
    ['no name', [form, '', false], 'Give it a name.'],
    ['a name taken', [form, 'review', true], 'There is already an @review in this channel.'],
    ['nobody seated', [{ ...form, agents: [] }, 'review', false], 'Choose who sits on it.'],
    ['talking it over alone', [{ ...form, agents: ['ann'], mode: 'discuss' }, 'review', false], 'Talking it over takes two agents at least.'],
    ['ready', [form, 'review', false], null],
  ];
  for (const [what, args, said] of cases) assert.equal(lacks(...args), said, what);
});

test('a council is a member of its own kind, listed after the bots', () => {
  assert.equal(kindOf('council:review'), 'council');
  const members = [
    { actor: 'council:review', name: 'review' },
    { actor: 'bot:uptime', name: 'uptime' },
    { actor: 'user:ada', name: 'Ada' },
  ];
  assert.deepEqual(
    listed(members).map((one) => one.kind),
    ['person', 'bot', 'council'],
  );
});
