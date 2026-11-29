// How large a loaded model is and how many triangles it has, measured on
// what the loaders made of it. In a part of its own with the drawing
// (`drawing.ts`), since it needs the drawing library.

import { Box3, Vector3 } from 'three';
import type { Object3D } from 'three';
import type { Measured } from './known.ts';

/** The triangles one mesh draws: by its index where it has one, else its points, held to its draw range, times its instances. */
function trianglesOf(object: Object3D): number {
  if (!object.isMesh || !object.geometry) return 0;
  const geometry = object.geometry;
  const points = geometry.index ? geometry.index.count : (geometry.attributes.position?.count ?? 0);
  const drawn = Math.min(points, Number.isFinite(geometry.drawRange.count) ? geometry.drawRange.count : points);
  const instances = object.isInstancedMesh ? (object.count ?? 1) : 1;
  return Math.floor(drawn / 3) * instances;
}

/** The bounding box of `root` along its own axes (as it is placed, none of its parents counted) and every triangle in it. */
export function measured(root: Object3D): Measured {
  root.updateMatrixWorld(true);
  const box = new Box3().setFromObject(root, true);
  const size = box.isEmpty() ? new Vector3(0, 0, 0) : box.getSize(new Vector3());
  let triangles = 0;
  root.traverse((one) => {
    triangles += trianglesOf(one);
  });
  return { size: [size.x, size.y, size.z], triangles };
}
