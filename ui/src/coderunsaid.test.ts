import assert from 'node:assert/strict';
import { test } from 'node:test';
import { endedSaid, languageOf, runnerOf } from './coderunsaid.ts';
import type { CodeStatus, Outcome } from './coderunsaid.ts';

const status: CodeStatus = {
  package: 'blocks',
  runners: [
    { name: 'python', languages: ['python', 'py'], gpu: false, tool: 'python3', ready: true, why: null },
    { name: 'card', languages: ['card'], gpu: true, tool: 'kc', ready: false, why: 'No kc here.' },
  ],
  wall: { held: true },
  gpu: null,
  allowed: { open: false, gpu: false },
  may: true,
};

test('a block names its language by the first word of its fence, in small letters', () => {
  assert.equal(languageOf('Python title="x"'), 'python');
  assert.equal(languageOf('  c  '), 'c');
  assert.equal(languageOf(''), '');
  assert.equal(languageOf(null), '');
});

test('a block has a runner where running blocks is on and one runs its language, whether or not it is ready here', () => {
  assert.equal(runnerOf(status, 'PY')?.name, 'python');
  assert.equal(runnerOf(status, 'card')?.ready, false);
  assert.equal(runnerOf(status, 'cobol'), null);
  assert.equal(runnerOf(null, 'python'), null, 'off, nothing runs');
});

test('how a run ended is said by its code, or the signal that ended it, how long it took, and how long it took to build', () => {
  const ran: Outcome = { runner: 'c', stage: 'run', output: '', errors: '', exit: 0, signal: null, ms: 12, built_ms: 340, stopped: null, cut: false, walled: true, gpu: null };
  assert.equal(endedSaid(ran), 'Exit code 0 · 12 ms, built in 340 ms');
  assert.equal(endedSaid({ ...ran, exit: null, signal: 9, ms: 10_004, built_ms: null }), 'Ended by signal 9 · 10.0 s');
  assert.equal(endedSaid({ ...ran, stage: 'build', exit: 1, ms: 80 }), 'Did not build (80 ms)');
});
