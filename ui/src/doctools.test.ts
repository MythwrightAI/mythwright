import assert from 'node:assert/strict';
import { test } from 'node:test';
import { detailsOf } from './doctools.ts';
import type { Known } from './doctools.ts';

const known: Known = {
  path: 'docs/guides/install.md',
  library: 'Shop docs',
  size: '1.2 kB',
  lines: 40,
  edited: 'Last edited by Ada · 2 min ago',
  public: false,
  marks: true,
};

test('Details says where the document is, its library, how big it is, when it was changed and whether it is public', () => {
  assert.deepEqual(detailsOf(known), [
    ['Path', 'docs/guides/install.md'],
    ['Library', 'Shop docs'],
    ['Size', '1.2 kB · 40 lines'],
    ['Changed', 'Last edited by Ada · 2 min ago'],
    ['Public', 'No'],
  ]);
  assert.deepEqual(detailsOf({ ...known, public: true }).find(([what]) => what === 'Public'), ['Public', 'Yes: written out when its library is']);
  assert.deepEqual(detailsOf({ ...known, public: null }).find(([what]) => what === 'Public'), ['Public', 'Reading']);
});

test('Details says nothing of what is not known: no time, and no mark where the library has none', () => {
  const said = detailsOf({ ...known, size: null, lines: 1, edited: null, marks: false, public: null });
  assert.deepEqual(said, [
    ['Path', 'docs/guides/install.md'],
    ['Library', 'Shop docs'],
    ['Size', '1 line'],
  ]);
});
