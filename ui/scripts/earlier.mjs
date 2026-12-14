// The earlier text of a card's body, a press away from the line of its history that says it changed
// (`views/earlier.tsx`, `GET /api/records/{id}/earlier/{seq}`).
//
//   DAEMON=../target/debug/factory node scripts/earlier.mjs [out-dir]
//
// A card's body is written, then changed twice, its title with the second change. In its History, each line that
// says its body changed has Earlier text; the line that changed the title too says the title from and to itself.
// Pressed, the drawer shows the body as it changed there, line by line as a code review draws a change (card 1281),
// the line taken out on red with − and the line put in on green with +, the words that changed marked inside them,
// counted in lines, and
// Before and After show each whole: the first change's After is what the second found. The way back returns to the
// card. `mw board history` numbers the line and `mw record earlier` says the same. Nothing lies over anything else or scrolls sideways at a phone's width and in the light theme. The
// environment variables are those of walkthrough.mjs.
import { execFile, spawn } from 'node:child_process';
import { mkdir, readdir, rm } from 'node:fs/promises';
import { homedir } from 'node:os';
import { join, resolve } from 'node:path';
import { promisify } from 'node:util';
import { chromium } from 'playwright-core';
import { pageCrowded } from './crowded.mjs';
import { drawerAtRest } from './drawer.mjs';
import { endsWithThis } from './ends.mjs';
import { saysWhere } from './where.ts';

const run = promisify(execFile);
const out = resolve(process.argv[2] ?? 'shots');
const binary = resolve(process.env.DAEMON ?? '../target/debug/factory');
const repo = resolve('..');
const data = join(out, 'earlier-data');
const home = join(out, 'earlier-home');

const FIRST = 'Bake the bread.\nUse the rye flour from the top shelf, and leave it to rise overnight.';
const SECOND = 'Bake the bread.\nUse the spelt flour, and leave it to rise for two hours in the warm.';
const THIRD = 'Bake two loaves.\nUse the spelt flour.';

await mkdir(out, { recursive: true });
for (const dir of [data, home]) await rm(dir, { recursive: true, force: true });
await mkdir(home, { recursive: true });
const env = { ...process.env, HOME: home, XDG_CONFIG_HOME: join(home, 'config'), XDG_DATA_HOME: join(home, 'share') };

const daemon = spawn(binary, ['serve', '--workspace', 'off', '--data', data, '--listen', '127.0.0.1:0', '--adapter', 'builtin', '--walls', 'off'], { cwd: repo, env, stdio: ['ignore', 'pipe', 'inherit'] });
endsWithThis(daemon);
const url = await saysWhere(daemon);
const cli = (...args) => run(binary, [...args, '--url', url], { cwd: repo, env });

let failed = null;
try {
  await cli('register', '--email', 'ada@example.com', '--name', 'Ada', '--password', 'correct horse');
  await cli('project', 'create', '--bare', 'Shop');
  await cli('apply', 'std/board', '--project', 'shop');
  await cli('board', 'add', 'shop', 'Bread', '--body', FIRST);
  await cli('board', 'set', 'shop-1', `body=${SECOND}`);
  await cli('board', 'set', 'shop-1', `body=${THIRD}`, 'title=Loaves');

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
  const signedIn = async (how, scheme = process.env.SCHEME ?? 'dark') => {
    const context = await browser.newContext({ ...how, colorScheme: scheme });
    const page = await context.newPage();
    page.on('pageerror', (err) => problems.push(err.message));
    await page.goto(`${url}/shop/board`);
    await page.getByLabel('Email').fill('ada@example.com');
    await page.getByLabel('Password').fill('correct horse');
    await page.getByRole('button', { name: 'Sign in', exact: true }).last().click();
    await page.locator('.board .card').first().waitFor({ timeout: 20000 });
    return page;
  };
  /** The card's History, once both changes are lines of it. */
  const history = async (on, touch = false) => {
    const card = on.locator('.board .card', { hasText: 'Loaves' });
    await (touch ? card.tap() : card.click());
    const drawer = drawerAtRest(on);
    const tab = drawer.getByRole('tab', { name: /^History/ });
    await (touch ? tab.tap() : tab.click());
    const buttons = drawer.locator('.journey-earlier');
    await buttons.nth(1).waitFor({ timeout: 20000 });
    return { drawer, buttons };
  };
  const laid = async (on, what) => {
    const wrong = await pageCrowded(on, '.drawer');
    expect(`nothing over anything else ${what}: ${wrong.join('; ')}`, wrong.length === 0);
    const sideways = await on.evaluate(() => document.documentElement.scrollWidth - document.documentElement.clientWidth);
    expect(`nothing to scroll sideways ${what}, got ${sideways}px`, sideways <= 0);
  };
  const whole = (drawer) => drawer.locator('.earlier-field[data-field="body"] .earlier-whole').textContent();
  const pill = (drawer, name) => drawer.locator('.earlier-field[data-field="body"]').getByRole('tab', { name, exact: true });

  const page = await signedIn({ viewport: { width: 1280, height: 900 } });
  const { drawer, buttons } = await history(page);
  expect(`one Earlier text for each change of the body, got ${await buttons.count()}`, (await buttons.count()) === 2);
  const lines = await drawer.locator('li:has(.journey-earlier)').allTextContents();
  expect(`the lines to say the body changed and the title from and to, got ${lines.join(' / ')}`, lines.every((one) => /body/.test(one)) && lines.some((one) => /Bread/.test(one) && /Loaves/.test(one)));
  await page.screenshot({ path: `${out}/earlier-1-history.png` });

  // ── The first change: what changed, then before and after whole ──
  await buttons.first().click();
  const shown = drawerAtRest(page).locator('.earlier-text');
  await shown.locator('.earlier-field[data-field="body"]').waitFor({ timeout: 10000 });
  const marked = await shown.locator('.earlier-field[data-field="body"] .line-diff').evaluate((one) => ({
    lines: [...one.querySelectorAll('.line-diff-line')].map((line) => [line.dataset.kind, line.querySelector('.line-diff-mark').textContent]),
    added: [...one.querySelectorAll('.line-diff-added ins.line-diff-word')].map((word) => word.textContent).join(''),
    removed: [...one.querySelectorAll('.line-diff-removed del.line-diff-word')].map((word) => word.textContent).join(''),
  }));
  expect(
    `the first line kept, the second taken out with − and put in with +, got ${JSON.stringify(marked.lines)}`,
    JSON.stringify(marked.lines) === JSON.stringify([['same', ''], ['removed', '−'], ['added', '+']]),
  );
  expect(`the words that changed marked inside the lines, got ${JSON.stringify(marked)}`, marked.removed.includes('rye') && marked.added.includes('spelt'));
  expect('the lines counted', /^\+1 −1 lines$/.test((await shown.locator('.earlier-counted').first().textContent()) ?? ''));
  await page.screenshot({ path: `${out}/earlier-2-changed.png` });
  await pill(shown, 'Before').click();
  expect('the body before whole', (await whole(shown)) === FIRST);
  await pill(shown, 'After').click();
  expect('the body after whole: what the next change found', (await whole(shown)) === SECOND);
  await laid(page, 'at the drawer');
  await page.screenshot({ path: `${out}/earlier-3-after.png` });

  // ── The way back, and the second change: its after is the body now ──
  await drawerAtRest(page).getByRole('button', { name: /^Back/ }).first().click();
  const again = drawerAtRest(page).locator('.journey-earlier');
  await again.nth(1).waitFor({ timeout: 10000 });
  await again.nth(1).click();
  const second = drawerAtRest(page).locator('.earlier-text');
  await second.locator('.earlier-field[data-field="body"]').waitFor({ timeout: 10000 });
  await pill(second, 'After').click();
  expect('the second change after: the body now', (await whole(second)) === THIRD);
  expect('the title kept with it too', (await second.locator('.earlier-field[data-field="title"]').count()) === 1);

  // ── The terminal says the same, by the number its history puts before the line ──
  const kept = (await cli('board', 'history', 'shop-1')).stdout;
  const number = kept.split('\n').find((one) => one.includes('changed its body'))?.match(/#(\d+)/)?.[1];
  expect(`the line numbered in the terminal, got ${kept}`, number !== undefined);
  const printed = (await cli('record', 'earlier', 'shop-1', number)).stdout;
  expect(`the terminal to say the body before and after, got ${printed}`, printed.includes(`body, before:\n${FIRST}`) && printed.includes(`body, after:\n${SECOND}`));

  // ── At a phone's width, and in the light theme ──
  const phone = await signedIn({ viewport: { width: 390, height: 844 }, isMobile: true, hasTouch: true, deviceScaleFactor: 2 });
  const small = await history(phone, true);
  await small.buttons.first().tap();
  await drawerAtRest(phone).locator('.earlier-text .line-diff').first().waitFor({ timeout: 10000 });
  await laid(phone, "at a phone's width");
  await phone.screenshot({ path: `${out}/earlier-4-phone.png` });
  const light = await signedIn({ viewport: { width: 1280, height: 900 } }, 'light');
  const lit = await history(light);
  await lit.buttons.first().click();
  const litShown = drawerAtRest(light).locator('.earlier-text');
  await litShown.locator('.line-diff ins.line-diff-word').first().waitFor({ timeout: 10000 });
  const colours = await litShown.locator('.line-diff ins.line-diff-word').first().evaluate((one) => [getComputedStyle(one).backgroundColor, getComputedStyle(one.closest('.line-diff-line')).backgroundColor]);
  expect(`what was put in marked apart in the light theme, got ${colours}`, colours[0] !== colours[1]);
  await laid(light, 'in the light theme');
  await light.screenshot({ path: `${out}/earlier-5-light.png` });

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
