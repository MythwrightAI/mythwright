import assert from 'node:assert/strict';
import { test } from 'node:test';
import { changesUse, usesOf } from './uses.ts';

test('an instance coming or going may change what a project uses, and nothing else an instance says does', () => {
  for (const topic of ['instance.started', 'instance.active', 'instance.finished', 'instance.stopped', 'instance.failed']) {
    assert.equal(changesUse(topic), true, topic);
  }
  for (const topic of ['instance.state', 'instance.updated', 'run.started', 'step.finished']) {
    assert.equal(changesUse(topic), false, topic);
  }
});

test('what runs in a project is each name alive there once, whatever version, and nothing of no project', () => {
  const uses = usesOf([
    { blueprint: 'std/board@16', project: 'shop' },
    { blueprint: 'std/role@7', project: 'shop' },
    { blueprint: 'std/role@7', project: 'shop' },
    { blueprint: 'std/board', project: 'shop' },
    { blueprint: 'research', project: 'blog' },
    { blueprint: 'std/bot@4', project: null },
  ]);
  assert.deepEqual(uses, { shop: { applied: ['std/board', 'std/role'] }, blog: { applied: ['research'] } });
});
