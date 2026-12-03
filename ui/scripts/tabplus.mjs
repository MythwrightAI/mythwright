// The row of tabs' + sits snug beside the last tab and on the middle of the row (card 831; the owner, 2026-12-03: "move
// the + button to the left and up a bit so it looks more polished next to the last tab"), held by element boxes.
//
//   DAEMON=../target/debug/factory node scripts/tabplus.mjs [out-dir]
//
// Ada has Shop. With Start alone (the last tab shown), with Shop's page beside it and Start shown (the last tab not
// shown), and with Shop shown again: the + (its pointed-at box, `::before`) begins no more than 4 px past the last tab,
// the tab shown drawn over it so its right foot is whole, and its sign clear of that foot; and the + it draws is on
// the middle of the row (the room over the tabs too) within a pixel, and no lower than the tab's name. Run plainly and with `LOOK` (the sizes and densities,
// `LOOK="size=largest density=compact"`, `LOOK="size=smaller density=roomy"`), dark and light. Pictures are
// `tabplus-*.png`. The environment variables are those of walkthrough.mjs; several may run at once.
import { execFile, spawn } from 'node:child_process';
import { mkdir, readdir, rm } from 'node:fs/promises';
import { homedir } from 'node:os';
import { join, resolve } from 'node:path';
import { promisify } from 'node:util';
import { chromium } from 'playwright-core';
import { sideAtRest } from './drawer.mjs';
import { endsWithThis } from './ends.mjs';
import { saysWhere } from './where.ts';

const run = promisify(execFile);
const out = resolve(process.argv[2] ?? 'shots');
const binary = resolve(process.env.DAEMON ?? '../target/debug/factory');
const repo = resolve('..');
const own = `tabplus-${process.pid}`;
const data = join(out, `${own}-data`);
const home = join(out, `${own}-home`);
const looked = process.env.LOOK ? `-${process.env.LOOK.replace(/\W+/g, '-')}` : '';

await mkdir(out, { recursive: true });
for (const dir of [data, home]) await rm(dir, { recursive: true, force: true });
await mkdir(home, { recursive: true });
const env = { ...process.env, HOME: home, XDG_CONFIG_HOME: join(home, 'config'), XDG_DATA_HOME: join(home, 'share') };
const daemon = spawn(binary, ['serve', '--workspace', 'off', '--data', data, '--listen', '127.0.0.1:0', '--adapter', 'builtin'], { cwd: repo, env, stdio: ['ignore', 'pipe', 'inherit'] });
endsWithThis(daemon);
const url = await saysWhere(daemon);
const cli = (...args) => run(binary, [...args, '--url', url], { cwd: repo, env, maxBuffer: 1 << 24 });

let failure = null;
let browser = null;
try {
  await cli('register', '--email', 'ada@example.com', '--name', 'Ada', '--password', 'correct horse');
  await cli('project', 'create', '--bare', 'Shop');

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

  /** The last tab, its right foot where it is shown, and the +, by their boxes. */
  const boxes = (page) =>
    page.evaluate(() => {
      const row = document.querySelector('.panes > .tabs');
      const tabs = [...row.querySelectorAll('.tab[data-key]')];
      const last = tabs.at(-1);
      const plus = row.querySelector('.tabs-new');
      const sign = plus.querySelector('svg');
      const words = last.querySelector('.truncate');
      const strip = row.getBoundingClientRect();
      const box = (one) => {
        const at = one.getBoundingClientRect();
        return { left: at.left, right: at.right, top: at.top, bottom: at.bottom, middle: (at.top + at.bottom) / 2 };
      };
      const pill = getComputedStyle(plus, '::before');
      const plusBox = box(plus);
      const shown = last.getAttribute('aria-selected') === 'true';
      const foot = shown ? parseFloat(getComputedStyle(last, '::after').width) : 0;
      const z = (one) => Number(getComputedStyle(one).zIndex) || 0;
      const over = z(last) > z(plus);
      return {
        last: box(last),
        words: box(words),
        shown,
        foot,
        over,
        plus: plusBox,
        pillLeft: plusBox.left + parseFloat(pill.left),
        sign: box(sign),
        row: { top: strip.top, bottom: strip.bottom, middle: (strip.top + strip.bottom) / 2 },
        keys: tabs.map((one) => one.dataset.key),
      };
    });

  for (const scheme of ['dark', 'light']) {
    const context = await browser.newContext({ viewport: { width: 1280, height: 800 }, colorScheme: scheme });
    const page = await context.newPage();
    page.setDefaultTimeout(30_000);
    page.on('pageerror', (err) => problems.push(err.message));
    await page.goto(url);
    await page.getByLabel('Email').fill('ada@example.com');
    await page.getByLabel('Password').fill('correct horse');
    await page.getByRole('button', { name: 'Sign in', exact: true }).last().click();
    await sideAtRest(page).waitFor();
    await page.locator('.panes > .tabs .tabs-new').waitFor();

    /** Holds the + beside the last tab and on the row's middle, said as `what`. */
    const held = async (what, keys) => {
      await page.waitForFunction((keys) => [...document.querySelectorAll('.panes > .tabs .tab[data-key]')].map((one) => one.dataset.key).join() === keys, keys);
      await page.mouse.move(900, 600);
      await page.evaluate(() => new Promise((drawn) => requestAnimationFrame(() => requestAnimationFrame(drawn))));
      const at = await boxes(page);
      const said = JSON.stringify(at);
      const after = at.last.right;
      expect(`${what} (${scheme}${looked}): the +'s box no more than 4 px past the last tab, got ${said}`, at.pillLeft - after >= -0.5 && at.pillLeft - after <= 4);
      // The tab shown is drawn over the +, its right foot whole (its feet take no pointer, so they are known by the order they are drawn in).
      expect(`${what} (${scheme}${looked}): the tab shown drawn over the +, got ${said}`, !at.shown || at.over);
      expect(`${what} (${scheme}${looked}): the +'s sign clear of the shown tab's foot, got ${said}`, !at.shown || at.sign.left >= after + at.foot - 0.5 || at.sign.bottom <= at.last.bottom - at.foot + 0.5);
      expect(`${what} (${scheme}${looked}): the + on the middle of the row, got ${said}`, Math.abs(at.sign.middle - at.row.middle) <= 1);
      expect(`${what} (${scheme}${looked}): the + no lower than the tab's name, got ${said}`, at.sign.middle <= at.words.middle + 0.5);
      expect(`${what} (${scheme}${looked}): the + inside the row, got ${said}`, at.sign.top >= at.row.top - 0.5 && at.sign.bottom <= at.row.bottom + 0.5);
      return at;
    };
    await held('with Start alone, shown', 'home');
    await page.screenshot({ path: `${out}/tabplus-1-start-${scheme}${looked}.png`, clip: { x: 0, y: 0, width: 860, height: 80 } });
    await page.goto(`${url}/shop`);
    await page.locator('.panes > .tabs .tab[data-key="project:shop"][aria-selected="true"]').waitFor();
    await held("with Shop's page beside Start, shown", 'home,project:shop');
    await page.locator('.panes > .tabs .tab[data-key="home"]').click();
    await page.locator('.panes > .tabs .tab[data-key="home"][aria-selected="true"]').waitFor();
    await held('with Start shown and Shop last, not shown', 'home,project:shop');
    await page.screenshot({ path: `${out}/tabplus-2-beside-${scheme}${looked}.png`, clip: { x: 0, y: 0, width: 860, height: 80 } });
    await context.close();
  }
  if (problems.length) throw new Error(`errors in the page:\n${problems.join('\n')}`);
} catch (err) {
  failure = err;
} finally {
  await browser?.close().catch(() => {});
  daemon.kill('SIGTERM');
  await new Promise((gone) => daemon.on('exit', gone));
  for (const dir of [data, home]) await rm(dir, { recursive: true, force: true });
}
if (failure) {
  console.error(failure);
  process.exit(1);
}
console.log(`the + sits snug beside the last tab and on the middle of the row; pictures are in ${out}`);
