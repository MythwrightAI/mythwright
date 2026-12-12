// The page of an instance that runs a blueprint.
//
//   DAEMON=../target/debug/factory node scripts/behaving.mjs [out-dir]
//
// The bot that ships is a blueprint (`std/bot`), applied from a terminal
// for a channel and asked once there, so that it has a run. Its instance's
// page has no text, graph or summary: its lead says what the blueprint
// is for, and the rest is tabs of tables (card 904): its Runs first, each
// opening as a page of its own; its Steps laid out with how often each
// ended; its Triggers (what it is begun for); its Settings (what it takes,
// what it may do, what it ends with); and its Versions. By the boxes at a desk's width and a phone's: nothing over anything
// else, nothing scrolling sideways. The environment variables are those
// of walkthrough.mjs, and `LOOK` (`looked.ts`).
//
// As the list of checks said it (docs/working/client-checks.md, moved here by card 1331):
// a process of a behaviour, shown by what it says of itself and tabs of tables (card 904): Runs first, Steps (counted
// over its runs), Triggers (what it is begun for), Settings and Versions, a run opened as its own page from its row;
// as a page (card 857): the lead saying what it is written in and its version, what it takes as a table (a name in
// code, a default as a value, Must be given), its actions as chips with their summaries as tips, and of a fleet's
// role the first few, More settings for the rest and a box finding one.
import { execFile, spawn } from 'node:child_process';
import { mkdir, readdir, rm } from 'node:fs/promises';
import { homedir } from 'node:os';
import { join, resolve } from 'node:path';
import { promisify } from 'node:util';
import { chromium } from 'playwright-core';
import { pageCrowded } from './crowded.mjs';
import { endsWithThis } from './ends.mjs';
import { saysWhere } from './where.ts';

const run = promisify(execFile);
const out = resolve(process.argv[2] ?? 'shots');
const binary = resolve(process.env.DAEMON ?? '../target/debug/factory');
const repo = resolve('..');
const data = join(out, 'behaving-data');
const home = join(out, 'behaving-home');

await mkdir(out, { recursive: true });
for (const dir of [data, home]) await rm(dir, { recursive: true, force: true });
await mkdir(home, { recursive: true });

const daemon = spawn(binary, ['serve', '--workspace', 'off', '--data', data, '--listen', '127.0.0.1:0', '--adapter', 'builtin'], { cwd: repo, stdio: ['ignore', 'pipe', 'inherit'] });
endsWithThis(daemon);
const url = await saysWhere(daemon);
const env = { ...process.env, HOME: home, XDG_CONFIG_HOME: join(home, 'config') };
const cli = (...args) => run(binary, [...args, '--url', url], { cwd: repo, env });

let failed = null;
let page = null;
try {
  await cli('register', '--email', 'ada@example.com', '--name', 'Ada', '--password', 'correct horse');
  await cli('channel', 'create', 'updates');
  await cli('apply', 'std/bot', '--key', 'bot-echo', '--param', 'channel=updates', '--param', 'name=echo');
  await cli('post', 'updates', '@echo are we there yet?');
  const listed = JSON.parse((await cli('processes', '--json')).stdout).instances;
  const bot = listed.find((one) => one.key === 'bot-echo');
  // A project's fleet runs a role for each kind of agent: a blueprint that takes many settings.
  await cli('project', 'create', 'Shop');
  const all = JSON.parse((await cli('processes', '--json')).stdout).instances;
  const role = all.find((one) => (one.blueprint ?? '').startsWith('std/role'));
  if (!role) throw new Error(`expected a role among what a project's fleet runs, got ${JSON.stringify(all.map((one) => one.blueprint))}`);
  if (!bot) throw new Error(`expected the bot among what runs, got ${JSON.stringify(listed)}`);

  const cache = `${homedir()}/.cache/ms-playwright`;
  const shells = (await readdir(cache)).filter((entry) => entry.startsWith('chromium_headless_shell')).sort();
  const browser = await chromium.launch({
    executablePath: process.env.BROWSER ?? `${cache}/${shells.at(-1)}/chrome-headless-shell-linux64/chrome-headless-shell`,
    args: (process.env.BROWSER_FLAGS ?? '').split(' ').filter(Boolean),
    env: process.env.BROWSER_LIBS ? { ...process.env, LD_LIBRARY_PATH: process.env.BROWSER_LIBS } : process.env,
  });
  const problems = [];
  const expect = (what, ok) => {
    if (!ok) throw new Error(`expected ${what}`);
  };
  const context = await browser.newContext({ viewport: { width: 1280, height: 860 }, colorScheme: process.env.SCHEME ?? 'dark' });
  page = await context.newPage();
  page.setDefaultTimeout(20_000);
  page.on('pageerror', (err) => problems.push(err.message));
  await page.goto(url);
  await page.getByLabel('Email').fill('ada@example.com');
  await page.getByLabel('Password').fill('correct horse');
  await page.getByRole('button', { name: 'Sign in', exact: true }).last().click();
  await page.locator('.rail').waitFor();
  await page.goto(`${url}/#/instance/${bot.id}`);

  // ── What it says of itself, in place of a text ─────────────────────────────────────────────────────
  const shown = page.locator('.blueprint-page[data-blueprint="std/bot"]');
  await shown.waitFor();
  expect('no text, graph or summary of a blueprint', (await page.locator('.cm-editor, .graph, .summary').count()) === 0);
  // Its lead: what it is for, what it is written in and its version (card 857).
  // Read once what it is written in is read, which the page asks for as it opens.
  await shown.locator('.blueprint-says', { hasText: /Written in/ }).waitFor();
  const lead = (await shown.locator('.blueprint-says').innerText()).replace(/\s+/g, ' ');
  expect(`the lead to say what it is written in and its version, got ${lead}`, /Written in (Rust|JavaScript)/.test(lead) && /Version \S+\./.test(lead));
  // Its tabs, its runs first.
  const tab = (name) => shown.locator(`[data-process-tab="${name}"]`);
  expect(`its tabs, its runs first, got ${await shown.locator('[data-process-tab]').allInnerTexts()}`, (await shown.locator('[data-process-tab]').allInnerTexts()).join(' ') === 'Runs Steps Triggers Settings Versions');
  expect('its Runs tab chosen as it opens', (await tab('runs').getAttribute('aria-selected')) === 'true');
  // What it is begun for, on its Triggers tab.
  await tab('triggers').click();
  await shown.locator('.process-triggers li').first().waitFor();
  // What it takes, as a table on its Settings tab: its name in code, its kind, its default as a value, what it is.
  await tab('settings').click();
  const row = (name) => shown.locator(`.blueprint-takes tr[data-setting="${name}"]`);
  await row('channel').waitFor();
  const cells = async (name) => (await row(name).locator('td').allInnerTexts()).map((one) => one.trim());
  expect(`channel's line, got ${await cells('channel')}`, (await cells('channel')).join(' | ') === 'channel | text | Must be given | The channel it takes part in.' && (await row('channel').locator('td:first-child code').count()) === 1);
  expect(`name's default as a value, got ${await cells('name')}`, (await cells('name'))[2] === 'bot' && (await row('name').locator('td:nth-child(3) code').count()) === 1);
  // What it may do, holds and ends with: chips, each with what it means as its tip.
  const meta = shown.locator('.blueprint-meta');
  for (const label of ['May do', 'Ends with']) {
    expect(`the part ${label}`, (await meta.locator('.field > span', { hasText: new RegExp(`^${label}$`) }).count()) === 1);
  }
  const answer = meta.locator('.blueprint-chip', { hasText: /^channel\.answer$/ });
  await answer.waitFor();
  // Its tip once the actions' summaries are read, which the page asks for as it opens.
  await answer.and(page.locator('[title]:not([title^="It may do"])')).waitFor();
  const tip = await answer.getAttribute('title');
  expect(`a chip's tip saying what it does, got ${tip}`, typeof tip === 'string' && tip.length > 10 && !tip.startsWith('It may do'));

  await page.screenshot({ path: `${out}/behaving-0-lead.png` });

  // ── A blueprint that takes many: the first few, More settings, and a box to find one ──
  {
    await page.goto(`${url}/#/instance/${role.id}`);
    const roleShown = page.locator('.blueprint-page[data-blueprint="std/role"]');
    await roleShown.locator('[data-process-tab="settings"]').click();
    const rows = roleShown.locator('.blueprint-takes tbody tr[data-setting]');
    await rows.first().waitFor();
    const atFirst = await rows.count();
    const more = roleShown.getByRole('button', { name: /^More settings \(\d+\)$/ });
    expect(`the first few at once and the rest under More settings, got ${atFirst}`, atFirst >= 5 && atFirst < 10 && (await more.count()) === 1);
    const hidden = Number(/\((\d+)\)/.exec(await more.innerText())[1]);
    await more.click();
    await roleShown.getByRole('button', { name: 'Fewer settings' }).waitFor();
    expect('every setting once More settings is pressed', (await rows.count()) === atFirst + hidden);
    await roleShown.getByLabel('Find a setting').fill('permission');
    await roleShown.locator('.blueprint-takes tbody tr[data-setting="permission"]').waitFor();
    expect(`a setting found by what is typed, got ${await rows.count()}`, (await rows.count()) >= 1 && (await rows.count()) < atFirst);
    await page.screenshot({ path: `${out}/behaving-0-role.png` });
    await page.goto(`${url}/#/instance/${bot.id}`);
    await shown.waitFor();
  }

  // ── Its steps, as its runs decided them, its versions, and its runs ────────────────────────────────
  await tab('steps').click();
  const steps = shown.locator('.process-steps tbody tr[data-row]');
  await steps.first().waitFor();
  const counted = await shown.locator('.process-steps').innerText();
  expect(`its steps counted over its runs, got ${counted}`, /Counted over its last/.test(counted));
  await tab('versions').click();
  await shown.locator('.process-versions tbody tr[data-version]').first().waitFor();
  await tab('runs').click();
  const runs = shown.locator('.process-runs tbody tr[data-row]');
  await runs.first().waitFor();
  await page.screenshot({ path: `${out}/behaving-1-page.png` });

  // ── By the boxes, at a desk's width and a phone's ──────────────────────────────────────────────────
  for (const width of [1280, 390]) {
    await page.setViewportSize({ width, height: 860 });
    const crowded = await pageCrowded(page, '.blueprint-page');
    expect(`at ${width} wide, nothing of the page over anything else, got ${crowded.join('; ')}`, crowded.length === 0);
    const sideways = await page.evaluate(() => document.documentElement.scrollWidth - window.innerWidth);
    expect(`at ${width} wide, nothing scrolling sideways, got ${sideways}px`, sideways <= 0);
  }
  await page.screenshot({ path: `${out}/behaving-2-phone.png` });
  await page.setViewportSize({ width: 1280, height: 860 });

  // ── A run opens as a page of its own ───────────────────────────────────────────────────────────────
  const first = await runs.first().getAttribute('data-row');
  await runs.first().locator('.cell-opens').click();
  await page.locator('.pipeline-run').waitFor();
  expect(`the run's own page, at its address, got ${page.url()}`, page.url().includes(first));

  console.log('behaving: a process shown by what its blueprint says of itself, and tabs of its runs, steps, triggers, settings and versions');
  await browser.close();
  if (problems.length) throw new Error(`errors in the page:\n${problems.join('\n')}`);
} catch (err) {
  failed = err;
  await page?.screenshot({ path: `${out}/behaving-0-failed.png` }).catch(() => {});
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
