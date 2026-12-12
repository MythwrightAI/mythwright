// Elevated access in the client (`views/elevated.tsx`, `people::elevated`):
// something held only while elevated asked for from Settings brings "Confirm
// it's you"; a wrong password said in it and nothing done; the right one
// done, and the quiet line over the side panel's foot saying how long is
// left, drawn in neutral colours (nothing of the accent); End ending it; the
// line counting down and gone as the page's clock runs out, with nothing
// waited for; the code a terminal on this machine answers (`mw elevate
// <code>`) confirming for the page; the Audit log a plain table of each; and
// nothing of the dialog or the line over anything else at three widths and
// a phone's.
//
//   DAEMON=../target/debug/factory node scripts/elevated.mjs [out-dir]
//
// The environment variables are those of walkthrough.mjs.
//
// As the list of checks said it (docs/working/client-checks.md, moved here by card 1331):
// elevated access (card 700): Confirm it's you asked by something held only
// while elevated, a wrong password said, the right one done; the quiet line
// over the side panel's foot in neutral colours with End; the code a terminal
// answers; the Audit log a plain table; the line gone as the page's clock runs
// out. Checks that do a dangerous act answer the dialog by `confirming.mjs`.
import { execFile, spawn } from 'node:child_process';
import { mkdir, readdir, rm } from 'node:fs/promises';
import { homedir } from 'node:os';
import { join, resolve } from 'node:path';
import { promisify } from 'node:util';
import { chromium } from 'playwright-core';
import { confirmItsYou } from './confirming.mjs';
import { pageCrowded } from './crowded.mjs';
import { endsWithThis } from './ends.mjs';
import { saysWhere } from './where.ts';
import { settingsAt } from './settingsat.mjs';

const run = promisify(execFile);
const out = resolve(process.argv[2] ?? 'shots');
const binary = resolve(process.env.DAEMON ?? '../target/debug/factory');
const repo = resolve('..');
const data = join(out, 'elevated-data');
const home = join(out, 'elevated-home');

await mkdir(out, { recursive: true });
for (const dir of [data, home]) await rm(dir, { recursive: true, force: true });
await mkdir(home, { recursive: true });
const env = { ...process.env, HOME: home, XDG_CONFIG_HOME: join(home, 'config'), XDG_DATA_HOME: join(home, 'share') };
const daemon = spawn(binary, ['serve', '--workspace', 'off', '--data', data, '--listen', '127.0.0.1:0', '--adapter', 'builtin'], {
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
  const expect = (what, ok) => {
    if (!ok) throw new Error(`expected ${what}`);
  };
  const cache = `${homedir()}/.cache/ms-playwright`;
  const shells = (await readdir(cache)).filter((entry) => entry.startsWith('chromium_headless_shell')).sort();
  const browser = await chromium.launch({
    executablePath: process.env.BROWSER ?? `${cache}/${shells.at(-1)}/chrome-headless-shell-linux64/chrome-headless-shell`,
    args: (process.env.BROWSER_FLAGS ?? '').split(' ').filter(Boolean),
    env: process.env.BROWSER_LIBS ? { ...process.env, LD_LIBRARY_PATH: process.env.BROWSER_LIBS } : process.env,
  });
  const problems = [];
  const opened = async (clocked) => {
    const context = await browser.newContext({ viewport: { width: 1280, height: 860 }, colorScheme: process.env.SCHEME ?? 'dark' });
    const page = await context.newPage();
    page.on('pageerror', (err) => problems.push(err.message));
    if (clocked) await page.clock.install();
    await page.goto(url);
    await page.getByLabel('Email').fill('ada@example.com');
    await page.getByLabel('Password').fill('correct horse');
    await page.getByRole('button', { name: 'Sign in', exact: true }).last().click();
    await page.locator('.rail').waitFor();
    return page;
  };
  const elevation = (on) =>
    on.evaluate(async () => {
      const me = await (await fetch('/api/me', { headers: { 'x-page-key': localStorage.getItem('page-key') ?? '' } })).json();
      return me.elevation ?? null;
    });
  const minutes = (on) => on.evaluate(async () => (await (await fetch('/api/system/elevation', { headers: { 'x-page-key': localStorage.getItem('page-key') ?? '' } })).json()).minutes);
  // Whether any of what `selector` finds is drawn in the accent: its text, its ground or its edge.
  const accented = (on, selector) =>
    on.evaluate((selector) => {
      const probe = document.createElement('span');
      probe.style.color = 'var(--accent)';
      document.body.append(probe);
      const accent = getComputedStyle(probe).color;
      probe.remove();
      const found = [];
      for (const element of document.querySelectorAll(selector)) {
        for (const one of [element, ...element.querySelectorAll('*')]) {
          const style = getComputedStyle(one);
          for (const part of ['color', 'backgroundColor', 'borderTopColor', 'borderBottomColor', 'outlineColor']) {
            if (style[part] === accent) found.push(`${one.tagName.toLowerCase()}.${one.className} ${part}`);
          }
        }
      }
      return found;
    }, selector);

  const page = await opened(false);
  expect('nobody elevated as the page opens', (await elevation(page)) === null);
  await page.getByRole('button', { name: 'System', exact: true }).click();
  await settingsAt(page, 'elevated');
  const panel = page.locator('.elevation-panel');
  await panel.getByRole('heading', { name: 'Elevated access' }).waitFor();
  await panel.getByText('Nobody has been elevated yet.').waitFor();

  // Asked for, refused at rest: the page asks to confirm.
  await panel.getByLabel('Lasts').selectOption('15');
  const dialog = page.locator('.elevate-ask');
  await dialog.getByRole('heading', { name: "Confirm it's you" }).waitFor();
  await dialog.getByText('lasts 10 minutes once you confirm').waitFor();
  await page.screenshot({ path: `${out}/elevated-0-asked.png` });
  const inDialog = await accented(page, '.elevate-ask');
  expect(`nothing of the dialog in the accent, got ${inDialog.join('; ')}`, inDialog.length === 0);
  await dialog.getByLabel('Password').fill('wrong horse');
  await dialog.getByRole('button', { name: 'Confirm', exact: true }).click();
  await dialog.getByText('that is not your password').waitFor();
  expect('nothing done on a wrong password', (await minutes(page)) === 10 && (await elevation(page)) === null);
  await dialog.getByLabel('Password').fill('correct horse');
  await dialog.getByRole('button', { name: 'Confirm', exact: true }).click();
  await dialog.waitFor({ state: 'detached' });
  expect('what was asked done once confirmed', (await minutes(page)) === 15);

  // The quiet line over the side panel's foot, in neutral colours, with End.
  const line = page.locator('.elevated-line');
  await line.getByText('Elevated · 10 min').waitFor();
  const inLine = await accented(page, '.elevated-line');
  expect(`nothing of the line in the accent, got ${inLine.join('; ')}`, inLine.length === 0);
  await page.locator('nav:has(.elevated-line)').screenshot({ path: `${out}/elevated-1-line.png` });
  // Where the side panel is shown beside the page; narrower, it is folded away, and the line with it.
  for (const [width, height] of [[1280, 860], [900, 800]]) {
    await page.setViewportSize({ width, height });
    const wrong = await pageCrowded(page, '.elevated-line');
    expect(`nothing of the line over anything else at ${width}: ${wrong.join('; ')}`, wrong.length === 0);
    const sideways = await page.evaluate(() => document.documentElement.scrollWidth > window.innerWidth);
    expect(`the page not to scroll sideways at ${width}`, !sideways);
  }
  await page.setViewportSize({ width: 1280, height: 860 });
  await line.getByRole('button', { name: 'End', exact: true }).click();
  await line.waitFor({ state: 'detached' });
  expect('ended by End', (await elevation(page)) === null);

  // The code a terminal on this machine answers, from the same dialog.
  await panel.getByLabel('Lasts').selectOption('5');
  await dialog.getByRole('heading', { name: "Confirm it's you" }).waitFor();
  await dialog.getByRole('button', { name: 'Use a terminal instead' }).click();
  await dialog.locator('.elevate-terminal .code-box').waitFor();
  const command = (await dialog.locator('.elevate-terminal .code-box').innerText()).trim();
  expect(`the command written whole, got ${command}`, /^\S+ elevate [A-Z0-9]{4}-[A-Z0-9]{4}$/.test(command));
  await page.screenshot({ path: `${out}/elevated-2-terminal.png` });
  await page.setViewportSize({ width: 900, height: 800 });
  const crowdedAt900 = await pageCrowded(page, '.elevate-ask');
  expect(`nothing of the dialog over anything else at 900: ${crowdedAt900.join('; ')}`, crowdedAt900.length === 0);
  await page.setViewportSize({ width: 1280, height: 860 });
  const answered = await cli('elevate', command.split(' ').at(-1));
  expect(`the terminal to say it elevated the page, got ${answered.stdout}`, answered.stdout.includes('is elevated for'));
  await dialog.waitFor({ state: 'detached' });
  expect('what was asked done once the terminal confirmed', (await minutes(page)) === 5);
  await line.getByText('Elevated · 15 min').waitFor();

  // The Audit log: a plain table, a row each, with what was done in it.
  const log = panel.locator('table.audit-log');
  await log.waitFor();
  const said = await log.innerText();
  expect(`each elevation and how it was confirmed, got ${said}`, said.includes('password') && said.includes('terminal, for a page') && said.includes('ended'));
  expect(`what was done in each, got ${said}`, said.includes('PUT /api/system/elevation'));
  const inLog = await accented(page, '.elevation-panel');
  expect(`nothing of the panel in the accent, got ${inLog.join('; ')}`, inLog.length === 0);
  await panel.screenshot({ path: `${out}/elevated-3-log.png` });
  await page.getByRole('button', { name: 'End', exact: true }).click();
  await line.waitFor({ state: 'detached' });

  // Counted down on the page's clock and gone as it runs out, nothing waited for.
  const clocked = await opened(true);
  await clocked.getByRole('button', { name: /^You:/ }).click();
  await clocked.getByRole('button', { name: "Confirm it's you" }).click();
  await confirmItsYou(clocked, { password: 'correct horse' });
  const counting = clocked.locator('.elevated-line');
  await counting.getByText('Elevated · 5 min').waitFor();
  await clocked.clock.fastForward('02:30');
  await counting.getByText('Elevated · 3 min').waitFor();
  await clocked.clock.fastForward('02:15');
  await counting.getByText('Elevated · <1 min').waitFor();
  await clocked.clock.fastForward('00:30');
  await counting.waitFor({ state: 'detached' });

  // On a phone's width, asked for from Profile (and the window narrowed as it is shown): nothing of the dialog over anything else, and Cancel does nothing.
  const phone = await opened(false);
  await phone.getByRole('button', { name: /^You:/ }).click();
  await phone.getByRole('button', { name: "Confirm it's you" }).click();
  await phone.locator('.elevate-ask').getByLabel('Password').waitFor();
  await phone.setViewportSize({ width: 390, height: 844 });
  const onPhone = await pageCrowded(phone, '.elevate-ask');
  expect(`nothing of the dialog over anything else on a phone: ${onPhone.join('; ')}`, onPhone.length === 0);
  await phone.screenshot({ path: `${out}/elevated-4-phone.png` });
  await phone.locator('.elevate-ask').getByRole('button', { name: 'Cancel', exact: true }).click();
  await phone.locator('.elevate-ask').waitFor({ state: 'detached' });
  expect('nothing elevated by a dialog cancelled', (await elevation(phone)) === null);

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
