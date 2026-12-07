import assert from 'node:assert/strict';
import { test } from 'node:test';
import { galleryIn, shownOf } from '../brought.ts';
import { besideFile, gltfJsonOf, modelKind, neighboursOf, neighboursRefused, noWebglSaid, sizeSaid, undecodedOf, Unread, unreadSaid } from './known.ts';
import type { GltfJson } from './known.ts';
import { readFileSync } from 'node:fs';

const gltfCases = JSON.parse(readFileSync(new URL('./gltfcases.json', import.meta.url), 'utf8'));

test('a glTF, a binary glTF, an OBJ and an STL are models, by the end of their names', () => {
  const cases: [string, ReturnType<typeof modelKind>][] = [
    ['art/ship.glb', 'glb'],
    ['art/Ship.GLTF', 'gltf'],
    ['bench.obj', 'obj'],
    ['parts/bracket.STL', 'stl'],
    ['scene.bin', null],
    ['ship.blend', null],
    ['ship.fbx', null],
    ['glb', null],
  ];
  for (const [path, kind] of cases) {
    assert.equal(modelKind(path), kind, path);
    assert.equal(shownOf(path) === 'model', kind !== null, path);
  }
});

test("a folder's gallery is its pictures and its models, by name", () => {
  const entries = [
    { path: 'art/b.png', dir: false, size: 1 },
    { path: 'art/a.glb', dir: false, size: 1 },
    { path: 'art/a.bin', dir: false, size: 1 },
    { path: 'art/c.stl', dir: false, size: 1 },
    { path: 'art/deep/d.obj', dir: false, size: 1 },
    { path: 'art/notes.md', dir: false, size: 1 },
  ];
  assert.deepEqual(
    galleryIn(entries, 'art').map((one) => one.path),
    ['art/a.glb', 'art/b.png', 'art/c.stl'],
  );
});

/** A binary glTF holding `json`, as its header and first chunk are laid out. */
function glb(json: unknown, version = 2): ArrayBuffer {
  let text = JSON.stringify(json);
  while (text.length % 4 !== 0) text += ' ';
  const said = new TextEncoder().encode(text);
  const bytes = new ArrayBuffer(20 + said.length);
  const view = new DataView(bytes);
  view.setUint32(0, 0x46546c67, true);
  view.setUint32(4, version, true);
  view.setUint32(8, bytes.byteLength, true);
  view.setUint32(12, said.length, true);
  view.setUint32(16, 0x4e4f534a, true);
  new Uint8Array(bytes, 20).set(said);
  return bytes;
}
const encoded = (text: string) => new TextEncoder().encode(text).buffer as ArrayBuffer;

test("a glTF's JSON is read from the file, or from a binary glTF's first chunk", () => {
  const json = { asset: { version: '2.0' }, buffers: [{ uri: 'ship.bin' }] };
  assert.deepEqual(gltfJsonOf(encoded(JSON.stringify(json)), 'gltf', 'art/ship.gltf'), json);
  assert.deepEqual(gltfJsonOf(glb(json), 'glb', 'art/ship.glb'), json);
});

test('a file that is no glTF of version 2 is refused, saying why', () => {
  const cases: [ArrayBuffer, 'glb' | 'gltf', string][] = [
    [encoded('not json'), 'gltf', 'ship.gltf is not a glTF: what it holds is not JSON.'],
    [encoded('[1, 2]'), 'gltf', 'ship.gltf is not a glTF: what it holds is not one.'],
    [encoded('{"asset": {"version": "1.0"}}'), 'gltf', 'ship.gltf is a glTF of version 1.0, and only version 2 is drawn here.'],
    [encoded('{}'), 'gltf', 'ship.gltf is a glTF of version none it says, and only version 2 is drawn here.'],
    [encoded('solid nothing'), 'glb', 'ship.glb is not a binary glTF: it does not begin as one does.'],
    [glb({ asset: { version: '2.0' } }, 1), 'glb', 'ship.glb is a binary glTF of version 1, and only version 2 is drawn here.'],
    [glb({ asset: { version: '2.0' } }).slice(0, 24), 'glb', 'ship.glb is not a whole binary glTF: what it says of itself is not in it.'],
  ];
  for (const [bytes, kind, said] of cases) {
    assert.throws(
      () => gltfJsonOf(bytes, kind, `art/ship.${kind}`),
      (err: unknown) => err instanceof Unread && err.message === said,
      said,
    );
  }
});

test("a glTF's buffers and pictures are found from its folder, held in their address, or refused where they lead elsewhere", () => {
  const json = {
    asset: { version: '2.0' },
    buffers: [{ uri: 'ship.bin' }, { uri: 'data:application/octet-stream;base64,AAAA' }, {}],
    images: [{ uri: 'textures/Hull%20paint.png' }, { uri: '../shared/rope.png' }, { uri: 'ship.bin' }, { bufferView: 2 }, { uri: 'https://example.com/sail.png' }, { uri: '/abs/sail.png' }, { uri: '../../../out.png' }],
  };
  assert.deepEqual(neighboursOf(json, 'art/ship/ship.gltf'), {
    files: ['art/ship/ship.bin', 'art/ship/textures/Hull paint.png', 'art/shared/rope.png'],
    elsewhere: ['https://example.com/sail.png', '/abs/sail.png', '../../../out.png'],
  });
  // A model at the top of the project reads beside it there.
  assert.deepEqual(neighboursOf({ buffers: [{ uri: './a.bin' }] }, 'a.gltf'), { files: ['a.bin'], elsewhere: [] });
  // A binary glTF that names nothing reads nothing.
  assert.deepEqual(neighboursOf({ asset: { version: '2.0' }, buffers: [{ byteLength: 12 }] } as never, 'a.glb'), { files: [], elsewhere: [] });
});

test('a glTF that reads what is elsewhere or not there is refused in a sentence, before anything is read', () => {
  const at = 'art/ship.gltf';
  assert.equal(
    neighboursRefused(at, { files: ['art/ship.bin'], elsewhere: ['https://example.com/sail.png'] }, () => true),
    'ship.gltf reads https://example.com/sail.png, which is not in the project; nothing is fetched from anywhere else, so it is not drawn.',
  );
  assert.equal(
    neighboursRefused(at, { files: ['art/ship.bin', 'art/hull.png', 'art/sail.png'], elsewhere: [] }, (file) => file === 'art/ship.bin'),
    'ship.gltf reads art/hull.png and art/sail.png, which are not there: put them beside it as ship.gltf names them.',
  );
  assert.equal(neighboursRefused(at, { files: ['art/ship.bin'], elsewhere: [] }, () => true), null);
  // Where the project's files are not known yet, the daemon says what is missing as it is read.
  assert.equal(neighboursRefused(at, { files: ['art/ship.bin'], elsewhere: [] }, null), null);
});

test("a model's line says its bounding box, in metres for a glTF and in units for the others, and its triangles", () => {
  assert.equal(sizeSaid({ size: [2.4, 1.1, 0.8], triangles: 12345 }, 'glb'), '2.4 × 1.1 × 0.8 m · 12,345 triangles');
  assert.equal(sizeSaid({ size: [1, 1, 1], triangles: 1 }, 'gltf'), '1 × 1 × 1 m · 1 triangle');
  assert.equal(sizeSaid({ size: [120.456, 0.0123456, 1234.5], triangles: 12 }, 'stl'), '120 × 0.0123 × 1,230 units · 12 triangles');
  assert.equal(sizeSaid({ size: [2, 0, 1], triangles: 0 }, 'obj'), '2 × 0 × 1 units · 0 triangles');
});

test('what is said where a model cannot be drawn or read', () => {
  assert.equal(noWebglSaid('art/ship.glb'), 'ship.glb cannot be drawn here: this browser has no WebGL 2, or it is turned off. Download it to open it with a program that draws models.');
  assert.equal(unreadSaid('art/ship.glb', new Unread('ship.glb holds no scene to draw.')), 'ship.glb holds no scene to draw.');
  assert.equal(unreadSaid('art/bench.obj', new Error('Unexpected line: "x 1 2"')), 'bench.obj could not be read as an OBJ model: Unexpected line: "x 1 2".');
  assert.equal(unreadSaid('art/part.stl', new Error('')), 'part.stl could not be read as an STL model.');
});

test('an address a model writes leads where the daemon finds it, case for case (`kernel::gltf`)', () => {
  for (const one of gltfCases.addresses as { says: string; document: string; address: string; file: string | null }[]) assert.equal(besideFile(one.document, one.address), one.file, one.says);
});

test("a model's neighbours and what a site cannot decode are as the daemon reads them (`kernel::gltf`)", () => {
  for (const one of gltfCases.models as { says: string; path: string; json: unknown; files: string[]; elsewhere: string[]; undecoded: string | null }[]) {
    const json = one.json as GltfJson;
    assert.deepEqual(neighboursOf(json, one.path), { files: one.files, elsewhere: one.elsewhere }, one.says);
    assert.equal(undecodedOf(json), one.undecoded, one.says);
  }
});
