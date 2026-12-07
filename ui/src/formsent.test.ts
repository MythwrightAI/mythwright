import { test } from 'node:test';
import assert from 'node:assert/strict';
import { answerSaid, answersAsked, sentOf, withSent } from './formsent.ts';

test('a send told while the list was read is put first, and one told twice is kept once', () => {
  const ada = { seq: 4, at: 400, answers: { name: 'Ada' } };
  const read = [ada];
  const told = { seq: 9, at: 900, answers: { name: 'Bo' } };
  assert.deepEqual(
    withSent(read, [told, told, ada]).map((one) => one.answers.name),
    ['Bo', 'Ada'],
  );
  assert.equal(withSent(read, [ada]), read, 'nothing new leaves the list as it was');
});

test('only a send of this form of this project is taken from what is told', () => {
  const event = { seq: 3, data: { project: 'shop', table: 'leads', form: 'form_a', at: 30, answers: { name: 'Ada' } } };
  assert.deepEqual(sentOf(event, 'shop', 'form_a'), { seq: 3, at: 30, answers: { name: 'Ada' } });
  assert.equal(sentOf(event, 'shop', 'form_b'), null);
  assert.equal(sentOf(event, 'home', 'form_a'), null);
});

test('an answer is read back in words', () => {
  assert.equal(answerSaid(['red', 'blue']), 'red, blue');
  assert.equal(answerSaid(true), 'Yes');
  assert.equal(answerSaid(false), 'No');
  assert.equal(answerSaid(1200), '1200');
  assert.equal(answerSaid(null), '—');
});

test('a send is read back in the order the form asks, each by its words, and what it no longer asks after', () => {
  const questions = [{ field: 'name', ask: 'Your name' }, { field: 'figure' }];
  assert.deepEqual(answersAsked({ figure: 9, gone: 'x', name: 'Ada' }, questions), [
    ['Your name', 'Ada'],
    ['figure', 9],
    ['gone', 'x'],
  ]);
});
