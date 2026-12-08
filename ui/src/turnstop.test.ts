import assert from 'node:assert/strict';
import { test } from 'node:test';
import type { Message } from './api.ts';
import { askedFirst, calledOffSaid, mayCallOff } from './turnstop.ts';

const said = (id: string, author: string) => ({ id, author }) as Message;

test('calling off one turn is offered to whoever may stop agents, whoever asked it, and nobody else', () => {
  assert.equal(mayCallOff(['agents'], 'user:a', null, []), true);
  assert.equal(mayCallOff(['agents:write'], 'user:a', null, []), true);
  assert.equal(mayCallOff(['*'], 'user:a', null, []), true);
  assert.equal(mayCallOff(['channels', 'agents:read'], 'user:b', 'm1', [said('m1', 'user:b')]), true);
  assert.equal(mayCallOff(['channels', 'agents:read'], 'user:b', 'm1', [said('m1', 'user:a')]), false);
  assert.equal(mayCallOff(['channels', 'agents:read'], 'user:b', null, [said('m1', 'user:b')]), false);
  assert.equal(mayCallOff(['channels', 'agents:read'], null, 'm1', [said('m1', 'user:b')]), false);
});

test('calling off one turn says what it does before and after', () => {
  assert.match(askedFirst('maker'), /maker stays/);
  assert.equal(calledOffSaid('maker'), "maker's turn was called off; maker goes on");
});
