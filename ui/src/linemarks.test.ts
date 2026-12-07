import assert from 'node:assert/strict';
import { test } from 'node:test';
import { foldedAll, ofResources, projectFold, resourcesFolds, unfoldedAll } from './folds.ts';
import { FILE, FILES_FOLDER, MARKS, OUTLINE_FOLDER, PROJECT, PROJECTS_FOLDER, rowMark, tableOfThing, thingFold, thingLine, thingsUnfolded } from './linemarks.ts';
import { keysOf } from './outline.ts';

test('every thing a project lists folds, whether or not anything is in it now', () => {
  const all = keysOf({ board: true, tables: ['ab-attempts'], libraries: ['docs'], mockups: ['screens'], environments: true, pipelines: true, blueprints: true, git: true, repo: true });
  assert.deepEqual(
    all.filter((thing) => !thingLine(thing).folds),
    [],
  );
});

test('a board, a table, a library and mockups fold their rows, read as they are unfolded', () => {
  for (const thing of ['board', 'table:ab-attempts', 'library:docs', 'mockups:screens']) {
    assert.equal(thingLine(thing).under, 'rows', thing);
    assert.equal(thingLine(thing).read, true, thing);
  }
});

test('the Repo folds its files, read as it is unfolded', () => {
  assert.deepEqual(thingLine('repo'), { folds: true, under: 'files', read: true, mark: MARKS.repo });
});

test('Environments, Pipelines, Blueprints and Git fold what the project holds of each, read as they are unfolded', () => {
  for (const thing of ['environments', 'pipelines', 'blueprints', 'git']) {
    assert.deepEqual(thingLine(thing), { folds: true, under: 'held', read: true, mark: MARKS[thing as 'git'] }, thing);
    assert.equal(tableOfThing(thing), null, `${thing} holds no table's rows`);
  }
});

test('each thing is drawn with the mark its tab is drawn with', () => {
  const marks = Object.fromEntries(['board', 'table:runs', 'library:docs', 'mockups:screens', 'environments', 'pipelines', 'blueprints', 'git', 'repo'].map((thing) => [thing, thingLine(thing).mark]));
  assert.deepEqual(marks, {
    board: { sign: 'board' },
    'table:runs': { sign: 'table' },
    'library:docs': { sign: 'library' },
    'mockups:screens': { sign: 'mockups' },
    environments: { sign: 'environments' },
    pipelines: { sign: 'pipeline' },
    blueprints: { sign: 'blueprint' },
    git: { sign: 'git' },
    repo: { sign: 'repo' },
  });
});

test('every mark of a line is a drawing, or a letter every font has: none is drawn as an empty box where a font lacks it', () => {
  const things = ['board', 'table:runs', 'library:docs', 'mockups:screens', 'environments', 'insights', 'pipelines', 'design', 'blueprints', 'git', 'repo', 'entry:a.md', 'timeline:q3'];
  const marks = [...Object.values(MARKS), ...things.map((thing) => thingLine(thing).mark), rowMark('documents'), rowMark('mockups'), rowMark(undefined), FILE.mark];
  for (const mark of marks) assert.ok('sign' in mark || /^[\x20-\x7e]*$/.test(mark.glyph), JSON.stringify(mark));
});

test('a thing of a kind nobody knows yet is a page with nothing in it, never a line without a mark', () => {
  assert.deepEqual(thingLine('timeline:q3'), { folds: true, under: 'nothing', read: false, mark: MARKS.file });
});

test('a project is drawn with the product mark and folds what it lists', () => {
  assert.deepEqual(PROJECT, { folds: true, under: 'things', read: false, mark: { sign: 'mark' } });
});

test('every kind of folder folds and is drawn as a folder', () => {
  assert.deepEqual(OUTLINE_FOLDER, { folds: true, under: 'things', read: false, mark: { sign: 'folder' } });
  assert.deepEqual(PROJECTS_FOLDER, { folds: true, under: 'projects', read: false, mark: { sign: 'folder' } });
  assert.deepEqual(FILES_FOLDER, { folds: true, under: 'files', read: false, mark: { sign: 'folder' } });
});

test('a file holds nothing and has no toggle, only its room', () => {
  assert.deepEqual(FILE, { folds: false, under: 'nothing', read: false, mark: { sign: 'page' } });
  assert.equal(thingLine('entry:README.md').folds, false);
});

test('a row is drawn as what its table keeps: a document as a file, mockups as mockups, anything else as a row', () => {
  assert.deepEqual(rowMark('documents'), { sign: 'page' });
  assert.deepEqual(rowMark('mockups'), { sign: 'mockups' });
  assert.deepEqual(rowMark('local'), { sign: 'record' });
  assert.deepEqual(rowMark(undefined), { sign: 'record' });
});

test('the table a thing reads its rows from is the board\'s own or the one it names', () => {
  assert.equal(tableOfThing('board'), 'board');
  assert.equal(tableOfThing('table:ab-attempts'), 'ab-attempts');
  assert.equal(tableOfThing('library:docs'), 'docs');
  assert.equal(tableOfThing('mockups:screens'), 'screens');
  assert.equal(tableOfThing('environments'), null);
  assert.equal(tableOfThing('repo'), null);
});

test('a thing\'s fold is the Resources panel\'s, and the Repo keeps the name its fold always had', () => {
  assert.equal(thingFold('shop', 'repo'), 'project:shop:repo');
  assert.equal(thingFold('shop', 'table:ab-attempts'), 'project:shop:thing:table:ab-attempts');
  assert.equal(ofResources(thingFold('shop', 'environments')), true);
});

test('Collapse all folds every thing again', () => {
  const kept = [projectFold('shop'), thingFold('shop', 'environments'), thingFold('shop', 'board'), 'channel:c1'];
  assert.deepEqual(foldedAll(kept), ['channel:c1', 'section:pinned:folded', 'section:projects:folded', 'section:factory:folded']);
});

test('Expand all unfolds a thing whose rows were read and are some, and asks for nothing else', () => {
  const things = ['board', 'table:ab-attempts', 'table:ideas', 'library:docs', 'environments', 'blueprints', 'git', 'pipelines', 'repo'];
  const read: Record<string, number> = { board: 3, 'ab-attempts': 1, ideas: 0, environments: 2, git: 0 };
  const unfolded = thingsUnfolded('shop', things, (thing) => {
    const table = tableOfThing(thing) ?? thing;
    return table in read ? read[table]! : null;
  });
  // Docs, the pipelines and the blueprints were never read, Ideas and the branches are none, and the Repo is its files' (`resourcesFolds`).
  assert.deepEqual(unfolded, [thingFold('shop', 'board'), thingFold('shop', 'table:ab-attempts'), thingFold('shop', 'environments')]);
  // A line hidden from the tree is not among those handed, and is left as it is.
  assert.deepEqual(thingsUnfolded('shop', ['board'], () => 3), [thingFold('shop', 'board')]);
  const all = resourcesFolds([{ id: 'shop', files: null, things: unfolded }]);
  assert.ok(all.includes(thingFold('shop', 'board')));
  assert.ok(!all.includes(thingFold('shop', 'git')));
  assert.deepEqual(
    unfoldedAll([], all).filter((one) => one.includes(':thing:')),
    unfolded,
  );
});
