// Models and pictures made by the checks, small and of known size, for
// `models.mjs` and `resaved.mjs`: a binary glTF box with a picture in it, a
// glTF panel with its buffer and picture beside it, an OBJ pyramid and an
// STL, and PNGs of one colour. Not a check.
import { crc32, deflateSync } from 'node:zlib';

/** A PNG of one colour, `size` wide and `high` high (square where that is not said). */
export function png(size, [r, g, b], high = size) {
  const chunk = (type, body) => {
    const head = Buffer.alloc(8);
    head.writeUInt32BE(body.length, 0);
    head.write(type, 4, 'latin1');
    const sum = Buffer.alloc(4);
    sum.writeUInt32BE(crc32(Buffer.concat([Buffer.from(type, 'latin1'), body])), 0);
    return Buffer.concat([head, body, sum]);
  };
  const header = Buffer.alloc(13);
  header.writeUInt32BE(size, 0);
  header.writeUInt32BE(high, 4);
  header.set([8, 2, 0, 0, 0], 8);
  const row = Buffer.from([0, ...Array.from({ length: size }, () => [r, g, b]).flat()]);
  const pixels = Buffer.concat(Array.from({ length: high }, () => row));
  return Buffer.concat([Buffer.from([0x89, 0x50, 0x4e, 0x47, 0x0d, 0x0a, 0x1a, 0x0a]), chunk('IHDR', header), chunk('IDAT', deflateSync(pixels)), chunk('IEND', Buffer.alloc(0))]);
}

export const floats = (values) => Buffer.from(new Float32Array(values).buffer);
export const shorts = (values) => Buffer.from(new Uint16Array(values).buffer);
export const padded = (bytes, by = 0) => (bytes.length % 4 === 0 ? bytes : Buffer.concat([bytes, Buffer.alloc(4 - (bytes.length % 4), by)]));
/** The least and the most of each of three along `values`, as a glTF's accessor says them. */
export function bounds(values) {
  const min = [Infinity, Infinity, Infinity];
  const max = [-Infinity, -Infinity, -Infinity];
  values.forEach((value, at) => {
    min[at % 3] = Math.min(min[at % 3], value);
    max[at % 3] = Math.max(max[at % 3], value);
  });
  return { min, max };
}

/** A binary glTF: a box of 2 × 1 × 0.5, each face a picture of one colour (red), the picture held in the file. */
export function boxGlb(colour = [220, 30, 30]) {
  const half = [1, 0.5, 0.25];
  const positions = [];
  const uvs = [];
  const indices = [];
  for (const axis of [0, 1, 2]) {
    for (const sign of [1, -1]) {
      const [u, v] = [0, 1, 2].filter((one) => one !== axis);
      const base = positions.length / 3;
      for (const [a, b] of [[-1, -1], [1, -1], [1, 1], [-1, 1]]) {
        const point = [0, 0, 0];
        point[axis] = sign * half[axis];
        point[u] = a * half[u] * sign;
        point[v] = b * half[v];
        positions.push(...point);
        uvs.push((a + 1) / 2, (b + 1) / 2);
      }
      // Each face looks out of the box: wound the other way where its corners came round the other way.
      const corner = (at) => positions.slice((base + at) * 3, (base + at) * 3 + 3);
      const [p0, p1, p2] = [corner(0), corner(1), corner(2)];
      const [a, b] = [p1.map((one, at) => one - p0[at]), p2.map((one, at) => one - p0[at])];
      const facing = [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]][axis] * sign;
      indices.push(...(facing > 0 ? [0, 1, 2, 0, 2, 3] : [0, 2, 1, 0, 3, 2]).map((one) => base + one));
    }
  }
  const parts = [floats(positions), floats(uvs), shorts(indices), png(4, colour)];
  const views = [];
  let at = 0;
  for (const part of parts) {
    views.push({ buffer: 0, byteOffset: at, byteLength: part.length });
    at += padded(part).length;
  }
  const json = {
    asset: { version: '2.0', generator: 'a check' },
    scene: 0,
    scenes: [{ nodes: [0] }],
    nodes: [{ mesh: 0 }],
    meshes: [{ primitives: [{ attributes: { POSITION: 0, TEXCOORD_0: 1 }, indices: 2, material: 0 }] }],
    materials: [{ pbrMetallicRoughness: { baseColorTexture: { index: 0 }, metallicFactor: 0, roughnessFactor: 0.9 } }],
    textures: [{ source: 0 }],
    images: [{ bufferView: 3, mimeType: 'image/png' }],
    accessors: [
      { bufferView: 0, componentType: 5126, count: positions.length / 3, type: 'VEC3', ...bounds(positions) },
      { bufferView: 1, componentType: 5126, count: uvs.length / 2, type: 'VEC2' },
      { bufferView: 2, componentType: 5123, count: indices.length, type: 'SCALAR' },
    ],
    bufferViews: views,
    buffers: [{ byteLength: at }],
  };
  const text = padded(Buffer.from(JSON.stringify(json)), 0x20);
  const bin = Buffer.concat(parts.map((part) => padded(part)));
  const chunkHead = (length, type) => {
    const head = Buffer.alloc(8);
    head.writeUInt32LE(length, 0);
    head.writeUInt32LE(type, 4);
    return head;
  };
  const header = Buffer.alloc(12);
  header.writeUInt32LE(0x46546c67, 0);
  header.writeUInt32LE(2, 4);
  header.writeUInt32LE(12 + 8 + text.length + 8 + bin.length, 8);
  return Buffer.concat([header, chunkHead(text.length, 0x4e4f534a), text, chunkHead(bin.length, 0x004e4942), bin]);
}

/** A glTF panel of 1 × 1: its points in `panel.bin` beside it, its picture in `textures/`, its indices held in their address. */
export function panelGltf(names = { bin: 'panel.bin', picture: 'textures/green.png' }) {
  const positions = [-0.5, -0.5, 0, 0.5, -0.5, 0, 0.5, 0.5, 0, -0.5, 0.5, 0];
  const bin = Buffer.concat([floats(positions), floats([0, 0, 1, 0, 1, 1, 0, 1])]);
  const indices = shorts([0, 1, 2, 0, 2, 3]);
  const json = {
    asset: { version: '2.0' },
    scene: 0,
    scenes: [{ nodes: [0] }],
    nodes: [{ mesh: 0 }],
    meshes: [{ primitives: [{ attributes: { POSITION: 0, TEXCOORD_0: 1 }, indices: 2, material: 0 }] }],
    materials: [{ doubleSided: true, pbrMetallicRoughness: { baseColorTexture: { index: 0 }, metallicFactor: 0, roughnessFactor: 0.9 } }],
    textures: [{ source: 0 }],
    images: [{ uri: names.picture }],
    accessors: [
      { bufferView: 0, componentType: 5126, count: 4, type: 'VEC3', ...bounds(positions) },
      { bufferView: 1, componentType: 5126, count: 4, type: 'VEC2' },
      { bufferView: 2, componentType: 5123, count: 6, type: 'SCALAR' },
    ],
    bufferViews: [
      { buffer: 0, byteOffset: 0, byteLength: 48 },
      { buffer: 0, byteOffset: 48, byteLength: 32 },
      { buffer: 1, byteOffset: 0, byteLength: 12 },
    ],
    buffers: [{ uri: names.bin, byteLength: bin.length }, { uri: `data:application/octet-stream;base64,${indices.toString('base64')}`, byteLength: 12 }],
  };
  return { json: JSON.stringify(json, null, 1), bin };
}

/** An OBJ pyramid of 1 × 1 × 1: a square floor, two triangles, and four sides. */
export const pyramidObj = ['# a pyramid', 'v 0 0 0', 'v 1 0 0', 'v 1 0 1', 'v 0 0 1', 'v 0.5 1 0.5', 'f 1 2 3 4', 'f 1 5 2', 'f 2 5 3', 'f 3 5 4', 'f 4 5 1', ''].join('\n');

/** A binary STL of four triangles, 3 × 2 × 1 along its own axes. */
export function tetraStl() {
  const [o, x, y, z] = [[0, 0, 0], [3, 0, 0], [0, 2, 0], [0, 0, 1]];
  const facets = [[o, y, x], [o, x, z], [o, z, y], [x, y, z]];
  const bytes = Buffer.alloc(84 + facets.length * 50);
  bytes.write('a check', 0, 'latin1');
  bytes.writeUInt32LE(facets.length, 80);
  facets.forEach((facet, at) => {
    const values = [0, 0, 0, ...facet.flat()];
    values.forEach((value, one) => bytes.writeFloatLE(value, 84 + at * 50 + one * 4));
  });
  return bytes;
}
