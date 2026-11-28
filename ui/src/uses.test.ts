import assert from 'node:assert/strict';
import { test } from 'node:test';
import { changesUse } from './uses.ts';

test('an instance coming or going may change what a project uses, and nothing else an instance says does', () => {
  for (const topic of ['instance.started', 'instance.active', 'instance.finished', 'instance.stopped', 'instance.failed']) {
    assert.equal(changesUse(topic), true, topic);
  }
  for (const topic of ['instance.state', 'instance.updated', 'run.started', 'step.finished']) {
    assert.equal(changesUse(topic), false, topic);
  }
});
