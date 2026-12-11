import { test } from 'node:test';
import assert from 'node:assert/strict';
import { begunFor, conditionWords, lastSaid, making, putIn, sent, sentence, stepOf, unfilled, usualWords, withConditions } from './automations.ts';
import type { Automation, Making, Saying, Step } from './automations.ts';
import type { Field } from './table.ts';

const field = (name: string, kind: string, more: Partial<Field> = {}): Field => ({ name, kind, of: [], required: false, ...more });
const FIELDS: Field[] = [
  field('title', 'text', { required: true }),
  field('seconds', 'number'),
  field('time', 'text', { label_chosen: 'How long' }),
  field('result', 'choice', { of: ['passed', 'failed'] }),
  field('public', 'flag'),
];
const AS: Saying = { fields: FIELDS, say: (_, thing) => thing, who: (actor) => (actor === 'user:me' ? 'you' : actor.split(':')[1]!), channel: (name) => name, what: 'row' };
const slow = { field: 'seconds', is: 'gt', value: 1200 };
const tell: Step = { do: 'tell', to: ['user:me'], says: 'x' };

test('what one does is a sentence', () => {
  const said = (when: Making['when'], conditions: Making['conditions'], ...steps: Step[]) => sentence({ when, conditions, steps }, AS);
  assert.equal(said('matches', [slow], tell), 'When a row comes to match Seconds is greater than 1200, send you an inbox message.');
  assert.equal(said('matches', [slow, { field: 'result', is: 'any', value: ['failed'] }], tell), 'When a row comes to match Seconds is greater than 1200 and Result is any of failed, send you an inbox message.');
  assert.equal(said('matches', [], tell), 'When a row is added, send you an inbox message.');
  assert.equal(said('added', [], { do: 'say', channel: 'shop', says: 'x' }), 'When a row is added, say it in #shop.');
  assert.equal(said('changed', [{ field: 'public', is: 'checked' }], { do: 'ring', to: ['user:me'], says: 'x' }), 'When a row is added or changed and Public is checked, send you an inbox notice.');
  assert.equal(
    said('matches', [slow], { do: 'ring', to: ['user:Bo'], says: 'x' }, { do: 'set', field: 'result', to: 'failed' }, { do: 'ask', agent: 'ada', says: 'x' }),
    'When a row comes to match Seconds is greater than 1200, send Bo an inbox notice, set Result to failed and ask ada.',
  );
  assert.equal(said('matches', [slow]), 'When a row comes to match Seconds is greater than 1200, do nothing.');
  assert.equal(conditionWords({ field: 'time', is: 'contains', value: '20 min' }, FIELDS, AS.say), 'How long contains 20 min');
});

test('the words a new one says name what it is about, and follow its conditions until somebody writes their own', () => {
  assert.equal(usualWords(FIELDS, []), '{Title}');
  assert.equal(usualWords(FIELDS, [slow]), '{Title}, Seconds {Seconds}');
  const begun = begunFor('user:me', FIELDS);
  assert.deepEqual(begun.steps, [{ do: 'tell', to: ['user:me'], says: '{Title}' }]);
  const held = withConditions(begun, [slow], FIELDS);
  assert.deepEqual(held.steps, [{ do: 'tell', to: ['user:me'], says: '{Title}, Seconds {Seconds}' }]);
  const own = { ...held, steps: [{ ...held.steps[0]!, says: 'mine' } as Step] };
  assert.deepEqual(withConditions(own, [], FIELDS).steps, own.steps);
});

test('what is sent is what its row keeps, and is read back as it was made', () => {
  const made: Making = { title: ' Slow builds ', when: 'matches', conditions: [slow], steps: [tell], limit: null };
  assert.deepEqual(sent('builds', made), { title: 'Slow builds', table: 'builds', when: 'matches', if: JSON.stringify([slow]), then: JSON.stringify([tell]), limit: null });
  assert.equal(sent('builds', { ...made, conditions: [] }).if, '');
  const kept = { id: 'a', project: 'shop', title: 'Slow', table: 'builds', table_called: 'Builds', when: null, if: [slow], then: [tell], on: true, limit: 5, wrong: null } as Automation;
  assert.deepEqual(making(kept), { title: 'Slow', when: 'matches', conditions: [slow], steps: [tell], limit: 5 });
  assert.equal(making({ ...kept, then: undefined }), null);
});

test('what is still to be filled in is said, and nothing where it can be saved', () => {
  const made: Making = { title: '', when: 'matches', conditions: [slow], steps: [tell], limit: null };
  assert.equal(unfilled(made, FIELDS), null);
  assert.equal(unfilled({ ...made, conditions: [{ field: 'seconds', is: 'gt' }] }, FIELDS), 'Fill in what Seconds is compared with');
  assert.equal(unfilled({ ...made, conditions: [{ field: 'public', is: 'checked' }] }, FIELDS), null);
  assert.equal(unfilled({ ...made, steps: [] }, FIELDS), 'Add something to do');
  assert.equal(unfilled({ ...made, steps: [{ do: 'tell', to: [], says: 'x' }] }, FIELDS), 'Choose whom to tell');
  assert.equal(unfilled({ ...made, steps: [{ do: 'tell', to: ['user:me'], says: ' ' }] }, FIELDS), 'Write what it says');
  assert.equal(unfilled({ ...made, steps: [stepOf('say', { me: 'user:me', says: 'x', channel: '', agent: '', field: '' })] }, FIELDS), 'Choose a channel');
});

test('when one last acted is said, what went wrong, and how often it was held back', () => {
  const one = { id: 'a', project: 'shop', title: 'Slow', table: 'builds', table_called: 'Builds', when: 'matches', if: [], then: [tell], on: true, limit: null, wrong: null } as Automation;
  const ago = () => '3 min ago';
  const words = (more: Partial<Automation>) => lastSaid({ ...one, ...more }, ago).map((line) => line.words);
  const last = { at: 1, record: 'r', title: 'gate', came: '', count: 0 };
  assert.deepEqual(words({}), ['Not acted yet']);
  assert.deepEqual(words({ last }), ['Last acted 3 min ago on gate']);
  assert.deepEqual(words({ last: { ...last, came: null } }), ['Acting on gate']);
  assert.deepEqual(words({ last: { ...last, came: 'no channel' } }), ['Could not act 3 min ago on gate: no channel']);
  assert.deepEqual(words({ last: { ...last, came: 'no channel' }, wrong: 'no channel' }), ['no channel']);
  assert.deepEqual(words({ last, held: { ...last, came: 'limit', count: 3 } }), ['Held back 3 times in the last hour: past 60 an hour', 'Last acted 3 min ago on gate']);
});

test('a property is put into the words where the cursor is', () => {
  assert.deepEqual(putIn('', 'Title', 0, 0), { words: '{Title}', at: 7 });
  assert.deepEqual(putIn('It took', 'Seconds', 7, 7), { words: 'It took {Seconds}', at: 17 });
  assert.deepEqual(putIn('a  b', 'T', 2, 2), { words: 'a {T} b', at: 5 });
});
