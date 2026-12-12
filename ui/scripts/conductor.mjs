// A conductor's page (`views/conductor.tsx` over `ui/src/conductors.ts`),
// reached from the Bots tab's Conductors and from a conductor's row in
// Activity's Processes.
//
//   DAEMON=../target/debug/factory node scripts/conductor.mjs [out-dir]
//
// Shop has a channel, #counter, where the factory's bot is its conductor
// (in it once it has answered something asked there),
// and a watcher of its own that stands. Held here:
//
//   - the Conductors panel lists the factory's conductor before Shop's, and
//     the factory's, pressed, opens its page in the drawer: called by the
//     bot's name and said to be a conductor, What it looks after lists
//     Shop's conductor;
//   - Shop's, pressed, opens its page: it speaks in #counter, its process
//     runs, What it looks after lists the watcher with how it stands,
//     Undecided says nothing waits, and What it did lately is there;
//   - with the page open and never read again by hand: a second watcher
//     applied from a terminal comes into What it looks after, and a
//     blueprint that fails on its first run comes into Failed on its
//     first run, said so, with the command that applies it again as
//     whoever runs it (`mw apply --process <its id>`), its id the one the
//     daemon gave it;
//   - Apply again applies the conductor again and says so;
//   - Shop's conductor's row in Activity's Processes opens the same page;
//   - nothing of the page lies over anything else at the desk's width and a
//     phone's, and nothing on it throws.
//
// The environment variables are those of walkthrough.mjs.
//
// As the list of checks said it (docs/working/client-checks.md, moved here by card 1331):
// (card 859 C7) a conductor's page from the Bots tab's Conductors (the
// factory's before Shop's) and from its row in Processes: the channel it speaks
// in, its process, What it looks after, Undecided, What it did lately; a second
// process applied from a terminal and one that fails on its first run coming in
// with the page never read again, the failure with its `mw apply --process
// <id>`; Apply again; at a desk and a phone.
import { execFile, spawn } from 'node:child_process';
import { mkdir, readdir, rm } from 'node:fs/promises';
import { homedir } from 'node:os';
import { join, resolve } from 'node:path';
import { promisify } from 'node:util';
import { chromium } from 'playwright-core';
import { blueprint, loaded } from './behaved.mjs';
import { pageCrowded } from './crowded.mjs';
import { drawerAtRest } from './drawer.mjs';
import { endsWithThis } from './ends.mjs';
import { unfoldAll } from './folded.mjs';
import { saysWhere } from './where.ts';

const run = promisify(execFile);
const out = resolve(process.argv[2] ?? 'shots');
const binary = resolve(process.env.DAEMON ?? '../target/debug/factory');
const repo = resolve('..');
const data = join(out, 'conductor-data');
const home = join(out, 'conductor-home');

const WATCHER = blueprint({
  name: 'watcher',
  description: 'Says that something was said.',
  on: { said: { hears: { on: 'channel.message' }, steps: [{ key: 'go', do: 'emit', with: { topic: 'shop.heard' } }] } },
});
const BROKEN = blueprint({ name: 'broken', description: 'Fails at its one step.', holds: ['shell'], steps: [{ key: 'build', do: 'shell', with: { cmd: ['sh', '-c', 'exit 3'] } }] });

await mkdir(out, { recursive: true });
for (const dir of [data, home]) await rm(dir, { recursive: true, force: true });
await mkdir(home, { recursive: true });
const env = { ...process.env, HOME: home, XDG_CONFIG_HOME: join(home, 'config'), XDG_DATA_HOME: join(home, 'share') };
const daemon = spawn(binary, ['serve', '--workspace', 'off', '--data', data, '--listen', '127.0.0.1:0', '--adapter', 'builtin'], { cwd: repo, env, stdio: ['ignore', 'pipe', 'inherit'] });
endsWithThis(daemon);
const url = await saysWhere(daemon);
const cli = (...args) => run(binary, [...args, '--url', url], { cwd: repo, env });

let failed = null;
try {
  await cli('register', '--email', 'ada@example.com', '--name', 'Ada', '--password', 'correct horse');
  await cli('project', 'create', '--bare', 'Shop');
  await cli('channel', 'create', 'counter', '--project', 'shop');
  for (const text of [WATCHER, BROKEN]) await loaded(cli, home, text);
  await cli('apply', 'watcher', '--project', 'shop');
  // The conductor is in #counter from the first thing it says there (card 859): asked something, it answers.
  await cli('post', 'counter', '@conductor', 'status');
  let answered = false;
  for (let tries = 0; tries < 200 && !answered; tries += 1) answered = (await cli('read', 'counter', '--json')).stdout.includes('conductor:shop');
  if (!answered) throw new Error('expected the conductor to answer in #counter, and so be in it');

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
  const page = await browser.newPage({ viewport: { width: 1280, height: 860 }, colorScheme: process.env.SCHEME ?? 'dark' });
  page.on('pageerror', (err) => problems.push(err.message));
  await page.goto(url);
  await page.getByLabel('Email').fill('ada@example.com');
  await page.getByLabel('Password').fill('correct horse');
  await page.getByRole('button', { name: 'Sign in', exact: true }).last().click();
  await page.locator('.rail').waitFor({ state: 'attached' });
  await page.goto(`${url}/#/members/bots`);
  const conductors = page.locator('.bots-page .bots-conductors');
  await conductors.locator('.bot-line[data-actor="conductor:shop"]').waitFor();
  await conductors.locator('.bot-line[data-actor="conductor:@"]').waitFor();
  const order = await conductors.locator('.bot-line').evaluateAll((all) => all.map((one) => one.getAttribute('data-actor')));
  expect(`the factory's conductor before Shop's, got ${order.join(', ')}`, order.join(', ') === 'conductor:@, conductor:shop');

  // ── The factory's conductor: it looks after Shop's ─────────────────────────
  await conductors.locator('.bot-line[data-actor="conductor:@"] .bot-open').click();
  let drawer = drawerAtRest(page);
  let at = drawer.locator('.conductor-page[data-place="@"]');
  await at.waitFor();
  expect('the factory’s conductor said to be a conductor', (await at.locator('.row .faint').first().innerText()).trim() === 'conductor');
  await at.locator('[data-list="looks-after"] .conductor-line', { hasText: 'std/conductor' }).waitFor();
  await page.screenshot({ path: `${out}/conductor-0-factory.png` });
  await page.keyboard.press('Escape');
  await page.locator('.drawer').waitFor({ state: 'detached' });

  // ── Shop's conductor ───────────────────────────────────────────────────────
  await conductors.locator('.bot-line[data-actor="conductor:shop"] .bot-open').click();
  drawer = drawerAtRest(page);
  at = drawer.locator('.conductor-page[data-place="shop"]');
  await at.waitFor();
  await at.locator('.conductor-channels', { hasText: '#counter' }).waitFor();
  await at.locator('.conductor-process .badge').waitFor();
  const looks = at.locator('[data-list="looks-after"]');
  await looks.locator('.conductor-line', { hasText: 'watcher' }).first().waitFor();
  expect('each it looks after to say how it stands', (await looks.locator('.conductor-line .badge').count()) >= 1);
  await at.locator('[data-list="undecided"]', { hasText: 'Nothing waits to be decided.' }).waitFor();
  await at.getByRole('heading', { name: 'What it did lately' }).waitFor();
  const crowded = await pageCrowded(page, '.drawer');
  expect(`nothing of the page over anything else at the desk: ${crowded.join('; ')}`, crowded.length === 0);
  await page.screenshot({ path: `${out}/conductor-1-shop.png` });

  // ── Followed, never read again by hand ─────────────────────────────────────
  await cli('apply', 'watcher', '--project', 'shop', '--key', 'second');
  await looks.locator('.conductor-line', { hasText: 'second' }).waitFor({ timeout: 20_000 });
  await cli('apply', 'broken', '--project', 'shop').catch(() => {});
  const first = at.locator('[data-list="failed-first"] .conductor-line', { hasText: 'broken' });
  await first.waitFor({ timeout: 20_000 });
  const broken = JSON.parse((await cli('processes', '--all', '--project', 'shop', '--json')).stdout).instances.find((one) => one.blueprint.split('@')[0].endsWith('broken'));
  expect('the daemon to list the broken blueprint', !!broken);
  expect(`it said to have failed on its first run, got "${(await first.innerText()).replace(/\s+/g, ' ')}"`, (await first.locator('.conductor-decided').innerText()).trim() === 'failed on its first run');
  const command = (await first.locator('.conductor-command code').innerText()).trim();
  expect(`the command that applies it again, got "${command}"`, command === `mw apply --process ${broken.id}`);
  await page.screenshot({ path: `${out}/conductor-2-followed.png` });

  // ── Apply again ────────────────────────────────────────────────────────────
  await at.getByRole('button', { name: 'Apply again', exact: true }).click();
  await page.locator('.toasts .toast', { hasText: 'was applied again' }).waitFor();

  // ── From its row in Activity's Processes, the same page ────────────────────
  await page.keyboard.press('Escape');
  await page.locator('.drawer').waitFor({ state: 'detached' });
  const button = page.locator('.rail').getByRole('button', { name: 'Resources', exact: true });
  if ((await button.getAttribute('aria-pressed')) !== 'true') await button.click();
  await unfoldAll(page);
  await page.locator('.nav').getByText('Activity', { exact: true }).click();
  // A conductor's row is called as the conductor is named, its blueprint beside (card 901).
  const shopRow = page.locator('.processes-panel tbody tr[data-row]', { hasText: 'std/conductor' }).filter({ hasText: 'Shop' }).first();
  // Its Open is shown as the row is pointed at, as any table's is.
  await shopRow.locator('td.grid-title').hover();
  await shopRow.locator('.grid-open').click();
  await drawerAtRest(page).locator('.conductor-page[data-place="shop"]').waitFor();

  // ── At a phone's width ─────────────────────────────────────────────────────
  await page.setViewportSize({ width: 390, height: 800 });
  await drawerAtRest(page).locator('.conductor-page[data-place="shop"] [data-list="looks-after"]').waitFor();
  const phone = await pageCrowded(page, '.drawer');
  expect(`nothing of the page over anything else at a phone's width: ${phone.join('; ')}`, phone.length === 0);
  const sideways = await page.evaluate(() => document.documentElement.scrollWidth - window.innerWidth);
  expect(`the page not to scroll sideways at a phone's width, got ${sideways}px`, sideways <= 0);
  await page.screenshot({ path: `${out}/conductor-3-phone.png` });

  await browser.close();
  if (problems.length) throw new Error(`errors in the page:\n${problems.join('\n')}`);
} catch (err) {
  failed = err;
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
