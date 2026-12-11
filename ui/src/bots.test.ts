import assert from 'node:assert/strict';
import { test } from 'node:test';
import type { Instance } from './api.ts';
import { botLines, heardOf, pressOf, runsSaid, whereSaid } from './bots.ts';
import type { Bot, Bots } from './bots.ts';
import type { Workspace } from './workspaces.ts';

const instance = (more: Partial<Instance> = {}): Instance => ({
  id: 'in_1',
  blueprint: 'std/bot@4',
  revision: 'r',
  params: { channel: 'general', name: 'uptime' },
  state: {},
  status: 'active',
  parent: null,
  key: 'bot-uptime',
  target: null,
  project: null,
  labels: [],
  holds: [],
  error: null,
  created: 1,
  updated: 1,
  ...more,
});

const bot = (more: Partial<Bot> = {}): Bot => ({
  actor: 'bot:uptime',
  name: 'uptime',
  channel: 'c1',
  called: 'general',
  kept: false,
  project: null,
  answers: '@uptime',
  member: true,
  blueprint: 'std/bot@4',
  status: 'active',
  running: true,
  instance: instance(),
  ...more,
});

test("where a bot is is said as its channel is named, with the channel's project after it", () => {
  const named = (id: string) => (id === 'shop' ? 'Shop' : id);
  assert.equal(whereSaid(bot(), named), '#general');
  assert.equal(whereSaid(bot({ kept: true, called: 'Pay review' }), named), 'Pay review');
  assert.equal(whereSaid(bot({ called: 'shop', project: 'shop' }), named), '#shop · Shop');
  assert.equal(whereSaid(bot({ called: 'shop', project: 'shop', kind: 'conductor' }), named), "Shop's conductor · #shop");
});

test('whether a bot runs is said in a word, and nothing where what is applied is not read', () => {
  assert.equal(runsSaid(bot()), 'Running');
  assert.equal(runsSaid(bot({ member: false })), 'Coming in');
  assert.equal(runsSaid(bot({ running: false, instance: null, status: null })), 'Nothing runs it');
  assert.equal(runsSaid(bot({ running: false, status: 'failed', instance: instance({ status: 'failed' }) })), 'Failed');
  assert.equal(runsSaid(bot({ running: false, status: 'stopped', instance: instance({ status: 'stopped' }) })), 'Not running');
  assert.equal(runsSaid(bot({ running: null, instance: null })), '');
});

test("a channel's bot opens its settings for whoever may apply, what runs it for whoever may read that, and its page otherwise", () => {
  assert.equal(pressOf(bot(), ['*']), 'settings');
  assert.equal(pressOf(bot(), ['blueprints:read']), 'instance');
  assert.equal(pressOf(bot({ instance: instance({ parent: 'in_0' }) }), ['*']), 'instance');
  assert.equal(pressOf(bot({ instance: null }), ['*']), 'page');
});

test("the panel lists the factory's own bot first, then the bots of the workspace's channels by name", () => {
  const all: Bots = {
    speaker: { name: 'conductor', actor: 'bot:conductor', usual: 'conductor', channels: 2 },
    bots: [bot({ name: 'zed', actor: 'bot:zed', channel: 'c2', called: 'away' }), bot(), bot({ channel: 'c3', called: 'Few', kept: true })],
  };
  const spaces: Workspace[] = [
    { id: 'home', name: 'Home', created: 1, usual: true, projects: [], channels: ['c1', 'c3'] },
    { id: 'away', name: 'Away', created: 2, projects: [], channels: ['c2'] },
  ];
  const lines = botLines(all, { kind: 'space', id: 'home' }, spaces, []);
  assert.deepEqual(
    lines.map((line) => [line.key, line.said]),
    [
      ['bot:conductor@factory', "the factory's bot"],
      ['bot:uptime@c3', 'bot · Few'],
      ['bot:uptime@c1', 'bot · #general'],
    ],
  );
  assert.equal(botLines(all, { kind: 'all' }, spaces, []).length, 4);
  // A project's conductor, the factory's bot in its channels, before the rest, said to be one.
  const shop = bot({ actor: 'conductor:shop', kind: 'conductor', name: 'Shop conductor', answers: '@shop-conductor', called: 'shop', project: 'shop', channel: 'c1' });
  assert.deepEqual(
    botLines({ ...all, bots: [...all.bots, shop] }, { kind: 'space', id: 'home' }, spaces, []).map((line) => [line.key, line.said]),
    [
      ['bot:conductor@factory', "the factory's bot"],
      ['conductor:shop@c1', 'conductor · #shop'],
      ['bot:uptime@c3', 'bot · Few'],
      ['bot:uptime@c1', 'bot · #general'],
    ],
  );
  assert.deepEqual(botLines(null, { kind: 'all' }, spaces, []), []);
});

test('the bots are read again as somebody comes into or leaves a channel, or something is applied or ends', () => {
  for (const topic of ['channel.joined', 'channel.left', 'instance.started', 'instance.finished']) assert.ok(heardOf(topic), topic);
  assert.ok(!heardOf('channel.message'));
});

test("a process changed or ended reads the bots again only where it runs one of them, and before any are read", () => {
  const known = { bots: [{ instance: { id: 'in_bot' } }] } as unknown as Bots;
  for (const topic of ['instance.updated', 'instance.finished']) {
    assert.ok(heardOf(topic, 'in_bot', known), `${topic} of a bot's process`);
    assert.ok(!heardOf(topic, 'in_kept', known), `${topic} of a process that runs no bot (a conductor keeping its runs)`);
    assert.ok(heardOf(topic, 'in_kept', null), `${topic} with no bots read yet`);
  }
  assert.ok(heardOf('instance.started', 'in_new', known), 'a process applied may be a new bot');
  assert.ok(heardOf('channel.joined', undefined, known));
});
