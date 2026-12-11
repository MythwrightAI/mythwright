import assert from 'node:assert/strict';
import { test } from 'node:test';
import { builtIn, nameOfFile, nameWrong, ownFound, ownParts } from './ownemoji.ts';
import type { Own } from './ownemoji.ts';
import { shortcodeOf } from './reactions.ts';

const own = (name: string): Own => ({ name, kind: 'image/png', bytes: 10, by: 'user:mira', by_name: 'Mira', at: 1 });
const all = [own('shipit'), own('party-parrot'), own('lgtm')];

test('a name of the factory’s own between colons is its emoji, and anything else stays as it was written', () => {
  const parts = ownParts('ready :shipit: and :nope: then :lgtm:', all);
  assert.deepEqual(
    parts.map((part) => (typeof part === 'string' ? part : `[${part.own.name}]`)),
    ['ready ', '[shipit]', ' and :nope: then ', '[lgtm]'],
  );
  assert.deepEqual(ownParts('no emoji here', all), ['no emoji here']);
  assert.deepEqual(ownParts(':shipit:', []), [':shipit:'], 'one the reader does not see is its name');
  assert.deepEqual(
    ownParts(':shipit::lgtm:', all).map((part) => (typeof part === 'string' ? part : part.own.name)),
    ['shipit', 'lgtm'],
  );
});

test('the factory’s own are found by what is typed, those whose name begins with it first', () => {
  assert.deepEqual(
    ownFound('it', all).map((one) => one.name),
    ['shipit'],
  );
  assert.deepEqual(
    ownFound('par', all).map((one) => one.name),
    ['party-parrot'],
  );
  assert.deepEqual(
    ownFound('t', [own('ttt'), own('lgtm')]).map((one) => one.name),
    ['ttt', 'lgtm'],
  );
  assert.equal(ownFound('', all).length, 3);
  assert.deepEqual(
    ownFound(':party_parrot', all).map((one) => one.name),
    ['party-parrot'],
  );
});

test('a new one’s name is said wrong as the daemon would say it', () => {
  assert.equal(nameWrong('shipit2', all), null);
  assert.match(nameWrong('', all)!, /Give it a name/);
  assert.match(nameWrong('s', all)!, /2 to 32/);
  assert.match(nameWrong('Ship', all)!, /lower-case/);
  assert.match(nameWrong('shipit', all)!, /already/);
  assert.match(nameWrong('thumbs_up', all)!, /built-in/);
  assert.equal(builtIn('rocket'), true);
  assert.equal(builtIn('shipit'), false);
});

test('a picture’s file name is made a name', () => {
  assert.equal(nameOfFile('Party Parrot.GIF'), 'party-parrot');
  assert.equal(nameOfFile('ship_it!.png'), 'ship_it');
  assert.equal(nameOfFile('a'.repeat(40) + '.png'), 'a'.repeat(32));
});

test('one of the factory’s own is offered by its name as its shortcode', () => {
  assert.equal(shortcodeOf(':shipit:'), 'shipit');
  assert.equal(shortcodeOf('👍'), 'thumbs_up');
});
