// A 3D model on a page (card 910, C8): drawn in the factory by card 559's viewer, and on the page's site by the
// program's own viewer in a frame, live and exported.
//
//   DAEMON=../target/debug/factory node scripts/modelblock.mjs [out-dir]
//
// A project Shop with a binary glTF box whose red picture is held inside it (`models/box.glb`) and one compressed
// with Draco (`models/squashed.glb`), and a page of Shop holding a model block of each. In the factory the box is
// drawn in the page, and the Draco one is drawn there too, saying under it that a site will not draw it. The page is
// Shop's site: in its live preview the box's frame draws the box with its red picture, which three fetches as a
// `blob:` the frame made (what the viewer's own policy lets it read), and the Draco one's frame says why it is not
// drawn. Exported and served by a plain host with the header the notes ask for, the same: the red picture drawn, the
// sentence said. The browser draws WebGL in software (SwiftShader), as models.mjs does; where it cannot, the check
// says so and holds the sentences alone.
import { execFile, spawn } from 'node:child_process';
import { mkdir, readFile, readdir, rm, writeFile } from 'node:fs/promises';
import { createServer } from 'node:http';
import { homedir } from 'node:os';
import { dirname, extname, join, normalize, resolve } from 'node:path';
import { promisify } from 'node:util';
import { chromium } from 'playwright-core';
import { endsWithThis } from './ends.mjs';
import { boxGlb } from './modelsmade.mjs';
import { saysWhere } from './where.ts';

const run = promisify(execFile);
const out = resolve(process.argv[2] ?? 'shots');
const binary = resolve(process.env.DAEMON ?? '../target/debug/factory');
const repo = resolve('..');
const data = join(out, 'modelblock-data');
const home = join(out, 'modelblock-home');
const shop = join(out, 'modelblock-shop');
const exported = join(out, 'modelblock-site');

await mkdir(out, { recursive: true });
for (const dir of [data, home, shop, exported]) await rm(dir, { recursive: true, force: true });
await mkdir(home, { recursive: true });
const env = { ...process.env, HOME: home, XDG_CONFIG_HOME: join(home, 'config'), XDG_DATA_HOME: join(home, 'share') };
const daemon = spawn(binary, ['serve', '--workspace', 'off', '--data', data, '--listen', '127.0.0.1:0', '--adapter', 'builtin'], { cwd: repo, env, stdio: ['ignore', 'pipe', 'inherit'] });
endsWithThis(daemon);
const url = await saysWhere(daemon);
const cli = (...args) => run(binary, [...args, '--url', url], { cwd: repo, env });

const put = async (path, bytes) => {
  await mkdir(dirname(join(shop, path)), { recursive: true });
  await writeFile(join(shop, path), bytes);
};

/** A binary glTF holding only `json`: what a site reads to know it cannot decode it. */
function glbOf(json) {
  let text = Buffer.from(JSON.stringify(json));
  if (text.length % 4) text = Buffer.concat([text, Buffer.alloc(4 - (text.length % 4), 0x20)]);
  const head = Buffer.alloc(20);
  head.writeUInt32LE(0x46546c67, 0);
  head.writeUInt32LE(2, 4);
  head.writeUInt32LE(20 + text.length, 8);
  head.writeUInt32LE(text.length, 12);
  head.writeUInt32LE(0x4e4f534a, 16);
  return Buffer.concat([head, text]);
}

/** The exported folder served as a plain host does, with the one header the notes ask for. */
const served = createServer(async (asked, answer) => {
  const path = normalize(decodeURIComponent(new URL(asked.url, 'http://x').pathname)).replace(/^\/+/, '');
  const file = join(exported, path.endsWith('/') || path === '' ? `${path}index.html` : path);
  const kinds = { '.html': 'text/html', '.js': 'text/javascript', '.css': 'text/css' };
  try {
    const bytes = await readFile(file);
    answer.writeHead(200, { 'content-type': kinds[extname(file)] ?? 'application/octet-stream', 'access-control-allow-origin': '*' });
    answer.end(bytes);
  } catch {
    answer.writeHead(404).end();
  }
});

/** How much of a canvas is the box's red, read back from what it drew. */
const redOf = (frame) =>
  frame.evaluate(() => {
    const canvas = document.querySelector('canvas');
    if (!canvas || !canvas.width) return 0;
    const copy = Object.assign(document.createElement('canvas'), { width: canvas.width, height: canvas.height });
    const drawing = copy.getContext('2d');
    drawing.drawImage(canvas, 0, 0);
    const pixels = drawing.getImageData(0, 0, copy.width, copy.height).data;
    let red = 0;
    for (let at = 0; at < pixels.length; at += 4) if (pixels[at] > 120 && pixels[at + 1] < 90 && pixels[at + 2] < 90) red += 1;
    return red / (pixels.length / 4);
  });

let failed = null;
let browser = null;
try {
  await cli('register', '--email', 'ada@example.com', '--name', 'Ada', '--password', 'correct horse');
  await put('models/box.glb', boxGlb());
  await put('models/squashed.glb', glbOf({ asset: { version: '2.0' }, extensionsUsed: ['KHR_draco_mesh_compression'], extensionsRequired: ['KHR_draco_mesh_compression'] }));
  await cli('project', 'create', '--bare', 'Shop', '--path', shop);
  await cli('design', 'init', 'shop');
  const body = 'The box:\n\n```model\nfile: models/box.glb\nalt: A red box\nheight: 300\n```\n\nSquashed:\n\n```model\nfile: models/squashed.glb\nheight: 200\n```\n';
  const made = (await cli('page', 'make', 'Models', '--project', 'shop', '--body', body)).stdout;
  const id = made.match(/@-topics-\d+/)[0];
  await put('design/site.json', JSON.stringify({ title: 'Shop', pages: [{ route: '/', page: id, template: 'article-page' }] }));

  const cache = `${homedir()}/.cache/ms-playwright`;
  const shells = (await readdir(cache)).filter((entry) => entry.startsWith('chromium_headless_shell')).sort();
  browser = await chromium.launch({
    executablePath: process.env.BROWSER ?? `${cache}/${shells.at(-1)}/chrome-headless-shell-linux64/chrome-headless-shell`,
    args: ['--use-angle=swiftshader', '--enable-unsafe-swiftshader', '--ignore-gpu-blocklist', ...(process.env.BROWSER_FLAGS ?? '').split(' ').filter(Boolean)],
    env: process.env.BROWSER_LIBS ? { ...process.env, LD_LIBRARY_PATH: process.env.BROWSER_LIBS } : process.env,
  });
  const context = await browser.newContext({ viewport: { width: 1100, height: 900 }, colorScheme: process.env.SCHEME ?? 'dark' });
  const problems = [];
  const refused = [];
  const expect = (what, ok) => {
    if (!ok) throw new Error(`expected ${what}`);
  };
  const watched = (page) => {
    page.on('pageerror', (err) => problems.push(err.message));
    page.on('console', (said) => /Content Security Policy/i.test(said.text()) && refused.push(said.text()));
    return page;
  };

  // ── In the factory: card 559's viewer in the page ───────────────────────
  const client = watched(await context.newPage());
  await client.goto(url);
  await client.getByLabel('Email').fill('ada@example.com');
  await client.getByLabel('Password').fill('correct horse');
  await client.getByRole('button', { name: 'Sign in', exact: true }).last().click();
  await client.locator('.rail').waitFor();
  const webgl = await client.evaluate(() => document.createElement('canvas').getContext('webgl2') !== null);
  if (!webgl) console.log('This browser has no WebGL 2 here, even in software: the sentences are checked instead of the drawings.');
  await client.goto(`${url}/topic/${encodeURIComponent(id)}`);
  const box = client.locator('.model-block[data-model="shop:models/box.glb"]');
  await box.waitFor();
  if (webgl) await box.locator('.model-room[data-state="drawn"]').first().waitFor({ timeout: 30_000 }).catch(() => {});
  const squashed = client.locator('.model-block[data-model="shop:models/squashed.glb"]');
  await squashed.locator('.model-block-said', { hasText: 'Not drawn on a site: compressed with Draco' }).waitFor();
  const roomHeight = (await box.locator('.model-block-room').boundingBox())?.height ?? 0;
  expect(`the box's room as tall as its block says, got ${roomHeight}`, Math.abs(roomHeight - 300) < 2);
  await client.screenshot({ path: `${out}/modelblock-01-factory.png` });

  // ── Its site, live ───────────────────────────────────────────────────────
  const way = await client.evaluate(async () => {
    const key = localStorage.getItem('page-key');
    const headers = { 'content-type': 'application/json', ...(key ? { 'x-page-key': key } : {}) };
    const answer = await fetch('/api/sites/way', { method: 'POST', headers, credentials: 'same-origin', body: JSON.stringify({ project: 'shop' }) });
    return (await answer.json()).path;
  });
  expect(`a way in to the site, got ${way}`, typeof way === 'string' && way.startsWith('/sites/in/'));
  const drawnIn = async (page, where) => {
    const frames = page.locator('iframe.model-frame');
    await frames.first().waitFor();
    expect(`two model frames ${where}, got ${await frames.count()}`, (await frames.count()) === 2);
    const boxFrame = await (await frames.nth(0).elementHandle()).contentFrame();
    const squashedFrame = await (await frames.nth(1).elementHandle()).contentFrame();
    await squashedFrame.locator('#said:not([hidden])').waitFor({ timeout: 20_000 });
    const said = await squashedFrame.locator('#said').textContent();
    expect(`the Draco model said not drawn ${where}, got "${said}"`, /compressed with Draco, which a site cannot decode/.test(said ?? ''));
    if (webgl) {
      await boxFrame.locator('body[data-drawn="yes"]').waitFor({ timeout: 30_000 });
      const red = await redOf(boxFrame);
      expect(`the box's picture, held in the file and fetched as a blob:, drawn ${where}: ${red}`, red > 0.02);
    }
  };
  const live = watched(await context.newPage());
  await live.goto(`${url}${way}`);
  await drawnIn(live, 'in the live preview');
  await live.screenshot({ path: `${out}/modelblock-02-live.png` });

  // ── Exported, served by a plain host with the header ────────────────────
  await cli('design', 'publish', 'shop', '--to', exported);
  const viewer = await readdir(join(exported, '_app/model'));
  expect(`the viewer written beside the site, got ${viewer}`, viewer.includes('index.html') && viewer.includes('viewer.js'));
  const files = await readdir(join(exported, 'assets/_files/shop/models'));
  expect(`the models written under their project, got ${files}`, files.includes('box.glb') && files.includes('squashed.glb'));
  await new Promise((up) => served.listen(0, '127.0.0.1', up));
  const site = watched(await context.newPage());
  await site.goto(`http://127.0.0.1:${served.address().port}/`);
  await drawnIn(site, 'in the export');
  await site.screenshot({ path: `${out}/modelblock-03-exported.png` });

  await browser.close();
  browser = null;
  if (refused.length) throw new Error(`what a page's policy refused:\n${refused.join('\n')}`);
  if (problems.length) throw new Error(`errors in the page:\n${problems.join('\n')}`);
} catch (err) {
  failed = err;
} finally {
  await browser?.close();
  served.close();
  daemon.kill('SIGTERM');
  await new Promise((gone) => daemon.on('exit', gone));
  for (const dir of [data, home, shop, exported]) await rm(dir, { recursive: true, force: true });
}
if (failed) {
  console.error(failed);
  process.exit(1);
}
console.log(`pictures are in ${out}`);
