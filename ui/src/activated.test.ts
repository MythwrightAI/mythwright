import assert from 'node:assert/strict';
import { test } from 'node:test';
import { activatesSaid, isUsual, notRunning } from './activated.ts';

const REACTIONS = 'std/agent-reactions';
const running = (...names: string[]) => names.map((blueprint, at) => ({ blueprint, instance: `in_${at}` }));

test('what an agent activates is said in a few words, the usual named as such', () => {
  const cases: [string, { said: string[]; blueprints: string[] }, string][] = [
    ['said as nothing, the usual', { said: [], blueprints: [REACTIONS] }, `${REACTIONS}, the usual`],
    ['said as the usual', { said: ['usual'], blueprints: [REACTIONS] }, `${REACTIONS}, the usual`],
    ['none', { said: ['none'], blueprints: [] }, 'nothing'],
    ['one of its own beside the usual', { said: ['usual', 'noted'], blueprints: [REACTIONS, 'noted'] }, `${REACTIONS}, noted`],
    ['one of its own in its place', { said: ['noted'], blueprints: ['noted'] }, 'noted'],
  ];
  for (const [what, activates, said] of cases) assert.equal(activatesSaid({ ...activates, running: [] }), said, what);
  assert.ok(isUsual([]) && isUsual(['usual']) && !isUsual(['none']) && !isUsual(['usual', 'noted']));
});

test('what it names and is not running now is said apart', () => {
  assert.deepEqual(notRunning({ said: [], blueprints: [REACTIONS], running: running(REACTIONS) }), []);
  assert.deepEqual(notRunning({ said: ['usual', 'noted'], blueprints: [REACTIONS, 'noted'], running: running(REACTIONS) }), ['noted']);
});
