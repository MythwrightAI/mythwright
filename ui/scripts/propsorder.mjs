// A table's properties in an order people choose (card 1138, `views/carrylines.tsx`), as Notion's: a row of Shop's
// `articles` opened in its tab, its Rating carried by the grip at the left of its line below its last property, and
// there for everybody: read again (a reload) it is still last, the table's grid has the column last too (a view that
// says no order of its own follows the table's), and `mw table column` says it stands last. Then Url moved one line up
// from the keyboard (Alt and an arrow on its grip). At 1280 and at a phone's 390 across. Each grip has a little room
// of its own between it and its name, and nothing of it past the panel's edge (card 1210); a press on a grip moves
// nothing and saves nothing, a hand's wander of a pixel or two included, and Escape while a line is carried puts it
// back; each grip is beside its own line after a line was put elsewhere (card 1211). `grips.mjs` reads them.
//
//   DAEMON=../target/debug/factory node scripts/propsorder.mjs [out-dir]
//
// The environment variables are those of walkthrough.mjs.
import { execFile, spawn } from 'node:child_process';
import { mkdir, readdir, rm } from 'node:fs/promises';
import { homedir } from 'node:os';
import { join, resolve } from 'node:path';
import { promisify } from 'node:util';
import { chromium } from 'playwright-core';
import { blueprint, loaded } from './behaved.mjs';
import { endsWithThis } from './ends.mjs';
import { gripsAstray, middleOf, placings } from './grips.mjs';
import { saysWhere } from './where.ts';

const run = promisify(execFile);
const out = resolve(process.argv[2] ?? 'shots');
const binary = resolve(process.env.DAEMON ?? '../target/debug/factory');
const repo = resolve('..');
const own = `propsorder-${process.pid}`;
const data = join(out, `${own}-data`);
const home = join(out, `${own}-home`);
const scheme = process.env.SCHEME ?? 'dark';
const TABLES = blueprint({
  name: 'reading',
  holds: ['projects', 'records'],
  steps: [
    {
      key: 'articles',
      do: 'collection.ensure',
      with: {
        name: 'articles',
        fields: { title: { type: 'text', required: true }, url: { type: 'text' }, rating: { type: 'choice', of: ['1', '2', '3', '4', '5'] }, notes: { type: 'text' }, read: { type: 'flag' } },
        views: { rows: { kind: 'table' } },
      },
    },
  ],
});

await mkdir(out, { recursive: true });
for (const dir of [data, home]) await rm(dir, { recursive: true, force: true });
await mkdir(home, { recursive: true });
const env = { ...process.env, HOME: home, XDG_CONFIG_HOME: join(home, 'config'), XDG_DATA_HOME: join(home, 'share') };
const daemon = spawn(binary, ['serve', '--workspace', 'off', '--data', data, '--listen', '127.0.0.1:0', '--adapter', 'builtin'], { cwd: repo, env, stdio: ['ignore', 'pipe', 'inherit'] });
endsWithThis(daemon);
const url = await saysWhere(daemon);
const cli = (...args) => run(binary, [...args, '--url', url], { cwd: repo, env });

let failed = null;
let browser = null;
const pages = [];
try {
  await cli('register', '--email', 'ada@example.com', '--name', 'Ada', '--password', 'correct horse');
  await cli('project', 'create', '--bare', 'Shop');
  await loaded(cli, home, TABLES);
  await cli('apply', 'reading', '--project', 'shop');
  await cli('record', 'add', 'shop', 'articles', 'title=Queues and their tails', 'url=http://127.0.0.1:9/queues');
  const id = 'shop-articles-1';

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
  const opened = async (width, at) => {
    const context = await browser.newContext({ viewport: { width, height: 860 }, colorScheme: scheme });
    const page = await context.newPage();
    page.setDefaultTimeout(20_000);
    pages.push(page);
    page.on('pageerror', (err) => problems.push(err.message));
    await page.goto(at);
    await page.getByLabel('Email').fill('ada@example.com');
    await page.getByLabel('Password').fill('correct horse');
    await page.getByRole('button', { name: 'Sign in', exact: true }).last().click();
    return page;
  };
  /** The row's properties in its tab, by name, in the order they are drawn, once `last` is drawn last. */
  const order = async (page, last) => {
    const props = page.locator('.row-tab .row-props');
    await props.locator(`[data-prop="${last}"]`).waitFor();
    await page.waitForFunction((last) => [...document.querySelectorAll('.row-tab .row-props [data-prop]')].at(-1)?.getAttribute('data-prop') === last, last);
    return props.locator('[data-prop]').evaluateAll((all) => all.map((one) => one.getAttribute('data-prop')));
  };

  // ── Carried by its grip below the last property ──────────────────────────────────────────────────────────────────
  const page = await opened(1280, `${url}/shop/articles/${id}`);
  const before = await order(page, 'url');
  expect(`the row's properties as its table shows them, title first, got ${JSON.stringify(before)}`, JSON.stringify(before) === '["title","rating","read","notes","url"]');
  const line = (name) => page.locator(`.row-tab .row-props [data-prop="${name}"]`);
  await line('rating').hover();
  const grip = line('rating').getByRole('button', { name: 'Move Rating' });
  await grip.waitFor().catch(() => {
    throw new Error('expected a grip at the left of a property, to carry it to another line');
  });
  await page.screenshot({ path: `${out}/propsorder-1-grip-1280-${scheme}.png` });
  const props = page.locator('.row-tab .row-props');
  const placed = placings(page);
  const drawn = () => props.locator('[data-prop]').evaluateAll((all) => all.map((one) => one.getAttribute('data-prop')));
  // A frame drawn: whatever a press or a key changed is on the page by then.
  const framed = () => page.evaluate(() => new Promise((then) => requestAnimationFrame(() => requestAnimationFrame(then))));
  // Each grip in the gutter at the left of its own name, with a little room between them, nothing of it past the
  // panel's edge (card 1210).
  let astray = await gripsAstray(props, 1280);
  expect(`each grip beside its own line, with room of its own: ${astray.join('; ')}`, astray.length === 0);

  // ── A press is no move; Escape puts a line carried back (card 1211) ───────────────────────────────────────────────
  const held = await middleOf(grip);
  await page.mouse.move(held.x, held.y);
  await page.mouse.down();
  await page.mouse.up();
  // As a hand presses: the pointer wanders a pixel or two before it is let go.
  await page.mouse.down();
  await page.mouse.move(held.x + 1, held.y + 2);
  await page.mouse.move(held.x, held.y + 1);
  await framed();
  expect(`nothing moved while the grip is only pressed, got ${JSON.stringify(await drawn())}`, JSON.stringify(await drawn()) === JSON.stringify(before));
  await page.mouse.up();
  await framed();
  expect(`a press alone moving nothing and saving nothing, got ${JSON.stringify(await drawn())} and ${placed.count} saved`, JSON.stringify(await drawn()) === JSON.stringify(before) && placed.count === 0);
  const toUrl = await line('url').locator('dt').boundingBox();
  await page.mouse.move(held.x, held.y);
  await page.mouse.down();
  for (let step = 1; step <= 6; step += 1) await page.mouse.move(held.x, held.y + ((toUrl.y + toUrl.height + 6 - held.y) * step) / 6);
  await page.waitForFunction(() => [...document.querySelectorAll('.row-tab .row-props [data-prop]')].at(-1)?.getAttribute('data-prop') === 'rating');
  await page.keyboard.press('Escape');
  await framed();
  await page.mouse.up();
  await framed();
  expect(`Escape putting Rating back where it was, nothing saved, got ${JSON.stringify(await drawn())} and ${placed.count} saved`, JSON.stringify(await drawn()) === JSON.stringify(before) && placed.count === 0);
  const from = await grip.boundingBox();
  const to = await line('url').locator('dt').boundingBox();
  await page.mouse.move(from.x + from.width / 2, from.y + from.height / 2);
  await page.mouse.down();
  for (let step = 1; step <= 8; step += 1) await page.mouse.move(from.x + from.width / 2, from.y + ((to.y + to.height + 6 - from.y) * step) / 8);
  await page.mouse.up();
  expect('Rating drawn last once it is let go', JSON.stringify(await order(page, 'rating')) === '["title","read","notes","url","rating"]');
  expect(`the order saved once, as it was let go, got ${placed.count}`, placed.count === 1);
  await line('rating').hover();
  await page.screenshot({ path: `${out}/propsorder-2-moved-1280-${scheme}.png` });
  astray = await gripsAstray(props, 1280);
  expect(`each grip beside its own line once Rating was put last: ${astray.join('; ')}`, astray.length === 0);

  // ── Read again, and everywhere the table is read ─────────────────────────────────────────────────────────────────
  await page.reload();
  expect('Rating still last once the page is read again', JSON.stringify(await order(page, 'rating')) === '["title","read","notes","url","rating"]');
  await page.goto(`${url}/shop/articles`);
  await page.locator('table.grid tr[data-row]').first().waitFor();
  const heads = await page.locator('table.grid thead th').evaluateAll((all) => all.map((one) => one.textContent.trim()).filter(Boolean));
  const at = (word) => heads.findIndex((one) => one.includes(word));
  expect(`the grid's Rating after its Url, as the table's order says, got ${JSON.stringify(heads)}`, at('Rating') > at('Url') && at('Url') > at('Notes') && at('Notes') > at('Read'));
  const listed = (await cli('table', 'column', 'shop', 'articles', 'url', '--after', 'notes')).stdout;
  expect(`mw saying the order it now stands in, got ${listed}`, listed.includes('stands among: title, read, notes, url, rating'));

  // ── From the keyboard: Url one line up ───────────────────────────────────────────────────────────────────────────
  await page.goto(`${url}/shop/articles/${id}`);
  await order(page, 'rating');
  await line('url').hover();
  await line('url').getByRole('button', { name: 'Move Url' }).focus();
  await page.keyboard.press('Alt+ArrowUp');
  await page.waitForFunction(() => [...document.querySelectorAll('.row-tab .row-props [data-prop]')].map((one) => one.getAttribute('data-prop')).join(' ') === 'title read url notes rating');

  // ── At a phone's width: the same order, and a grip on each line within the screen ──────────────────────────────
  const narrow = await opened(390, `${url}/shop/articles/${id}`);
  expect('the same order at 390', JSON.stringify(await order(narrow, 'rating')) === '["title","read","url","notes","rating"]');
  const grips = await narrow.locator('.row-tab .row-props .carry-grip').evaluateAll((all) => all.map((one) => one.getBoundingClientRect().toJSON()));
  expect(`a grip on each property but the title, within the screen, got ${JSON.stringify(grips)}`, grips.length === 4 && grips.every((one) => one.left >= 0 && one.right <= 390));
  astray = await gripsAstray(narrow.locator('.row-tab .row-props'), 390);
  expect(`each grip beside its own line at 390, with room of its own: ${astray.join('; ')}`, astray.length === 0);
  await narrow.screenshot({ path: `${out}/propsorder-3-moved-390-${scheme}.png`, fullPage: true });

  if (problems.length) throw new Error(`errors in the page:\n${problems.join('\n')}`);
  console.log('propsorder: a property carried below the last by its grip, kept for everybody (read again, the grid, mw), and one line up from the keyboard, at 1280 and 390');
} catch (err) {
  failed = err;
  for (const [nth, page] of pages.entries()) await page.screenshot({ path: `${out}/propsorder-failed-${nth}.png` }).catch(() => undefined);
} finally {
  await browser?.close();
  daemon.kill('SIGTERM');
  await new Promise((gone) => daemon.on('exit', gone));
  for (const dir of [data, home]) await rm(dir, { recursive: true, force: true });
}
if (failed) {
  console.error(failed);
  process.exit(1);
}
