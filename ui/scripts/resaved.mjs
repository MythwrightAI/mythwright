// Files open in the client saved over by another program, as a 3D program
// exports a model over the one in a library's folder: each is drawn again
// where it is, with nothing reloaded, seen as it was seen.
//
//   DAEMON=../target/debug/factory node scripts/resaved.mjs [out-dir]
//
// A binary glTF box (red) is opened, turned and zoomed; half of a blue one
// is written over it, as a program that is still writing leaves it, and the
// red one stays drawn with why over it; the rest is written, and the blue
// box is drawn seen from where the red one was. A glTF panel's picture
// beside it is written over, and the panel is drawn again in the new
// colour. The panel is removed, which is said in its place, and written
// back, and it is drawn again. A picture is zoomed and written over with
// one of another size: it is drawn at the zoom it had. Its tile in its
// folder's gallery is drawn again when it is written over, and the picture
// removed says so in its tab and comes back with its file. Nothing is
// fetched from anywhere but the daemon and nothing on the page throws.
//
// The browser draws with WebGL in software (SwiftShader), as `models.mjs`
// says; where it cannot, the models are left out and said to be.
import { execFile, spawn } from 'node:child_process';
import { mkdir, readdir, rm, writeFile } from 'node:fs/promises';
import { homedir } from 'node:os';
import { join, resolve } from 'node:path';
import { promisify } from 'node:util';
import { chromium } from 'playwright-core';
import { endsWithThis } from './ends.mjs';
import { boxGlb, panelGltf, png } from './modelsmade.mjs';
import { saysWhere } from './where.ts';

const run = promisify(execFile);
const out = resolve(process.argv[2] ?? 'shots');
const binary = resolve(process.env.DAEMON ?? '../target/debug/factory');
const repo = resolve('..');
const data = join(out, 'resaved-data');
const home = join(out, 'resaved-home');

const RED = [220, 30, 30];
const BLUE = [30, 60, 220];
const GREEN = [30, 200, 60];

await mkdir(out, { recursive: true });
for (const dir of [data, home]) await rm(dir, { recursive: true, force: true });
await mkdir(home, { recursive: true });
const env = { ...process.env, HOME: home, XDG_CONFIG_HOME: join(home, 'config'), XDG_DATA_HOME: join(home, 'share') };
const daemon = spawn(binary, ['serve', '--workspace', 'off', '--data', data, '--listen', '127.0.0.1:0', '--adapter', 'builtin'], { cwd: repo, env, stdio: ['ignore', 'pipe', 'inherit'] });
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
  const pictures = join(docs, 'pictures');
  await mkdir(join(models, 'textures'), { recursive: true });
  await mkdir(pictures, { recursive: true });
  await writeFile(join(docs, 'atlas.md'), '# Atlas\n\nWhat the shop is made of.\n');
  await writeFile(join(models, 'box.glb'), boxGlb(RED));
  const panel = panelGltf();
  await writeFile(join(models, 'panel.gltf'), panel.json);
  await writeFile(join(models, 'panel.bin'), panel.bin);
  await writeFile(join(models, 'textures', 'green.png'), png(4, GREEN));
  await writeFile(join(pictures, 'sea.png'), png(64, BLUE, 48));
  await cli('apply', 'std/docs', '--project', 'atlas');

  const cache = `${homedir()}/.cache/ms-playwright`;
  const shells = (await readdir(cache)).filter((entry) => entry.startsWith('chromium_headless_shell')).sort();
  const browser = await chromium.launch({
    executablePath: process.env.BROWSER ?? `${cache}/${shells.at(-1)}/chrome-headless-shell-linux64/chrome-headless-shell`,
    args: ['--use-angle=swiftshader', '--enable-unsafe-swiftshader', '--ignore-gpu-blocklist', ...(process.env.BROWSER_FLAGS ?? '').split(' ').filter(Boolean)],
    env: process.env.BROWSER_LIBS ? { ...process.env, LD_LIBRARY_PATH: process.env.BROWSER_LIBS } : process.env,
  });
  const problems = [];
  const elsewhere = [];
  const context = await browser.newContext({ viewport: { width: 1280, height: 860 }, colorScheme: 'dark' });
  /** How much of the model drawn now is each colour, read back from its canvas: put on every page, so that it can be waited on there. */
  await context.addInitScript(() => {
    window.countDrawn = () => {
      const canvas = [...document.querySelectorAll('.model-canvas')].find((one) => one.offsetParent !== null);
      if (!canvas || canvas.width < 2) return null;
      const copy = Object.assign(document.createElement('canvas'), { width: canvas.width, height: canvas.height });
      const drawing = copy.getContext('2d');
      drawing.drawImage(canvas, 0, 0);
      const pixels = drawing.getImageData(0, 0, copy.width, copy.height).data;
      let [red, green, blue] = [0, 0, 0];
      for (let at = 0; at < pixels.length; at += 4) {
        const [r, g, b] = [pixels[at], pixels[at + 1], pixels[at + 2]];
        if (r > 70 && r > g * 1.6 && r > b * 1.6) red += 1;
        if (g > 70 && g > r * 1.4 && g > b * 1.4) green += 1;
        if (b > 70 && b > r * 1.6 && b > g * 1.2) blue += 1;
      }
      const all = copy.width * copy.height;
      return { red: red / all, green: green / all, blue: blue / all };
    };
  });
  const page = await context.newPage();
  shown = page;
  page.on('pageerror', (err) => problems.push(err.message));
  page.on('request', (asked) => !asked.url().startsWith(url) && !/^(data|blob|about):/.test(asked.url()) && elsewhere.push(asked.url()));
  await page.goto(url);
  await page.getByLabel('Email').fill('ada@example.com');
  await page.getByLabel('Password').fill('correct horse');
  await page.getByRole('button', { name: 'Sign in', exact: true }).last().click();
  await page.locator('.rail').waitFor({ state: 'attached' });
  const expect = (what, ok) => {
    if (!ok) throw new Error(`expected ${what}`);
  };
  const webgl = await page.evaluate(() => document.createElement('canvas').getContext('webgl2') !== null);
  if (!webgl) console.log('This browser has no WebGL 2 here, even in software: the models are left out, and the pictures checked.');

  const drawnNow = () => page.evaluate(() => window.countDrawn());
  /** Waits until `wanted`, asked in the page with `by`, says the model is drawn as it should be. */
  const drawnAs = (wanted, by) => page.waitForFunction(wanted, by, { timeout: 30000 });
  const room = page.locator('.model-room');
  const openFile = async (path) => {
    await page.goto(`${url}/#/file/atlas/docs/${path}`);
    await page.locator('.crumbs h1', { hasText: path.split('/').pop() }).waitFor();
  };

  if (webgl) {
    // ── A model turned and zoomed, written over in two pieces ──────────────
    await openFile('models/box.glb');
    await page.locator('.model-room[data-state="drawn"]').waitFor({ timeout: 30000 });
    const first = await drawnNow();
    expect(`the red box drawn, got ${JSON.stringify(first)}`, first.red > 0.02);
    const box = await page.locator('.model-canvas').boundingBox();
    const middle = { x: box.x + box.width / 2, y: box.y + box.height / 2 };
    await page.mouse.move(middle.x, middle.y);
    await page.mouse.down();
    await page.mouse.move(middle.x + 220, middle.y + 60, { steps: 8 });
    await page.mouse.up();
    const dragged = await drawnNow();
    // Zoomed out, so that it is drawn smaller than it was first.
    await page.mouse.wheel(0, 900);
    await drawnAs((by) => window.countDrawn()?.red < by * 0.6, dragged.red);
    const turned = await drawnNow();
    expect(`it seen otherwise than at first, got ${JSON.stringify([first, turned])}`, Math.abs(turned.red - first.red) > 0.02);
    await page.screenshot({ path: `${out}/resaved-1-turned.png` });

    // Half of the blue box, as a program still writing it leaves it: the red one stays, with why over it.
    const blue = boxGlb(BLUE);
    await writeFile(join(models, 'box.glb'), blue.subarray(0, Math.floor(blue.length / 2)));
    await room.locator('.file-unread', { hasText: 'It is shown as it was until it is saved again.' }).waitFor({ timeout: 30000 });
    const kept = await drawnNow();
    expect(`the red box still drawn as it was turned, got ${JSON.stringify([turned, kept])}`, Math.abs(kept.red - turned.red) < 0.002 && kept.blue < 0.002);
    await page.screenshot({ path: `${out}/resaved-2-half.png` });

    // The rest: the blue box drawn where the red one was, from where it was seen.
    await writeFile(join(models, 'box.glb'), blue);
    await drawnAs(() => window.countDrawn()?.blue > 0.02 && window.countDrawn().red < 0.002);
    await room.locator('.file-unread').waitFor({ state: 'detached' });
    const again = await drawnNow();
    expect(`the blue box seen as the red one was, turned and zoomed, got ${JSON.stringify([first, turned, again])}`, Math.abs(again.blue - turned.red) < 0.01);
    await page.screenshot({ path: `${out}/resaved-3-whole.png` });
    // And Reset view sees it from where it was first seen.
    await page.getByRole('button', { name: 'Reset view' }).click();
    const reset = await drawnNow();
    expect(`the blue box seen again as the red one was first, got ${JSON.stringify([first, reset])}`, Math.abs(reset.blue - first.red) < 0.01);

    // ── A glTF's picture beside it written over ────────────────────────────
    await openFile('models/panel.gltf');
    await drawnAs(() => window.countDrawn()?.green > 0.02);
    await writeFile(join(models, 'textures', 'green.png'), png(4, RED));
    await drawnAs(() => window.countDrawn()?.red > 0.02 && window.countDrawn().green < 0.002);

    // ── Removed, said to be; written back, drawn again ─────────────────────
    await rm(join(models, 'panel.gltf'));
    await room.getByText('panel.gltf is not there any more', { exact: false }).waitFor();
    expect('the room said to be without its file', (await room.getAttribute('data-gone')) === '');
    await page.screenshot({ path: `${out}/resaved-4-gone.png` });
    await writeFile(join(models, 'panel.gltf'), panel.json);
    await page.locator('.model-room:not([data-gone])[data-state="drawn"]').waitFor();
    await drawnAs(() => window.countDrawn()?.red > 0.02);
  }

  // ── A picture zoomed, written over with one of another size ──────────────
  await openFile('pictures/sea.png');
  const picture = page.locator('.picture-stage-picture');
  await page.waitForFunction(() => document.querySelector('.picture-stage-picture')?.naturalWidth === 64);
  await page.getByRole('button', { name: 'Larger' }).click();
  await page.getByRole('button', { name: 'Larger' }).click();
  await page.locator('.picture-stage-room.zoomed').waitFor();
  const scale = await page.locator('.picture-stage-scale').textContent();
  const zoom = Number.parseInt(scale, 10) / 100;
  await writeFile(join(pictures, 'sea.png'), png(96, GREEN, 32));
  await page.waitForFunction(() => document.querySelector('.picture-stage-picture')?.naturalWidth === 96);
  expect(`the zoom kept, got ${await page.locator('.picture-stage-scale').textContent()} for ${scale}`, (await page.locator('.picture-stage-scale').textContent()) === scale && (await page.locator('.picture-stage-room.zoomed').count()) === 1);
  const width = await picture.evaluate((img) => img.getBoundingClientRect().width);
  expect(`the new picture drawn at the zoom it had, got ${width} for ${96 * zoom}`, Math.abs(width - 96 * zoom) <= 2);
  await page.screenshot({ path: `${out}/resaved-5-picture.png` });

  // ── Its tile in the folder's gallery ────────────────────────────────────
  await page.goto(`${url}/#/library/atlas/docs`);
  const folder = page.locator('.library-shelf[aria-label="pictures"]');
  await folder.getByRole('button', { name: 'Gallery (1)' }).click();
  await page.waitForFunction(() => document.querySelector('.gallery-tile img')?.naturalWidth === 96);
  await writeFile(join(pictures, 'sea.png'), png(40, BLUE));
  await page.waitForFunction(() => document.querySelector('.gallery-tile img')?.naturalWidth === 40);

  // ── Removed while open, said to be; written back, drawn again ────────────
  await openFile('pictures/sea.png');
  await page.waitForFunction(() => document.querySelector('.picture-stage-picture')?.naturalWidth === 40);
  await rm(join(pictures, 'sea.png'));
  await page.getByText('sea.png is not there any more: it was deleted, or moved or renamed.', { exact: false }).waitFor();
  await page.screenshot({ path: `${out}/resaved-6-picture-gone.png` });
  await writeFile(join(pictures, 'sea.png'), png(64, BLUE, 48));
  await page.waitForFunction(() => document.querySelector('.picture-stage-picture')?.naturalWidth === 64);

  await browser.close();
  if (problems.length) throw new Error(`errors in the page:\n${problems.join('\n')}`);
  if (elsewhere.length) throw new Error(`fetched from elsewhere: ${elsewhere.join(', ')}`);
} catch (err) {
  failed = err;
  await shown?.screenshot({ path: `${out}/resaved-failed.png` }).catch(() => {});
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
