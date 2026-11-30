import assert from 'node:assert/strict';
import { test } from 'node:test';
import { bodyOf, bodyToBegin, commandOf, errorOf, sentWith, filled, fromSent, holds, kept, lacking, narrowed, partsOf, queryOf, refusalOf, routeNamed, statusSaid, treeOf } from './tryroute.ts';
import type { Route, Tried } from './tryroute.ts';

const moved: Route = {
  method: 'PATCH',
  path: '/api/board/items/{id}',
  area: 'The board',
  scope: '`board:write`, and what its fields take',
  scopes: ['board:write'],
  does: 'Changes a card.',
  example: { path: '/api/board/items/shop-1', body: { status: 'ready' }, answer: '{"status":"ready"}' },
};
const page: Route = { method: 'GET', path: '/library/{project}/{name}/{*path}', area: 'Served beside the API', scope: '`records:read`', scopes: ['records:read'], does: 'A page.' };
const meta: Route = { method: 'GET', path: '/api/meta', area: 'Signing in, and who is asking', scope: 'none', scopes: [], does: 'What a client needs before signing in.' };

test("a path's parts are read from it, the rest of a path among them", () => {
  assert.deepEqual(partsOf(moved.path), [{ name: 'id', rest: false }]);
  assert.deepEqual(partsOf(page.path), [
    { name: 'project', rest: false },
    { name: 'name', rest: false },
    { name: 'path', rest: true },
  ]);
  assert.deepEqual(partsOf('/api/meta'), []);
});

test('a path is filled from its fields, each part one part and the rest keeping its slashes', () => {
  assert.deepEqual(filled(moved.path, { id: 'shop-1' }), { path: '/api/board/items/shop-1', missing: [] });
  assert.deepEqual(filled(moved.path, { id: 'a b/c' }), { path: '/api/board/items/a%20b%2Fc', missing: [] });
  assert.deepEqual(filled(page.path, { project: 'shop', name: 'docs', path: 'how to/ship.html' }), { path: '/library/shop/docs/how%20to/ship.html', missing: [] });
  assert.deepEqual(filled(page.path, { project: 'shop' }).missing, ['name', 'path']);
});

test('the query is built from the parameters that have a name, each written as a query writes it', () => {
  assert.equal(queryOf([]), '');
  assert.equal(queryOf([{ name: '', value: 'x' }]), '');
  assert.equal(
    queryOf([
      { name: 'topics', value: 'board.**' },
      { name: 'limit', value: '1' },
    ]),
    '?topics=board.**&limit=1',
  );
  assert.equal(queryOf([{ name: 'find', value: 'a&b c' }]), '?find=a%26b%20c');
});

test('what a path as sent fills a route with: its parts and its query', () => {
  assert.deepEqual(fromSent(moved.path, '/api/board/items/shop-1'), { values: { id: 'shop-1' }, params: [] });
  assert.deepEqual(fromSent('/api/events/recent', '/api/events/recent?topics=board.**&limit=1'), {
    values: {},
    params: [
      { name: 'topics', value: 'board.**' },
      { name: 'limit', value: '1' },
    ],
  });
  assert.deepEqual(fromSent(page.path, '/library/shop/docs/a/b.html').values, { project: 'shop', name: 'docs', path: 'a/b.html' });
  // A path the route does not name fills nothing.
  assert.deepEqual(fromSent(moved.path, '/api/board/shop').values, {});
  assert.deepEqual(fromSent(moved.path, '/api/board/items/shop-1/more').values, {});
});

test('a body is checked as JSON before it is sent, and begins as the guide wrote it', () => {
  assert.deepEqual(bodyOf(''), {});
  assert.deepEqual(bodyOf('{"a": 1}'), { value: { a: 1 } });
  assert.match(bodyOf('{a').wrong ?? '', /^The body is not JSON/);
  assert.equal(bodyToBegin(moved), '{\n  "status": "ready"\n}');
  assert.equal(bodyToBegin(meta), '');
  assert.equal(bodyToBegin({ ...moved, example: undefined }), '{}');
});

test('copied as the guide writes a request out, the token is $TOKEN and the address $URL, never what was sent with', () => {
  // The program is what the guide sends with, as the daemon says it; any word here.
  assert.equal(sentWith({ method: 'GET', path: '/api/meta', body: '' }, 'fetch'), 'fetch -s -H "Authorization: Bearer $TOKEN" "$URL/api/meta"');
  assert.equal(
    sentWith({ method: 'PATCH', path: '/api/board/items/shop-1', body: '{\n  "status": "it\'s ready"\n}' }, 'fetch'),
    `fetch -s -X PATCH -H "Authorization: Bearer $TOKEN" -H 'Content-Type: application/json' -d '{"status":"it'\\''s ready"}' "$URL/api/board/items/shop-1"`,
  );
  // A body typed for a method that sends none is not copied.
  assert.equal(sentWith({ method: 'DELETE', path: '/api/groups/g1', body: '{}' }, 'fetch'), 'fetch -s -X DELETE -H "Authorization: Bearer $TOKEN" "$URL/api/groups/g1"');
});

test('copied as the command line, it is `api` with the method, the path and the body', () => {
  assert.equal(commandOf({ method: 'GET', path: '/api/meta', body: '' }, 'mw'), 'mw api GET /api/meta');
  assert.equal(commandOf({ method: 'POST', path: '/api/board/shop/items', body: '{"title": "A card"}' }, 'mw'), `mw api POST /api/board/shop/items --body '{"title":"A card"}'`);
  assert.equal(commandOf({ method: 'GET', path: '/api/rows?find=a b', body: '' }, 'mw'), `mw api GET '/api/rows?find=a b'`);
});

test('a status is said with its words', () => {
  assert.equal(statusSaid(200), '200 OK');
  assert.equal(statusSaid(403), '403 Forbidden');
  assert.equal(statusSaid(299, 'Odd'), '299 Odd');
  assert.equal(statusSaid(299), '299');
});

test('a scope is held by itself, by its whole area, or by everything', () => {
  assert.equal(holds(['board:write'], 'board:write'), true);
  assert.equal(holds(['board'], 'board:write'), true);
  assert.equal(holds(['*'], 'admin'), true);
  assert.equal(holds(['board:read'], 'board:write'), false);
  assert.equal(holds(['board:write'], 'board'), false);
  assert.deepEqual(lacking(moved, ['board:read']), ['board:write']);
  assert.deepEqual(lacking({ scopes: ['emit:<topic>'] }, []), []);
});

test("a refusal by scope says which scope the key does not hold, and the API's sentence is read as it says it", () => {
  assert.equal(refusalOf(403, moved, ['board:read'], 'reader'), 'Refused by scope: reader does not hold board:write.');
  assert.equal(refusalOf(403, moved, ['board:read'], 'you'), 'Refused by scope: you do not hold board:write.');
  assert.equal(refusalOf(403, moved, ['board'], 'reader'), 'Refused: reader does not hold what this takes.');
  assert.equal(refusalOf(200, moved, [], 'reader'), null);
  assert.deepEqual(errorOf('{"error":{"kind":"denied","message":"reader is not allowed to do this (needs `board:write`)"}}'), { kind: 'denied', message: 'reader is not allowed to do this (needs `board:write`)' });
  assert.equal(errorOf('{"status":"ready"}'), null);
  assert.equal(errorOf('not json'), null);
});

test('an answer is folded: what is near the top is open, what is deeper or long begins folded', () => {
  const tree = treeOf({ name: 'shop', items: [{ id: 'a', more: { deep: true } }], none: null, many: Array.from({ length: 60 }, (_, n) => n) });
  assert.equal(tree.kind, 'object');
  assert.equal(tree.said, '4 keys');
  assert.equal(tree.folded, false);
  const [name, items, none, many] = tree.children!;
  assert.deepEqual([name!.key, name!.kind, name!.said], ['name', 'string', '"shop"']);
  assert.deepEqual([items!.at, items!.said, items!.folded], ['$.items', '1 item', false]);
  const first = items!.children![0]!;
  assert.deepEqual([first.at, first.folded], ['$.items[0]', true]);
  assert.deepEqual([first.children![1]!.at, first.children![1]!.said], ['$.items[0].more', '1 key']);
  assert.deepEqual([none!.kind, none!.said], ['null', 'null']);
  assert.deepEqual([many!.said, many!.folded], ['60 items', true]);
  assert.deepEqual(treeOf(3), { at: '$', key: undefined, kind: 'number', said: '3' });
});

test('what was sent is kept newest first, and no more than so many', () => {
  const one = (n: number): Tried => ({ n, route: meta, values: {}, params: [], body: '', as: 'you', asName: 'you', status: 200, ms: 3, at: n });
  let history: Tried[] = [];
  for (let n = 1; n <= 4; n++) history = kept(history, one(n), 3);
  assert.deepEqual(
    history.map((tried) => tried.n),
    [4, 3, 2],
  );
});

test('the routes are narrowed by every word typed, and a line of a page names a route served', () => {
  const routes = [moved, page, meta];
  assert.deepEqual(narrowed(routes, ''), routes);
  assert.deepEqual(narrowed(routes, 'board patch'), [moved]);
  assert.deepEqual(narrowed(routes, 'GET /api/meta'), [meta]);
  assert.deepEqual(narrowed(routes, 'nothing'), []);
  assert.equal(routeNamed('PATCH /api/board/items/{id}', routes), moved);
  assert.equal(routeNamed(' GET /api/meta ', routes), meta);
  assert.equal(routeNamed('GET /api/meta?x=1', routes), meta);
  assert.equal(routeNamed('GET /api/nowhere', routes), null);
  assert.equal(routeNamed('the board', routes), null);
});
