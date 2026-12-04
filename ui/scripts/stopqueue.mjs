// Stopping an agent something waits for (card 721): Stop on its line of
// the Members page's Agents tab asks what becomes of what waits (fail it,
// keep it until the agent is back, hand it to another of its role), its
// slot's own way chosen first; kept, it waits, and the agent added back
// takes it. One with nothing waiting is stopped at once, asking nothing.
// And the agent's setup says the two settings, saved as they were chosen.
//
//   DAEMON=../target/debug/factory node scripts/stopqueue.mjs [out-dir]
//
// The agent is a few lines of shell that wait to be let go: no agent's
// program is started. The environment variables are those of walkthrough.mjs.
import { execFile, spawn } from 'node:child_process';
import { chmod, mkdir, readdir, rm, writeFile } from 'node:fs/promises';
import { homedir } from 'node:os';
import { join, resolve } from 'node:path';
import { promisify } from 'node:util';
import { chromium } from 'playwright-core';
import { openMenu } from './agentmenu.mjs';
import { agentsPage } from './apart.mjs';
import { endsWithThis } from './ends.mjs';
import { saysWhere } from './where.ts';
const run = promisify(execFile);
const out = resolve(process.argv[2] ?? 'shots');
const binary = resolve(process.env.DAEMON ?? '../target/debug/factory');
const repo = resolve('..');
const data = join(out, 'stopqueue-data');
const home = join(out, 'stopqueue-home');

await mkdir(out, { recursive: true });
for (const dir of [data, home]) await rm(dir, { recursive: true, force: true });
await mkdir(home, { recursive: true });
const env = { ...process.env, HOME: home, XDG_CONFIG_HOME: join(home, 'config'), XDG_DATA_HOME: join(home, 'share') };
// What waits to be let go, so that its agent has something in hand and something behind it.
const gate = join(home, 'let-go');
const waits = join(home, 'waits.sh');
await writeFile(waits, `#!/bin/sh\ncat >/dev/null\nwhile [ ! -e '${gate}' ]; do sleep 0.1; done\necho Here it is.\n`);
await chmod(waits, 0o755);
const daemon = spawn(binary, ['serve', '--workspace', 'off', '--data', data, '--listen', '127.0.0.1:0', '--adapter', 'builtin', '--command', `waits=${waits}`, '--walls', 'off'], {
  cwd: repo,
  env,
  stdio: ['ignore', 'pipe', 'inherit'],
});
endsWithThis(daemon);
const url = await saysWhere(daemon);
const cli = (...args) => run(binary, [...args, '--url', url], { cwd: repo, env });

let failed = null;
try {
  await cli('register', '--email', 'ada@example.com', '--name', 'Ada', '--password', 'correct horse');
  await cli('project', 'create', '--bare', 'Shop');
  await cli('channel', 'create', 'workshop');
  await cli('agent', 'add', 'maker', '--adapter', 'waits', '--project', 'shop', '--channel', 'workshop', '--on-stop', 'keep', '--template', 'helper', '--yes');
  await cli('agent', 'add', 'idler', '--project', 'shop', '--template', 'helper', '--yes');

  const cache = `${homedir()}/.cache/ms-playwright`;
  const shells = (await readdir(cache)).filter((entry) => entry.startsWith('chromium_headless_shell')).sort();
  const browser = await chromium.launch({
    executablePath: process.env.BROWSER ?? `${cache}/${shells.at(-1)}/chrome-headless-shell-linux64/chrome-headless-shell`,
    args: (process.env.BROWSER_FLAGS ?? '').split(' ').filter(Boolean),
    env: process.env.BROWSER_LIBS ? { ...process.env, LD_LIBRARY_PATH: process.env.BROWSER_LIBS } : process.env,
  });
  const context = await browser.newContext({ viewport: { width: 1280, height: 860 }, colorScheme: process.env.SCHEME ?? 'dark' });
  const problems = [];
  const expect = (what, ok) => {
    if (!ok) throw new Error(`expected ${what}`);
  };
  const until = async (what, ask) => {
    let last;
    for (let tries = 0; tries < 300; tries += 1) {
      last = await ask();
      if (last === true) return;
      await new Promise((later) => setTimeout(later, 100));
    }
    throw new Error(`expected ${what}, and it is ${JSON.stringify(last)}`);
  };
  const page = await context.newPage();
  page.on('pageerror', (err) => problems.push(err.message));
  await page.goto(url);
  await page.getByLabel('Email').fill('ada@example.com');
  await page.getByLabel('Password').fill('correct horse');
  await page.getByRole('button', { name: 'Sign in', exact: true }).last().click();
  await page.locator('.rail').waitFor();
  await agentsPage(page, out);
  const line = (name) => page.locator(`.agent-line[data-agent="${name}"]`);
  const statuses = async () => [...(await cli('agent', 'turns', 'maker')).stdout.matchAll(/\b(queued|running|done|failed)\b/g)].map((found) => found[1]);

  // ---- nothing waits: stopped at once, nothing asked ----------------------------------
  await openMenu(page, 'idler');
  await page.getByRole('menuitem', { name: 'Stop', exact: true }).click();
  await line('idler').locator('.agent-doing[data-doing="stopped"]').waitFor();
  expect('nothing to have been asked of one nothing waits for', (await page.getByRole('dialog').count()) === 0);

  // ---- something waits: asked, its slot's way first ------------------------------------
  await cli('post', 'workshop', '@maker three palettes, please');
  await until('maker to have that in hand', async () => (await statuses()).includes('running'));
  await cli('post', 'workshop', '@maker and a fourth');
  await until('a second to wait behind it', async () => (await statuses()).includes('queued'));
  await page.locator(`.agent-line[data-agent="maker"] .agent-doing[data-doing="working"]`).waitFor();
  await openMenu(page, 'maker');
  await page.getByRole('menuitem', { name: 'Stop', exact: true }).click();
  const dialog = page.getByRole('dialog');
  await dialog.getByRole('heading', { name: 'Stop maker' }).waitFor();
  const ways = await dialog.getByRole('radio').evaluateAll((all) => all.map((one) => [one.value, one.checked]));
  expect(`the three ways, its slot's (keep) chosen, got ${JSON.stringify(ways)}`, JSON.stringify(ways) === '[["fail",false],["keep",true],["hand_on",false]]');
  expect('each way said in words', (await dialog.getByText('Keep it: taken when it is added back').count()) === 1);
  const [box, frame] = [await dialog.boundingBox(), page.viewportSize()];
  expect('the question inside the window', box && box.x >= 0 && box.y >= 0 && box.x + box.width <= frame.width && box.y + box.height <= frame.height);
  await page.screenshot({ path: `${out}/stopqueue-1-asked.png` });
  await dialog.getByRole('button', { name: 'Stop it', exact: true }).click();
  await dialog.waitFor({ state: 'detached' });
  await line('maker').locator('.agent-doing[data-doing="stopped"]').waitFor();
  await page.getByText('maker has stopped; 1 kept until it is back.').waitFor();
  expect(`the one that waited to wait still, got ${await statuses()}`, (await statuses()).filter((one) => one === 'queued').length === 1);

  // ---- added back, it takes what was kept ---------------------------------------------
  await writeFile(gate, '');
  await cli('agent', 'add', 'maker', '--template', 'helper', '--yes');
  await until('maker to have answered what was kept', async () => !(await statuses()).includes('queued') && (await statuses()).includes('done'));

  // ---- its setup says the two settings, and saves them ----------------------------------
  await openMenu(page, 'maker');
  await page.getByRole('menuitem', { name: 'Edit…', exact: true }).click();
  const order = page.getByLabel('The order it takes what waits');
  await order.waitFor();
  expect('the order to be the oldest first', (await order.inputValue()) === 'oldest');
  expect('stopping to keep, as its slot says', (await page.getByLabel('When it is stopped').inputValue()) === 'keep');
  await order.selectOption('people_first');
  await page.getByRole('button', { name: /^Save/ }).click();
  await until('the order to be saved', async () => /people_first/.test((await cli('agent', 'list', '--json')).stdout));

  await browser.close();
  if (problems.length) throw new Error(`errors in the page:\n${problems.join('\n')}`);
} catch (err) {
  failed = err;
} finally {
  await writeFile(gate, '').catch(() => {});
  daemon.kill('SIGTERM');
  await new Promise((gone) => daemon.on('exit', gone));
  for (const dir of [data, home]) await rm(dir, { recursive: true, force: true });
}
if (failed) {
  console.error(failed);
  process.exit(1);
}
console.log(`pictures are in ${out}`);
