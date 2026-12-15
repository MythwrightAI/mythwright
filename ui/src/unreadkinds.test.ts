import assert from 'node:assert/strict';
import { test } from 'node:test';
import { counted, isTool, kept, newestFirst, split, splitAll, splitSays, toolsRead } from './unreadkinds.ts';
import type { Waiting } from './unreadkinds.ts';

const said = (channel: string, author: string, at: number) => ({ channel, author, author_name: author, body: `said at ${at}`, at });

test('the tools are the bot, a conductor and what the factory wrote; people, agents and councils are not', () => {
  for (const tool of ['bot:factory', 'conductor:shop', 'conductor:@', 'system', 'system:Build times']) assert.equal(isTool(tool), true, tool);
  for (const one of ['user:acct_1', 'agent:builder', 'council:review']) assert.equal(isTool(one), false, one);
});

test('what was counted unread is split by who said it, the newest kept', () => {
  let known: Record<string, Waiting> = {};
  known = counted(known, { c1: 1 }, said('c1', 'user:ada', 1));
  known = counted(known, { c1: 2 }, said('c1', 'conductor:shop', 2));
  known = counted(known, { c1: 3 }, said('c1', 'bot:factory', 3));
  assert.deepEqual({ people: known.c1!.people, tools: known.c1!.tools, at: known.c1!.newest?.at }, { people: 1, tools: 2, at: 3 });
  // Something said in a channel that is showing is not counted: nothing changes.
  assert.equal(counted(known, { c1: 3 }, said('c1', 'user:ada', 4)), known);
});

test('a channel read is let go, and one never counted here is all people', () => {
  const known = { c1: { people: 1, tools: 2, newest: null }, c2: { people: 1, tools: 0, newest: null } };
  assert.deepEqual(Object.keys(kept(known, { c1: 0, c2: 1 })), ['c2']);
  assert.equal(kept(known, { c1: 3, c2: 1 }), known);
  assert.deepEqual(split('c1', 3, known), { people: 1, tools: 2 });
  assert.deepEqual(split('c9', 5, known), { people: 5, tools: 0 });
  assert.deepEqual(splitAll(['c1', 'c2', 'c9'], { c1: 3, c2: 1, c9: 5 }, known), { people: 7, tools: 2 });
  assert.equal(splitSays({ people: 12, tools: 1136 }), '12 from people and agents · 1136 from tools');
  assert.equal(splitSays({ people: 0, tools: 4 }), '4 from tools');
});

test("the tools' share read leaves what people and agents said unread", () => {
  const known = {
    c1: { people: 1, tools: 2, newest: { author: 'bot:factory', author_name: 'bot', body: 'x', at: 3 } },
    c2: { people: 0, tools: 4, newest: { author: 'conductor:shop', author_name: 'Shop conductor', body: 'y', at: 4 } },
  };
  const after = toolsRead(['c1', 'c2'], { c1: 3, c2: 4, c3: 2 }, known);
  assert.deepEqual(after.unread, { c1: 1, c3: 2 });
  assert.deepEqual(after.known, { c1: { people: 1, tools: 0, newest: null } });
});

test('the channels where something waits are listed the one said in last first', () => {
  const known = { b: { people: 1, tools: 0, newest: { author: 'user:a', author_name: 'a', body: '', at: 9 } }, a: { people: 1, tools: 0, newest: { author: 'user:a', author_name: 'a', body: '', at: 5 } } };
  const listed = newestFirst([{ id: 'a' }, { id: 'b' }, { id: 'c' }, { id: 'd' }], { a: 1, b: 2, c: 4 }, known);
  assert.deepEqual(listed.map((one) => one.id), ['b', 'a', 'c']);
});
