import assert from 'node:assert/strict';
import { test } from 'node:test';
import { folderOf, kindOf, mayRemove, removalAsked } from './tableremoved.ts';

const reading = { name: 'reading', store: 'local' };
const docs = { name: 'docs', store: 'documents', at: 'docs' };

test('a table is offered to be removed to whoever may make one and change its rows and its columns', () => {
  assert.equal(mayRemove(['projects', 'records', 'columns'], reading), true);
  assert.equal(mayRemove(['projects:write', 'records:write', 'columns'], docs), true);
  assert.equal(mayRemove(['projects', 'records'], reading), false, 'its columns too');
  assert.equal(mayRemove(['projects', 'columns', 'records:read'], reading), false, 'its rows too');
  assert.equal(mayRemove(['projects:read', 'records', 'columns'], reading), false, 'what making one takes too');
  assert.equal(mayRemove(['*'], reading), true);
});

test('the board and a table whose rows the program reads are offered to nobody', () => {
  assert.equal(mayRemove(['*'], { name: 'board', store: 'local', model: 'card' }), false);
  assert.equal(mayRemove(['*'], { name: 'fills', store: 'local', model: 'fill' }), false);
});

test('a table kept as files keeps them in its folder, the whole project where it says so, and one kept here in none', () => {
  assert.equal(folderOf(reading), null);
  assert.equal(folderOf({ name: 'notes', store: 'service' }), null);
  assert.equal(folderOf(docs), 'docs');
  assert.equal(folderOf({ name: 'docs', store: 'documents', at: '.' }), '');
  assert.equal(folderOf({ name: 'screens', store: 'mockups' }), 'screens');
  assert.equal(folderOf({ name: 'cards', store: 'files' }), 'cards');
  assert.deepEqual([kindOf(reading), kindOf(docs), kindOf({ name: 'screens', store: 'mockups' })], ['table', 'library', 'mockups']);
});

test('the question says what goes with it, where its files go, that nothing is called its name, and how it comes back', () => {
  const asked = removalAsked(reading, 'Reading', 'Shop', 30);
  assert.equal(asked.heading, 'Remove Reading?');
  assert.equal(asked.button, 'Remove');
  assert.equal(
    asked.says,
    'Reading goes to the Trash with its rows, the history of each with what was said and attached on it, its columns and its views. Nothing shows it while it is there, and no other table of Shop is called reading. Restore in the Trash gives it back whole, where it was, for 30 days.',
  );
  const library = removalAsked(docs, 'Docs', 'Shop', null);
  assert.match(library.says, /^Docs goes to the Trash with its documents, with what was said on each\. Its files leave Shop's folder \(docs\) with it\./);
  assert.match(library.says, /for as long as nobody deletes it for good\.$/);
  assert.match(removalAsked({ ...docs, at: '.' }, 'Docs', 'Shop', 1).says, /Its files are the whole of Shop's folder, and stay where they are\..*for a day\.$/);
  assert.match(removalAsked(reading, 'Reading', 'Shop', 0).says, /This factory keeps nothing deleted: it cannot be given back\.$/);
  assert.match(removalAsked(reading, 'Reading', 'Shop', undefined).says, /where it was\.$/);
});
