import assert from 'node:assert/strict';
import { test } from 'node:test';
import { ApiError } from './sent.ts';
import { LONGEST, MOST, OWN, answered, chunks, requests } from './gathered.ts';

test('reads asked in a moment go in as few requests as hold each to the most paths and the longest address', () => {
  assert.deepEqual(chunks([]), []);
  assert.deepEqual(chunks(['/a', '/b']), [['/a', '/b']]);
  // A hundred projects' four reads: in the order asked, none longer than an address is let be.
  const paths = Array.from({ length: 100 }, (_, n) => [`/projects/shop-${n}/tree`, `/collections?project=shop-${n}`]).flat();
  const made = chunks(paths);
  assert.deepEqual(made.flat(), paths);
  for (const some of made) {
    assert.ok(some.length <= MOST);
    assert.ok(some.map((path) => `get=${encodeURIComponent(path)}&`).join('').length <= LONGEST, `${some.length}`);
  }
  assert.ok(made.length > 1);
  // Never more than the daemon takes, however short each is.
  const short = Array.from({ length: 450 }, (_, n) => `/m${n}`);
  assert.ok(chunks(short).every((some) => some.length <= MOST));
  // One longer than an address is let be on its own still goes, alone.
  const long = `/projects/${'x'.repeat(LONGEST)}/tree`;
  assert.deepEqual(chunks(['/a', long, '/b']), [['/a'], [long], ['/b']]);
});

test('each answer comes to what its route alone would have handed back or thrown', () => {
  assert.deepEqual(answered({ get: '/me', status: 200, body: { name: 'Ada' } }), { body: { name: 'Ada' } });
  assert.deepEqual(answered({ get: '/x', status: 204, body: null }), { body: null });
  const refused = answered({ get: '/projects/shop/tree', status: 403, body: { error: { kind: 'denied', message: 'this key may not read projects' } } });
  assert.ok('error' in refused && refused.error instanceof ApiError);
  assert.equal(refused.error.status, 403);
  assert.equal(refused.error.kind, 'denied');
  assert.equal(refused.error.message, 'this key may not read projects');
  // Words said as a string, or nothing said at all.
  const plain = answered({ get: '/y', status: 500, body: { error: 'it broke' } });
  assert.ok('error' in plain && plain.error.message === 'it broke' && plain.error.kind === 'error');
  const bare = answered({ get: '/z', status: 502, body: null });
  assert.ok('error' in bare && bare.error.message === 'The request failed (502).');
  // An answer the daemon did not hand back is the daemon not answering it.
  const missing = answered(undefined);
  assert.ok('error' in missing && missing.error.status === 0 && missing.error.kind === 'unavailable');
});

test('reads of one kind go together apart from those of another, each once however often it was asked', () => {
  const asked = [
    { path: '/projects/shop/tree', kind: '' },
    { path: '/appearance', kind: OWN },
    { path: '/projects/shop/outline', kind: '' },
    { path: '/keymap', kind: OWN },
    { path: '/appearance', kind: OWN },
  ];
  assert.deepEqual(requests(asked), [
    ['', ['/projects/shop/tree', '/projects/shop/outline']],
    [OWN, ['/appearance', '/keymap']],
  ]);
  assert.deepEqual(requests([]), []);
});
