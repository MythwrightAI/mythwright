import assert from 'node:assert/strict';
import { test } from 'node:test';
import type { Line } from './inbox.ts';
import { sentenceOf, wordsOf } from './inbox.ts';
import { agentOf, asksIn, cardCalled, cardTitle, stateOf, wordsShown } from './toldhead.ts';

// What an agent reported of a card it could not do, as the fleet told it: the card and its state, then the agent's
// own words begun with the card and the word it ended with, in the Markdown agents write.
const REPORT = [
  'shop-569: blocked.',
  '',
  '**Why it came back**',
  '- The check needs the network, which the wall keeps from me.',
  '- `cargo xtask check` stops at `offline`.',
  '',
  '**What I need**',
  '1. Let the check reach the network once, or',
  '2. run `cargo xtask check` yourself and say what it printed.',
  '',
  'Nothing was changed in `crates/api`.',
].join('\n');
const SAYS = `shop-569: its agent could not do what it needed, and it is left for a person: ${REPORT}`;

function told(why: string, says: string, place = 'shop-569'): Line {
  return { id: 'in_1', owner: 'user:acct_ada', kind: 'told', about: place, place, from: 'bot:conductor', why, says, count: 1, created: 1, raised: 1, read: null, away: null };
}

test('a told line says the state of what it is about from why it was told, and a card sent back as often as it may be says how often', () => {
  assert.deepEqual(stateOf(told('blocked', SAYS)), { word: 'blocked', called: 'Blocked', tone: 'failed' });
  assert.equal(stateOf(told('review', 'shop-1 waits for a person to review it.'))?.called, 'Needs review');
  assert.equal(stateOf(told('failed', 'Something in the fleet for shop failed.', 'in_1a2b3c4d5e6f'))?.called, 'Failed');
  assert.equal(stateOf(told('left', 'shop-1 is left for a person: no tests.'))?.called, 'Left for a person');
  assert.deepEqual(stateOf(told('left', 'shop-1 was sent back 3 times, which is as often as it may be: it is left for a person.')), { word: 'sent-back', called: 'Sent back 3 times', tone: 'warning' });
  assert.equal(stateOf(told('left', 'shop-1 was sent back 1 time, which is as often as it may be: it is left for a person.'))?.called, 'Sent back once');
  // A blueprint's own reason is none of these, and a line of something said has no state.
  assert.equal(stateOf(told('built', 'The build is green.')), null);
  assert.equal(stateOf({ ...told('blocked', SAYS), kind: 'named' }), null);
});

test('the words under the head of a card say neither the card nor its state again, and a sentence whose subject is the card keeps it', () => {
  const shown = wordsShown(SAYS, 'shop-569');
  assert.ok(shown.startsWith('Its agent could not do what it needed, and it is left for a person:\n\n**Why it came back**'), shown);
  assert.ok(!shown.includes('shop-569'), shown);
  assert.equal(wordsShown('shop-569: blocked. The wall kept the network from me.', 'shop-569'), 'The wall kept the network from me.');
  assert.equal(wordsShown('shop-1 is left for a person: no tests.', 'shop-1'), 'shop-1 is left for a person: no tests.');
  assert.equal(wordsShown('shop-1: Ada asks: which total?', 'shop-1'), 'Ada asks: which total?');
  // Another card's id is no prefix of this one's.
  assert.equal(wordsShown('shop-12: its agent could not do it.', 'shop-1'), 'shop-12: its agent could not do it.');
  // The agent's word is taken only where it is one word and a full stop, on the first line.
  assert.equal(wordsShown('shop-1: it is left for a person: shop-1: blocked on the wall.', 'shop-1'), 'It is left for a person: shop-1: blocked on the wall.');
});

test('a tab of a line about a card is called by its title and state, never by the card and its state twice', () => {
  const line = told('blocked', SAYS);
  assert.equal(cardCalled(line, 'Make the check run offline'), 'Make the check run offline · Blocked');
  assert.equal(cardCalled(line, 'Make the check run offline', true), 'Make the check run offline · Blocked');
  assert.equal(cardCalled(line, 'A title much longer than any tab has room for, by far'), 'A title much longer than any… · Blocked');
  assert.equal(cardCalled(told('built', 'shop-569: built.'), 'Make it'), 'Make it');
  // Until the card is read it is called as a line is.
  assert.equal(cardCalled(line, null), null);
  // Called as before, by its first sentence, it said the card and its state twice.
  assert.equal(sentenceOf(line), 'shop-569: its agent could not do what it needed, and it is left for a person: shop-569: blocked.');
  assert.equal(cardTitle({ title: '  Fix it ' }, 'shop-1'), 'Fix it');
  assert.equal(cardTitle({ title: '' }, 'shop-1'), 'shop-1');
  // Whose words it hands on is what the line kept; one told before that was kept says nobody's.
  assert.equal(agentOf({ ...line, agent: 'shop-worker-1' }), 'shop-worker-1');
  assert.equal(agentOf(line), null);
  assert.equal(agentOf({ ...line, agent: ' ' }), null);
  assert.equal(agentOf({ ...line, kind: 'named', agent: 'shop-worker-1' }), null);
});

test('what an agent asks of a person is set apart by its heading, to the next heading, and by a line ending in a colon with its list', () => {
  const asked = asksIn(wordsShown(SAYS, 'shop-569'));
  assert.equal(asked.asks, '**What I need**\n1. Let the check reach the network once, or\n2. run `cargo xtask check` yourself and say what it printed.');
  assert.ok(asked.before.endsWith('`cargo xtask check` stops at `offline`.'), asked.before);
  assert.equal(asked.after, 'Nothing was changed in `crates/api`.');
  // A heading over words and no list: to the next heading.
  assert.deepEqual(asksIn('**What I need**\nThe network, once.\n\nOr the output.\n**Done**\nThe rest.'), { before: '', asks: '**What I need**\nThe network, once.\n\nOr the output.', after: '**Done**\nThe rest.' });
  // A heading of `#`, ended by the next.
  const hashed = asksIn('Done most of it.\n\n## Questions for you\n- Which total?\n\n## What I did\nThe cart.');
  assert.deepEqual(hashed, { before: 'Done most of it.', asks: '## Questions for you\n- Which total?', after: '## What I did\nThe cart.' });
  // A line that says what is needed, ending in a colon, and the list after it: that far and no further.
  const listed = asksIn('It stops at the wall.\nWhat I need from a person:\n\n1. the network\n   once\n2. or the output\n\nThe rest is done.');
  assert.deepEqual(listed, { before: 'It stops at the wall.', asks: 'What I need from a person:\n\n1. the network\n   once\n2. or the output', after: 'The rest is done.' });
  // Nothing guessed: words with no such heading or list, a heading of something else, and a heading inside a block of code.
  assert.equal(asksIn('I need the network.').asks, null);
  assert.equal(asksIn('**Why it came back**\n- the wall').asks, null);
  assert.equal(asksIn('What I need:\nthe network').asks, null);
  assert.equal(asksIn('```\n## What I need\n- x\n```').asks, null);
});

test('the inbox says a told line short without its Markdown marks', () => {
  const said = wordsOf(told('blocked', SAYS));
  for (const mark of ['**', '`', '- The', '1. Let']) assert.ok(!said.includes(mark), `${mark} in ${said}`);
  assert.ok(said.startsWith('shop-569: its agent could not do what it needed, and it is left for a person: shop-569: blocked. Why it came back The check needs the network'), said);
  assert.equal(wordsOf(told('built', '## Built\nSee [the preview](https://example.com/p) or https://example.com/q.')), 'Built See the preview or https://example.com/q.');
});
