// 3D models in a library: dropped on a folder, opened as themselves and
// drawn, turned about and zoomed, seen again from the start, fitted, the
// floor hidden, drawn again in the light, and in the folder's gallery as
// tiles of their own.
//
//   DAEMON=../target/debug/factory node scripts/models.mjs [out-dir]
//
// The models are made here, small and of known size: a binary glTF box of
// 2 × 1 × 0.5 with a red picture in it, an OBJ pyramid of 1 × 1 × 1 and an
// STL of 3 × 2 × 1, dropped on a folder of the library; and a glTF panel
// put in the folder with its buffer beside it, its picture (green) in a
// folder beside that and its indices held in an address of their own
// (`data:`). Each opens drawn, saying its size and its triangles, its
// pictures drawn on it (read from the daemon, from a `blob:` the page
// made and from a `data:` address, as the page's policy lets it and
// nothing more). A glTF that names a file elsewhere, one that names a file
// that is not there, and a file that is no model each say why in a
// sentence with Download, and the page goes on. Where the browser has no
// WebGL 2, the model says so, with Download. Nothing is fetched from
// anywhere but the daemon, the page's policy refuses nothing it asks, and
// nothing on the page throws.
//
// The browser draws with WebGL in software where it has no graphics
// (SwiftShader, which the headless shell carries): the flags for it are
// given here. Where that cannot be had, the check says so and holds the
// sentence said in place of a drawing instead.
import { execFile, spawn } from 'node:child_process';
import { mkdir, readdir, rm, writeFile } from 'node:fs/promises';
import { homedir } from 'node:os';
import { join, resolve } from 'node:path';
import { promisify } from 'node:util';
import { crc32, deflateSync } from 'node:zlib';
import { chromium } from 'playwright-core';
import { endsWithThis } from './ends.mjs';
import { saysWhere } from './where.ts';

const run = promisify(execFile);
const out = resolve(process.argv[2] ?? 'shots');
const binary = resolve(process.env.DAEMON ?? '../target/debug/factory');
const repo = resolve('..');
const data = join(out, 'models-data');
const home = join(out, 'models-home');

// ── The models, made here ───────────────────────────────────────────────────

/** A PNG of one colour, `size` square. */
function png(size, [r, g, b]) {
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
  header.writeUInt32BE(size, 4);
  header.set([8, 2, 0, 0, 0], 8);
  const row = Buffer.from([0, ...Array.from({ length: size }, () => [r, g, b]).flat()]);
  const pixels = Buffer.concat(Array.from({ length: size }, () => row));
  return Buffer.concat([Buffer.from([0x89, 0x50, 0x4e, 0x47, 0x0d, 0x0a, 0x1a, 0x0a]), chunk('IHDR', header), chunk('IDAT', deflateSync(pixels)), chunk('IEND', Buffer.alloc(0))]);
}

const floats = (values) => Buffer.from(new Float32Array(values).buffer);
const shorts = (values) => Buffer.from(new Uint16Array(values).buffer);
const padded = (bytes, by = 0) => (bytes.length % 4 === 0 ? bytes : Buffer.concat([bytes, Buffer.alloc(4 - (bytes.length % 4), by)]));
/** The least and the most of each of three along `values`, as a glTF's accessor says them. */
function bounds(values) {
  const min = [Infinity, Infinity, Infinity];
  const max = [-Infinity, -Infinity, -Infinity];
  values.forEach((value, at) => {
    min[at % 3] = Math.min(min[at % 3], value);
    max[at % 3] = Math.max(max[at % 3], value);
  });
  return { min, max };
}

/** A binary glTF: a box of 2 × 1 × 0.5, each face a picture of red, the picture held in the file. */
function boxGlb() {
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
  const parts = [floats(positions), floats(uvs), shorts(indices), png(4, [220, 30, 30])];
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
function panelGltf(names = { bin: 'panel.bin', picture: 'textures/green.png' }) {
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
const pyramidObj = ['# a pyramid', 'v 0 0 0', 'v 1 0 0', 'v 1 0 1', 'v 0 0 1', 'v 0.5 1 0.5', 'f 1 2 3 4', 'f 1 5 2', 'f 2 5 3', 'f 3 5 4', 'f 4 5 1', ''].join('\n');

/** A binary STL of four triangles, 3 × 2 × 1 along its own axes. */
function tetraStl() {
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

const EXPECTED = {
  'box.glb': '2 × 1 × 0.5 m · 12 triangles',
  'pyramid.obj': '1 × 1 × 1 units · 6 triangles',
  'bracket.stl': '3 × 2 × 1 units · 4 triangles',
  'panel.gltf': '1 × 1 × 0 m · 2 triangles',
};

// ── The check ───────────────────────────────────────────────────────────────

await mkdir(out, { recursive: true });
for (const dir of [data, home]) await rm(dir, { recursive: true, force: true });
await mkdir(home, { recursive: true });
const env = { ...process.env, HOME: home, XDG_CONFIG_HOME: join(home, 'config'), XDG_DATA_HOME: join(home, 'share') };
const daemon = spawn(binary, ['serve', '--data', data, '--listen', '127.0.0.1:0', '--adapter', 'builtin'], { cwd: repo, env, stdio: ['ignore', 'pipe', 'inherit'] });
endsWithThis(daemon);
const url = await saysWhere(daemon);
const cli = (...args) => run(binary, [...args, '--url', url], { cwd: repo, env });

let failed = null;
let shown = null;
try {
  await cli('register', '--email', 'ada@example.com', '--name', 'Ada', '--password', 'correct horse');
  await cli('project', 'create', '--bare', 'Atlas');
  const docs = join(data, 'projects', 'atlas', 'docs');
  await rm(docs, { recursive: true, force: true });
  const models = join(docs, 'models');
  await mkdir(join(models, 'textures'), { recursive: true });
  await writeFile(join(docs, 'models.md'), '# Models\n\nWhat the shop is made of.\n');
  const panel = panelGltf();
  await writeFile(join(models, 'panel.gltf'), panel.json);
  await writeFile(join(models, 'panel.bin'), panel.bin);
  await writeFile(join(models, 'textures', 'green.png'), png(4, [30, 200, 60]));
  await writeFile(join(models, 'far.gltf'), panelGltf({ bin: 'panel.bin', picture: 'https://example.com/sign.png' }).json);
  await writeFile(join(models, 'gone.gltf'), panelGltf({ bin: 'gone.bin', picture: 'textures/green.png' }).json);
  await cli('apply', 'std/docs', '--project', 'atlas');

  const cache = `${homedir()}/.cache/ms-playwright`;
  const shells = (await readdir(cache)).filter((entry) => entry.startsWith('chromium_headless_shell')).sort();
  const browser = await chromium.launch({
    executablePath: process.env.BROWSER ?? `${cache}/${shells.at(-1)}/chrome-headless-shell-linux64/chrome-headless-shell`,
    // WebGL drawn in software where there are no graphics to draw it with.
    args: ['--use-angle=swiftshader', '--enable-unsafe-swiftshader', '--ignore-gpu-blocklist', ...(process.env.BROWSER_FLAGS ?? '').split(' ').filter(Boolean)],
    env: process.env.BROWSER_LIBS ? { ...process.env, LD_LIBRARY_PATH: process.env.BROWSER_LIBS } : process.env,
  });
  const problems = [];
  const elsewhere = [];
  const refused = [];
  /** A page signed in as Ada, watched for what it throws, what it fetches from elsewhere and what its policy refuses. */
  const signedIn = async (options = {}) => {
    const context = await browser.newContext({ viewport: { width: 1280, height: 860 }, colorScheme: 'dark', ...options });
    const page = await context.newPage();
    page.on('pageerror', (err) => problems.push(err.message));
    page.on('request', (asked) => !asked.url().startsWith(url) && !/^(data|blob|about):/.test(asked.url()) && elsewhere.push(asked.url()));
    page.on('console', (said) => /Content Security Policy/i.test(said.text()) && refused.push(said.text()));
    await page.goto(url);
    await page.getByLabel('Email').fill('ada@example.com');
    await page.getByLabel('Password').fill('correct horse');
    await page.getByRole('button', { name: 'Sign in', exact: true }).last().click();
    await page.locator('.rail').waitFor({ state: 'attached' });
    return page;
  };
  const page = await signedIn();
  shown = page;
  const expect = (what, ok) => {
    if (!ok) throw new Error(`expected ${what}`);
  };
  const webgl = await page.evaluate(() => document.createElement('canvas').getContext('webgl2') !== null);
  if (!webgl) console.log('This browser has no WebGL 2 here, even in software: the sentence said in place of a drawing is checked instead of the drawings.');

  // ── Three models dropped on the folder ───────────────────────────────────
  await page.goto(`${url}/#/library/atlas/docs`);
  const folder = page.locator('.library-shelf[aria-label="models"]');
  await folder.waitFor();
  const dropped = { 'box.glb': boxGlb(), 'pyramid.obj': Buffer.from(pyramidObj), 'bracket.stl': tetraStl(), 'broken.glb': Buffer.from('this is not a model at all') };
  await page.evaluate((files) => {
    const transfer = new DataTransfer();
    for (const [name, base64] of Object.entries(files)) transfer.items.add(new File([Uint8Array.from(atob(base64), (c) => c.charCodeAt(0))], name, { type: 'application/octet-stream' }));
    window.carried = transfer;
  }, Object.fromEntries(Object.entries(dropped).map(([name, bytes]) => [name, bytes.toString('base64')])));
  await folder.evaluate((element) => {
    const box = element.getBoundingClientRect();
    const at = { bubbles: true, cancelable: true, clientX: box.left + 20, clientY: box.top + 10, dataTransfer: window.carried };
    for (const type of ['dragenter', 'dragover', 'drop']) element.dispatchEvent(new DragEvent(type, at));
  });
  for (const name of Object.keys(dropped)) await folder.locator('.library-file', { hasText: name }).waitFor();
  expect('each model marked as a model in the folder', (await folder.locator('.library-file', { hasText: 'box.glb' }).locator('.library-file-kind').textContent()) === '⬡');

  /** The model drawn in the view showing: how much of it is not the background, and of what colours, read back from its canvas. */
  const drawnNow = () =>
    page.evaluate(() => {
      const canvas = [...document.querySelectorAll('.model-canvas')].find((one) => one.offsetParent !== null);
      if (!canvas) return null;
      const copy = Object.assign(document.createElement('canvas'), { width: canvas.width, height: canvas.height });
      const drawing = copy.getContext('2d');
      drawing.drawImage(canvas, 0, 0);
      const pixels = drawing.getImageData(0, 0, copy.width, copy.height).data;
      const back = [pixels[0], pixels[1], pixels[2]];
      let other = 0;
      let red = 0;
      let green = 0;
      for (let at = 0; at < pixels.length; at += 4) {
        const [r, g, b] = [pixels[at], pixels[at + 1], pixels[at + 2]];
        if (Math.abs(r - back[0]) + Math.abs(g - back[1]) + Math.abs(b - back[2]) > 24) other += 1;
        if (r > 70 && r > g * 1.6 && r > b * 1.6) red += 1;
        if (g > 70 && g > r * 1.4 && g > b * 1.4) green += 1;
      }
      const all = copy.width * copy.height;
      return { other: other / all, red: red / all, green: green / all, back, width: copy.width, height: copy.height };
    });
  const room = () => page.locator('.model-room:visible');
  const line = () => page.locator('.model-size:visible');
  /** Opens a model of the folder from the library, and waits for it to be drawn or for what is said in its place. */
  const open = async (name) => {
    await page.goto(`${url}/#/library/atlas/docs`);
    await folder.locator('.library-file', { hasText: name }).click();
    await page.locator('.crumbs h1', { hasText: name }).waitFor();
    await page.waitForFunction(() => [...document.querySelectorAll('.model-room')].some((one) => one.offsetParent !== null && one.dataset.state !== 'reading'), null, { timeout: 30000 });
    return room().getAttribute('data-state');
  };

  for (const [name, said] of Object.entries(EXPECTED)) {
    const state = await open(name);
    if (!webgl) {
      expect(`${name} to say it cannot be drawn here, got ${state}`, state === 'unable');
      await room().getByText(`${name} cannot be drawn here: this browser has no WebGL 2`).waitFor();
      await room().getByRole('link', { name: 'Download' }).waitFor();
      continue;
    }
    expect(`${name} drawn, got ${state}: ${await room().innerText()}`, state === 'drawn');
    expect(`${name}'s line to say ${said}, got ${await line().textContent()}`, (await line().textContent()) === said);
    const drawn = await drawnNow();
    expect(`${name} drawn on its canvas, got ${JSON.stringify(drawn)}`, drawn && drawn.other > 0.02 && drawn.width > 400);
    if (name === 'box.glb') expect(`the box's picture, held in the file, drawn on it, got ${JSON.stringify(drawn)}`, drawn.red > 0.02);
    if (name === 'panel.gltf') expect(`the panel's picture, read from beside it, drawn on it, got ${JSON.stringify(drawn)}`, drawn.green > 0.02);
    await page.screenshot({ path: `${out}/models-${name.replace('.', '-')}.png` });
  }

  if (webgl) {
    // ── Turned, zoomed, seen again from the start, fitted, the floor hidden ─
    await open('box.glb');
    const first = await drawnNow();
    const canvas = page.locator('.model-canvas:visible');
    const box = await canvas.boundingBox();
    const middle = { x: box.x + box.width / 2, y: box.y + box.height / 2 };
    await page.mouse.move(middle.x, middle.y);
    await page.mouse.down();
    await page.mouse.move(middle.x + 220, middle.y + 60, { steps: 8 });
    await page.mouse.up();
    const turned = await drawnNow();
    expect(`it turned by a drag, got ${JSON.stringify([first, turned])}`, Math.abs(turned.other - first.other) > 0.002 || Math.abs(turned.red - first.red) > 0.002);
    await page.mouse.wheel(0, -600);
    await page.waitForFunction((was) => {
      const canvas = [...document.querySelectorAll('.model-canvas')].find((one) => one.offsetParent !== null);
      const copy = Object.assign(document.createElement('canvas'), { width: canvas.width, height: canvas.height });
      copy.getContext('2d').drawImage(canvas, 0, 0);
      const pixels = copy.getContext('2d').getImageData(0, 0, copy.width, copy.height).data;
      let red = 0;
      for (let at = 0; at < pixels.length; at += 4) if (pixels[at] > 70 && pixels[at] > pixels[at + 1] * 1.6 && pixels[at] > pixels[at + 2] * 1.6) red += 1;
      return red / (copy.width * copy.height) > was * 1.15;
    }, turned.red);
    await page.screenshot({ path: `${out}/models-turned.png` });
    await page.getByRole('button', { name: 'Reset view' }).click();
    const again = await drawnNow();
    expect(`it seen again as it was first, got ${JSON.stringify([first, again])}`, Math.abs(again.other - first.other) < 0.002 && Math.abs(again.red - first.red) < 0.002);
    // Zoomed in, and fitted again from where it is seen.
    await page.mouse.move(middle.x, middle.y);
    await page.mouse.wheel(0, -900);
    await page.getByRole('button', { name: 'Fit', exact: true }).click();
    const fitted = await drawnNow();
    expect(`it fitted to its room again, got ${JSON.stringify([first, fitted])}`, Math.abs(fitted.red - first.red) < 0.01);
    const floor = page.getByRole('button', { name: 'Floor', exact: true });
    expect('the floor shown at first', (await floor.getAttribute('aria-pressed')) === 'true');
    await floor.click();
    expect('the floor hidden', (await floor.getAttribute('aria-pressed')) === 'false');
    const bare = await drawnNow();
    expect(`less drawn with the floor hidden, got ${JSON.stringify([fitted, bare])}`, bare.other < fitted.other - 0.001);
    await floor.click();

    // ── In the light, drawn again among the page's colours ─────────────────
    await page.emulateMedia({ colorScheme: 'light' });
    await page.waitForFunction(() => 'light' in document.documentElement.dataset);
    await page.waitForFunction(() => {
      const canvas = [...document.querySelectorAll('.model-canvas')].find((one) => one.offsetParent !== null);
      const copy = Object.assign(document.createElement('canvas'), { width: 4, height: 4 });
      copy.getContext('2d').drawImage(canvas, 0, 0);
      const [r, g, b] = copy.getContext('2d').getImageData(0, 0, 1, 1).data;
      return r + g + b > 600;
    });
    await page.screenshot({ path: `${out}/models-light.png` });
    await page.emulateMedia({ colorScheme: 'dark' });
    await page.waitForFunction(() => !('light' in document.documentElement.dataset));
  }

  // ── What cannot be read says why, and the page goes on ────────────────────
  const cannot = {
    'broken.glb': 'broken.glb is not a binary glTF: it does not begin as one does.',
    'far.gltf': 'far.gltf reads https://example.com/sign.png, which is not in the project; nothing is fetched from anywhere else, so it is not drawn.',
    'gone.gltf': 'gone.gltf reads docs/models/gone.bin, which is not there: put it beside it as gone.gltf names it.',
  };
  for (const [name, said] of Object.entries(cannot)) {
    const state = await open(name);
    if (!webgl) continue;
    expect(`${name} not drawn, got ${state}`, state === 'failed');
    await room().getByText(said, { exact: true }).waitFor();
    await room().getByRole('link', { name: 'Download' }).waitFor();
  }
  await page.screenshot({ path: `${out}/models-unread.png` });

  // ── The folder's gallery: each model a tile, opened over the page ─────────
  await page.goto(`${url}/#/library/atlas/docs`);
  await folder.getByRole('button', { name: 'Gallery (7)' }).click();
  const tiles = page.locator('.gallery-tile.gallery-model');
  await tiles.first().waitFor();
  expect(`a tile for each of the seven models, with a mark and no picture, got ${await tiles.count()}`, (await tiles.count()) === 7 && (await page.locator('.gallery-tile.gallery-model img').count()) === 0);
  expect('each tile with its name and its kind', (await tiles.filter({ hasText: 'bracket.stl' }).innerText()).includes('STL'));
  await page.screenshot({ path: `${out}/models-gallery.png` });
  await tiles.filter({ hasText: 'box.glb' }).click();
  const viewer = page.locator('.viewer');
  await viewer.locator('.model-room').waitFor();
  await page.waitForFunction(() => document.querySelector('.viewer .model-room')?.dataset.state !== 'reading', null, { timeout: 30000 });
  if (webgl) {
    expect('the model drawn over the page', (await viewer.locator('.model-room').getAttribute('data-state')) === 'drawn');
    await viewer.getByText(EXPECTED['box.glb']).waitFor();
    await viewer.getByText('1 of 7').waitFor();
    await page.screenshot({ path: `${out}/models-viewer.png` });
    await page.keyboard.press('ArrowRight');
    await viewer.getByText('2 of 7').waitFor();
    await viewer.getByText('bracket.stl').waitFor();
    await viewer.getByText(EXPECTED['bracket.stl']).waitFor({ timeout: 30000 });
  }
  await page.keyboard.press('Escape');
  await viewer.waitFor({ state: 'detached' });

  // ── Where the browser has no WebGL 2: a sentence, and Download ─────────────
  const plain = await signedIn();
  await plain.addInitScript(() => {
    const was = HTMLCanvasElement.prototype.getContext;
    HTMLCanvasElement.prototype.getContext = function (kind, ...rest) {
      return kind === 'webgl2' || kind === 'webgl' ? null : was.call(this, kind, ...rest);
    };
  });
  await plain.goto(`${url}/#/file/atlas/docs/models/box.glb`);
  await plain.reload();
  await plain.locator('.model-room[data-state="unable"]').waitFor({ timeout: 30000 });
  await plain.getByText('box.glb cannot be drawn here: this browser has no WebGL 2, or it is turned off. Download it to open it with a program that draws models.').waitFor();
  expect('Download offered', (await plain.locator('.model-room').getByRole('link', { name: 'Download' }).getAttribute('href')).includes('/raw?path=docs%2Fmodels%2Fbox.glb'));
  await plain.screenshot({ path: `${out}/models-no-webgl.png` });

  await browser.close();
  if (problems.length) throw new Error(`errors in the page:\n${problems.join('\n')}`);
  if (elsewhere.length) throw new Error(`fetched from elsewhere: ${elsewhere.join(', ')}`);
  if (refused.length) throw new Error(`the page's policy refused what it asked:\n${refused.join('\n')}`);
} catch (err) {
  failed = err;
  await shown?.screenshot({ path: `${out}/models-failed.png` }).catch(() => {});
} finally {
  daemon.kill('SIGTERM');
  await new Promise((gone) => daemon.on('exit', gone));
  for (const dir of [data, home]) await rm(dir, { recursive: true, force: true });
}
if (failed) {
  console.error(failed);
  process.exit(1);
}
console.log(`pictures are in ${out}`);
