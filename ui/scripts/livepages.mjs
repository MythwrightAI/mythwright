// A project's page, run live: `web/index.html` importing its engine from
// `../sim/engine.js` and drawing with it, opened from the Repo tree as a
// tab (its top row of Reload, its source and a browser tab of its own, and its gear's drawer with the widths it is
// shown at in Settings, and Details; on a phone too), from
// a link in a document (inline, as a tab; alone on its line, drawn there
// in Write), and drawn inside a topic's article with a bar and a foot to
// make it taller by, on a wide screen and a phone's. And what the page's
// script can reach: its own project's files, and nothing of the daemon's
// API or of whoever is looking.
//
//   DAEMON=../target/debug/factory node scripts/livepages.mjs [out-dir]
//
// The environment variables are those of walkthrough.mjs.
//
// As the list of checks said it (docs/working/client-checks.md, moved here by card 1331):
// a project's page (`web/index.html` importing `../sim/engine.js`) run from the Repo tree in a tab, drawing (read
// back), its top row (Reload, Source, Open in a browser tab, Copy link, Pin, the gear), at a phone's and a
// tablet's width chosen in its drawer's Settings (Shown at), Details saying where it is served, the width kept
// with the drawer put away, the top row whole at a phone's width and its drawer the screen there, Reload, drawn
// again when its engine changes on the disk, its Source, a browser tab of its own; a document's line that is its
// link drawn as the page in Write and an inline link opening the tab; drawn in a topic, its foot dragged and kept,
// on a phone the screen's width, opened in a tab from its bar, and drawn under its line as the topic is written;
// what its script reached each time (no cookie, no storage, `/api/me` refused, its own files read).
import { execFile, spawn } from 'node:child_process';
import { mkdir, readdir, rm, writeFile } from 'node:fs/promises';
import { homedir } from 'node:os';
import { dirname, join, resolve } from 'node:path';
import { promisify } from 'node:util';
import { chromium } from 'playwright-core';
import { sideSettled } from './drawer.mjs';
import { endsWithThis } from './ends.mjs';
import { unfold, unfoldAll } from './folded.mjs';
import { saysWhere } from './where.ts';

const run = promisify(execFile);
const out = resolve(process.argv[2] ?? 'shots');
const binary = resolve(process.env.DAEMON ?? '../target/debug/factory');
const repo = resolve('..');
const data = join(out, 'livepages-data');
const home = join(out, 'livepages-home');
const sim = join(out, 'livepages-sim');

await mkdir(out, { recursive: true });
for (const dir of [data, home, sim]) await rm(dir, { recursive: true, force: true });
await mkdir(home, { recursive: true });
// The daemon and the command line are given a home of their own, so that
// nothing here reads or writes what a factory already on this machine keeps.
const env = { ...process.env, HOME: home, XDG_CONFIG_HOME: join(home, 'config'), XDG_DATA_HOME: join(home, 'share') };
const daemon = spawn(binary, ['serve', '--workspace', 'off', '--data', data, '--listen', '127.0.0.1:0', '--adapter', 'builtin'], { cwd: repo, env, stdio: ['ignore', 'pipe', 'inherit'] });
endsWithThis(daemon);
const url = await saysWhere(daemon);
const cli = (...args) => run(binary, [...args, '--url', url], { cwd: repo, env });

const put = async (path, text) => {
  await mkdir(dirname(join(sim, path)), { recursive: true });
  await writeFile(join(sim, path), text);
};

// The page, which draws with an engine beside its own folder, and writes down what it could reach.
const PAGE = `<!doctype html><html><head><meta charset="utf-8"><title>Load balancer</title><link rel="stylesheet" href="style.css"></head>
<body><h1>Black Friday, at midnight</h1><canvas id="drawn" width="320" height="120"></canvas>
<p id="said">not drawn</p><p id="loaded"></p><p id="wide"></p><pre id="reach">asking</pre>
<script type="module" src="main.js"></script></body></html>
`;
const MAIN = `import { servers, draw } from '../sim/engine.js';
const drawn = draw(document.getElementById('drawn'), servers);
document.getElementById('said').textContent = 'drew ' + drawn + ' servers';
document.getElementById('loaded').textContent = String(Math.random());
document.getElementById('wide').textContent = String(window.innerWidth);
const got = [];
try { got.push('cookie: ' + JSON.stringify(document.cookie)); } catch { got.push('cookie: refused'); }
try { localStorage.setItem('a', 'b'); got.push('storage: open'); } catch { got.push('storage: refused'); }
for (const path of ['/api/me', '/api/projects']) {
  try { const answer = await fetch(path, { credentials: 'include' }); got.push(path + ': ' + answer.status); } catch { got.push(path + ': refused'); }
}
try { got.push('own: ' + (await (await fetch('../sim/data.json')).json()).servers); } catch { got.push('own: refused'); }
try { got.push('parent: ' + window.parent.document.title); } catch { got.push('parent: refused'); }
document.getElementById('reach').textContent = got.join('\\n');
`;
const ENGINE = `export const servers = 4;
export function draw(canvas, count) {
  const pen = canvas.getContext('2d');
  pen.fillStyle = '#00aa88';
  for (let at = 0; at < count; at += 1) pen.fillRect(10 + at * 75, 20, 60, 80);
  return count;
}
`;

let failed = null;
try {
  await cli('register', '--email', 'ada@example.com', '--name', 'Ada', '--password', 'correct horse');
  await put('web/index.html', PAGE);
  await put('web/main.js', MAIN);
  await put('web/style.css', 'body { font: 16px system-ui; margin: 1rem; } h1 { font-size: 1.2rem; }\n');
  await put('sim/engine.js', ENGINE);
  await put('sim/data.json', '{ "servers": 4 }\n');
  await put('docs/writeup.md', '# Black Friday at midnight\n\nThe load was shared four ways: here is [the first simulation](../web/index.html), as it ran.\n\n[The simulator](../web/index.html?h=420)\n\nThat is all.\n');
  await cli('project', 'create', '--bare', 'Sim', '--path', sim);
  await cli('apply', 'std/docs', '--project', 'sim');
  await cli('page', 'make', '--discussion', 'Black Friday at midnight', '--body', 'It ran like this:\n\n[The simulator](/sim/run/web/index.html)\n\nOr [open it by itself](/sim/repo/web/index.html) in a tab.');

  const cache = `${homedir()}/.cache/ms-playwright`;
  const shells = (await readdir(cache)).filter((entry) => entry.startsWith('chromium_headless_shell')).sort();
  const browser = await chromium.launch({
    executablePath: process.env.BROWSER ?? `${cache}/${shells.at(-1)}/chrome-headless-shell-linux64/chrome-headless-shell`,
    args: (process.env.BROWSER_FLAGS ?? '').split(' ').filter(Boolean),
    env: process.env.BROWSER_LIBS ? { ...process.env, LD_LIBRARY_PATH: process.env.BROWSER_LIBS } : process.env,
  });
  // Wide enough for a tablet's 820 beside the drawer whose Settings choose it: the drawer is attached, and the page beside it narrower.
  const context = await browser.newContext({ viewport: { width: 1680, height: 860 }, colorScheme: process.env.SCHEME ?? 'dark' });
  const page = await context.newPage();
  globalThis.lastPage = page;
  const problems = [];
  page.on('pageerror', (err) => problems.push(err.message));
  const expect = (what, ok) => {
    if (!ok) throw new Error(`expected ${what}`);
  };
  /** Waits until `read` gives what `ok` takes, saying what it last gave where it never does. */
  const until = async (what, read, ok) => {
    let last;
    for (let tries = 0; tries < 200; tries += 1) {
      last = await read().catch((err) => `unread: ${err.message}`);
      if (ok(last)) return last;
      await page.waitForTimeout(50);
    }
    throw new Error(`expected ${what}, got ${JSON.stringify(last)}`);
  };
  /** That a frame's page drew with its engine: its words, and a pixel of its drawing read back. */
  const drew = async (frame, what) => {
    await frame.locator('#said', { hasText: 'drew 4 servers' }).waitFor({ timeout: 10000 }).catch(async (err) => {
      await page.screenshot({ path: `${out}/livepages-failed.png` });
      throw new Error(`${what}: ${err.message}`);
    });
    const green = await frame.locator('#drawn').evaluate((canvas) => canvas.getContext('2d').getImageData(40, 60, 1, 1).data[1]);
    expect(`${what} to have drawn its servers, read back ${green}`, green > 150);
  };

  await page.goto(url);
  await page.getByLabel('Email').fill('ada@example.com');
  await page.getByLabel('Password').fill('correct horse');
  await page.getByRole('button', { name: 'Sign in', exact: true }).last().click();
  await page.locator('.rail').waitFor();

  // ---- From the Repo tree: the page opens as itself, run, in a tab.
  // Everything there starts folded: unfolded, the project's files are under its Repo, folder by folder.
  const resources = page.getByRole('button', { name: 'Resources', exact: true });
  if ((await resources.getAttribute('aria-pressed')) !== 'true') await resources.click();
  await unfoldAll(page);
  const nav = page.locator('.nav');
  await unfold(page, 'Sim repo');
  await unfold(page, 'web');
  await nav.getByText('index.html', { exact: true }).click();
  const head = page.locator('.live-top');
  await head.waitFor();
  // Its action row is over the drawer while the drawer is open beside it (card 1013): its buttons found in either.
  const row = head;
  const tabbed = page.frameLocator('.live-stage .live-frame');
  await drew(tabbed, 'the page opened from the Repo');
  // What its script reached: its own files, and nothing of the daemon's or of whoever is looking.
  const reach = await until('the page to say what it reached', () => tabbed.locator('#reach').innerText(), (said) => said.includes('parent:'));
  for (const line of ['cookie: refused', 'storage: refused', '/api/me: refused', '/api/projects: refused', 'own: 4', 'parent: refused']) {
    expect(`the page's script to say "${line}", it said:\n${reach}`, reach.split('\n').includes(line));
  }
  expect('the page\'s address to say where it is', new URL(page.url()).pathname === '/sim/run/web/index.html');
  // Its top row is a topic's: where it is at the left, its few words and icons at the right, the gear last.
  expect('no widths in its top row: they are its drawer\'s Settings', (await head.getByRole('radio').count()) === 0);
  const acts = await head.locator('.topic-head-acts > button').evaluateAll((all) => all.map((one) => one.getAttribute('aria-label') ?? one.textContent.trim()));
  expect(`its top row to be Reload, Source, Open in a browser tab, Copy link, Pin and the gear, got ${acts.join(', ')}`, acts.join(', ') === 'Reload, Source, Open in a browser tab, Copy link, Pin, Settings and details');
  await page.screenshot({ path: `${out}/livepages-1-tab.png` });

  // Its widths, in its drawer's Settings: as wide as a phone, a tablet, and the room there is.
  const gear = row.getByRole('button', { name: 'Settings and details', exact: true });
  await gear.click();
  const drawer = page.locator('.drawer[data-rest]');
  await drawer.waitFor();
  expect('its drawer to have Settings first, then Details', (await drawer.getByRole('tab').allTextContents()).join(', ') === 'Settings, Details');
  expect('its drawer to open at Settings', (await drawer.getByRole('tab', { selected: true }).textContent()) === 'Settings');
  const shownAt = drawer.getByRole('radiogroup', { name: 'Shown at' });
  expect('Whole chosen until another is', (await shownAt.getByRole('radio', { name: 'Whole', exact: true }).getAttribute('aria-checked')) === 'true');
  const holder = page.locator('.live-holder');
  for (const [label, across] of [['Phone', 390], ['Tablet', 820]]) {
    await shownAt.getByRole('radio', { name: label, exact: true }).click();
    const box = await until(`the page ${across} across`, () => holder.boundingBox(), (one) => one && Math.abs(one.width - across) <= 1);
    // Run again at that width, the page itself is as wide as that, less the frame's edges.
    await row.getByRole('button', { name: 'Reload', exact: true }).click();
    const inside = Number(await until(`the page itself as wide as ${label}'s`, () => tabbed.locator('#wide').innerText(), (said) => Math.abs(Number(said) - (across - 2)) <= 2));
    expect(`${label} to be ${across} across, got ${box.width} and ${inside} inside`, true);
    expect(`the top row to say it is shown at ${label}`, (await head.locator('.head-title').innerText()).includes(label));
    if (label === 'Phone') await page.screenshot({ path: `${out}/livepages-2-phone.png` });
  }
  // Details: where it is and where it is served.
  await drawer.getByRole('tab', { name: 'Details', exact: true }).click();
  await drawer.locator('.live-details', { hasText: 'web/index.html' }).waitFor();
  expect('Details to say where it is served', (await drawer.locator('.live-details').innerText()).includes('/pages/sim/web/index.html'));
  await page.screenshot({ path: `${out}/livepages-2-details.png` });
  // Put away and opened again, the drawer is at the tab it was left at; the width is kept by the tab.
  const putAway = async () => {
    await drawer.getByRole('button', { name: 'Close', exact: true }).click();
    await page.locator('.drawer').waitFor({ state: 'detached' });
  };
  await putAway();
  expect('the page still a tablet across with its drawer put away', Math.abs((await holder.boundingBox()).width - 820) <= 1);
  await gear.click();
  await drawer.waitFor();
  expect('the drawer opened again at Details', (await drawer.getByRole('tab', { selected: true }).textContent()) === 'Details');
  await drawer.getByRole('tab', { name: 'Settings', exact: true }).click();
  await shownAt.getByRole('radio', { name: 'Whole', exact: true }).click();
  await until('the page as wide as the room there is', () => holder.boundingBox(), (one) => one && one.width > 820);
  await putAway();
  // Reload runs it again from the start.
  const before = await tabbed.locator('#loaded').innerText();
  await row.getByRole('button', { name: 'Reload', exact: true }).click();
  await until('Reload to run it again', () => tabbed.locator('#loaded').innerText(), (now) => now && now !== before);
  await drew(tabbed, 'the page reloaded');
  // A file it is made of changed by another program: it is drawn again by itself.
  const was = await tabbed.locator('#loaded').innerText();
  await put('sim/engine.js', ENGINE.replace('#00aa88', '#00bb99'));
  await until('a change to its engine to draw it again', () => tabbed.locator('#loaded').innerText(), (now) => now && now !== was);

  // Its source, from the bar and from the file's name.
  await row.getByRole('button', { name: 'Source', exact: true }).click();
  await page.locator('.cm-content', { hasText: '<canvas id="drawn"' }).waitFor();
  await page.locator('.tab', { hasText: 'index.html' }).filter({ has: page.locator('svg[data-sign="run"]') }).click();
  await head.waitFor();

  // A browser tab of its own, at its served address: sent on to the page under a way in.
  const [apart] = await Promise.all([context.waitForEvent('page'), row.getByRole('button', { name: 'Open in a browser tab', exact: true }).click()]);
  await apart.waitForURL(/\/pages\/in\/[^/]+\/web\/index\.html$/);
  await apart.locator('#said', { hasText: 'drew 4 servers' }).waitFor();
  const alone = await apart.locator('#reach').innerText();
  expect(`the page by itself to reach nothing of the daemon's either, it said:\n${alone}`, alone.includes('/api/me: refused') && alone.includes('own: 4'));
  await apart.screenshot({ path: `${out}/livepages-3-apart.png` });
  await apart.close();

  // ---- From a document: a link alone on its line is the page, drawn in Write; one in a sentence opens the tab.
  await page.goto(`${url}/sim/docs/writeup.md`);
  // A library's document, a page as every page is (card 735).
  const doc = page.locator('.topic-page[data-file="docs/writeup.md"] .topic-post');
  const among = doc.locator('.live-among');
  await among.waitFor({ timeout: 10000 });
  expect('one page drawn in the document, for the line that is nothing but its link', (await among.count()) === 1);
  await drew(page.frameLocator('.topic-page[data-file="docs/writeup.md"] .topic-post .live-among .live-frame'), 'the page drawn in the document');
  const asked = await among.locator('.live-frame').boundingBox();
  expect(`the page drawn as tall as its link says (420), got ${asked?.height}`, asked && Math.abs(asked.height - 420) <= 1);
  expect('the link it is drawn for to stay in the document, to be changed', (await doc.locator('.ProseMirror a', { hasText: 'The simulator' }).count()) === 1);
  await page.screenshot({ path: `${out}/livepages-4-document.png` });
  await doc.locator('.ProseMirror a', { hasText: 'the first simulation' }).click();
  await head.waitFor();
  await drew(tabbed, 'the page opened from the document\'s link');
  expect('the document\'s link to open the page run', new URL(page.url()).pathname === '/sim/run/web/index.html');

  // ---- In a topic: drawn in its article, with a bar over it and a foot to make it taller by. Read as somebody who may only
  // read it: whoever may write has the article written in place (the end of this part).
  let reading = true;
  await page.context().route('**/api/me', async (route) => {
    const answer = await route.fetch();
    const me = await answer.json();
    if (!reading || !me.principal) return route.fulfill({ response: answer });
    me.principal.scopes = me.principal.scopes.filter((scope) => !['*', 'records', 'records:write'].includes(scope)).concat(['records:read', 'channels:read', 'inbox:read', 'themes:read', 'projects:read']);
    await route.fulfill({ response: answer, json: me });
  });
  await page.goto(`${url}/topic/${encodeURIComponent('Black Friday at midnight')}`);
  const article = page.locator('.topic-post');
  const shown = article.locator('.live-among');
  await shown.waitFor({ timeout: 10000 });
  const inTopic = page.frameLocator('.topic-post .live-among .live-frame');
  await drew(inTopic, 'the page drawn in the topic');
  const frame = shown.locator('.live-frame');
  const first = await frame.boundingBox();
  expect(`the page in the topic to be 640 tall, got ${first?.height}`, first && Math.abs(first.height - 640) <= 1);
  const foot = await shown.locator('.live-foot').boundingBox();
  await page.mouse.move(foot.x + foot.width / 2, foot.y + foot.height / 2);
  await page.mouse.down();
  await page.mouse.move(foot.x + foot.width / 2, foot.y + foot.height / 2 - 200, { steps: 5 });
  await page.mouse.up();
  const dragged = await until('its foot dragged up to make it shorter', () => frame.boundingBox(), (box) => box && Math.abs(box.height - 440) <= 2);
  await page.screenshot({ path: `${out}/livepages-5-topic.png` });
  // Kept for whoever reads it here, as they left it.
  await page.reload();
  await shown.waitFor({ timeout: 10000 });
  await until(`the page to be as tall as it was left, ${dragged.height}`, () => shown.locator('.live-frame').boundingBox(), (box) => box && Math.abs(box.height - dragged.height) <= 2);
  // A link in a sentence is a link.
  expect('the link in a sentence to stay a link', (await article.locator('a', { hasText: 'open it by itself' }).count()) === 1);
  // On a phone it is as wide as the screen: the side panel put away first, as a phone has it.
  await page.getByRole('button', { name: 'Collapse the side panel', exact: true }).click();
  await sideSettled(page);
  await page.setViewportSize({ width: 390, height: 844 });
  await shown.waitFor();
  const narrow = await until('the page in the topic as wide as a phone', () => shown.boundingBox(), (box) => box && box.width >= 380);
  expect(`the page in the topic to be the phone's width, got ${narrow.width} at ${narrow.x}`, narrow.x <= 6);
  await shown.scrollIntoViewIfNeeded();
  await page.screenshot({ path: `${out}/livepages-6-topic-phone.png` });
  await page.setViewportSize({ width: 1280, height: 860 });
  // Opened in a tab from its bar.
  await shown.locator('.live-bar').getByRole('button', { name: 'Open in a tab', exact: true }).click();
  await head.waitFor();
  await drew(tabbed, 'the page opened from the topic\'s bar');
  expect('the bar to open the page run', new URL(page.url()).pathname === '/sim/run/web/index.html');
  // On a phone its top row wraps, and nothing of it is past the screen's edge; its gear opens its drawer over the page.
  await page.setViewportSize({ width: 390, height: 844 });
  await until('nothing of the running page past a phone\'s edge', () => page.evaluate(() => {
    const row = document.querySelector('.live-top');
    const past = [...row.querySelectorAll('button, .head-title')].filter((one) => one.getBoundingClientRect().right > window.innerWidth + 0.5 || one.getBoundingClientRect().left < -0.5);
    return document.documentElement.scrollWidth <= window.innerWidth && row.scrollWidth <= row.clientWidth && past.length === 0;
  }), Boolean);
  await page.screenshot({ path: `${out}/livepages-8-tab-phone.png` });
  await gear.click();
  await drawer.getByRole('radiogroup', { name: 'Shown at' }).waitFor();
  await page.screenshot({ path: `${out}/livepages-9-tab-phone-drawer.png` });
  await putAway();
  await page.setViewportSize({ width: 1280, height: 860 });

  // Written in place by whoever may, the topic has the page drawn under its line as well, the line staying the link it is.
  reading = false;
  await page.goto(`${url}/topic/${encodeURIComponent('Black Friday at midnight')}`);
  const writing = page.locator('.topic-doc .live-among');
  await writing.waitFor({ timeout: 10000 });
  await drew(page.frameLocator('.topic-doc .live-among .live-frame'), 'the page drawn in the topic as it is written');
  expect('the line it is drawn for to stay its link, to be changed', (await page.locator('.topic-doc .ProseMirror a', { hasText: 'The simulator' }).count()) === 1);
  await page.screenshot({ path: `${out}/livepages-7-topic-writing.png` });

  expect(`no errors on the page, got ${problems.join('; ')}`, problems.length === 0);
  await browser.close();
  console.log('livepages: a page run from the Repo, from a document and in a topic, held apart from the factory');
} catch (err) {
  failed = err;
  await globalThis.lastPage?.screenshot({ path: `${out}/livepages-failed.png` }).catch(() => {});
} finally {
  daemon.kill('SIGTERM');
}
if (failed) {
  console.error(failed);
  process.exit(1);
}
