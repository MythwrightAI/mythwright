import assert from 'node:assert/strict';
import { test } from 'node:test';
import { elapsedSaid, heard, partialOf, planOf, sketchOf, stageOf, threadOf, UNWATCHED } from './making.ts';
import type { Watched } from './making.ts';

const thread = threadOf('@-topics-3', 'v1', 7);
const event = (topic: string, data: Record<string, unknown>) => ({ topic, data });

test('the turn that makes a visual is known by the conversation of its asking', () => {
  assert.equal(thread, 'visual:@-topics-3:v1:7');
  const started = heard(UNWATCHED, thread, event('agent.turn.started', { turn: 't1', thread }));
  assert.equal(started.turn, 't1');
  assert.equal(heard(UNWATCHED, thread, event('agent.turn.started', { turn: 't2', thread: 'visual:@-topics-3:v1:6' })), UNWATCHED, 'an asking since replaced is not this one');
  assert.equal(heard(started, thread, event('agent.output', { turn: 't9', text: 'other' })), started, "another turn's words are not its");
  const late = heard(UNWATCHED, thread, event('agent.output', { turn: 't1', thread, text: 'Plan: a dot.' }));
  assert.deepEqual([late.turn, late.said], ['t1', 'Plan: a dot.'], 'its words known by their conversation where its beginning was not seen');
});

test('what its program prints is gathered in order, and its end says what it cost', () => {
  let watched: Watched = heard(UNWATCHED, thread, event('agent.turn.queued', { turn: 't1', thread }));
  watched = heard(watched, thread, event('agent.output', { turn: 't1', text: 'Plan: a dot crosses.' }));
  watched = heard(watched, thread, event('agent.output', { turn: 't1', text: '```html' }));
  assert.equal(watched.said, 'Plan: a dot crosses.\n```html');
  watched = heard(watched, thread, event('agent.turn.finished', { turn: 't1', ok: true, cost_usd: 0.03 }));
  assert.deepEqual([watched.ended, watched.cost], [true, 0.03]);
  assert.equal(heard(watched, thread, event('agent.turn.started', { turn: 't1', thread })).said, watched.said, 'started again after a restart, what was seen is kept');
});

test('the stage is reading until it says something, planning until the page begins, drawing as it is written, and checking once it ended', () => {
  assert.equal(stageOf(UNWATCHED), 'reading');
  assert.equal(stageOf({ ...UNWATCHED, said: 'Plan: a grid turns.' }), 'planning');
  assert.equal(stageOf({ ...UNWATCHED, said: 'Plan: a grid.\n```html\n<!doctype html>' }), 'drawing');
  assert.equal(stageOf({ ...UNWATCHED, said: '<!doctype html><p>' }), 'drawing');
  assert.equal(stageOf({ ...UNWATCHED, said: 'x', ended: true }), 'checking');
});

test('the plan is what was said before the page, without its label or the tools reached for, at most three sentences', () => {
  assert.equal(planOf('Plan: A dot moves. Then it stops!\n[Read]\nThe grid turns. A fourth one.\n```html\n<p>'), 'A dot moves. Then it stops! The grid turns.');
  assert.equal(planOf('Plan: still writing the first'), 'still writing the first');
  assert.equal(planOf(''), '');
});

test('the page as far as it is written is what follows its block of code, to where the block ends', () => {
  assert.equal(partialOf('Plan: x.\n```html\n<!doctype html><p>A'), '<!doctype html><p>A');
  assert.equal(partialOf('```html\n<p>A</p>\n```\nEnjoy.'), '<p>A</p>\n');
  assert.equal(partialOf('Plan: no page yet'), null);
});

test('a sketch draws what is written without its scripts, a tag cut short taken off and a style begun closed', () => {
  assert.equal(sketchOf('<!doctype html><style>p{color:red}</style><p>A dot</p><di'), '<!doctype html><style>p{color:red}</style><p>A dot</p>');
  assert.equal(sketchOf('<p>A</p><script>let x = 1;</script><p>B</p><script>let'), '<p>A</p><p>B</p>');
  assert.equal(sketchOf('<div>a</div><style>div{color:'), '<div>a</div><style>div{color:</style>');
  assert.equal(sketchOf('<!doctype html><title>Grid</title><style>p{'), null, 'nothing that shows yet');
  assert.equal(sketchOf(null), null);
});

test('the time it has taken is said as a clock says it', () => {
  assert.deepEqual([elapsedSaid(0), elapsedSaid(42_400), elapsedSaid(725_000), elapsedSaid(-5)], ['0:00', '0:42', '12:05', '0:00']);
});
