// What of three is served to a page's frame, under `_app/three/` (card 910,
// C7): three itself as its authors built it (`build/three.module.js`, which
// imports `three.core.js` beside it) and its addons (`examples/jsm`, served
// as `addons/`), which a page names through the import map the daemon puts
// in it (`three`, `three/addons/`). Read by no bundler: copied as they are,
// by `build.mjs`, and said in the notices here.
//
// Left out of the addons, each with why, and then every file that imports
// one left out, until none does (so that no file served names one that is
// not):
// - what needs WebGPU or its node language (`three/webgpu`, `three/tsl`),
//   which a later card may bring;
// - what fetches from elsewhere (a CDN), which a frame's policy refuses and
//   an exported site would ask of its reader's browser;
// - Draco's and Basis's decoders, which run in workers, and a frame may make
//   none (`worker-src 'none'`); meshopt's, a module, stays.
//
// Nothing here is fetched: three is the client's own package (card 559).

import { readFile, readdir } from 'node:fs/promises';
import { posix } from 'node:path';

export const THREE = 'node_modules/three';

/** The folders of the addons left out whole, from the top of `examples/jsm`. */
const WORKERS = ['libs/draco/', 'libs/basis/'];
/** What needs WebGPU or its node language. */
const WEBGPU = /(?:from|import)\s*\(?\s*['"]three\/(?:webgpu|tsl)['"]/;
/** What fetches from a CDN, as an import or as an address it defaults to. */
const ELSEWHERE = /['"`]https?:\/\/[^'"`\s]*(?:cdn|unpkg|esm\.sh|skypack)/;
/** Every module a file names: relative, or through `three/addons/`. */
const NAMED = /(?:from|import)\s*\(?\s*['"]((?:\.{1,2}\/|three\/addons\/)[^'"]+)['"]/g;

/** The files under `dir`, each from the top of it. */
async function walk(dir, under = '') {
  const found = [];
  for (const entry of await readdir(`${dir}/${under}`, { withFileTypes: true })) {
    const path = under ? `${under}/${entry.name}` : entry.name;
    if (entry.isDirectory()) found.push(...(await walk(dir, path)));
    else found.push(path);
  }
  return found;
}

/** The addon `named` from the addon `from` names, from the top of `examples/jsm`. */
export function resolved(from, named) {
  if (named.startsWith('three/addons/')) return named.slice('three/addons/'.length);
  return posix.normalize(posix.join(posix.dirname(from), named));
}

/**
 * What of three is served, each `{ from, to }` (from the top of the package,
 * and from the top of `_app/three/`), and what of the addons is left out
 * with why, as a map from each file to the reason.
 */
export async function shipped(top = THREE) {
  const jsm = `${top}/examples/jsm`;
  const files = (await walk(jsm)).filter((path) => path.endsWith('.js'));
  const texts = new Map(await Promise.all(files.map(async (path) => [path, await readFile(`${jsm}/${path}`, 'utf8')])));
  const left = new Map();
  for (const [path, text] of texts) {
    if (WORKERS.some((folder) => path.startsWith(folder))) left.set(path, 'decodes in a worker, which a frame may not make');
    else if (WEBGPU.test(text)) left.set(path, 'needs WebGPU (`three/webgpu`, `three/tsl`)');
    else if (ELSEWHERE.test(text)) left.set(path, 'fetches from a CDN');
  }
  // Then what names one left out, or one that is not there, until nothing does.
  for (let changed = true; changed; ) {
    changed = false;
    for (const [path, text] of texts) {
      if (left.has(path)) continue;
      for (const [, named] of text.matchAll(NAMED)) {
        const target = resolved(path, named);
        if (left.has(target) || !texts.has(target)) {
          left.set(path, `imports ${target}, which is not served`);
          changed = true;
          break;
        }
      }
    }
  }
  const kept = files.filter((path) => !left.has(path)).sort();
  return {
    files: [
      { from: 'build/three.module.js', to: 'three.module.js' },
      { from: 'build/three.core.js', to: 'three.core.js' },
      ...kept.map((path) => ({ from: `examples/jsm/${path}`, to: `addons/${path}` })),
    ],
    left,
  };
}

/**
 * Whose work besides three's own is in what is served, each said as the
 * file it is in says it, or as the notice beside it does: the libraries
 * three carries in `examples/jsm/libs`, and SculptGL's, which a file of
 * `misc/` is.
 */
const BESIDES = [
  { file: 'libs/chevrotain.module.min.js', said: 'chevrotain 9.0.1, under the Apache License 2.0' },
  { file: 'libs/fflate.module.js', head: true },
  { file: 'libs/ktx-parse.module.js', said: 'ktx-parse, by Don McCurdy, under the MIT License' },
  { file: 'libs/lil-gui.module.min.js', head: true },
  { file: 'libs/meshopt_clusterizer.module.js', head: true },
  { file: 'libs/meshopt_decoder.module.js', head: true },
  { file: 'libs/meshopt_simplifier.module.js', head: true },
  { file: 'libs/mikktspace.module.js', head: true },
  { file: 'libs/motion-controllers.module.js', said: '@webxr-input-profiles/motion-controllers 1.0.0, under the MIT License' },
  { file: 'libs/potpack.module.js', said: 'potpack, by Volodymyr Agafonkin, under the ISC License' },
  { file: 'libs/stats.module.js', said: 'stats.js, by mrdoob, under the MIT License' },
  { file: 'libs/tween.module.js', said: 'tween.js, under the MIT License' },
  { file: 'libs/utif.module.js', said: 'UTIF.js, by Photopea, under the MIT License' },
  { file: 'libs/zstddec.module.js', said: 'zstddec, by Don McCurdy, under the MIT License; Zstandard by Meta, under the BSD License' },
  { file: 'misc/SculptGL.LICENSE.txt', notice: true, of: 'misc/' },
];

/** The comment a file begins with, as it is written. */
function headOf(text) {
  const block = text.match(/^\s*\/\*[\s\S]*?\*\//);
  if (block) return block[0].trim();
  const lines = text.split('\n');
  const end = lines.findIndex((line) => !line.startsWith('//'));
  return lines.slice(0, end === -1 ? lines.length : end).join('\n').trim();
}

/** The notices of what is served besides three's own, in the form `cargo xtask notices` reads. */
export async function threeSaid(top = THREE, served = null) {
  const { version } = JSON.parse(await readFile(`${top}/package.json`, 'utf8'));
  const files = served ?? (await shipped(top)).files;
  const there = new Set(files.map(({ from }) => from.replace(/^examples\/jsm\//, '')));
  const said = (file, text) => ['%%besides%% ' + file, `%%library%% three ${version}`, '%%text%%', text.trim(), '%%end%%'].join('\n') + '\n';
  const out = [];
  for (const one of BESIDES) {
    const used = one.of ? [...there].some((path) => path.startsWith(one.of)) : there.has(one.file);
    if (!used) continue;
    const path = `examples/jsm/${one.file}`;
    const text = one.said ?? (one.notice || one.head ? await readFile(`${top}/${path}`, 'utf8') : '');
    out.push(said(path, one.head ? headOf(text) : text));
  }
  return out.join('');
}
