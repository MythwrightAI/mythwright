// Every select looks like the text field beside it (card 854): the same
// height, border, corners, background, padding and size of text as the search
// field, its caret small and in the text's grey (`select` in `style.css`).
//
//   DAEMON=../target/debug/factory node scripts/selectlook.mjs [out-dir]
//
// Held by the boxes and the styles the page computes: Activity's History,
// whose Who and What stand beside its search field, the same height, top and
// baseline, at each size of text and density a look may say; and every select
// on a few pages that have many (History, an agent's setup in the drawer, a
// table's Tools panel, the dialog that adds to a channel), each against a text
// field put beside it there for the measure, which takes the place's own
// styles as the select does. Run it with `SCHEME=light` too. The environment
// variables are those of walkthrough.mjs.
import { execFile, spawn } from 'node:child_process';
import { mkdir, readdir, rm } from 'node:fs/promises';
import { homedir } from 'node:os';
import { join, resolve } from 'node:path';
import { promisify } from 'node:util';
import { chromium } from 'playwright-core';
import { openAdding, pickLine } from './adding.mjs';
import { openMenu } from './agentmenu.mjs';
import { agentsPage } from './apart.mjs';
import { drawerAtRest } from './drawer.mjs';
import { endsWithThis } from './ends.mjs';
import { unfoldChannels } from './folded.mjs';
import { saysWhere } from './where.ts';

const run = promisify(execFile);
const out = resolve(process.argv[2] ?? 'shots');
const binary = resolve(process.env.DAEMON ?? '../target/debug/factory');
const repo = resolve('..');
const data = join(out, 'selectlook-data');
const home = join(out, 'selectlook-home');
const scheme = process.env.SCHEME ?? 'dark';

await mkdir(out, { recursive: true });
for (const dir of [data, home]) await rm(dir, { recursive: true, force: true });
await mkdir(home, { recursive: true });
const env = { ...process.env, HOME: home, XDG_CONFIG_HOME: join(home, 'config'), XDG_DATA_HOME: join(home, 'share') };
const daemon = spawn(binary, ['serve', '--workspace', 'off', '--data', data, '--listen', '127.0.0.1:0', '--adapter', 'builtin', '--walls', 'off'], { cwd: repo, env, stdio: ['ignore', 'pipe', 'inherit'] });
endsWithThis(daemon);
const url = await saysWhere(daemon);
const cli = (...args) => run(binary, [...args, '--url', url], { cwd: repo, env });

let failed = null;
let page = null;
try {
  await cli('register', '--email', 'ada@example.com', '--name', 'Ada', '--password', 'correct horse');
  await cli('project', 'create', '--bare', 'Shop');
  await cli('channel', 'create', 'studio', '--project', 'shop');
  await cli('agent', 'add', 'helper', '--project', 'shop', '--channel', 'studio', '--template', 'helper', '--yes');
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
  page = await (await browser.newContext({ viewport: { width: 1280, height: 860 }, colorScheme: scheme })).newPage();
  page.setDefaultTimeout(20_000);
  page.on('pageerror', (err) => problems.push(err.message));
  await page.goto(`${url}/activity`);
  await page.getByLabel('Email').fill('ada@example.com');
  await page.getByLabel('Password').fill('correct horse');
  await page.getByRole('button', { name: 'Sign in', exact: true }).last().click();
  await page.locator('.activity-tabs').getByRole('tab', { name: 'History', exact: true }).click();
  const who = page.getByLabel('Who did it');
  await who.waitFor();

  /** A select's look and a text field's, as the page computes them, and where each stands. */
  const looks = (selects) =>
    page.evaluate((selects) => {
      const of = (one) => {
        const style = getComputedStyle(one);
        const box = one.getBoundingClientRect();
        return {
          height: Math.round(box.height * 2) / 2,
          top: Math.round(box.top * 2) / 2,
          border: `${style.borderTopWidth} ${style.borderTopStyle} ${style.borderTopColor}`,
          radius: style.borderTopLeftRadius,
          background: style.backgroundColor,
          padding: `${style.paddingTop} ${style.paddingLeft}`,
          font: `${style.fontSize} ${style.fontWeight}`,
          colour: style.color,
        };
      };
      return [...document.querySelectorAll(selects)].filter((one) => one.getClientRects().length > 0 && !one.multiple && one.size <= 1).map((select) => {
        // A text field put beside it, which takes what the place says of a field as the select takes what it says.
        const field = document.createElement('input');
        field.type = 'search';
        field.value = 'x';
        for (const name of ['style']) if (select.getAttribute(name)) field.setAttribute(name, select.getAttribute(name));
        field.className = select.className;
        select.after(field);
        const them = [of(select), of(field)];
        // The caret: small, in the text's grey, at its right.
        const style = getComputedStyle(select);
        const caret = { appearance: style.appearance, image: style.backgroundImage.includes('gradient'), room: parseFloat(style.paddingRight) };
        field.remove();
        return { said: select.getAttribute('aria-label') ?? select.closest('label')?.textContent?.trim().slice(0, 30) ?? select.className, select: them[0], field: them[1], caret };
      });
    }, selects);
  /** Each select of `where` to look as the field beside it does. */
  const alike = async (where, what) => {
    const all = await looks(where);
    expect(`selects to be found ${what}`, all.length > 0);
    for (const one of all) {
      const said = `${what}: ${one.said}, got ${JSON.stringify(one)}`;
      for (const part of ['height', 'border', 'radius', 'background', 'padding', 'font']) expect(`its ${part} as the field's ${said}`, one.select[part] === one.field[part]);
      expect(`its own caret, small, drawn by the page ${said}`, one.caret.appearance === 'none' && one.caret.image && one.caret.room >= 16 && one.caret.room <= 30);
    }
    return all.length;
  };

  // ---- History: Who and What beside the search field, at each size and density ---------------------------
  const row = () =>
    page.evaluate(() => {
      const box = (one) => one.getBoundingClientRect();
      const base = (one) => {
        // Where its text sits: the middle of its box, for a one-line control, less half its line.
        const style = getComputedStyle(one);
        return box(one).top + parseFloat(style.borderTopWidth) + parseFloat(style.paddingTop);
      };
      const [who, what] = ['Who did it', 'What kind of thing'].map((label) => document.querySelector(`select[aria-label="${label}"]`));
      const find = document.querySelector('.history-search input');
      return [who, what, find].map((one) => ({ top: Math.round(box(one).top * 2) / 2, height: Math.round(box(one).height * 2) / 2, text: Math.round(base(one) * 2) / 2 }));
    });
  for (const size of ['0.9', '1', '1.2']) {
    for (const density of ['0.8', '1', '1.25']) {
      await page.evaluate(([size, density]) => {
        document.documentElement.style.setProperty('--size', size);
        document.documentElement.style.setProperty('--density', density);
      }, [size, density]);
      await page.evaluate(() => new Promise((done) => requestAnimationFrame(() => requestAnimationFrame(done))));
      const [w, k, f] = await row();
      const said = `at size ${size} and density ${density}, got ${JSON.stringify([w, k, f])}`;
      expect(`Who and What as tall as the search field, top and text level with it, ${said}`, [w, k].every((one) => one.height === f.height && one.top === f.top && one.text === f.text));
      await alike('.history-panel select', `in History ${said}`);
      if (size === '1' && density === '1') await page.locator('.history-panel').screenshot({ path: `${out}/selectlook-1-history-${scheme}.png` });
    }
  }
  await page.evaluate(() => {
    document.documentElement.style.removeProperty('--size');
    document.documentElement.style.removeProperty('--density');
  });
  await page.screenshot({ path: `${out}/selectlook-1-history-page-${scheme}.png` });

  // ---- an agent's setup in the drawer ----------------------------------------------------------------
  await agentsPage(page, out);
  await openMenu(page, 'helper');
  await page.getByRole('menuitem', { name: 'Edit…', exact: true }).click();
  await drawerAtRest(page).locator('.agent-setup').waitFor();
  const setup = await alike('.drawer .agent-setup select', 'in an agent’s setup');
  await page.screenshot({ path: `${out}/selectlook-2-setup-${scheme}.png` });
  await page.keyboard.press('Escape');

  // ---- the dialog that adds to a channel --------------------------------------------------------------
  const rail = page.locator('.rail').getByRole('button', { name: 'Channels', exact: true });
  if ((await rail.getAttribute('aria-pressed')) !== 'true') await rail.click();
  await unfoldChannels(page);
  await page.locator('.nav').getByText('studio', { exact: true }).first().click();
  await page.getByRole('heading', { name: '# studio' }).waitFor();
  const dialog = await openAdding(page);
  await pickLine(dialog, 'An agent run here');
  await dialog.getByLabel('Runs on').waitFor();
  const adding = await alike('.modal select', 'in the dialog that adds to a channel');
  await page.screenshot({ path: `${out}/selectlook-3-adding-${scheme}.png` });
  await page.keyboard.press('Escape');
  console.log(`selectlook: every select looks as the field beside it (History's, ${setup} in an agent's setup, ${adding} in the dialog that adds), its caret small and grey`);
  await browser.close();
  if (problems.length) throw new Error(`errors in the page:\n${problems.join('\n')}`);
} catch (err) {
  failed = err;
  await page?.screenshot({ path: `${out}/selectlook-0-failed.png` }).catch(() => {});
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
