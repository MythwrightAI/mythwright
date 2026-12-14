import assert from 'node:assert/strict';
import { test } from 'node:test';
import { amongChecked, apartOf, appliedOf, foldOf, lacks, listedSaid, pastSeats, rolesOf, roomOf, seatableOf, seatSaid, seatsIn, settingsSaid, tablesOffered, withRole } from './council.ts';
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
      ['3 seats: ann, bo and @ada.', 'They talk it over first, 4 turns at most, then each answers.', 'A verdict: approved when 2 of 3 choose ship, not when one says hold.'],
    ],
    ['a score', { seats: ['agent:ann'], outcome: 'score', scale: 5 }, ['One seat: ann.', 'Each answers for itself.', 'A score from 0 to 5: the mean, the middle and the spread of what they gave.']],
    ['a summary, with a bot', { seats: ['bot:./check'], outcome: 'summary' }, ['One seat: the command ./check.', 'Each answers for itself.', 'A summary of what each said.']],
  ];
  for (const [what, settings, said] of cases) assert.deepEqual(settingsSaid(settings), said, what);
  assert.equal(listedSaid([]), '');
  assert.equal(seatSaid('person:@ada'), '@ada');
  assert.equal(seatSaid('role:reviewer'), 'any reviewer');
  assert.equal(seatSaid('among:ann bo cy'), 'one of ann, bo and cy');
  assert.equal(
    settingsSaid({ seats: ['role:reviewer', 'agent:ann'], pick: 'least' })[2],
    'Who sits in a seat of a role or a list is drawn each session (the one given the least so far), never the same agent twice.',
  );
});

test('adding a council applies the blueprint once for each name in a channel, with the agents as seats', () => {
  const form = { name: ' Review ', agents: ['ann', 'bo'], mode: 'independent' as const, outcome: 'verdict' as const };
  assert.deepEqual(appliedOf(form, { name: 'shop', project: 'shop' }, 'review'), {
    blueprint: 'std/council',
    key: 'council-shop-review',
    project: 'shop',
    params: { channel: 'shop', name: 'Review', seats: ['agent:ann', 'agent:bo'], mode: 'independent', outcome: 'verdict' },
  });
  // The environment is said only where one was chosen.
  assert.equal(appliedOf(form, { name: 'shop', project: 'shop' }, 'review', 'dev').environment, 'dev');
  const cases: [string, Parameters<typeof lacks>, string | null][] = [
    ['no name', [form, '', false], 'Give it a name.'],
    ['a name taken', [form, 'review', true], 'There is already an @review in this channel.'],
    ['nobody seated', [{ ...form, agents: [] }, 'review', false], 'Choose who sits on it.'],
    ['talking it over alone', [{ ...form, agents: ['ann'], mode: 'discuss' }, 'review', false], 'Talking it over takes two agents at least.'],
    ['ready', [form, 'review', false], null],
  ];
  for (const [what, args, said] of cases) assert.equal(lacks(...args), said, what);
  // Where each answers is said only where somebody chose; its usual is the daemon's to work out.
  assert.deepEqual(appliedOf({ ...form, blind: 'yes' }, { name: 'shop', project: 'shop' }, 'review').params.blind, 'yes');
  assert.equal('blind' in appliedOf({ ...form, blind: '' }, { name: 'shop', project: 'shop' }, 'review').params, false);
  // Blind seats may talk it over (P5): in the room, each voting in a channel of its own.
  assert.equal(lacks({ ...form, mode: 'discuss', blind: 'yes' }, 'review', false), null);
  assert.equal(lacks({ ...form, agents: ['ann'], mode: 'asked' }, 'review', false), 'Talking it over takes two agents at least.');
  assert.equal(appliedOf({ ...form, captain: 'cleo' }, { name: 'shop', project: 'shop' }, 'review').params.reporter, 'agent:cleo');
  assert.equal('reporter' in appliedOf(form, { name: 'shop', project: 'shop' }, 'review').params, false);
  assert.deepEqual(settingsSaid({ seats: ['agent:ann'], reporter: 'agent:cleo', captain_sees: 'numbered', report: 'count' }).slice(2), [
    'A captain, cleo, words its report under the count, handed every ballot (each seat by its number); it does not vote.',
    'The asking thread is told each seat’s word, its reasons left in the ballots.',
    'A verdict: approved when more than half choose approve, not when one says reject.',
  ]);
  const asked = appliedOf({ ...form, mode: 'asked' }, { name: 'shop', project: 'shop' }, 'review').params;
  assert.deepEqual([asked.mode, asked.discussion], ['independent', 'asked']);
  assert.equal(
    settingsSaid({ seats: ['agent:ann', 'agent:bo'], discussion: 'asked', turns: 4 })[1],
    'Each is asked first whether to talk it over; where more than half say so, they do, 4 turns at most, then each answers.',
  );
});

test('a council says whether its seats are kept apart, and why not where they could be', () => {
  assert.deepEqual(apartOf({ instance: { state: { blind: true } } } as never), { blind: true });
  assert.deepEqual(apartOf({ instance: { state: { open_because: '`cleo` works with no wall' } } } as never), { blind: false, because: '`cleo` works with no wall' });
  assert.equal(apartOf({ instance: { state: { room: { id: 'c2', name: 'shop-review-room' } } } } as never), null);
  assert.deepEqual(settingsSaid({ seats: ['agent:ann'], blind: 'yes' })[2], 'Blind: each agent answers in a channel of its own, and reads no other seat’s answer.');
  assert.deepEqual(settingsSaid({ seats: ['agent:ann'], outcome: 'score', pass: 7, procedure: 'two-questions', memory: 'all' }), [
    'One seat: ann.',
    'Each answers for itself.',
    'Its sessions run the procedure two-questions.',
    'Each seat is handed every seat’s reasons of the round before, named by nobody.',
    'A score from 0 to 10: the mean, the middle and the spread of what they gave. It passes at a mean of 7.',
  ]);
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

test('a council offers as seats the agents that can work where its channel is, never one from outside or of another project', () => {
  const slot = (name: string, project: string | null, more: { adapter?: string; active?: boolean; works?: 'own' | 'asked' } = {}) => ({
    name,
    project,
    adapter: more.adapter ?? 'builtin',
    active: more.active ?? true,
    works: more.works,
  });
  const slots = [
    slot('ann', 'shop'),
    slot('cleo', null),
    slot('dan', null, { works: 'own' }),
    slot('eve', 'farm'),
    slot('fay', 'shop', { adapter: 'external' }),
    slot('gus', 'shop', { active: false }),
  ];
  assert.deepEqual(seatableOf(slots, 'shop'), ['ann', 'cleo']);
  assert.deepEqual(seatableOf(slots, null), ['cleo'], 'a channel of no project: only those of none that work where asked');
});

test('a council says where its seats answer and which of them are in the channel from before', () => {
  assert.deepEqual(roomOf({ instance: { state: { room: { id: 'ch_2', name: 'shop-review-room' } } } } as never), { id: 'ch_2', name: 'shop-review-room' });
  assert.equal(roomOf({ instance: { state: {} } } as never), null, 'applied before it had a room');
  assert.equal(roomOf(null), null);
  const members = [{ actor: 'agent:ann' }, { actor: 'agent:cleo' }, { actor: 'user:ada' }, { actor: 'council:review' }];
  assert.deepEqual(seatsIn(members, ['agent:ann', 'agent:bo', 'person:ada']), ['ann']);
  assert.deepEqual(seatsIn(members, undefined), []);
});

test("a council's answer folds each seat's word under what it came to", () => {
  const said = 'Not approved: 1 of 2 chose `approve`, 1 `reject` (2 needed).\n\n- ann (approve): Fine.\n- bo (reject): The total is wrong.';
  assert.deepEqual(foldOf(said), {
    head: 'Not approved: 1 of 2 chose `approve`, 1 `reject` (2 needed).',
    seats: '- ann (approve): Fine.\n- bo (reject): The total is wrong.',
    count: 2,
  });
  assert.equal(foldOf('Asking 2 seats: ann and bo, each for itself, for a verdict.'), null, 'its opening line is not folded');
});

test("a council's card offers each of its tables the reader is listed, its ballots kept private only to whoever may read them", () => {
  const kept = { project: 'shop', sessions: 'council-sessions', seats: 'council-ballots', view: '@review' };
  const before = { project: 'shop', sessions: 'review-councils', seats: 'review-council-seats', view: '@review' };
  const said = (offered: { name: string; said: string }[]) => offered.map((one) => `${one.said} ${one.name}`);
  const cases: [string, Parameters<typeof tablesOffered>[0], { name: string }[] | undefined, string[]][] = [
    ['kept private, listed: both, the answers as its Ballots', kept, [{ name: 'council-sessions' }, { name: 'council-ballots' }], ['Sessions council-sessions', 'Ballots council-ballots']],
    ['kept private, listed to nobody who may not read them', kept, [{ name: 'board' }], []],
    ['kept private, the tables not read yet', kept, undefined, []],
    ['of version 3, the tables not read yet: open, so offered', before, undefined, ['Sessions review-councils', 'Seats review-council-seats']],
    ['of version 3, listed', before, [{ name: 'review-councils' }, { name: 'review-council-seats' }], ['Sessions review-councils', 'Seats review-council-seats']],
  ];
  for (const [name, tables, listed, offered] of cases) assert.deepEqual(said(tablesOffered(tables, listed)), offered, name);
});

test('adding a council may seat any agent of a role, or one of the agents checked, drawn each session (card 1334)', () => {
  const form = { name: 'review', agents: ['ann', 'bo'], mode: 'independent' as const, outcome: 'verdict' as const };
  const slots = [
    { name: 'ann', role: 'reviewer' },
    { name: 'bo', role: 'reviewer' },
    { name: 'cy', role: 'tester' },
    { name: 'dan', role: 'worker' },
    { name: 'eve' },
  ];
  assert.deepEqual(rolesOf(slots, ['ann', 'bo', 'cy', 'eve']), ['reviewer', 'tester']);
  // One of those checked: they no longer sit each in a seat of their own; one checked is no list.
  const among = amongChecked(form);
  assert.deepEqual([among.agents, among.drawn], [[], ['among:ann bo']]);
  assert.deepEqual(amongChecked({ ...form, agents: ['ann'] }).drawn, undefined);
  // A role twice is two seats.
  const roles = withRole(withRole({ ...form, agents: [] }, 'reviewer'), 'reviewer');
  assert.deepEqual(roles.drawn, ['role:reviewer', 'role:reviewer']);
  assert.equal(withRole(form, ''), form);
  // Applied as the settings say them, named seats first; how one is drawn said only where it is not its usual.
  const applied = appliedOf({ ...withRole(among, 'tester'), agents: ['cy'], pick: 'least' }, { name: 'shop', project: 'shop' }, 'review').params;
  assert.deepEqual([applied.seats, applied.pick], [['agent:cy', 'among:ann bo', 'role:tester'], 'least']);
  assert.equal('pick' in appliedOf({ ...roles, pick: 'random' }, { name: 'shop', project: 'shop' }, 'review').params, false);
  assert.equal('pick' in appliedOf({ ...form, pick: 'least' }, { name: 'shop', project: 'shop' }, 'review').params, false);
  // Drawn seats count as seats, and as agents for talking it over.
  assert.equal(lacks(roles, 'review', false), null);
  assert.equal(lacks({ ...form, agents: [], drawn: ['role:reviewer'], mode: 'discuss' }, 'review', false), 'Talking it over takes two agents at least.');
});

test("a council says per seat what lets the agent in it see past its seat, from its slot (card 1334)", () => {
  const slots = [
    { name: 'ann', role: 'reviewer', scopes: ['board:read'], sees: { walled: true } },
    { name: 'bo', role: 'reviewer', scopes: ['channels', 'private:councils'], sees: { walled: false } },
    { name: 'cy', scopes: ['channels:read'], wall: true },
  ];
  const shop = { name: 'shop', members: [{ actor: 'user:u1' }, { actor: 'agent:ann' }] };
  const said = pastSeats(['agent:ann', 'role:reviewer', 'among:cy dan', 'person:ada', 'bot:./check'], slots, shop);
  assert.deepEqual(said, [
    { seat: 'ann', agents: [{ name: 'ann', sees: ['reads #shop, where the council’s last report is said'] }] },
    {
      seat: 'any reviewer',
      agents: [
        { name: 'ann', sees: ['reads #shop, where the council’s last report is said'] },
        { name: 'bo', sees: ['reads #shop, where the council’s last report is said', 'holds private:councils, which reads every ballot', 'has no wall, so its program sees the whole device'] },
      ],
    },
    { seat: 'one of cy and dan', agents: [{ name: 'cy', sees: ['reads #shop, where the council’s last report is said'] }] },
  ]);
  // A channel kept to its members is read by its members alone, whatever an agent holds.
  const kept = pastSeats(['agent:bo', 'agent:ann'], slots, { ...shop, kept: true });
  assert.deepEqual(kept.map((one) => one.agents[0]?.sees.length), [2, 1]);
});
