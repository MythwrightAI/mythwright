import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { test } from 'node:test';
import { canvasFaces, editedBy, following, lookingAt, paced, pinned, placedOn, redoMine, savedByAnother, together, undoMine, undoneOver } from './designtogether.ts';

// The table the daemon's suite reads too (`crates/design/tests/suite/together.rs`).
const table = JSON.parse(readFileSync(new URL('./designtogethercases.json', import.meta.url), 'utf8')) as {
  merge: { says: string; path: string; base: unknown; now: unknown; saved: unknown; then: unknown }[];
  undo: { says: string; path: string; now: unknown; before: unknown; after: unknown; then: unknown }[];
  pins: { says: string; tree: unknown; node: string | null; then: unknown }[];
};
const text = (value: unknown) => `${JSON.stringify(value, null, 2)}\n`;
const read = (one: string | null) => (one === null ? null : (JSON.parse(one) as unknown));

test('saves made at once merge by node and property, the later winning, case for case with the daemon', () => {
  for (const one of table.merge) assert.deepEqual(read(together(one.path, text(one.base), text(one.now), text(one.saved))), one.then, one.says);
});

test('an undo takes back only one’s own change, case for case with the daemon', () => {
  for (const one of table.undo) assert.deepEqual(read(undoneOver(one.path, text(one.now), text(one.before), text(one.after))), one.then, one.says);
});

test('a pin follows its node and is gone with it, case for case with the daemon', () => {
  for (const one of table.pins) assert.deepEqual(pinned(one.tree, one.node), one.then, one.says);
});

const PATH = 'design/screens/home.json';
const screen = (title: string, lede: string) => text({ name: 'home', device: 'phone', root: { id: 'root', kind: 'frame', children: [{ id: 'title', kind: 'text', props: { text: title } }, { id: 'lede', kind: 'text', props: { text: lede } }] } });

test('each person undoes and redoes their own edits only, others’ since kept', () => {
  // Ada changes the title; Nell then the lede. Ada's undo takes back her title and leaves Nell's lede.
  const start = screen('Shop', 'Buy');
  const ada = editedBy({ past: [], future: [] }, start, screen('Our shop', 'Buy'));
  const now = screen('Our shop', 'Buy more');
  const undone = undoMine(PATH, ada, now)!;
  assert.deepEqual(read(undone.text), read(screen('Shop', 'Buy more')));
  assert.equal(undoMine(PATH, undone.history, undone.text), null, 'nothing more of Ada’s to undo');
  const redone = redoMine(PATH, undone.history, undone.text)!;
  assert.deepEqual(read(redone.text), read(now));
});

test('an edit of one’s own another has since put back is passed over for the one before it', () => {
  const first = editedBy({ past: [], future: [] }, screen('Shop', 'Buy'), screen('Shop', 'Buy now'));
  const both = editedBy(first, screen('Shop', 'Buy now'), screen('Our shop', 'Buy now'));
  // Somebody else put the title back already: the undo takes back the lede.
  const went = undoMine(PATH, both, screen('Shop', 'Buy now'))!;
  assert.deepEqual(read(went.text), read(screen('Shop', 'Buy')));
  assert.equal(went.history.past.length, 0);
  assert.equal(went.history.future.length, 2);
});

test('a pin is drawn at its offset on its node, held inside a node that grew smaller', () => {
  assert.deepEqual(placedOn({ x: 100, y: 50, width: 80, height: 20 }, { x: 10, y: 5 }), { x: 110, y: 55 });
  assert.deepEqual(placedOn({ x: 100, y: 50, width: 8, height: 4 }, { x: 10, y: 5 }), { x: 108, y: 54 });
  assert.deepEqual(placedOn({ x: 0, y: 0, width: 10, height: 10 }, { x: -3, y: 2 }), { x: 0, y: 2 });
});

test('a pointer is said a few times a second at most', () => {
  assert.equal(paced(0, 79), false);
  assert.equal(paced(0, 80), true);
  assert.equal(paced(1000, 1500), true);
});

test('a page following another looks at the same middle at the same zoom, whatever its own size', () => {
  const said = lookingAt({ x: -100, y: 50, zoom: 0.5 }, { width: 1000, height: 600 });
  assert.deepEqual(said, { x: 1200, y: 500, zoom: 0.5 });
  const view = following(said, { width: 390, height: 700 });
  assert.deepEqual(lookingAt(view, { width: 390, height: 700 }), said);
});

test('each other person is one face, and an agent making frames is one too, on its frames', () => {
  const others = [
    { client: 'c-1', by: 'user:nell', name: 'Nell', agent: false, selection: { screen: 'sign-in' }, frame: null },
    { client: 'c-2', by: 'user:nell', name: 'Nell', agent: false, selection: null, frame: null },
    { client: 'c-3', by: 'user:ada', name: 'Ada', agent: false, selection: null, frame: 'home' },
  ];
  const faces = canvasFaces(others, 'user:ada', [{ agent: 'designer', frames: ['welcome'] }]);
  assert.deepEqual(faces.map((one) => [one.name, one.client, one.said]), [
    ['Nell', 'c-1', 'Nell, on sign-in. Press to follow.'],
    ['designer', null, 'designer (an agent), making welcome.'],
  ]);
  assert.deepEqual(faces[1]!.frames, ['welcome']);
});

test('a design file is saved by another where somebody else saved it, never where the factory only found it changed by looking', () => {
  assert.equal(savedByAnother('user:bea', 'user:ada'), true);
  assert.equal(savedByAnother('agent:designer', 'user:ada'), true);
  assert.equal(savedByAnother('user:ada', 'user:ada'), false, 'this page’s own');
  assert.equal(savedByAnother('system', 'user:ada'), false, 'a scan of the folder, as often this page’s own save seen again');
  assert.equal(savedByAnother(undefined, 'user:ada'), false);
});
