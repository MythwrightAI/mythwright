import assert from 'node:assert/strict';
import { test } from 'node:test';
import { brief, byFolder, checkCame, checksSaid, compared, fillShown, jsonDiff, namesIn, paramsOf, queryLines, routeOf } from './saved.ts';
import type { SavedRequest } from './saved.ts';
import { filled } from './tryroute.ts';
import type { Route } from './tryroute.ts';

const item: Route = { method: 'GET', path: '/api/board/items/{id}', area: 'The board', scope: '`board:read`', scopes: ['board:read'], does: 'A card.' };
const meta: Route = { method: 'GET', path: '/api/meta', area: 'Signing in', scope: 'none', scopes: [], does: 'Meta.' };

test('each name is found once in the order it first comes, as the daemon reads one', () => {
  assert.deepEqual(namesIn('/api/{{ card }}/{{count}}?{{card}}&{{}}&{{a b}}&{{token}}'), ['card', 'count', 'token']);
  assert.deepEqual(namesIn('nothing {here} {{ }}'), []);
});

test('a variable is filled where it is, a secret is left as its name, and what is neither is said', () => {
  const vars = { card: 'shop-1', count: 3, on: true };
  const shown = fillShown('/api/board/items/{{card}}?n={{count}}&on={{on}}&t={{token}}&x={{nowhere}}', vars, ['token']);
  assert.equal(shown.text, '/api/board/items/shop-1?n=3&on=true&t={{token}}&x={{nowhere}}');
  assert.deepEqual(shown.missing, ['nowhere']);
  assert.deepEqual(shown.secrets, ['token']);
  // A variable of the same name as a secret is the variable, as the daemon fills it.
  assert.equal(fillShown('{{card}}', vars, ['card']).text, 'shop-1');
});

test("a path's parts keep each name as it is written, and the rest is encoded", () => {
  assert.deepEqual(filled(item.path, { id: '{{card}}' }), { path: '/api/board/items/{{card}}', missing: [] });
  assert.deepEqual(filled(item.path, { id: 'a {{card}}/b' }), { path: '/api/board/items/a%20{{card}}%2Fb', missing: [] });
});

test('a query is kept a parameter a line and read back as it was', () => {
  const params = [
    { name: 'status', value: 'ready' },
    { name: ' ', value: 'dropped' },
    { name: 'q', value: 'a=b {{x}}' },
  ];
  assert.equal(queryLines(params), 'status=ready\nq=a=b {{x}}');
  assert.deepEqual(paramsOf('status=ready\n\nq=a=b {{x}}\nflag'), [
    { name: 'status', value: 'ready' },
    { name: 'q', value: 'a=b {{x}}' },
    { name: 'flag', value: '' },
  ]);
  assert.deepEqual(paramsOf(undefined), []);
});

test('a saved request is a request of the route its method and path fit', () => {
  assert.deepEqual(routeOf({ method: 'GET', path: '/api/board/items/{{card}}' }, [meta, item]), { route: item, values: { id: '{{card}}' } });
  assert.deepEqual(routeOf({ method: 'GET', path: '/api/meta' }, [item, meta]), { route: meta, values: {} });
  assert.equal(routeOf({ method: 'POST', path: '/api/meta' }, [item, meta]), null);
});

test('saved requests are listed by folder, the one of none first and the rest by name', () => {
  const one = (id: string, folder?: string): SavedRequest => ({ id, project: 'shop', number: 1, created: 0, created_by: 'user:a', data: { title: id, method: 'GET', path: '/api/meta', folder } });
  const folders = byFolder([one('a', 'Cards'), one('b'), one('c', 'Board'), one('d', 'Cards'), one('e', ' ')]);
  assert.deepEqual(
    folders.map(([folder, all]) => [folder, all.map((saved) => saved.id)]),
    [
      ['', ['b', 'e']],
      ['Board', ['c']],
      ['Cards', ['a', 'd']],
    ],
  );
});

test('two JSON values differ where they differ, each place once, an object by key and a list by place', () => {
  const was = { id: 'shop-1', title: 'Pack', labels: ['a', 'b'], moved: { at: 1 }, gone: true, 'odd key': 1 };
  const now = { id: 'shop-1', title: 'Pack it', labels: ['a'], moved: { at: 2, by: 'ada' }, 'odd key': 2 };
  assert.deepEqual(jsonDiff(was, now), [
    { at: '$.title', kind: 'changed', was: 'Pack', now: 'Pack it' },
    { at: '$.labels[1]', kind: 'removed', was: 'b' },
    { at: '$.moved.at', kind: 'changed', was: 1, now: 2 },
    { at: '$.moved.by', kind: 'added', now: 'ada' },
    { at: '$.gone', kind: 'removed', was: true },
    { at: '$["odd key"]', kind: 'changed', was: 1, now: 2 },
  ]);
  assert.deepEqual(jsonDiff({ a: [1, { b: null }] }, { a: [1, { b: null }] }), []);
  assert.deepEqual(jsonDiff([1], { 0: 1 }), [{ at: '$', kind: 'changed', was: [1], now: { 0: 1 } }]);
});

test('two answers are compared as JSON where both are, else by their text', () => {
  assert.deepEqual(compared('{"n": 1}', '{"n": 2}'), { json: true, changes: [{ at: '$.n', kind: 'changed', was: 1, now: 2 }] });
  assert.deepEqual(compared('same', 'same'), { json: false, changes: [] });
  assert.equal(compared('one', '{"n": 2}').changes.length, 1);
  assert.equal(brief('x'.repeat(100), 10), `"${'x'.repeat(8)}…`);
});

test('a kept line of a check is read as whether it passed, the check and why it failed', () => {
  assert.deepEqual(checkCame('passed: status is 200'), { passed: true, check: 'status is 200' });
  assert.deepEqual(checkCame('failed: status is 200: it was 404'), { passed: false, check: 'status is 200', why: 'it was 404' });
  assert.deepEqual(checkCame('failed: $.a["b: c"] equals "x: y": it was "z"'), { passed: false, check: '$.a["b: c"] equals "x: y"', why: 'it was "z"' });
  assert.deepEqual(checkCame('failed: $.id exists: nothing is at `$.id`'), { passed: false, check: '$.id exists', why: 'nothing is at `$.id`' });
  assert.deepEqual(checkCame('failed: within 5 ms: it took 9 ms'), { passed: false, check: 'within 5 ms', why: 'it took 9 ms' });
});

test('what the checks came to is said in a few words, and nothing where nothing was checked', () => {
  assert.equal(checksSaid({ checks: ['passed: status is 200', 'failed: within 5 ms: it took 9 ms'] }), '1 of 2 checks passed');
  assert.equal(checksSaid({ checks: ['passed: status is 200'] }), '1 of 1 check passed');
  assert.equal(checksSaid({}), null);
  assert.equal(checksSaid({ checks: [] }), null);
});
