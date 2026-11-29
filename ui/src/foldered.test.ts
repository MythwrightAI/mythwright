import assert from 'node:assert/strict';
import { test } from 'node:test';
import { foldersIn, foldersOf, ofFolder, placed, placedItems, whereIs } from './foldered.ts';
import type { Placed } from './foldered.ts';
import { narrowed } from './panelsought.ts';

const ROOT = '/home/you/.local/share/factory/projects';
const at = (id: string, path: string) => ({ id, path });

/** What was placed, as names: a project by its id, a folder as `name[…]`. */
function drawn(laid: Placed<{ id: string }>[]): string[] {
  return laid.map((one) => ('folder' in one ? `${one.name}[${drawn(one.under).join(' ')}]` : one.project.id));
}

test('a project directly in the place for projects is in no folder, and one in a folder of it is in that folder', () => {
  assert.deepEqual(foldersOf(`${ROOT}/shop`, ROOT), []);
  assert.deepEqual(foldersOf(`${ROOT}/black-friday/blackfriday`, ROOT), ['black-friday']);
  assert.deepEqual(foldersOf(`${ROOT}/a/b/shop`, ROOT), ['a', 'b']);
  // A slash at the end of either, or two together, says nothing more.
  assert.deepEqual(foldersOf(`${ROOT}//black-friday/blackfriday/`, `${ROOT}/`), ['black-friday']);
});

test('a project anywhere else on the disk, or with a path that is not whole, is in no folder of it', () => {
  assert.equal(foldersOf('/home/you/mw-2/factory-app', ROOT), null);
  // A folder called as the place begins is not inside it.
  assert.equal(foldersOf(`${ROOT}-old/black-friday/shop`, ROOT), null);
  assert.equal(foldersOf(ROOT, ROOT), null);
  assert.equal(foldersOf('projects/black-friday/shop', 'projects'), null);
  assert.equal(foldersOf('black-friday/shop', ROOT), null);
  assert.equal(foldersOf(`${ROOT}/a/../shop`, ROOT), null);
  // Until the place is known, nothing is in a folder.
  assert.equal(foldersOf(`${ROOT}/black-friday/shop`, null), null);
  assert.equal(foldersOf(`${ROOT}/black-friday/shop`, ''), null);
});

test('a Windows path is read with either slash, in any case, and in its long form', () => {
  const root = 'C:\\Users\\you\\AppData\\Local\\factory\\projects';
  assert.deepEqual(foldersOf(`${root}\\black-friday\\blackfriday`, root), ['black-friday']);
  assert.deepEqual(foldersOf('c:\\users\\YOU\\appdata\\local\\factory\\projects\\Black-Friday\\sol', root), ['Black-Friday']);
  assert.deepEqual(foldersOf('C:/Users/you/AppData/Local/factory/projects/a/b/shop', root), ['a', 'b']);
  assert.deepEqual(foldersOf(`\\\\?\\${root}\\black-friday\\opus`, root), ['black-friday']);
  assert.deepEqual(foldersOf('\\\\?\\UNC\\host\\share\\projects\\x\\shop', '\\\\host\\share\\projects'), ['x']);
  assert.equal(foldersOf('D:\\work\\shop', root), null);
  assert.equal(foldersOf('C:\\Users\\you\\shop', root), null);
  // The top of a disk holds what is on it.
  assert.deepEqual(foldersOf('D:\\x\\shop', 'D:\\'), ['x']);
});

test('projects in one folder are listed under it where the first of them stood, the rest in their order', () => {
  const projects = [
    at('shop', `${ROOT}/shop`),
    at('blackfriday', `${ROOT}/black-friday/blackfriday`),
    at('app', '/home/you/mw-2/factory-app'),
    at('blackfriday-opus', `${ROOT}/black-friday/blackfriday-opus`),
    at('cafe', `${ROOT}/cafe`),
    at('blackfriday-sol', `${ROOT}/black-friday/blackfriday-sol`),
  ];
  assert.deepEqual(drawn(placed(projects, ROOT)), ['shop', 'black-friday[blackfriday blackfriday-opus blackfriday-sol]', 'app', 'cafe']);
  // Until the place is known they are listed as they always were.
  assert.deepEqual(drawn(placed(projects, null)), projects.map((one) => one.id));
});

test('a folder in a folder is a folder in a folder, beside the projects of the one it is in', () => {
  const projects = [at('x', `${ROOT}/a/x`), at('y', `${ROOT}/a/b/y`), at('z', `${ROOT}/a/b/c/z`), at('w', `${ROOT}/a/b/w`), at('v', `${ROOT}/d/b/v`)];
  const laid = placed(projects, ROOT);
  assert.deepEqual(drawn(laid), ['a[x b[y c[z] w]]', 'd[b[v]]']);
  // Two folders of one name in two places are two.
  assert.deepEqual(foldersIn(laid), ['a', 'a/b', 'a/b/c', 'd', 'd/b']);
});

test('a folder with one project in it is still a folder', () => {
  assert.deepEqual(drawn(placed([at('shop', `${ROOT}/shop`), at('sol', `${ROOT}/black-friday/sol`)], ROOT)), ['shop', 'black-friday[sol]']);
});

test('on Windows a folder written in two cases is one, called as the first project in it says', () => {
  const root = 'C:\\data\\projects';
  const laid = placed([at('a', 'C:\\data\\projects\\Black-Friday\\a'), at('b', 'c:/DATA/projects/black-friday/b')], root);
  assert.deepEqual(drawn(laid), ['Black-Friday[a b]']);
  assert.deepEqual(foldersIn(laid), ['black-friday']);
  // Elsewhere two cases are two folders.
  assert.deepEqual(drawn(placed([at('a', `${ROOT}/Black/a`), at('b', `${ROOT}/black/b`)], ROOT)), ['Black[a]', 'black[b]']);
});

test('the box finds every project of a folder by its name, and holds the folder open for one found by its own', () => {
  const laid = placed([at('blackfriday', `${ROOT}/black-friday/blackfriday`), at('sol', `${ROOT}/black-friday/sol`), at('shop', `${ROOT}/shop`)], ROOT);
  const items = placedItems(laid, (one) => ({ id: `project:${one.id}`, says: [one.id], carries: one.id }));
  const all = narrowed(items, 'black-friday')!;
  assert.deepEqual([...all.shown].sort(), [ofFolder('black-friday'), 'project:blackfriday', 'project:sol'].sort());
  assert.deepEqual([...all.held], []);
  const one = narrowed(items, 'sol')!;
  assert.deepEqual([...one.shown].sort(), [ofFolder('black-friday'), 'project:sol'].sort());
  assert.deepEqual([...one.held], [ofFolder('black-friday')]);
  // The folder's name carried to what is in it narrows to the one asked.
  assert.deepEqual([...narrowed(items, 'friday sol')!.shown].sort(), [ofFolder('black-friday'), 'project:sol'].sort());
});

test('where a folder of projects is, said as the place for projects is written', () => {
  assert.equal(whereIs(ROOT, 'a/b'), `${ROOT}/a/b`);
  assert.equal(whereIs('C:\\data\\projects\\', 'a/b'), 'C:\\data\\projects\\a\\b');
});
