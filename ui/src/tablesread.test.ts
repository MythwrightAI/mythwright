import assert from 'node:assert/strict';
import { test } from 'node:test';
import { againAfter, TABLE_TRIES, unreadAfter } from './tablesread.ts';

test("a failed reading of a project's tables is asked again a few times, each after longer, and then left to the next event", () => {
  const cases: [string, number, number | null][] = [
    ['none failed yet', 0, null],
    ['the first failure', 1, 250],
    ['the second', 2, 500],
    ['the last tried by itself', TABLE_TRIES, 250 * 2 ** (TABLE_TRIES - 1)],
    ['one past the tries', TABLE_TRIES + 1, null],
    ['many past', 40, null],
  ];
  for (const [said, failed, wanted] of cases) assert.equal(againAfter(failed), wanted, said);
});

test("a project is unread from its first failed reading until one comes in, counting the failures, and the others are left as they were", () => {
  const cases: [string, Record<string, number>, string, boolean, Record<string, number>][] = [
    ['a first failure', {}, 'shop', true, { shop: 1 }],
    ['another', { shop: 1 }, 'shop', true, { shop: 2 }],
    ['one of another project', { shop: 2 }, 'docs', true, { shop: 2, docs: 1 }],
    ['read at last', { shop: 2, docs: 1 }, 'shop', false, { docs: 1 }],
    ['read with nothing unread', { docs: 1 }, 'shop', false, { docs: 1 }],
  ];
  for (const [said, unread, project, failed, wanted] of cases) assert.deepEqual(unreadAfter(unread, project, failed), wanted, said);
  const none = {};
  assert.equal(unreadAfter(none, 'shop', false), none, 'what nothing changed is the same, so nothing is drawn again');
});
