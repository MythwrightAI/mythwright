import assert from 'node:assert/strict';
import { test } from 'node:test';
import { BoxGeometry, BufferAttribute, BufferGeometry, Group, InstancedMesh, Mesh, MeshBasicMaterial, Object3D } from 'three';
import { sizeSaid } from './known.ts';
import { measured } from './measure.ts';

test("a loaded model's line is its bounding box and every triangle of its meshes", () => {
  const root = new Group();
  // A box of 2 × 1 × 0.5 is twelve triangles, by its index.
  root.add(new Mesh(new BoxGeometry(2, 1, 0.5), new MeshBasicMaterial()));
  // A triangle with no index, put further along X and reaching above the box: the bounding box takes it in.
  const loose = new BufferGeometry();
  loose.setAttribute('position', new BufferAttribute(new Float32Array([0, 0, 0, 1, 0, 0, 0, 1, 0]), 3));
  const triangle = new Mesh(loose, new MeshBasicMaterial());
  triangle.position.set(3, 0, 0);
  root.add(triangle);
  const said = measured(root);
  assert.deepEqual(said.size.map((one) => Math.round(one * 1000) / 1000), [5, 1.5, 0.5]);
  assert.equal(said.triangles, 13);
  assert.equal(sizeSaid(said, 'glb'), '5 × 1.5 × 0.5 m · 13 triangles');
});

test('a mesh drawn many times counts its triangles as many times, and only what its range draws', () => {
  const root = new Group();
  root.add(new InstancedMesh(new BoxGeometry(1, 1, 1), new MeshBasicMaterial(), 4));
  const half = new BoxGeometry(1, 1, 1);
  half.setDrawRange(0, 18);
  root.add(new Mesh(half, new MeshBasicMaterial()));
  assert.equal(measured(root).triangles, 4 * 12 + 6);
});

test('a model with nothing in it measures nothing', () => {
  assert.deepEqual(measured(new Object3D()), { size: [0, 0, 0], triangles: 0 });
});
