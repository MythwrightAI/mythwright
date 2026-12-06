import { strict as assert } from 'node:assert';
import { test } from 'node:test';
import { type Membered, accessSaid, grantOf, grantSaid, namedOn, openToWorkspace, opensDirectly, reachOf } from './membered.ts';

const ACME = { id: 'acme', name: 'Acme', projects: ['shop', 'books', 'ops'] };
const SPACES = [ACME, { id: 'home', name: 'Home', projects: ['garden'] }];
const KEPT: Membered = {
  projects: { books: ['user:bob'], ops: ['user:ada'] },
  workspaces: { acme: { 'user:ada': 'whole', 'user:bob': 'named' }, home: { 'user:ada': 'whole' } },
  closed: ['ops'],
};

test('a member reach is what the workspace row says, and nothing where there is none', () => {
  assert.equal(reachOf(KEPT, 'acme', 'user:ada'), 'whole');
  assert.equal(reachOf(KEPT, 'acme', 'user:bob'), 'named');
  assert.equal(reachOf(KEPT, 'home', 'user:bob'), null);
  assert.equal(namedOn(KEPT, 'books', 'user:bob'), true);
  assert.equal(namedOn(KEPT, 'shop', 'user:bob'), false);
});

test('a project closed to its workspace is opened by who is named on it alone', () => {
  assert.equal(openToWorkspace(KEPT, 'ops'), false);
  assert.equal(opensDirectly(KEPT, ACME, 'ops', 'user:ada'), true);
  assert.equal(opensDirectly(KEPT, ACME, 'ops', 'user:bob'), false);
});

test('a named member opens only what it is named on, though the project is open to the workspace', () => {
  assert.equal(opensDirectly(KEPT, ACME, 'shop', 'user:bob'), false);
  assert.equal(opensDirectly(KEPT, ACME, 'books', 'user:bob'), true);
  assert.equal(opensDirectly(KEPT, ACME, 'shop', 'user:ada'), true);
});

test('what is said of access counts the projects opened, and says an admin is no boundary', () => {
  assert.equal(accessSaid(KEPT, SPACES, 'user:ada', false), 'Opens every project');
  assert.equal(accessSaid(KEPT, SPACES, 'user:bob', false), 'Opens 1 of 4 projects');
  assert.equal(accessSaid(KEPT, SPACES, 'user:eve', false), 'Opens no project');
  assert.equal(accessSaid(KEPT, SPACES, 'user:eve', true), 'Opens everything: an admin is no boundary');
  assert.equal(accessSaid(KEPT, [], 'user:eve', false), 'No project yet');
});

test('an invitation that names no workspace grants nothing said, and one that names projects is named', () => {
  assert.equal(grantOf('', 'whole', []), null);
  assert.deepEqual(grantOf('acme', '', []), { workspace: 'acme', reach: 'whole', projects: [] });
  assert.deepEqual(grantOf('acme', '', ['books']), { workspace: 'acme', reach: 'named', projects: ['books'] });
  assert.deepEqual(grantOf('acme', 'whole', ['books']), { workspace: 'acme', reach: 'whole', projects: ['books'] });
});

test('what an invitation lets in is said before it is made', () => {
  assert.match(grantSaid(null, SPACES), /^Every workspace/);
  assert.equal(grantSaid(grantOf('acme', '', ['books']), SPACES), 'Acme: only books.');
  assert.equal(grantSaid(grantOf('acme', 'named', []), SPACES), 'Acme: only the projects they are named on, none yet.');
  assert.equal(grantSaid(grantOf('home', 'whole', []), SPACES), 'Home: every project of it open to its workspace.');
});
