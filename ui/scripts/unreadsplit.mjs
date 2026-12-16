// The inbox's line of another workspace says what is unread there and what pressing it does (card 1478; the owner,
// 2026-12-14: pressing "1148 unread in channels of" another workspace switched to it and back, landing on whatever tab
// was open there, and never showed what was unread or why).
//
//   DAEMON=../target/debug/factory node scripts/unreadsplit.mjs [out-dir]
//
// Ada's side panel is of the usual workspace, with the inbox open. In Annex, Nell says two things in #depot-talk and
// then one in #yard; Ada asks the factory's bot for help twice in #alarms, and its two answers are the tools'. The
// line of Annex says 5 unread, "3 from people and agents · 2 from tools", with Switch to Annex and Mark tools' read
// under its words, inside its box. Mark tools' read leaves 3, said by people. Switch to Annex holds the panel to Annex
// and unfolds Unread in channels there: #yard, then #depot-talk, each with its count and its newest line. Nell then
// says something in #general of the usual workspace: Annex's inbox has its line, Switch to it, and the list there is
// #general's. At 1280 and 390 nothing is crowded. Pictures are `unreadsplit-*.png`. The environment variables are
// those of walkthrough.mjs; several may run at once.

import { execFile, spawn } from 'node:child_process';
import { mkdir, readdir, rm } from 'node:fs/promises';
import { homedir } from 'node:os';
import { join, resolve } from 'node:path';
import { promisify } from 'node:util';
import { chromium } from 'playwright-core';
import { endsWithThis } from './ends.mjs';
import { showInbox } from './notified.mjs';
import { saysWhere } from './where.ts';

const run = promisify(execFile);
const out = resolve(process.argv[2] ?? 'shots');
const binary = resolve(process.env.DAEMON ?? '../target/debug/factory');
const repo = resolve('..');
const own = `unreadsplit-${process.pid}`;
const data = join(out, `${own}-data`);
const home = join(out, `${own}-home`);
const hers = join(out, `${own}-home-nell`);
const scheme = process.env.SCHEME ?? 'dark';

await mkdir(out, { recursive: true });
for (const dir of [data, home, hers]) await rm(dir, { recursive: true, force: true });
for (const dir of [home, hers]) await mkdir(dir, { recursive: true });
const as = (dir) => ({ ...process.env, HOME: dir, XDG_CONFIG_HOME: join(dir, 'config'), XDG_DATA_HOME: join(dir, 'share') });
const daemon = spawn(binary, ['serve', '--workspace', 'off', '--data', data, '--listen', '127.0.0.1:0', '--adapter', 'builtin'], { cwd: repo, env: as(home), stdio: ['ignore', 'pipe', 'inherit'] });
endsWithThis(daemon);
const url = await saysWhere(daemon);
const cli = (...args) => run(binary, [...args, '--url', url], { cwd: repo, env: as(home) });
const nell = (...args) => run(binary, [...args, '--url', url], { cwd: repo, env: as(hers) });
const expect = (what, ok) => {
  if (!ok) throw new Error(`expected ${what}`);
};
/** Waits until `read` comes to `want`, saying what it came to where it does not. */
const until = async (read, want, what) => {
  const by = Date.now() + 15000;
  let got = await read();
  while (got !== want) {
    if (Date.now() > by) throw new Error(`expected ${what}: "${want}", got "${got}"`);
    await new Promise((next) => setTimeout(next, 50));
    got = await read();
  }
};
/** Whether box `inner` is inside box `outer`, within a pixel. */
const inside = (inner, outer) => inner && outer && inner.x >= outer.x - 1 && inner.y >= outer.y - 1 && inner.x + inner.width <= outer.x + outer.width + 1 && inner.y + inner.height <= outer.y + outer.height + 1;
const apart = (a, b) => a.x + a.width <= b.x + 0.5 || b.x + b.width <= a.x + 0.5 || a.y + a.height <= b.y + 0.5 || b.y + b.height <= a.y + 0.5;

let failed = null;
let browser = null;
let last = null;
try {
  await cli('register', '--email', 'ada@example.com', '--name', 'Ada', '--password', 'correct horse');
  const code = (await cli('invite', 'nell@example.com')).stdout.split('\n')[0].replace('invitation code: ', '').trim();
  await nell('register', '--email', 'nell@example.com', '--name', 'Nell', '--password', 'correct horse', '--invite', code);
  const usual = JSON.parse((await cli('workspace', 'list', '--json')).stdout).workspaces[0];
  await cli('workspace', 'create', 'Annex');
  for (const name of ['depot-talk', 'yard', 'alarms']) await cli('channel', 'create', name, '--workspace', 'annex');
  await cli('channel', 'create', 'general').catch(() => {});
  const bot = /`([^`]+)`/.exec((await cli('channel', 'speaker')).stdout)?.[1];
  expect("the factory's bot to say what it is called", !!bot);

  const cache = `${homedir()}/.cache/ms-playwright`;
  const shells = (await readdir(cache)).filter((entry) => entry.startsWith('chromium_headless_shell')).sort();
  browser = await chromium.launch({
    executablePath: process.env.BROWSER ?? `${cache}/${shells.at(-1)}/chrome-headless-shell-linux64/chrome-headless-shell`,
    args: (process.env.BROWSER_FLAGS ?? '').split(' ').filter(Boolean),
    env: process.env.BROWSER_LIBS ? { ...process.env, LD_LIBRARY_PATH: process.env.BROWSER_LIBS } : process.env,
  });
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
  const inbox = await showInbox(page);
  const showing = () => inbox.locator('.space-foot .space-said strong').innerText().then((one) => one.trim());
  await until(showing, usual.name, 'the side panel of the usual workspace to begin with');

  // ── Said in Annex: by Nell, and by the bot answering Ada ──
  await nell('post', 'depot-talk', 'the van is in at four');
  await nell('post', 'depot-talk', 'and the pallets are counted');
  await nell('post', 'yard', 'gate two is open');
  await cli('post', 'alarms', `@${bot} help`);
  await cli('post', 'alarms', `@${bot} help`);
  const line = inbox.locator('.inbox-elsewhere[data-space="annex"]');
  await until(async () => (await line.locator('.inbox-elsewhere-split').innerText().catch(() => '')).trim(), '3 from people and agents · 2 from tools', "Annex's line to split what waits by who said it");
  await until(async () => (await line.locator('.inbox-elsewhere-count').innerText()).trim(), '5 unread in channels of Annex', "Annex's line to say how many wait");
  const switching = line.getByRole('button', { name: 'Switch to Annex', exact: true });
  const marking = line.getByRole('button', { name: "Mark tools' read", exact: true });
  const [box, said, go, mark] = await Promise.all([line.boundingBox(), line.locator('.inbox-elsewhere-what').boundingBox(), switching.boundingBox(), marking.boundingBox()]);
  expect(`both buttons inside the line, apart from its words and each other: ${JSON.stringify({ box, said, go, mark })}`, inside(go, box) && inside(mark, box) && apart(go, said) && apart(mark, said) && apart(go, mark));
  await page.screenshot({ path: `${out}/unreadsplit-1-line.png` });

  // ── The tools' share read: what people said stays ──
  await marking.click();
  await until(async () => (await line.locator('.inbox-elsewhere-count').innerText()).trim(), '3 unread in channels of Annex', "what Nell said to stay unread once the tools' share is read");
  expect("no tools' share once it is read", (await line.locator('.inbox-elsewhere-split').count()) === 0 && (await marking.count()) === 0);

  // ── Switch to Annex: its unread channels, the one said in last first, each with its newest line ──
  await switching.click();
  await until(showing, 'Annex', 'the side panel to be of Annex');
  const part = inbox.locator('.inbox-unread');
  await part.getByRole('button', { name: 'Fold Unread in channels', exact: true }).waitFor({ timeout: 10000 });
  const rows = part.locator('.inbox-unread-line');
  const listed = async () => (await rows.evaluateAll((all) => all.map((one) => `${one.querySelector('.inbox-unread-name').textContent.trim()} ${one.querySelector('.inbox-unread-count').textContent.trim()}`))).join(' | ');
  await until(listed, '#yard 1 | #depot-talk 2', "Annex's unread channels, the one said in last first, each with its count");
  const newest = (await rows.nth(1).locator('.inbox-unread-newest').innerText()).trim();
  expect(`#depot-talk's newest line, got "${newest}"`, newest === 'Nell: and the pallets are counted');
  for (const at of [0, 1]) {
    const [row, name, count] = await Promise.all([rows.nth(at).boundingBox(), rows.nth(at).locator('.inbox-unread-name').boundingBox(), rows.nth(at).locator('.inbox-unread-count').boundingBox()]);
    expect(`a row's name and count inside it and apart, got ${JSON.stringify({ row, name, count })}`, inside(name, row) && inside(count, row) && apart(name, count));
  }
  await page.screenshot({ path: `${out}/unreadsplit-2-annex.png` });

  // ── And back the other way ──
  await nell('post', 'general', 'lunch is in');
  const back = inbox.locator(`.inbox-elsewhere[data-space="${usual.id}"]`);
  await back.getByRole('button', { name: `Switch to ${usual.name}`, exact: true }).click({ timeout: 15000 });
  await until(showing, usual.name, 'the side panel back on the usual workspace');
  await until(listed, '#general 1', "the usual workspace's unread channel listed there");
  await page.screenshot({ path: `${out}/unreadsplit-3-back.png` });

  // ── At a phone's width, nothing crowded ──
  await page.setViewportSize({ width: 390, height: 844 });
  // At a phone's width the side panel is put away, once the page has taken the width in: the inbox is brought back then, as
  // a person would.
  await inbox.waitFor({ state: 'hidden' });
  await showInbox(page);
  await rows.first().waitFor();
  const [row, name, count] = await Promise.all([rows.first().boundingBox(), rows.first().locator('.inbox-unread-name').boundingBox(), rows.first().locator('.inbox-unread-count').boundingBox()]);
  expect(`at 390 a row's name and count inside it and apart, got ${JSON.stringify({ row, name, count })}`, inside(name, row) && inside(count, row) && apart(name, count));
  await page.screenshot({ path: `${out}/unreadsplit-4-390.png` });
  expect(`no errors on the page, got ${problems.join(' | ')}`, problems.length === 0);
} catch (error) {
  failed = error;
  await last?.screenshot({ path: `${out}/unreadsplit-failed.png` }).catch(() => {});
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
console.log(`unreadsplit: all good; pictures in ${out}`);
