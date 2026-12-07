// A view's Sort with no sort, and every tip kept in the window (card 1062; the owner, 2026-12-07, on a Sort opened
// with none: a wide empty box holding only "+ Add a sort", its button's tip cut off at the window's edge: "this menu
// also looks weird"), on the table of builds `chartbar.mjs` draws, laid out as a table.
//
//   DAEMON=../target/debug/factory node scripts/sortmenu.mjs [out-dir]
//
// Held here, by what the page shows and by the boxes, at 1280 and 390 across:
//
//   - with no sort, Sort opens the columns to sort by, and never an editor of nothing;
//   - a sort there, the editor is as wide as what it holds, nothing of it cut;
//   - Add a sort's tip is whole inside the window;
//   - the first of two sorts taken away under a resting pointer: the remove that comes under the pointer says itself
//     in the client's tip, inside the window, its title taken while it does;
//   - the last sort taken away, Sort is the columns again;
//   - Sort's tip at the window's left and the head's last button's at its right are whole inside it.
//
// The environment variables are those of walkthrough.mjs. Run it with `SCHEME=light` too.
// `SCHEME=light` too.
import { execFile, spawn } from 'node:child_process';
import { mkdir, readdir, readFile, rm } from 'node:fs/promises';
import { homedir } from 'node:os';
import { join, resolve } from 'node:path';
import { promisify } from 'node:util';
import { chromium } from 'playwright-core';
import { blueprint, loaded } from './behaved.mjs';
import { pageCrowded } from './crowded.mjs';
import { drawerAtRest, sideSettled } from './drawer.mjs';
import { endsWithThis } from './ends.mjs';
import { unfoldAll } from './folded.mjs';
import { saysWhere } from './where.ts';

const run = promisify(execFile);
const out = resolve(process.argv[2] ?? 'shots');
const binary = resolve(process.env.DAEMON ?? '../target/debug/factory');
const repo = resolve('..');
const own = `sortmenu-${process.pid}`;
const data = join(out, `${own}-data`);
const home = join(out, `${own}-home`);
const scheme = process.env.SCHEME ?? 'dark';

const TABLES = blueprint({
  name: 'builds',
  description: 'A table of builds as a script keeps them, seen as charts three ways.',
  holds: ['projects'],
  steps: [
    {
      key: 'builds',
      do: 'collection.ensure',
      with: {
        name: 'builds',
        fields: { title: { type: 'text', required: true }, date: { type: 'date' }, began: { type: 'text' }, seconds: { type: 'number' }, kind: { type: 'choice', of: ['build', 'check', 'install'] }, result: { type: 'choice', of: ['passed', 'failed'] } },
        views: {
          over: { kind: 'chart', chart: { kind: 'scatter', x: 'date', time: 'began', y: ['seconds'], colour: 'result' } },
          kinds: { kind: 'chart', chart: { kind: 'bars', x: 'kind', count: true } },
          lines: { kind: 'chart', chart: { kind: 'lines', x: 'date', time: 'began', y: ['seconds'] } },
          all: { kind: 'table' },
        },
      },
    },
  ],
});

/** Three days of builds, eight a day, their seconds spread from a few to nine hundred. */
const BUILDS = [];
const KINDS = ['build', 'check', 'install'];
for (let day = 0; day < 3; day += 1) {
  for (let nth = 0; nth < 8; nth += 1) {
    const hour = 9 + nth;
    const at = day * 8 + nth;
    BUILDS.push({
      title: `${KINDS[at % 3]} ${at + 1}`,
      date: `2026-11-${22 + day}`,
      began: `${hour % 12 === 0 ? 12 : hour % 12}:${String((nth * 7) % 60).padStart(2, '0')}:00 ${hour < 12 ? 'AM' : 'PM'} CET`,
      seconds: [3, 40, 75, 90, 110, 130, 150, 180, 240, 400, 650, 900][(at * 5) % 12],
      kind: KINDS[at % 3],
      result: nth % 4 === 3 ? 'failed' : 'passed',
    });
  }
}

await mkdir(out, { recursive: true });
for (const dir of [data, home]) await rm(dir, { recursive: true, force: true });
await mkdir(home, { recursive: true });
const env = { ...process.env, HOME: home, XDG_CONFIG_HOME: join(home, 'config'), XDG_DATA_HOME: join(home, 'share') };
const daemon = spawn(binary, ['serve', '--workspace', 'off', '--data', data, '--listen', '127.0.0.1:0', '--adapter', 'builtin'], { cwd: repo, env, stdio: ['ignore', 'pipe', 'inherit'] });
endsWithThis(daemon);
const url = await saysWhere(daemon);
const cli = (...args) => run(binary, [...args, '--url', url], { cwd: repo, env });

let failure = null;
try {
  await cli('register', '--email', 'ada@example.com', '--name', 'Ada', '--password', 'correct horse');
  await cli('project', 'create', '--bare', 'Shop');
  await loaded(cli, home, TABLES);
  await cli('apply', 'builds', '--project', 'shop');
  const key = JSON.parse((await cli('key', 'filler', '--json')).stdout).token;
  const send = (path, body) =>
    fetch(`${url}/api${path}`, { method: 'POST', headers: { authorization: `Bearer ${key}`, 'content-type': 'application/json' }, body: JSON.stringify(body) }).then(async (answer) => {
      if (!answer.ok) throw new Error(`${path} was refused: ${answer.status} ${await answer.text()}`);
      return answer.json();
    });
  for (const fields of BUILDS) await send('/collections/shop/builds/records', { fields });
  const views = async () => (await (await fetch(`${url}/api/collections/shop/builds/views`, { headers: { authorization: `Bearer ${key}` } })).json());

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
  const until = (page, test, arg, what) => page.waitForFunction(test, arg, { timeout: 15_000 }).catch(() => expect(what, false));

  const opened = async (context, touch = false) => {
    const page = await context.newPage();
    page.setDefaultTimeout(30_000);
    page.on('pageerror', (err) => problems.push(err.message));
    await page.goto(url);
    await page.locator('.panes').or(page.getByLabel('Email')).first().waitFor();
    if (await page.getByLabel('Email').count()) {
      await page.getByLabel('Email').fill('ada@example.com');
      await page.getByLabel('Password').fill('correct horse');
      const signIn = page.getByRole('button', { name: 'Sign in', exact: true }).last();
      await (touch ? signIn.tap() : signIn.click());
    }
    await page.locator('.panes').waitFor();
    return page;
  };
  const show = async (page, touch = false) => {
    const press = (locator) => (touch ? locator.tap() : locator.click());
    if (touch) await press(page.getByRole('button', { name: 'Expand the side panel', exact: true }));
    await sideSettled(page);
    const resources = page.locator('.rail').getByRole('button', { name: 'Resources', exact: true });
    if ((await resources.getAttribute('aria-pressed')) !== 'true') await press(resources);
    await unfoldAll(page);
    const nav = page.locator('.nav');
    await nav.getByText('Shop', { exact: true }).waitFor();
    const twist = nav.getByRole('button', { name: 'Unfold Shop', exact: true });
    if (await twist.count()) await press(twist);
    await press(nav.locator('[data-project="shop"]').getByRole('button', { name: 'Builds', exact: true }).first());
    await page.getByRole('heading', { name: 'Shop builds', level: 1 }).waitFor();
  };
  const chart = (page) => page.locator('.table-main .chart-layout');
  const plot = (page) => chart(page).locator('.chart-plot');
  const tip = (page) => chart(page).locator('.chart-tip');
  const head = (page) => chart(page).locator('.chart-held');
  /** The y axis's rulings as they read, from its foot up. */
  const yTicks = (page) => chart(page).locator('.chart-tick:not(.chart-xtick):not(.chart-label)').allTextContents();
  /** The plot's box in the window: where its rulings run. */
  const area = (page) =>
    chart(page).evaluate((root) => {
      const boxes = [...root.querySelectorAll('line.chart-grid, line.chart-base')].map((one) => one.getBoundingClientRect());
      const left = Math.min(...boxes.map((one) => one.left));
      const right = Math.max(...boxes.map((one) => one.right));
      const top = Math.min(...boxes.map((one) => one.top));
      const bottom = Math.max(...boxes.map((one) => one.bottom));
      return { left, right, top, bottom, width: right - left, height: bottom - top };
    });
  /** Each point drawn, by its box's middle, and whether it is on the plot. */
  const points = (page) =>
    chart(page).evaluate((root) => {
      const boxes = [...root.querySelectorAll('line.chart-grid, line.chart-base')].map((one) => one.getBoundingClientRect());
      const [top, bottom] = [Math.min(...boxes.map((one) => one.top)), Math.max(...boxes.map((one) => one.bottom))];
      const [left, right] = [Math.min(...boxes.map((one) => one.left)), Math.max(...boxes.map((one) => one.right))];
      return [...root.querySelectorAll('.chart-mark')].map((one) => {
        const box = one.getBoundingClientRect();
        const [x, y] = [box.left + box.width / 2, box.top + box.height / 2];
        return { x, y, on: x >= left - 1 && x <= right + 1 && y >= top - 1 && y <= bottom + 1 };
      });
    });
  /** A place over the plot at least `far` from every point. */
  const emptyAt = async (page, far) => {
    const box = await area(page);
    const all = await points(page);
    for (let fy = 0.1; fy < 0.95; fy += 0.05) {
      for (let fx = 0.05; fx < 0.95; fx += 0.03) {
        const at = { x: box.left + box.width * fx, y: box.top + box.height * fy };
        if (all.every((one) => Math.hypot(one.x - at.x, one.y - at.y) >= far)) return at;
      }
    }
    throw new Error('expected a place of the plot with no point near it');
  };
  const said = async (page) => (await tip(page).innerText()).replace(/\s+/g, ' ').trim();
  const gone = (page, what) => tip(page).waitFor({ state: 'detached', timeout: 5000 }).catch(() => expect(what, false));
  const view = async (page, name) => {
    await page.getByRole('tab', { name: new RegExp(`^${name}`) }).click();
    await chart(page).locator('.chart-tick').first().waitFor();
  };
  const drag = async (page, from, to) => {
    await page.mouse.move(from.x, from.y);
    await page.mouse.down();
    await page.mouse.move((from.x + to.x) / 2, (from.y + to.y) / 2, { steps: 4 });
    await page.mouse.move(to.x, to.y, { steps: 4 });
    await chart(page).locator('.chart-zoom-box').waitFor();
    await page.mouse.up();
  };

  const sheet = (page) => page.locator('.dropdown[role="dialog"]');
  /** The tip shown, whole inside the window, saying `words`. */
  const tipInside = async (page, words, what) => {
    const tip = page.locator('.tip-said', { hasText: words });
    await tip.waitFor({ timeout: 5000 }).catch(() => expect(`${what}: a tip saying ${words}`, false));
    const box = await tip.evaluate((one) => {
      const at = one.getBoundingClientRect();
      return { left: at.left, right: at.right, top: at.top, bottom: at.bottom, width: document.documentElement.clientWidth, height: document.documentElement.clientHeight };
    });
    expect(`${what}: the tip ${words} inside the window, got ${JSON.stringify(box)}`, box.left >= 0 && box.top >= 0 && box.right <= box.width && box.bottom <= box.height);
  };
  /** Rests the pointer on `locator`, as a person does, from somewhere else. */
  const rest = async (page, locator) => {
    await page.mouse.move(2, 400);
    const box = await locator.boundingBox();
    await page.mouse.move(box.x + box.width / 2, box.y + box.height / 2, { steps: 3 });
  };

  for (const width of [1280, 390]) {
    // A mouse at either width: what a pointer resting says is what is held here.
    const context = await browser.newContext({ viewport: { width, height: 860 }, colorScheme: scheme });
    const page = await opened(context);
    await page.goto(`${url}/shop/builds`);
    await page.getByRole('tab', { name: /^All/ }).click();
    await page.locator('table.grid tbody tr[data-row]').first().waitFor();
    const sort = page.locator('.view-tools .view-sort-open');

    // ---- with no sort, Sort is the columns to sort by
    await sort.click();
    await sheet(page).and(page.getByRole('dialog', { name: 'Sort by' })).waitFor();
    expect('the columns to sort by, and no editor of nothing', (await sheet(page).getByRole('listbox', { name: 'Sort by' }).count()) === 1 && (await sheet(page).locator('.tune-add').count()) === 0);
    await page.screenshot({ path: `${out}/sortmenu-1-columns-${width}-${scheme}.png` });
    await sheet(page).locator('.tune-pick-box').fill('Seconds');
    await page.keyboard.press('Enter');

    // ---- a sort there: the editor as wide as what it holds
    await page.getByRole('dialog', { name: 'Sort this view' }).waitFor();
    const fits = await sheet(page).evaluate((one) => ({ width: one.getBoundingClientRect().width, inner: one.scrollWidth, client: one.clientWidth, held: Math.max(...[...one.querySelectorAll('.tune-sort, .tune-sort-acts')].map((part) => part.scrollWidth)) }));
    expect(`the sorts as wide as what they hold, got ${JSON.stringify(fits)}`, fits.inner <= fits.client + 1 && fits.width < 340 && fits.width <= fits.held + 40);
    await page.screenshot({ path: `${out}/sortmenu-2-sorted-${width}-${scheme}.png` });

    // ---- every tip inside the window: Add a sort's, Sort's at the left, the head's last at the right
    await rest(page, sheet(page).locator('.tune-add'));
    await tipInside(page, 'Sort rows alike in those above by another column', `Add a sort at ${width}`);
    await page.screenshot({ path: `${out}/sortmenu-3-tip-${width}-${scheme}.png` });

    // ---- a second sort, and the first taken away under a resting pointer: what comes under it says itself
    await sheet(page).locator('.tune-add').click();
    await sheet(page).locator('.tune-sort').nth(1).waitFor();
    const firstOut = sheet(page).locator('.tune-sort').nth(0).locator('.tune-remove');
    await rest(page, firstOut);
    await page.locator('.tip-said', { hasText: 'Remove this sort' }).waitFor();
    await page.mouse.down();
    await page.mouse.up();
    await until(page, () => document.querySelectorAll('.dropdown .tune-sort').length === 1, null, 'one sort left');
    await tipInside(page, 'Remove this sort', `the remove of the sort come under the resting pointer at ${width}`);
    expect('its title taken while the client says it', (await sheet(page).locator('.tune-sort .tune-remove').getAttribute('title')) === null);

    // ---- the last sort taken away: the columns again
    await page.mouse.down();
    await page.mouse.up();
    await page.getByRole('dialog', { name: 'Sort by' }).waitFor();
    expect('the columns again once no sort is left', (await sheet(page).getByRole('listbox', { name: 'Sort by' }).count()) === 1);
    await page.keyboard.press('Escape');
    await sheet(page).waitFor({ state: 'detached' });

    // ---- the tips at the window's edges: Sort's at its left, the head's last button's at its right
    await rest(page, sort);
    await tipInside(page, 'Sort:', `Sort at ${width}`);
    const last = page.locator('.view-head button[title]').last();
    const lastSays = (await last.getAttribute('title')).slice(0, 12);
    await rest(page, last);
    await tipInside(page, lastSays, `the head's last button at ${width}`);
    await context.close();
  }

  await browser.close();
  if (problems.length) throw new Error(`errors in the page:\n${problems.join('\n')}`);
} catch (err) {
  failure = err;
} finally {
  daemon.kill('SIGTERM');
  await new Promise((gone) => daemon.on('exit', gone));
  for (const dir of [data, home]) await rm(dir, { recursive: true, force: true });
}
if (failure) {
  console.error(failure);
  process.exit(1);
}
console.log(`a view's Sort: the columns with none, the sorts as wide as they hold, the columns again once the last is gone, and every tip inside the window, at 1280 and 390; pictures are in ${out}`);
