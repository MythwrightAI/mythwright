// Archived channels and every conversation stay out of the side panel (card 1456; the owner, 2026-12-14, with a picture
// of Resources: 83 conversations, every one archived, listed loose under the projects and filling the panel; card 1482:
// a conversation is the inbox's, archived or not). An archived one is listed where archived things are asked for (the
// inbox's Archived part), and is still found by search and by its link, said to be archived; a hit in a conversation
// reads its subject and who it is with, never its id.
//
//   DAEMON=../target/debug/factory node scripts/archivedaway.mjs [out-dir]
//
// Ada has Shop, in a workspace arranged with a folder of its own (`mw tree`), so that its own channels are drawn in
// Resources' Projects, and writes Nell a conversation, "Kiln schedule", and eighty, "A run has gone past 20 minutes",
// archived from a terminal before her page is opened, and two channels, #overnight-trial (the workspace's own) and
// #trialnotes (Shop's, linked into the tree), archived too. At 1280, Projects unfolded: Resources draws Making and Shop,
// no conversation (Kiln schedule, open, nor the eighty) and neither channel, and scrolls not at all; the two channels
// given back come back with nothing read by hand, and leave again archived again. The search of everything finds what
// was said in an archived conversation, with Archived beside it and its subject, with whom, as where it was said; its
// link opens it, Archived at its head; Unarchive there gives it back, and Resources still draws no conversation.
// Pictures are `archivedaway-*.png`. The
// environment variables are those of walkthrough.mjs; several may run at once.

import { execFile, spawn } from 'node:child_process';
import { mkdir, readdir, rm } from 'node:fs/promises';
import { homedir } from 'node:os';
import { join, resolve } from 'node:path';
import { promisify } from 'node:util';
import { chromium } from 'playwright-core';
import { endsWithThis } from './ends.mjs';
import { unfold } from './folded.mjs';
import { saysWhere } from './where.ts';

const run = promisify(execFile);
const out = resolve(process.argv[2] ?? 'shots');
const binary = resolve(process.env.DAEMON ?? '../target/debug/factory');
const repo = resolve('..');
const own = `archivedaway-${process.pid}`;
const data = join(out, `${own}-data`);
const home = join(out, `${own}-home`);
const hers = join(out, `${own}-home-nell`);
const scheme = process.env.SCHEME ?? 'dark';
/** How many archived conversations there are: as many as filled the owner's panel. */
const MANY = 80;
const ALARM = 'A run has gone past 20 minutes';

await mkdir(out, { recursive: true });
for (const dir of [data, home, hers]) await rm(dir, { recursive: true, force: true });
for (const dir of [home, hers]) await mkdir(dir, { recursive: true });
const as = (dir) => ({ ...process.env, HOME: dir, XDG_CONFIG_HOME: join(dir, 'config'), XDG_DATA_HOME: join(dir, 'share') });
const daemon = spawn(binary, ['serve', '--workspace', 'off', '--data', data, '--listen', '127.0.0.1:0', '--adapter', 'builtin'], { cwd: repo, env: as(home), stdio: ['ignore', 'pipe', 'inherit'] });
endsWithThis(daemon);
const url = await saysWhere(daemon);
const cli = (...args) => run(binary, [...args, '--url', url], { cwd: repo, env: as(home) });
const nell = (...args) => run(binary, [...args, '--url', url], { cwd: repo, env: as(hers) });
const archive = (id, back = false) => cli('api', 'POST', `/api/channels/${id}/${back ? 'unarchive' : 'archive'}`, '--body', '{}');

let failed = null;
let browser = null;
let last = null;
try {
  await cli('register', '--email', 'ada@example.com', '--name', 'Ada', '--password', 'correct horse');
  await cli('tier', 'premium');
  const code = (await cli('invite', 'nell@example.com')).stdout.split('\n')[0].replace('invitation code: ', '').trim();
  await nell('register', '--email', 'nell@example.com', '--name', 'Nell', '--password', 'correct horse', '--invite', code);
  await cli('project', 'create', '--bare', 'Shop');
  const workspace = JSON.parse((await cli('workspace', 'list', '--json')).stdout).workspaces[0].id;
  await cli('tree', workspace, 'folder', 'Making');
  await cli('to', '@nell', '--subject', 'Kiln schedule', 'when', 'is', 'the', 'next', 'firing?');
  // Eight at a time, as a factory's alarms came.
  for (let from = 0; from < MANY; from += 8) {
    await Promise.all(Array.from({ length: Math.min(8, MANY - from) }, (_, at) => cli('to', '@nell', '--subject', ALARM, `run ${from + at} went past twenty minutes`)));
  }
  const listed = JSON.parse((await cli('api', 'GET', '/api/channels')).stdout).channels;
  const alarms = listed.filter((one) => one.conversation && one.title === ALARM);
  const kiln = listed.find((one) => one.conversation && one.title === 'Kiln schedule');
  if (alarms.length !== MANY || !kiln) throw new Error(`expected ${MANY} alarms and Kiln schedule, got ${listed.map((one) => one.title ?? one.name).join(', ').slice(0, 400)}`);
  for (let from = 0; from < MANY; from += 8) await Promise.all(alarms.slice(from, from + 8).map((one) => archive(one.id)));
  // And channels: one of the workspace's own, and one of Shop's linked into the tree by hand, both archived.
  await cli('channel', 'create', 'overnight-trial');
  await cli('channel', 'create', 'trialnotes', '--project', 'shop');
  const channels = JSON.parse((await cli('api', 'GET', '/api/channels')).stdout).channels;
  const trial = channels.find((one) => one.name === 'overnight-trial');
  const notes = channels.find((one) => one.name === 'trialnotes');
  await cli('tree', workspace, 'link', `channel:${notes.id}`);
  for (const one of [trial, notes]) await archive(one.id);

  const cache = `${homedir()}/.cache/ms-playwright`;
  const shells = (await readdir(cache)).filter((entry) => entry.startsWith('chromium_headless_shell')).sort();
  browser = await chromium.launch({
    executablePath: process.env.BROWSER ?? `${cache}/${shells.at(-1)}/chrome-headless-shell-linux64/chrome-headless-shell`,
    args: (process.env.BROWSER_FLAGS ?? '').split(' ').filter(Boolean),
    env: process.env.BROWSER_LIBS ? { ...process.env, LD_LIBRARY_PATH: process.env.BROWSER_LIBS } : process.env,
  });
  const expect = (what, ok) => {
    if (!ok) throw new Error(`expected ${what}`);
  };
  const context = await browser.newContext({ viewport: { width: 1280, height: 860 }, colorScheme: scheme });
  const page = await context.newPage();
  last = page;
  const problems = [];
  page.on('pageerror', (err) => problems.push(err.message));
  await page.goto(url);
  await page.getByLabel('Email').fill('ada@example.com');
  await page.getByLabel('Password').fill('correct horse');
  await page.getByRole('button', { name: 'Sign in', exact: true }).last().click();
  await page.locator('.rail').waitFor();
  const resources = page.locator('.rail').getByRole('button', { name: 'Resources', exact: true });
  if ((await resources.getAttribute('aria-pressed')) !== 'true') await resources.click();
  // Projects alone unfolded, as the owner's panel had it: everything else of the panel as it starts, folded.
  await unfold(page, 'Projects');
  const nav = page.getByRole('navigation', { name: 'Resources' });
  const tree = nav.locator('.workspace-tree');
  /** What the workspace's tree draws at its top and in its folders, each line by its words. */
  const drawn = () => tree.evaluate((one) => [...one.querySelectorAll('.tree-folder-name, .tree-node .nav-item:first-of-type, .tree-line .nav-item')].map((line) => line.textContent.trim()).filter(Boolean));
  const kilnLine = tree.locator('.tree-line', { hasText: 'Kiln schedule' });
  const shopLine = tree.locator('.tree-node', { hasText: 'Shop' });
  const alarmLines = tree.locator('.tree-line', { hasText: ALARM });
  const channelLines = tree.locator('.tree-line', { hasText: /overnight-trial|trialnotes/ });

  // ── No conversation is drawn, open or archived, and the panel does not scroll ──
  await shopLine.first().waitFor({ timeout: 15000 });
  const lines = await drawn();
  expect(`Kiln schedule, a conversation, not in Resources, got ${lines.join(', ').slice(0, 300)}`, (await kilnLine.count()) === 0);
  expect(`none of the ${MANY} archived conversations in Resources, got ${await alarmLines.count()} of them among ${lines.join(', ').slice(0, 300)}`, (await alarmLines.count()) === 0);
  expect(`neither archived channel in Resources, by itself or linked, got ${await channelLines.allInnerTexts()}`, (await channelLines.count()) === 0);
  const scrolled = await nav.locator('.nav').first().evaluate((list) => ({ height: list.clientHeight, holds: list.scrollHeight }));
  expect(`Resources' list whole in its height, with nothing to scroll to, got ${JSON.stringify(scrolled)}`, scrolled.holds <= scrolled.height + 1);
  await page.screenshot({ path: `${out}/archivedaway-1-resources.png` });

  // ── The two channels given back come back, the linked one by its link, with nothing read by hand ──
  for (const one of [trial, notes]) await archive(one.id, true);
  await tree.locator('.tree-line', { hasText: 'overnight-trial' }).waitFor({ timeout: 10000 });
  await tree.locator(`.tree-line[data-tree-link="channel:${notes.id}"]`).waitFor({ timeout: 10000 });
  for (const one of [trial, notes]) await archive(one.id);
  await channelLines.first().waitFor({ state: 'detached', timeout: 10000 });

  // ── Found by the search of everything, said to be archived ──
  await page.keyboard.press('Control+KeyK');
  // What was said in them: every message found is one of the archived alarms'.
  await page.locator('.palette-input').fill('twenty');
  const hit = page.locator('.palette-results .hit', { hasText: 'twenty' }).first();
  await hit.waitFor({ timeout: 15000 }).catch(() => {
    throw new Error('expected the search of everything to find what was said in the archived conversations');
  });
  const said = (await hit.locator('.hit-archived').count()) === 1 ? (await hit.locator('.hit-archived').innerText()).trim() : '';
  expect(`Archived beside what was found in an archived conversation, got "${(await hit.innerText()).replace(/\s+/g, ' ').slice(0, 160)}"`, said === 'Archived');
  const where = (await hit.locator('strong').first().innerText()).trim();
  expect(`the hit named by the conversation's subject and with whom, never its id, got "${where}"`, where.startsWith(`${ALARM}, with `) && where.includes('Nell') && !where.includes('#'));
  await page.screenshot({ path: `${out}/archivedaway-3-found.png` });
  await page.keyboard.press('Escape');

  // ── By its link, Archived at its head; Unarchive there gives it back, and Resources draws it still not ──
  const first = alarms[0];
  await page.goto(`${url}/channels/${first.id}`);
  const head = page.locator('.channel > .split > .view-head');
  await head.locator('.archived-mark').waitFor({ timeout: 15000 });
  await page.screenshot({ path: `${out}/archivedaway-4-link.png` });
  if ((await resources.getAttribute('aria-pressed')) !== 'true') await resources.click();
  await head.locator('.archived-head button', { hasText: 'Unarchive' }).click();
  await head.locator('.archived-mark').waitFor({ state: 'detached', timeout: 10000 });
  const back = JSON.parse((await cli('api', 'GET', '/api/channels')).stdout).channels.find((one) => one.id === first.id);
  expect(`the conversation given back from its head, got ${JSON.stringify(back?.archived ?? null)}`, back && !back.archived);
  expect(`no conversation in Resources once one is given back, got ${await alarmLines.count()} of the alarms`, (await alarmLines.count()) === 0 && (await kilnLine.count()) === 0);
  await page.screenshot({ path: `${out}/archivedaway-5-back.png` });
  expect(`no errors on the page, got ${problems.join(' | ')}`, problems.length === 0);
  await context.close();
} catch (error) {
  failed = error;
  await last?.screenshot({ path: `${out}/archivedaway-failed.png` }).catch(() => {});
} finally {
  await browser?.close();
  daemon.kill('SIGTERM');
  await new Promise((gone) => daemon.on('exit', gone));
  for (const dir of [data, home, hers]) await rm(dir, { recursive: true, force: true });
}
if (failed) {
  console.error(failed);
  process.exit(1);
}
console.log(`archivedaway: all good; pictures in ${out}`);
