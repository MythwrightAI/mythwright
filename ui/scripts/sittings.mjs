// One person's saves of one thing in one sitting, one line of every history (card 853, `sittings.ts`, `views/sitting.tsx`).
//
//   DAEMON=../target/debug/factory node scripts/sittings.mjs [out-dir]
//
// A card is made with a body, which Ada then saves four times, its title changed between the third and the fourth.
// Its own History, Activity's History and the board's Analytics each draw the four saves as one line where the
// newest stood, `wrote in its body · 4 saves in under a minute`, the title's change and the making of the card lines
// of their own as they were. Each save opens the four under it, the newest first, each with its time and words, and
// folds them again; What it changed shows in the drawer the body from before the first save to after the last. At a
// phone's width nothing lies over anything else or scrolls sideways. The environment variables are those of
// walkthrough.mjs.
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
const data = join(out, 'sittings-data');
const home = join(out, 'sittings-home');
const looked = process.env.SCHEME === 'light' ? '-light' : '';

const MADE = 'Bake the bread.';
const SAVES = ['Bake the bread.\nUse rye.', 'Bake the bread.\nUse rye flour.', 'Bake the bread.\nUse spelt flour.', 'Bake two loaves.\nUse spelt flour, and leave them to rise.'];
const FOLDED = 'wrote in its body · 4 saves in under a minute';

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
  await cli('board', 'add', 'shop', 'Bread', '--body', MADE);
  for (const [at, body] of SAVES.entries()) {
    await cli('board', 'set', 'shop-1', `body=${body}`);
    if (at === 2) await cli('board', 'set', 'shop-1', 'title=Loaves');
  }
  // What the keeper of histories writes, it writes as it hears: the last save is the last thing it says.
  for (let tries = 0; tries < 200; tries += 1) {
    if ((await cli('history', '--by', 'Ada', '--limit', '1')).stdout.includes('changed its body')) break;
  }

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
  const shown = async (locator, what) => {
    await locator.first().waitFor({ timeout: 10000 }).catch(() => {
      throw new Error(`expected ${what}`);
    });
  };
  const signedIn = async (to, how = { viewport: { width: 1280, height: 900 } }) => {
    const context = await browser.newContext({ ...how, colorScheme: process.env.SCHEME ?? 'dark' });
    const page = await context.newPage();
    page.on('pageerror', (err) => problems.push(err.message));
    await page.goto(to);
    await page.getByLabel('Email').fill('ada@example.com');
    await page.getByLabel('Password').fill('correct horse');
    await page.getByRole('button', { name: 'Sign in', exact: true }).last().click();
    return page;
  };
  const laid = async (on, within, what) => {
    const wrong = await pageCrowded(on, within);
    expect(`nothing over anything else ${what}: ${wrong.join('; ')}`, wrong.length === 0);
    const sideways = await on.evaluate(() => document.documentElement.scrollWidth - document.documentElement.clientWidth);
    expect(`nothing to scroll sideways ${what}, got ${sideways}px`, sideways <= 0);
  };
  /**
   * A history's lines as they read: one says the four saves folded, the title's change and the card's making are lines
   * of their own, and no line says a save alone. Each save then opens the four under it, the newest first, and folds them.
   */
  const folds = async (lines, what, newestFirst = true) => {
    await shown(lines.filter({ hasText: FOLDED }), `${what}: the four saves one line, got ${(await lines.allInnerTexts()).join(' / ')}`);
    const said = await lines.allInnerTexts();
    expect(`${what}: one line of the saves, got ${said.join(' / ')}`, said.filter((one) => one.includes(FOLDED)).length === 1);
    expect(`${what}: no save a line alone, got ${said.join(' / ')}`, !said.some((one) => /changed its body/.test(one) && !one.includes(FOLDED)));
    expect(`${what}: the title's change kept, got ${said.join(' / ')}`, said.some((one) => one.includes('Bread') && one.includes('Loaves')));
    const at = said.findIndex((one) => one.includes(FOLDED));
    const title = said.findIndex((one) => one.includes('Loaves') && !one.includes(FOLDED));
    expect(`${what}: the folded line where the newest save stood, after the title's change, got ${said.join(' / ')}`, newestFirst ? at < title : at > title);
    const line = lines.filter({ hasText: FOLDED });
    const opener = line.locator('.sitting-open');
    expect(`${what}: Each save folded at first`, (await opener.getAttribute('aria-expanded')) === 'false' && (await line.locator('.sitting-save').count()) === 0);
    await opener.click();
    const saves = line.locator('.sitting-save');
    await shown(saves.nth(3), `${what}: the four saves under the line`);
    const seqs = (await saves.evaluateAll((all) => all.map((one) => Number(one.getAttribute('data-seq')))));
    expect(`${what}: four saves, the newest first, got ${seqs}`, seqs.length === 4 && seqs.every((one, n) => n === 0 || one < seqs[n - 1]));
    const words = await saves.allInnerTexts();
    expect(`${what}: each save its time and words, got ${words.join(' / ')}`, words.every((one) => one.includes('changed its body') && /\d/.test(one)));
    expect(`${what}: Fold the saves once open`, (await opener.getAttribute('aria-expanded')) === 'true' && (await opener.innerText()) === 'Fold the saves');
    return line;
  };
  /** What it changed: the body from before the first save to after the last. */
  const changed = async (page, line, what) => {
    await line.locator('.sitting-changed').click();
    const text = drawerAtRest(page).locator('.earlier-text');
    await shown(text.locator('.earlier-field[data-field="body"]'), `${what}: what the sitting changed in the drawer`);
    expect(`${what}: the sitting said over it`, (await text.locator('.earlier-line').innerText()).includes(FOLDED));
    const whole = text.locator('.earlier-field[data-field="body"] .earlier-whole');
    const pill = (name) => text.locator('.earlier-field[data-field="body"]').getByRole('tab', { name, exact: true });
    await pill('Before').click();
    expect(`${what}: before, the body before the first save, got ${await whole.textContent()}`, (await whole.textContent()) === MADE);
    await pill('After').click();
    expect(`${what}: after, the body after the last, got ${await whole.textContent()}`, (await whole.textContent()) === SAVES.at(-1));
    expect(`${what}: the title not among what it changed`, (await text.locator('.earlier-field[data-field="title"]').count()) === 0);
  };

  // ── The card's own History, oldest first ──
  const page = await signedIn(`${url}/shop/board`);
  await page.locator('.board .card', { hasText: 'Loaves' }).click();
  const drawer = drawerAtRest(page);
  await drawer.getByRole('tab', { name: /^History/ }).click();
  const own = await folds(drawer.locator('.journey li:not(.sitting-save)'), 'the card s History', false);
  await page.screenshot({ path: `${out}/sittings-1-card${looked}.png` });
  await changed(page, own, 'the card s History');
  await page.screenshot({ path: `${out}/sittings-2-changed${looked}.png` });
  await page.keyboard.press('Escape');

  // ── Activity's History, the newest first ──
  await page.goto(`${url}/activity`);
  await page.locator('.activity-tabs').getByRole('tab', { name: 'History', exact: true }).click();
  const activity = await folds(page.locator('.history-panel .history-line[data-record="shop-1"]'), 'Activity s History');
  await page.screenshot({ path: `${out}/sittings-3-activity${looked}.png` });
  await changed(page, activity, 'Activity s History');
  await page.keyboard.press('Escape');

  // ── The board's Analytics, the newest first ──
  await page.goto(`${url}/shop/board`);
  await page.locator('.head-acts button.head-analytics').click();
  await page.locator('.analytics-page .analytics-tabs').getByRole('tab', { name: 'History', exact: true }).click();
  const analysed = await folds(page.locator('.analytics-feed .analytics-line'), 'the board s Analytics');
  await page.screenshot({ path: `${out}/sittings-4-analytics${looked}.png` });
  await changed(page, analysed, 'the board s Analytics');

  // ── At a phone's width ──
  const phone = await signedIn(`${url}/activity`, { viewport: { width: 390, height: 844 }, isMobile: true, hasTouch: true, deviceScaleFactor: 2 });
  await phone.locator('.activity-tabs').getByRole('tab', { name: 'History', exact: true }).tap();
  const small = await folds(phone.locator('.history-panel .history-line[data-record="shop-1"]'), 'Activity s History on a phone');
  await small.scrollIntoViewIfNeeded();
  await laid(phone, '.history-panel', 'in Activity s History on a phone');
  await phone.screenshot({ path: `${out}/sittings-5-phone${looked}.png` });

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
