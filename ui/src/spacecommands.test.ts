import assert from 'node:assert/strict';
import { test } from 'node:test';
import { checkedKeymap } from './commands.ts';
import { spaceOf, spaceSpecs } from './spacecommands.ts';

test('each workspace is a command of its own, said by its name, heard anywhere, and known by an id a keymap binds', () => {
  const specs = spaceSpecs([
    { id: 'ada-s-workspace', name: "Ada's workspace" },
    { id: '2026-plans', name: '2026 plans' },
  ]);
  assert.deepEqual(specs, [
    { id: 'workspace.to-ada-s-workspace', name: "Switch to workspace Ada's workspace", context: 'anywhere' },
    { id: 'workspace.to-2026-plans', name: 'Switch to workspace 2026 plans', context: 'anywhere' },
  ]);
  const kept = checkedKeymap([{ context: 'anywhere', bindings: Object.fromEntries(specs.map((one, nth) => [`alt+shift+${nth + 1}`, one.id])) }]);
  assert.ok('keymap' in kept, JSON.stringify(kept));
});

test('a workspace whose id is no slug has no command, and the workspace of a command is read back from its id', () => {
  assert.deepEqual(spaceSpecs([{ id: 'Odd Id', name: 'Odd' }]), []);
  assert.equal(spaceOf('workspace.to-ada-s-workspace'), 'ada-s-workspace');
  assert.equal(spaceOf('workspace.choose'), null);
  assert.equal(spaceOf('tab.new'), null);
});
