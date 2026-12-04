import { strict as assert } from 'node:assert';
import { test } from 'node:test';
import { type Builder, type Shape, builderSaid, chosenOf, draftOf, formRefused, nameFor, nameRefused, runSaid } from './envbuilders.ts';

const site: Builder = { name: 'site', description: 'Serves `dist` as plain files.', own: true };
const deploy: Builder = { name: 'deploy', description: null, own: false };
const service: Shape = {
  shape: 'service',
  title: 'Build and start a service on a port',
  sentence: 'Checks the branch out, builds it, and keeps what was built running on a port.',
  fields: [
    { name: 'build', label: 'Build command', sentence: '', kind: 'text', required: false, default: '', placeholder: 'npm ci' },
    { name: 'start', label: 'Start command', sentence: '', kind: 'text', required: true, default: '', placeholder: 'npm start' },
    { name: 'port', label: 'Port', sentence: '', kind: 'number', required: false, default: 0, placeholder: 'a free one' },
  ],
};

test('what the environment says is a builder there is, one missing, or none', () => {
  assert.deepEqual(chosenOf(null, [site]), { kind: 'none' });
  assert.deepEqual(chosenOf('site', [site]), { kind: 'there', builder: site });
  assert.deepEqual(chosenOf('deploy', [site]), { kind: 'missing', name: 'deploy' });
  // Before the list is read nothing is said to be missing.
  assert.equal(chosenOf('deploy', null).kind, 'there');
});

test('Run is said in words: what it would do, or what is to be done first', () => {
  assert.equal(runSaid({ kind: 'none' }, 'main'), 'Choose a builder first: Run hands it the branch, and it builds and runs it. New… makes one.');
  assert.match(runSaid({ kind: 'missing', name: 'deploy' }, 'main'), /^There is no builder deploy here: .* Make one with New…/);
  assert.equal(runSaid({ kind: 'there', builder: site }, 'origin/dev'), 'Run checks out origin/dev and runs site: Serves `dist` as plain files.');
  assert.equal(runSaid({ kind: 'there', builder: deploy }, ''), 'Run runs deploy for the branch chosen.');
  assert.equal(builderSaid(site), 'site · Serves `dist` as plain files.');
  assert.equal(builderSaid(deploy), 'deploy');
});

test('New asks each field of the shape, a port left empty is a free one, and a name is one the project has not got', () => {
  assert.deepEqual(draftOf(service), { build: '', start: '', port: '' });
  assert.equal(formRefused(service, { start: '' }), 'Start command is needed.');
  assert.equal(formRefused(service, { start: 'npm start', port: 'lots' }), 'Port is a number from 0 to 65535.');
  assert.equal(formRefused(service, { start: 'npm start', port: '8080' }), null);
  assert.equal(nameFor(service, [site]), 'service');
  assert.equal(nameFor({ ...service, shape: 'site' }, [site]), 'site-2');
  assert.equal(nameRefused('site', [site]), "site is a builder of the resource group's already: choose another name.");
  assert.equal(nameRefused('Site', [site]), 'A name is lowercase letters, digits and -, beginning with a letter.');
  assert.equal(nameRefused('deploy', [deploy]), null);
});
