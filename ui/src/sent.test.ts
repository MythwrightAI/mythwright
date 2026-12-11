import assert from 'node:assert/strict';
import { test } from 'node:test';
import { ApiError, sentOnce, stopped } from './sent.ts';

/** A `send` the browser drops `drops` times (as it does every request in flight when the network changes), then answers. */
function dropping(drops: number) {
  const sent = { times: 0 };
  const send = async () => {
    sent.times += 1;
    if (sent.times <= drops) throw new TypeError('Failed to fetch');
    return new Response('{}', { status: 200 });
  };
  return { sent, send };
}

test('a read the browser dropped is sent once more and answered', async () => {
  const { sent, send } = dropping(1);
  const response = await sentOnce('GET', send);
  assert.equal(response.status, 200);
  assert.equal(sent.times, 2);
});

test('a read dropped twice is the daemon not answering', async () => {
  const { sent, send } = dropping(2);
  await assert.rejects(sentOnce('GET', send), (err: unknown) => err instanceof ApiError && err.kind === 'unavailable' && err.message === 'The daemon is not answering.');
  assert.equal(sent.times, 2);
});

test('a change the browser dropped is never sent again, since the daemon may have made it', async () => {
  for (const method of ['POST', 'PUT', 'PATCH', 'DELETE']) {
    const { sent, send } = dropping(1);
    await assert.rejects(sentOnce(method, send), (err: unknown) => err instanceof ApiError && err.kind === 'unavailable');
    assert.equal(sent.times, 1, method);
  }
});

test('an answer that says it failed is not sent again: only a request with no answer is', async () => {
  let times = 0;
  const response = await sentOnce('GET', async () => {
    times += 1;
    return new Response('{}', { status: 503 });
  });
  assert.equal(response.status, 503);
  assert.equal(times, 1);
});

test('a read stopped by whoever sent it is not sent again, and fails as it was stopped', async () => {
  let times = 0;
  const stop = new AbortController();
  stop.abort();
  const send = async () => {
    times += 1;
    return fetch('http://127.0.0.1:9/', { signal: stop.signal });
  };
  await assert.rejects(sentOnce('GET', send), (err: unknown) => stopped(err));
  assert.equal(times, 1);
});
