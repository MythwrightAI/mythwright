// The greeting: a new factory's conductor says hello in its own channel, with what it offers to begin.
//
//   DAEMON=../target/debug/factory node scripts/greeting.mjs [out-dir]
//
// A daemon with nothing in it, its owner named Ada. The Setup Guide's first step is the conductor's channel, and
// opens it; the greeting is there once, with two buttons. Each, pressed, says what it begins before it does
// (the tour as Ada; a project with a board, a library and a fleet), and Cancel begins nothing. The tour begun, its
// first step is said under the greeting, and a line Ada says in a channel checks it off and says the next. The
// project begun, it is in the side panel; pressed again, the offer says it was begun for her already. The
// environment variables are those of walkthrough.mjs.
import { execFile, spawn } from 'node:child_process';
import { mkdir, readdir, rm } from 'node:fs/promises';
import { homedir } from 'node:os';
import { join, resolve } from 'node:path';
import { promisify } from 'node:util';
import { chromium } from 'playwright-core';
import { endsWithThis } from './ends.mjs';
import { unfoldAll } from './folded.mjs';
import { saysWhere } from './where.ts';

const run = promisify(execFile);
const out = resolve(process.argv[2] ?? 'shots');
const binary = resolve(process.env.DAEMON ?? '../target/debug/factory');
const data = join(out, 'greeting-data');
const home = join(out, 'greeting-home');
const flags = (process.env.BROWSER_FLAGS ?? '').split(' ').filter(Boolean);

async function findBrowser() {
  if (process.env.BROWSER) return process.env.BROWSER;
  const cache = join(homedir(), '.cache/ms-playwright');
  const shells = (await readdir(cache)).filter((name) => name.startsWith('chromium_headless_shell')).sort();
  if (shells.length === 0) throw new Error('no browser found; set BROWSER to a Chromium binary');
  return join(cache, shells.at(-1), 'chrome-headless-shell-linux64/chrome-headless-shell');
}

await mkdir(out, { recursive: true });
for (const dir of [data, home]) await rm(dir, { recursive: true, force: true });
await mkdir(home, { recursive: true });
const env = { ...process.env, HOME: home, XDG_CONFIG_HOME: join(home, 'config'), XDG_DATA_HOME: join(home, 'share') };
const child = spawn(binary, ['serve', '--data', data, '--listen', '127.0.0.1:0', '--adapter', 'builtin'], { env, stdio: ['ignore', 'pipe', 'inherit'] });
endsWithThis(child);
const url = await saysWhere(child);
await run(binary, ['register', '--email', 'ada@example.com', '--name', 'Ada', '--password', 'correct horse', '--url', url], { env });
const link = (await run(binary, ['open', '--link', '--url', url], { env })).stdout.trim();

const browser = await chromium.launch({
  executablePath: await findBrowser(),
  args: flags,
  env: process.env.BROWSER_LIBS ? { ...process.env, LD_LIBRARY_PATH: process.env.BROWSER_LIBS } : process.env,
});
const page = await browser.newPage({ viewport: { width: 1440, height: 900 } });
const problems = [];
page.on('pageerror', (err) => problems.push(`page error: ${err.message}`));
/** The conductor's channel, from the side panel's Channels. */
async function openConductor() {
  const button = page.locator('.rail').getByRole('button', { name: 'Channels', exact: true });
  if ((await button.getAttribute('aria-pressed')) !== 'true') await button.click();
  await page.locator('.nav').getByText('conductor', { exact: true }).first().click();
}
let step = 0;
async function shot(name) {
  step += 1;
  await page.screenshot({ path: join(out, `greeting-${String(step).padStart(2, '0')}-${name}.png`) });
}

try {
  await page.goto(link);
  // The Setup Guide's first step is the conductor's channel, and opens it.
  const first = page.locator('[data-guide="setup"] [data-step]').first();
  await first.getByText('Meet your conductor').waitFor();
  if ((await first.getAttribute('data-step')) !== 'next') problems.push('meeting the conductor is not the first step of a new factory');
  await first.getByRole('button', { name: 'Open its channel', exact: true }).click();
  const greeting = page.locator('.message', { has: page.locator('[data-offers]') });
  await greeting.first().waitFor();
  await greeting.getByText('I am its conductor').waitFor();
  if ((await greeting.count()) !== 1) problems.push(`the greeting is said ${await greeting.count()} times`);
  const offers = await greeting.locator('[data-offer]').allInnerTexts();
  if (offers.join(' | ') !== 'Take the tour | Start a resource group') problems.push(`the greeting offers "${offers.join(' | ')}"`);
  await shot('greeted');

  // Pressed, an offer says what it begins first; Cancel begins nothing.
  await greeting.locator('[data-offer="template"]').click();
  const asked = greeting.locator('[data-confirm="template"]');
  await asked.getByText('Starts std/starter as you, with set_up: board, docs, fleet.').waitFor();
  await shot('starter-asked');
  await asked.getByRole('button', { name: 'Cancel', exact: true }).click();
  await asked.waitFor({ state: 'detached' });
  const processes = async () => (await run(binary, ['processes', '--all', '--json', '--url', url], { env })).stdout;
  // What it would begin is applied under the key it is offered by (`offered-template-…`): nothing is there.
  if ((await processes()).includes('offered-template')) problems.push('a cancelled offer began something');

  // The tour, begun as Ada: its first step is said under the greeting, and a line she says in a channel checks it
  // off and says the next, there.
  await greeting.locator('[data-offer="tutorial"]').click();
  await greeting.locator('[data-confirm="tutorial"]').getByText('Starts std/tutorial as you.').waitFor();
  await greeting.locator('[data-begin="tutorial"]').click();
  await greeting.locator('[data-confirm="tutorial"]').waitFor({ state: 'detached' });
  await openConductor();
  await page.locator('.message', { has: page.locator('[data-offers]') }).locator('.replies').click();
  await page.getByText('Step 1 of 5. Say something in a channel').waitFor();
  await shot('tour-begun');
  await run(binary, ['channel', 'create', 'general', '--url', url], { env });
  await run(binary, ['post', 'general', 'Hello there', '--url', url], { env });
  await page.getByText('Done: you said something in a channel. Step 2 of 5.').waitFor();
  await shot('tour-step-checked');

  // The project, begun as Ada, and found begun when it is pressed again.
  await openConductor();
  // The greeting in the channel, not as its thread opened beside it shows it again.
  const again = page.locator('.message', { has: page.locator('[data-offers]') }).first();
  await again.locator('[data-offer="template"]').click();
  await again.locator('[data-begin="template"]').click();
  await page.locator('.rail').getByRole('button', { name: 'Resources', exact: true }).click();
  await unfoldAll(page);
  await page.locator('.nav').getByText('My first project', { exact: true }).waitFor();
  await shot('project-begun');
  await openConductor();
  await again.locator('[data-offer="template"]').click();
  await again.locator('[data-confirm="template"]').getByText(/Begun for you already/).waitFor();
  await shot('found-begun');
} catch (err) {
  problems.push(`the greeting could not be gone through: ${err.message}`);
  await shot('stopped').catch(() => null);
}

await browser.close();
child.kill('SIGTERM');
await new Promise((gone) => child.on('exit', gone));
for (const dir of [data, home]) await rm(dir, { recursive: true, force: true });
if (problems.length > 0) {
  console.error(`\n${problems.length} problem(s):\n${problems.join('\n')}`);
  process.exit(1);
}
console.log(`\nthe greeting holds; pictures are in ${out}`);
