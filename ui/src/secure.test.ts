import { strict as assert } from 'node:assert';
import { test } from 'node:test';
import { randomUuid } from './uuid.ts';
import { toClipboard, type Placed } from './clipboard.ts';

const FORM = /^[0-9a-f]{8}-[0-9a-f]{4}-4[0-9a-f]{3}-[89ab][0-9a-f]{3}-[0-9a-f]{12}$/;

test('an id is made where the page has no randomUUID, as on a phone over plain http, in the form of a version 4 UUID', () => {
  const insecure = { getRandomValues: (array: Uint8Array<ArrayBuffer>) => globalThis.crypto.getRandomValues(array) };
  const made = new Set(Array.from({ length: 200 }, () => randomUuid(insecure)));
  assert.equal(made.size, 200);
  for (const id of made) assert.match(id, FORM);
});

test("an id is the browser's own where the page has randomUUID", () => {
  assert.equal(randomUuid({ getRandomValues: (array) => array, randomUUID: () => 'the-browsers-own' }), 'the-browsers-own');
  assert.match(randomUuid(), FORM);
});

/** A document of stand-ins that keeps what was copied the older way. */
function olderWay(copies: boolean) {
  const copied: string[] = [];
  let focused = 0;
  let inPage = 0;
  const box = {
    value: '',
    style: { cssText: '' },
    setAttribute() {},
    select() {},
    remove() {
      inPage--;
    },
  };
  const document = {
    createElement: () => box,
    activeElement: { focus: () => void focused++ },
    body: { append: () => void inPage++ },
    execCommand: (command: string) => {
      if (command === 'copy' && copies) copied.push(box.value);
      return copies;
    },
  } as unknown as Placed['document'];
  return { document, copied, focused: () => focused, inPage: () => inPage };
}

test("text is copied the older way where the page has no clipboard, and the keyboard is given back", async () => {
  const older = olderWay(true);
  await toClipboard('inv_secret', { navigator: {}, document: older.document });
  assert.deepEqual(older.copied, ['inv_secret']);
  assert.equal(older.focused(), 1);
  assert.equal(older.inPage(), 0);
});

test("text is copied the older way where the browser's clipboard refuses", async () => {
  const older = olderWay(true);
  const refusing = { clipboard: { writeText: () => Promise.reject(new Error('not allowed')) } };
  await toClipboard('a line', { navigator: refusing, document: older.document });
  assert.deepEqual(older.copied, ['a line']);
});

test("the browser's own clipboard is used where it is given, and the older way is not", async () => {
  const older = olderWay(true);
  const written: string[] = [];
  await toClipboard('a line', { navigator: { clipboard: { writeText: async (text) => void written.push(text) } }, document: older.document });
  assert.deepEqual(written, ['a line']);
  assert.deepEqual(older.copied, []);
});

test('a copy that neither way made fails, so the caller can say so', async () => {
  await assert.rejects(toClipboard('a line', { navigator: {}, document: olderWay(false).document }));
  await assert.rejects(toClipboard('a line', { navigator: {} }));
});
