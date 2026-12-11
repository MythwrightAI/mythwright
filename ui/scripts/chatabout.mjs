// Chat about this… (card 1105; the owner: "add a chat about this.. line item that opens a new panel (like the
// automations line item) and gives us a list of channels that we can select and if channel is selected open it (with a
// breadcrumb) embedded in that settings panel and when the user messages the channel attach the table as context or
// give an option to attach the table to the channel's docs"): `views/chatabout.tsx`.
//
//   DAEMON=../target/debug/factory node scripts/chatabout.mjs [out-dir]
//
// Ada has Shop's stock table and two channels she may write in: #aisles of Shop and #general of no project. The
// stock's Tools panel has a group Chat with one line, Chat about this…, after Pin. Pressed, it opens a part headed Chat
// that lists the channels, the table's project's first, found by what is typed. #aisles pressed opens it there under
// a path back, Settings › Chat › #aisles, with its messages and a box to write in. Sent, the message names the table
// as context: a link to it and its view. Add to this channel's Docs keeps the table in the channel's Docs, and is
// offered no more. The path's Chat goes back to the list, and its Settings to the panel's list. At a phone's 390 the
// part is inside the screen, nothing over anything. Pictures are `chatabout-*.png`. The environment variables are
// those of walkthrough.mjs.
import { execFile, spawn } from 'node:child_process';
import { mkdir, readdir, rm } from 'node:fs/promises';
import { homedir } from 'node:os';
import { join, resolve } from 'node:path';
import { promisify } from 'node:util';
import { chromium } from 'playwright-core';
import { blueprint, loaded } from './behaved.mjs';
import { pageCrowded } from './crowded.mjs';
import { endsWithThis } from './ends.mjs';
import { openDetails, partOf } from './gear.mjs';
import { saysWhere } from './where.ts';

const run = promisify(execFile);
const out = resolve(process.argv[2] ?? 'shots');
const binary = resolve(process.env.DAEMON ?? '../target/debug/factory');
const repo = resolve('..');
const own = `chatabout-${process.pid}`;
const data = join(out, `${own}-data`);
const home = join(out, `${own}-home`);

const TABLES = blueprint({
  name: 'stock',
  description: 'A table of stock, to talk about.',
  holds: ['projects', 'board'],
  steps: [{ key: 'stock', do: 'collection.ensure', with: { name: 'stock', fields: { title: { type: 'text', required: true }, status: { type: 'choice', of: ['todo', 'doing', 'done'] } } } }],
});

await mkdir(out, { recursive: true });
for (const dir of [data, home]) await rm(dir, { recursive: true, force: true });
await mkdir(home, { recursive: true });
const env = { ...process.env, HOME: home, XDG_CONFIG_HOME: join(home, 'config'), XDG_DATA_HOME: join(home, 'share') };
const daemon = spawn(binary, ['serve', '--workspace', 'off', '--data', data, '--listen', '127.0.0.1:0', '--adapter', 'builtin'], { cwd: repo, env, stdio: ['ignore', 'pipe', 'inherit'] });
endsWithThis(daemon);
const url = await saysWhere(daemon);
const cli = (...args) => run(binary, [...args, '--url', url], { cwd: repo, env });

let failed = null;
let browser = null;
try {
  await cli('register', '--email', 'ada@example.com', '--name', 'Ada', '--password', 'correct horse');
  await cli('project', 'create', '--bare', 'Shop');
  await loaded(cli, home, TABLES);
  await cli('apply', 'stock', '--project', 'shop');
  for (const title of ['Crates', 'Shelving']) await cli('record', 'add', 'shop', 'stock', `title=${title}`, 'status=doing');
  await cli('channel', 'create', 'general');
  await cli('channel', 'create', 'aisles', '--project', 'shop');

  const cache = `${homedir()}/.cache/ms-playwright`;
  const shells = (await readdir(cache)).filter((entry) => entry.startsWith('chromium_headless_shell')).sort();
  browser = await chromium.launch({
    executablePath: process.env.BROWSER ?? `${cache}/${shells.at(-1)}/chrome-headless-shell-linux64/chrome-headless-shell`,
    args: (process.env.BROWSER_FLAGS ?? '').split(' ').filter(Boolean),
    env: process.env.BROWSER_LIBS ? { ...process.env, LD_LIBRARY_PATH: process.env.BROWSER_LIBS } : process.env,
  });
  const problems = [];
  const expect = (what, ok) => {
    if (!ok) throw new Error(`expected ${what}`);
  };
  const page = await browser.newPage({ viewport: { width: 1280, height: 860 } });
  page.setDefaultTimeout(20_000);
  page.on('pageerror', (err) => problems.push(err.message));
  await page.goto(url);
  await page.getByLabel('Email').fill('ada@example.com');
  await page.getByLabel('Password').fill('correct horse');
  await page.getByRole('button', { name: 'Sign in', exact: true }).last().click();
  await page.locator('.rail').waitFor();
  const asked = (on, path) => on.evaluate((path) => fetch(`/api${path}`, { headers: { 'x-page-key': localStorage.getItem('page-key') ?? '' } }).then((answer) => answer.json()), path);
  const channelsRead = await asked(page, '/channels');
  const aisles = (channelsRead.channels ?? channelsRead).find((one) => one.name === 'aisles');
  expect(`a channel #aisles, got ${JSON.stringify(channelsRead).slice(0, 200)}`, !!aisles);

  // ── The stock's Tools panel: a group Chat, after Pin, with its one line ──
  await page.goto(`${url}/shop/stock`);
  await page.locator('.view .grid, .view table').first().waitFor();
  const list = await openDetails(page);
  const headings = await list.locator('.tools-group').evaluateAll((all) => all.map((one) => one.dataset.heading));
  const chatAt = headings.indexOf('Chat');
  expect(`a group Chat beside Pin, just after it, got ${headings}`, chatAt > 0 && headings.indexOf('Pin') === chatAt - 1);
  const line = list.locator('.table-detail[data-line]').filter({ has: page.locator('.truncate', { hasText: 'Chat about this…' }) }).first();
  await line.click();
  const part = partOf(page);
  await part.waitFor();
  await page.locator('.tools-title', { hasText: 'Chat' }).first().waitFor();

  // ── The channels she may write in, the table's project's first; found by what is typed ──
  const listed = () => part.locator('[data-chat-channel]').evaluateAll((all) => all.map((one) => one.dataset.chatChannel));
  await part.locator('[data-chat-channel]').first().waitFor();
  const names = await listed();
  expect(`#aisles first, then #general, got ${names}`, names[0] === 'aisles' && names.includes('general'));
  await part.getByRole('searchbox').fill('gen');
  await page.waitForFunction(() => [...document.querySelectorAll('[data-chat-channel]')].map((one) => one.dataset.chatChannel).join() === 'general');
  await part.getByRole('searchbox').fill('');
  await part.locator('[data-chat-channel="aisles"]').waitFor();
  await page.screenshot({ path: `${out}/chatabout-1-channels-1280.png` });

  // ── #aisles opened in the panel, under a path back ──
  await part.locator('[data-chat-channel="aisles"]').click();
  const path = part.getByRole('navigation', { name: 'Where this is' });
  await path.waitFor();
  const crumbs = (await path.innerText()).replace(/\s+/g, ' ').trim();
  expect(`the path Settings › Chat › #aisles, got ${crumbs}`, crumbs === 'Settings › Chat › #aisles');
  const box = part.getByRole('textbox', { name: 'Message #aisles' });
  await box.waitFor();
  const docsOffer = part.getByRole('button', { name: "Add to this channel's Docs" });
  await docsOffer.waitFor();

  // ── Sent: the message names the table as context, a link to it and its view ──
  await box.fill('How are the aisles stocked?');
  await part.getByRole('button', { name: 'Send', exact: true }).click();
  await part.locator('.chat-about-message', { hasText: 'How are the aisles stocked?' }).waitFor();
  const said = await asked(page, `/channels/${encodeURIComponent(aisles.id)}/messages`);
  const sent = (said.messages ?? []).find((one) => one.body.includes('How are the aisles stocked?'));
  expect(`the message to name the table as context, got ${JSON.stringify(sent)}`, !!sent && /\]\(\/shop\/stock(#[^)]*)?\)/.test(sent.body) && sent.body.includes('table:shop/stock'));
  await page.screenshot({ path: `${out}/chatabout-2-channel-1280.png` });

  // ── Kept in the channel's Docs, offered once ──
  await docsOffer.click();
  await docsOffer.waitFor({ state: 'detached' });
  const docs = await asked(page, `/channels/${encodeURIComponent(aisles.id)}/docs`);
  const kept = (docs.docs ?? []).find((one) => one.doc === 'table:shop/stock');
  expect(`the table kept in #aisles' Docs, there, got ${JSON.stringify(docs)}`, kept && kept.state === 'there' && kept.kind === 'table');

  // ── The path's Chat back to the list, its Settings to the panel's list ──
  await path.getByRole('button', { name: 'Chat', exact: true }).click();
  await part.locator('[data-chat-channel="aisles"]').waitFor();
  await part.locator('[data-chat-channel="aisles"]').click();
  await path.getByRole('button', { name: 'Settings', exact: true }).click();
  await list.waitFor();
  const crowded = await pageCrowded(page, '.table-tools');
  expect(`nothing over anything in the panel at 1280: ${crowded.join('; ')}`, crowded.length === 0);

  // ── A phone's 390: inside the screen, nothing over anything ──
  const phone = await browser.newContext({ storageState: await page.context().storageState(), viewport: { width: 390, height: 844 }, isMobile: true, hasTouch: true, deviceScaleFactor: 2 });
  const small = await phone.newPage();
  small.on('pageerror', (err) => problems.push(err.message));
  await small.goto(`${url}/shop/stock`);
  await small.locator('.view .grid, .view table').first().waitFor();
  const smallList = await openDetails(small);
  await smallList.locator('.table-detail[data-line]').filter({ has: small.locator('.truncate', { hasText: 'Chat about this…' }) }).first().click();
  await partOf(small).locator('[data-chat-channel="aisles"]').click();
  await partOf(small).getByRole('textbox', { name: 'Message #aisles' }).waitFor();
  const wide = await small.evaluate(() => document.documentElement.scrollWidth - window.innerWidth);
  expect(`nothing scrolling sideways at 390, got ${wide}`, wide <= 0);
  const crowdedSmall = await pageCrowded(small, '.table-tools');
  expect(`nothing over anything at 390: ${crowdedSmall.join('; ')}`, crowdedSmall.length === 0);
  await small.screenshot({ path: `${out}/chatabout-3-channel-390.png` });
  await phone.close();

  if (problems.length) throw new Error(`errors in the page:\n${problems.join('\n')}`);
} catch (err) {
  failed = err;
} finally {
  await browser?.close().catch(() => {});
  daemon.kill('SIGTERM');
  await new Promise((gone) => daemon.on('exit', gone));
  for (const dir of [data, home]) await rm(dir, { recursive: true, force: true });
}
if (failed) {
  console.error(failed);
  process.exit(1);
}
console.log(`Chat about this…: the channels, one opened in the panel under its path, a message naming the table, and the table kept in its Docs; pictures are in ${out}`);
