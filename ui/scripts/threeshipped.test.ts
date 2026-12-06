import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import { test } from 'node:test';
// @ts-expect-error: a module of the build's, written in JavaScript.
import { THREE, resolved, shipped, threeSaid } from '../threeshipped.mjs';

const NAMED = /(?:from|import)\s*\(?\s*['"]((?:\.{1,2}\/|three\/addons\/)[^'"]+)['"]/g;

test('every module a file of three served names is served too, and none it names is fetched from elsewhere', async () => {
  const { files } = await shipped();
  const addons = new Set(files.filter(({ to }: { to: string }) => to.startsWith('addons/')).map(({ to }: { to: string }) => to.slice('addons/'.length)));
  assert.ok(addons.size > 300, `three's addons are served: ${addons.size}`);
  for (const path of addons as Set<string>) {
    const text = await readFile(`${THREE}/examples/jsm/${path}`, 'utf8');
    for (const [, named] of text.matchAll(NAMED)) assert.ok(addons.has(resolved(path, named)), `${path} names ${named}`);
    assert.doesNotMatch(text, /from\s*['"]three\/(webgpu|tsl)['"]/, `${path} needs WebGPU`);
    assert.doesNotMatch(text, /['"`]https?:\/\/[^'"`\s]*(cdn|unpkg)/, `${path} fetches from a CDN`);
  }
  assert.ok(![...(addons as Set<string>)].some((path) => path.startsWith('libs/draco/') || path.startsWith('libs/basis/')), 'no decoder that runs in a worker');
  assert.deepEqual(files.slice(0, 2).map(({ to }: { to: string }) => to), ['three.module.js', 'three.core.js']);
});

test('what three carries besides its own work is said for each file of it that is served', async () => {
  const said = await threeSaid();
  const { files } = await shipped();
  const libs = files.map(({ from }: { from: string }) => from).filter((from: string) => from.startsWith('examples/jsm/libs/') && from.endsWith('.js'));
  for (const lib of libs) assert.ok(said.includes(`%%besides%% ${lib}`), `${lib} is said in the notices`);
});
