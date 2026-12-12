// A pipeline's triggers read plainly (card 1092; the owner, of a row of them in its drawer: "im not sure i understand
// the on / with options here"): `std/pipeline` 7's `triggers` in a row's drawer.
//
//   DAEMON=../target/debug/factory node scripts/triggersform.mjs [out-dir]
//
// Shop has its triggers kept (`std/pipeline`) and a row, Nightly release, that runs every hour. Opened in the drawer its
// form heads each field in words (Name, Pipeline, Runs, Every, Handed to it), Runs saying Every… and its tip what sets
// the pipeline off; Branch, Column and At are not shown, being for other ways of running. Runs changed to At a time
// of day shows At, its tip saying the project's zone. The same row at a phone's 390, inside the screen, nothing over
// anything. Pictures are `triggersform-*.png`. The environment variables are those of walkthrough.mjs.
//
// As the list of checks said it (docs/working/client-checks.md, moved here by card 1331):
// (card 1092) a pipeline's triggers read plainly: Shop's row Nightly release (every hour) opened in the drawer heads
// its properties Name, Pipeline, Runs, Every, Handed to it, with no Branch, Column or At and no On or With; Runs says
// Every… and, pressed in place, offers By hand, As a branch moves, As a card comes to a column, Every…, At a time of
// day, its tip what sets the pipeline off; changed in place to At a time of day (card 1131), At shown with its tip
// saying the project's zone; at 390 the same inside the screen, nothing over anything (`triggersform-*.png`).
import { spawn } from 'node:child_process';
import { mkdir, readdir, rm } from 'node:fs/promises';
import { homedir } from 'node:os';
import { join, resolve } from 'node:path';
import { chromium } from 'playwright-core';
import { pageCrowded } from './crowded.mjs';
import { drawerAtRest } from './drawer.mjs';
import { endsWithThis } from './ends.mjs';
import { saysWhere } from './where.ts';

const out = resolve(process.argv[2] ?? 'shots');
const binary = resolve(process.env.DAEMON ?? '../target/debug/factory');
const repo = resolve('..');
const own = `triggersform-${process.pid}`;
const data = join(out, `${own}-data`);
const home = join(out, `${own}-home`);

await mkdir(out, { recursive: true });
for (const dir of [data, home]) await rm(dir, { recursive: true, force: true });
await mkdir(home, { recursive: true });
const env = { ...process.env, HOME: home, XDG_CONFIG_HOME: join(home, 'config'), XDG_DATA_HOME: join(home, 'share') };
const daemon = spawn(binary, ['serve', '--data', data, '--listen', '127.0.0.1:0', '--adapter', 'builtin'], { cwd: repo, env, stdio: ['ignore', 'pipe', 'inherit'] });
endsWithThis(daemon);
const url = await saysWhere(daemon);
const { execFile } = await import('node:child_process');
const cli = (...args) => new Promise((done, failed) => execFile(binary, [...args, '--url', url], { cwd: repo, env }, (err, stdout) => (err ? failed(err) : done(stdout))));

let failed = null;
let browser = null;
try {
  await cli('register', '--email', 'ada@example.com', '--name', 'Ada', '--password', 'correct horse');
  await cli('project', 'create', '--bare', 'Shop');
  await cli('apply', 'std/pipeline', '--project', 'shop', '--param', 'project=shop');
  const row = JSON.parse(await cli('record', 'add', 'shop', 'triggers', 'title=Nightly release', 'pipeline=pipelines-release', 'on=every', 'every=1h', '--json')).id;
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

  /** The row's properties as they are headed, in order: each changed in place in the drawer (card 1131). */
  const headed = (on) =>
    on.locator('.drawer .row-props').evaluate((props) =>
      [...props.querySelectorAll('.doc-prop')].map((one) => {
        const head = one.querySelector(':scope > dt');
        return { name: head?.textContent?.trim() ?? '', tip: head?.getAttribute('title') ?? null };
      }),
    );
  /** One property of the row, by what it is headed. */
  const prop = (on, name) => on.locator('.drawer .row-props .doc-prop').filter({ has: on.locator(':scope > dt', { hasText: new RegExp(`^${name}$`) }) });
  const open = async (on) => {
    await on.goto(`${url}/shop/triggers#${row}`);
    await drawerAtRest(on).waitFor();
    await on.locator('.drawer .row-props .doc-prop').first().waitFor();
  };

  await open(page);
  const fields = await headed(page);
  const names = fields.map((one) => one.name);
  for (const wanted of ['Name', 'Pipeline', 'Runs', 'Every', 'Handed to it']) expect(`${wanted} in the form, got ${names}`, names.includes(wanted));
  for (const other of ['Branch', 'Column', 'At', 'On', 'With']) expect(`no ${other} in the form, got ${names}`, !names.includes(other));
  const runs = fields.find((one) => one.name === 'Runs');
  expect(`Runs' tip to say what sets the pipeline off, got ${JSON.stringify(runs)}`, /sets the pipeline off/.test(runs.tip ?? ''));
  const runsSays = (await prop(page, 'Runs').locator('dd').innerText()).trim();
  expect(`Runs to say Every…, got ${runsSays}`, runsSays === 'Every…');
  const crowded = await pageCrowded(page, '.drawer');
  expect(`nothing over anything in the drawer at 1280: ${crowded.join('; ')}`, crowded.length === 0);
  await page.screenshot({ path: `${out}/triggersform-1-every-1280.png` });
  // Pressed in place, it offers each way a pipeline is set off, by its words.
  await prop(page, 'Runs').getByRole('button', { name: 'Runs: change it', exact: true }).click();
  const options = page.locator('.drawer [role="listbox"][aria-label="Runs options"] [role="option"]');
  await options.first().waitFor();
  const offered = (await options.allInnerTexts()).map((one) => one.replace(/\s+/g, ' ').trim());
  for (const one of ['By hand', 'As a branch moves', 'As a card comes to a column', 'Every…', 'At a time of day']) expect(`${one} offered, got ${offered}`, offered.some((said) => said.includes(one)));

  // Runs changed in place to At a time of day: At, which it did not ask before, is shown, its tip saying the project's
  // zone (Every stays, as it says something: nothing a row holds is put out of sight).
  await page.locator('.drawer [role="listbox"][aria-label="Runs options"]').getByRole('option', { name: 'at', exact: true }).click();
  await prop(page, 'At').waitFor();
  const atField = (await headed(page)).find((one) => one.name === 'At');
  expect(`At's tip to say the project's zone, got ${JSON.stringify(atField)}`, /zone/.test(atField?.tip ?? ''));
  await page.screenshot({ path: `${out}/triggersform-2-at-1280.png` });

  // A phone's 390: the same row, inside the screen, nothing over anything.
  const phone = await browser.newContext({ storageState: await page.context().storageState(), viewport: { width: 390, height: 844 }, isMobile: true, hasTouch: true, deviceScaleFactor: 2 });
  const small = await phone.newPage();
  small.on('pageerror', (err) => problems.push(err.message));
  await open(small);
  const smallNames = (await headed(small)).map((one) => one.name);
  expect(`at 390 Runs and Every and no Branch, got ${smallNames}`, smallNames.includes('Runs') && smallNames.includes('Every') && !smallNames.includes('Branch'));
  const wide = await small.evaluate(() => document.documentElement.scrollWidth - window.innerWidth);
  expect(`nothing scrolling sideways at 390, got ${wide}`, wide <= 0);
  const crowdedSmall = await pageCrowded(small, '.drawer');
  expect(`nothing over anything in the drawer at 390: ${crowdedSmall.join('; ')}`, crowdedSmall.length === 0);
  await small.screenshot({ path: `${out}/triggersform-3-390.png` });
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
console.log(`A trigger's row read plainly, each field in words and only those its way of running needs; pictures are in ${out}`);
