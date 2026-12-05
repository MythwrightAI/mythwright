// three in a page's frame and in an exported site (card 910, C7 and C9).
//
//   DAEMON=../target/debug/factory node scripts/framethree.mjs [out-dir]
//
// A project Shop with a scene in a folder of its own (`scenes/hero/`), whose
// module imports three and an addon of it. Opened through a way in, where it
// is a place of its own as a frame is (no origin of its own), its module
// runs: the scene says three's revision and that the addon is a class. Then
// the site, a page running the scene in a frame, is exported to a folder
// and served by a plain server that answers `Access-Control-Allow-Origin: *`
// as the export's notes say: the frame's module runs there too, from the
// three written beside the site. The environment variables are those of
// walkthrough.mjs.
import { execFile, spawn } from 'node:child_process';
import { mkdir, readFile, readdir, rm, writeFile } from 'node:fs/promises';
import { createServer } from 'node:http';
import { homedir } from 'node:os';
import { dirname, extname, join, normalize, resolve } from 'node:path';
import { promisify } from 'node:util';
import { chromium } from 'playwright-core';
import { endsWithThis } from './ends.mjs';
import { saysWhere } from './where.ts';

const run = promisify(execFile);
const out = resolve(process.argv[2] ?? 'shots');
const binary = resolve(process.env.DAEMON ?? '../target/debug/factory');
const repo = resolve('..');
const data = join(out, 'framethree-data');
const home = join(out, 'framethree-home');
const shop = join(out, 'framethree-shop');
const exported = join(out, 'framethree-site');

await mkdir(out, { recursive: true });
for (const dir of [data, home, shop, exported]) await rm(dir, { recursive: true, force: true });
await mkdir(home, { recursive: true });
const env = { ...process.env, HOME: home, XDG_CONFIG_HOME: join(home, 'config'), XDG_DATA_HOME: join(home, 'share') };
const daemon = spawn(binary, ['serve', '--workspace', 'off', '--data', data, '--listen', '127.0.0.1:0', '--adapter', 'builtin'], { cwd: repo, env, stdio: ['ignore', 'pipe', 'inherit'] });
endsWithThis(daemon);
const url = await saysWhere(daemon);
const cli = (...args) => run(binary, [...args, '--url', url], { cwd: repo, env });

const put = async (path, text) => {
  await mkdir(dirname(join(shop, path)), { recursive: true });
  await writeFile(join(shop, path), text);
};
const SCENE = `<!doctype html><html><head><meta charset="utf-8"><title>Hero</title></head>
<body><p id="said">not run</p><script type="module" src="hero.js"></script></body></html>
`;
const HERO = `import * as THREE from 'three';
import { OrbitControls } from 'three/addons/controls/OrbitControls.js';
const box = new THREE.BoxGeometry(1, 1, 1);
document.getElementById('said').textContent = 'three ' + THREE.REVISION + ', ' + typeof OrbitControls + ', ' + box.attributes.position.count;
`;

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

let failed = null;
let browser = null;
try {
  await cli('register', '--email', 'ada@example.com', '--name', 'Ada', '--password', 'correct horse');
  await put('scenes/hero/index.html', SCENE);
  await put('scenes/hero/hero.js', HERO);
  await cli('project', 'create', '--bare', 'Shop', '--path', shop);
  await cli('design', 'init', 'shop');
  const made = (await cli('page', 'make', 'About', '--project', 'shop', '--body', 'The scene:\n\n[Scene](/shop/repo/scenes/hero/index.html?h=300)')).stdout;
  const about = made.match(/@-topics-\d+/)[0];
  await put('design/site.json', JSON.stringify({ title: 'Shop', pages: [{ route: '/', page: about, template: 'article-page' }] }));

  const cache = `${homedir()}/.cache/ms-playwright`;
  const shells = (await readdir(cache)).filter((entry) => entry.startsWith('chromium_headless_shell')).sort();
  browser = await chromium.launch({
    executablePath: process.env.BROWSER ?? `${cache}/${shells.at(-1)}/chrome-headless-shell-linux64/chrome-headless-shell`,
    args: (process.env.BROWSER_FLAGS ?? '').split(' ').filter(Boolean),
    env: process.env.BROWSER_LIBS ? { ...process.env, LD_LIBRARY_PATH: process.env.BROWSER_LIBS } : process.env,
  });
  const context = await browser.newContext({ viewport: { width: 1000, height: 700 }, colorScheme: process.env.SCHEME ?? 'dark' });
  const problems = [];
  const expect = (what, ok) => {
    if (!ok) throw new Error(`expected ${what}`);
  };
  const said = async (frame) => {
    await frame.waitForFunction(() => document.getElementById('said')?.textContent !== 'not run', undefined, { timeout: 20_000 }).catch(() => {});
    return frame.evaluate(() => document.getElementById('said')?.textContent);
  };

  // ── Through a way in, a place of its own ────────────────────────────────
  const client = await context.newPage();
  client.on('pageerror', (err) => problems.push(err.message));
  await client.goto(url);
  await client.getByLabel('Email').fill('ada@example.com');
  await client.getByLabel('Password').fill('correct horse');
  await client.getByRole('button', { name: 'Sign in', exact: true }).last().click();
  await client.locator('.rail').waitFor();
  const way = await client.evaluate(async () => {
    // As the client asks (`api.ts`): its session, and the key this page holds.
    const key = localStorage.getItem('page-key');
    const headers = { 'content-type': 'application/json', ...(key ? { 'x-page-key': key } : {}) };
    const answer = await fetch('/api/livepages/way', { method: 'POST', headers, credentials: 'same-origin', body: JSON.stringify({ project: 'shop', path: 'scenes/hero/index.html' }) });
    return (await answer.json()).path;
  });
  expect(`a way in, got ${way}`, typeof way === 'string' && way.startsWith('/pages/in/'));
  const scene = await context.newPage();
  scene.on('pageerror', (err) => problems.push(err.message));
  await scene.goto(`${url}${way}`);
  const live = await said(scene);
  expect(`the scene's module to run through its way in, three and its addon imported, got "${live}"`, /^three \d+, function, 24$/.test(live ?? ''));
  const origin = await scene.evaluate(() => self.origin);
  expect(`the page to have no origin of its own, got ${origin}`, origin === 'null');
  await scene.screenshot({ path: `${out}/framethree-01-way.png` });

  // ── Exported, and served by a plain host with the header ────────────────
  await cli('design', 'publish', 'shop', '--to', exported);
  const three = await readdir(join(exported, '_app/three'));
  expect(`three written beside the site, got ${three}`, three.includes('three.module.js') && three.includes('LICENSE'));
  await new Promise((up) => served.listen(0, '127.0.0.1', up));
  const site = `http://127.0.0.1:${served.address().port}/`;
  const page = await context.newPage();
  page.on('pageerror', (err) => problems.push(err.message));
  await page.goto(site);
  const frame = await (await page.locator('iframe.live-frame').elementHandle()).contentFrame();
  const there = await said(frame);
  expect(`the exported frame's module to run, three from beside the site, got "${there}"`, /^three \d+, function, 24$/.test(there ?? ''));
  await page.screenshot({ path: `${out}/framethree-02-exported.png` });

  await browser.close();
  browser = null;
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
