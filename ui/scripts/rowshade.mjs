// A row opened from anywhere marks that row only (card 1024; the owner, 2026-12-06: "a weird highlight on the entire
// table, that shouldn't happen").
//
//   DAEMON=../target/debug/factory node scripts/rowshade.mjs [out-dir]
//
// Ada's shop has a table of interests, five rows. In dark and in light, wide and at a phone's width: a row opened from
// its own table marks that row, and the rest of the table, its empty room under the rows included, is on the page's
// ground. Then, on a page opened afresh, the table unfolded in the side panel's Resources and a row pressed there: the
// table's page opens with that row's form in the drawer, the row marked, and the rest of the table on the page's ground
// as before, never a lighter ground over the whole table. Wide, another row is pressed there with the table showing.
// The colours are read from a picture of the window (`rowshade-<scheme>-<width>-<from>.png`); at a phone's width the
// drawer lies over the whole page, so there nothing of the table is read beside it.
//
// What the owner saw was in WebKit (the desktop window on Linux, Safari), where a table's row holds nothing placed in
// it: the mark, a layer of the row's own, lay over the nearest box that is placed, the whole table under its toolbar,
// from the side panel and from the table alike. The browser here holds it to the row, so the check also reads who
// draws the mark: each cell of the row, a layer placed in it, never the row itself. The environment variables are
// those of walkthrough.mjs.
import { execFile, spawn } from 'node:child_process';
import { mkdir, readdir, rm } from 'node:fs/promises';
import { homedir } from 'node:os';
import { join, resolve } from 'node:path';
import { promisify } from 'node:util';
import { chromium } from 'playwright-core';
import { blueprint, loaded } from './behaved.mjs';
import { drawerAtRest, sideSettled } from './drawer.mjs';
import { endsWithThis } from './ends.mjs';
import { resourcesOf, unfold } from './folded.mjs';
import { saysWhere } from './where.ts';

const run = promisify(execFile);
const out = resolve(process.argv[2] ?? 'shots');
const binary = resolve(process.env.DAEMON ?? '../target/debug/factory');
const repo = resolve('..');
const own = `rowshade-${process.pid}`;
const data = join(out, `${own}-data`);
const home = join(out, `${own}-home`);

const TABLES = blueprint({
  name: 'interests',
  description: 'A table of interests.',
  holds: ['projects'],
  steps: [{ key: 'interests', do: 'collection.ensure', with: { name: 'interests', fields: { subject: { type: 'text', required: true }, kind: { type: 'choice', of: ['followed', 'adjacent'] }, note: { type: 'text' } } } }],
});
const SUBJECTS = ['NVIDIA', 'GPU programming', 'AI agents', 'Systems design', 'Rust'];

await mkdir(out, { recursive: true });
for (const dir of [data, home]) await rm(dir, { recursive: true, force: true });
await mkdir(home, { recursive: true });
const env = { ...process.env, HOME: home, XDG_CONFIG_HOME: join(home, 'config'), XDG_DATA_HOME: join(home, 'share') };
const daemon = spawn(binary, ['serve', '--workspace', 'off', '--data', data, '--listen', '127.0.0.1:0', '--adapter', 'builtin'], { cwd: repo, env, stdio: ['ignore', 'pipe', 'inherit'] });
endsWithThis(daemon);
const url = await saysWhere(daemon);
const cli = (...args) => run(binary, [...args, '--url', url], { cwd: repo, env });

let failure = null;
let browser = null;
try {
  await cli('register', '--email', 'ada@example.com', '--name', 'Ada', '--password', 'correct horse');
  await cli('project', 'create', '--bare', 'Shop');
  await loaded(cli, home, TABLES);
  await cli('apply', 'interests', '--project', 'shop');
  for (const [nth, subject] of SUBJECTS.entries()) await cli('record', 'add', 'shop', 'interests', `subject=${subject}`, `kind=${nth === 0 ? 'followed' : 'adjacent'}`, `note=About ${subject}`);
  const rows = JSON.parse((await cli('record', 'list', 'shop', 'interests', '--json')).stdout).records;
  const idOf = (subject) => rows.find((one) => one.data.subject === subject).id;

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

  /** A page signed in at `width`, the Resources panel showing (on a phone, slid out over the page). */
  const signedIn = async (scheme, width) => {
    const phone = width < 600;
    const context = await browser.newContext(phone ? { viewport: { width, height: 844 }, isMobile: true, hasTouch: true, colorScheme: scheme } : { viewport: { width, height: 900 }, colorScheme: scheme });
    const page = await context.newPage();
    page.setDefaultTimeout(30_000);
    page.on('pageerror', (err) => problems.push(err.message));
    await page.goto(url);
    await page.getByLabel('Email').fill('ada@example.com');
    await page.getByLabel('Password').fill('correct horse');
    await page.getByRole('button', { name: 'Sign in', exact: true }).last().click();
    await page.locator('.rail').waitFor({ state: 'attached' });
    return page;
  };
  /** The Resources panel showing, slid out over the page on a phone. */
  const resources = async (page, phone) => {
    if (phone && (await resourcesOf(page).count()) === 0) {
      await page.getByRole('button', { name: 'Expand the side panel', exact: true }).tap();
      await sideSettled(page);
    }
    const button = page.locator('.rail').getByRole('button', { name: 'Resources', exact: true });
    await button.waitFor();
    if ((await button.getAttribute('aria-pressed')) !== 'true') await (phone ? button.tap() : button.click());
    await resourcesOf(page).waitFor();
  };
  /** On a phone, the side panel out of the page's way once a line in it is pressed. */
  const sideAway = async (page) => {
    await page.locator('.shell > .sidebar').waitFor({ state: 'detached' });
    await sideSettled(page);
  };
  const shop = (page) => resourcesOf(page).locator('[data-project="shop"]');
  /** The line under Shop called `name`, by its name's words. */
  const line = (page, name) => shop(page).locator('.nav-row', { has: page.locator(`:scope > .nav-item > .truncate:text-is("${name}")`) }).first();
  const marked = (id) => `.view .grid tbody tr[data-row="${id}"][aria-current="true"]`;

  /**
   * What the screen shows of the table once a row is opened and its mark has swept in: the colour of its empty room
   * under the rows, of each row not opened, and of the opened one, each where no words are drawn (at the row's right,
   * past its last column's words, read from a picture of the whole window), beside the page's ground.
   */
  const grounds = async (page, opened) => {
    await page.locator(marked(opened)).waitFor();
    await drawerAtRest(page).waitFor();
    await page.evaluate(() => document.getAnimations().forEach((one) => one.finish()));
    // Pointed at nothing in the table, so that no row is lit by the pointer.
    if (!(await page.evaluate(() => matchMedia('(hover: none)').matches))) await page.mouse.move(1, 1);
    await page.evaluate(() => new Promise((drawn) => requestAnimationFrame(() => requestAnimationFrame(() => drawn()))));
    const where = await page.evaluate((opened) => {
      const scroll = document.querySelector('.view .grid-scroll');
      const grid = scroll.querySelector('.grid');
      const drawer = document.querySelector('.main > .drawer')?.getBoundingClientRect();
      const box = scroll.getBoundingClientRect();
      // What is seen of the table: left of the drawer where it lies over the page.
      const right = Math.min(box.right, drawer && drawer.width > 0 ? drawer.left : Infinity, window.innerWidth) - 4;
      const rows = [...grid.querySelectorAll(':scope > tbody > tr[data-row]')].map((tr) => {
        const cells = [...tr.children];
        const r = tr.getBoundingClientRect();
        // A spot in the row's first cell, half way down it and left of its words (a cell's padding): no words, no border.
        const first = cells[0].getBoundingClientRect();
        return { id: tr.dataset.row, x: first.left + 4, y: (r.top + r.bottom) / 2, seen: r.top >= box.top && r.bottom <= box.bottom && first.left + 4 < right };
      });
      const lastRow = grid.getBoundingClientRect();
      // The room under the table's rows and its foot, inside what scrolls it.
      const under = { x: box.left + Math.min(box.width, right - box.left) / 2, y: Math.min(box.bottom - 6, lastRow.bottom + (box.bottom - lastRow.bottom) / 2) };
      const probe = document.createElement('div');
      probe.style.cssText = 'position:fixed;left:0;top:0;width:1px;height:1px;background:var(--bg0)';
      document.body.append(probe);
      const ground = getComputedStyle(probe).backgroundColor;
      probe.remove();
      const stack = (x, y) =>
        document
          .elementsFromPoint(x, y)
          .slice(0, 6)
          .map((one) => `${one.tagName.toLowerCase()}${one.className && typeof one.className === 'string' ? `.${one.className.trim().split(/\s+/).join('.')}` : ''} ${getComputedStyle(one).backgroundColor}`);
      // Who draws the mark: a table's row holds nothing placed in it in WebKit (the desktop window on Linux, Safari), where
      // a layer of the row's own lies over the whole table, so it is the cells' (a layer in each), never the row's.
      const current = grid.querySelector(':scope > tbody > tr[aria-current="true"]');
      const mark = { own: getComputedStyle(current, '::after').content, cells: [...current.cells].map((td) => getComputedStyle(td, '::after').content !== 'none' && getComputedStyle(td).position !== 'static') };
      // On a phone the drawer lies over the whole page, and nothing of the table is seen beside it.
      const seen = right - box.left > 40;
      return { rows, under, seen, underRoom: seen && lastRow.bottom < box.bottom - 12, ground, stack: stack(under.x, under.y), dpr: window.devicePixelRatio, mark };
    }, opened);
    const picture = (await page.screenshot()).toString('base64');
    const points = [where.under, ...where.rows.filter((one) => one.seen)];
    const colours = await page.evaluate(
      async ({ picture, points, dpr }) => {
        const bytes = Uint8Array.from(atob(picture), (c) => c.charCodeAt(0));
        const image = await createImageBitmap(new Blob([bytes], { type: 'image/png' }));
        const canvas = new OffscreenCanvas(image.width, image.height);
        const drawn = canvas.getContext('2d', { willReadFrequently: true });
        drawn.drawImage(image, 0, 0);
        return points.map(({ x, y }) => [...drawn.getImageData(Math.round(x * dpr), Math.round(y * dpr), 1, 1).data.slice(0, 3)]);
      },
      { picture, points, dpr: where.dpr },
    );
    const ground = where.ground.match(/\d+/g).slice(0, 3).map(Number);
    const seenRows = where.rows.filter((one) => one.seen);
    return {
      ground,
      under: where.underRoom ? colours[0] : null,
      rows: seenRows.map((one, nth) => ({ id: one.id, colour: colours[nth + 1] })),
      stack: where.stack,
      layer: where.mark,
      seen: where.seen,
    };
  };
  const near = (a, b) => a.every((value, nth) => Math.abs(value - b[nth]) <= 2);
  /** That only the row `opened` is marked: every other row seen, and the room under them, on the page's ground. */
  const onlyItMarked = (said, got, opened) => {
    const detail = JSON.stringify(got);
    expect(`${said}: the mark drawn by each cell of the row, placed in it, never by the row itself, got ${JSON.stringify(got.layer)}`, got.layer.own === 'none' && got.layer.cells.length > 0 && got.layer.cells.every(Boolean));
    if (got.under) expect(`${said}: the table's room under its rows on the page's ground ${got.ground}, got ${got.under} (${detail})`, near(got.under, got.ground));
    const others = got.rows.filter((one) => one.id !== opened);
    expect(`${said}: rows not opened seen beside the drawer, got ${detail}`, !got.seen || others.length > 0);
    for (const one of others) expect(`${said}: the row ${one.id}, not opened, on the page's ground ${got.ground}, got ${one.colour} (${detail})`, near(one.colour, got.ground));
    const it = got.rows.find((one) => one.id === opened);
    if (it) expect(`${said}: the opened row ${opened} marked off the page's ground, got ${it.colour} (${detail})`, !near(it.colour, got.ground));
  };

  for (const scheme of ['dark', 'light']) {
    for (const width of [1280, 390]) {
      const phone = width < 600;
      const said = `${scheme}, ${width} wide`;

      // ── Opened from its own table: that row marked, the rest on the page's ground ──
      const own = await signedIn(scheme, width);
      await resources(own, phone);
      await unfold(own, 'Shop');
      await (phone ? line(own, 'Interests').locator(':scope > .nav-item').tap() : line(own, 'Interests').locator(':scope > .nav-item').click());
      const first = own.locator(`.view .grid tbody tr[data-row="${idOf('GPU programming')}"]`);
      await first.waitFor();
      if (phone) {
        await sideAway(own);
        await first.getByRole('button', { name: /^Open/ }).tap();
      } else {
        await first.hover();
        await first.locator('.grid-open').first().click();
      }
      const fromTable = await grounds(own, idOf('GPU programming'));
      await own.screenshot({ path: `${out}/rowshade-${scheme}-${width}-table.png` });
      onlyItMarked(`${said}, opened from its table`, fromTable, idOf('GPU programming'));
      await own.context().close();

      // ── Pressed in the side panel, on a page opened afresh: that row marked, the rest on the page's ground ──
      const side = await signedIn(scheme, width);
      await resources(side, phone);
      await unfold(side, 'Shop');
      await unfold(side, 'Interests');
      const pressed = line(side, 'GPU programming').locator(':scope > .nav-item');
      await (phone ? pressed.tap() : pressed.click());
      if (phone) await sideAway(side);
      const fromSide = await grounds(side, idOf('GPU programming'));
      await side.screenshot({ path: `${out}/rowshade-${scheme}-${width}-side.png` });
      onlyItMarked(`${said}, pressed in the side panel`, fromSide, idOf('GPU programming'));

      // ── Wide, another row pressed there with the table showing: it takes the mark, and still nothing else is shaded ──
      if (!phone) {
        await line(side, 'Systems design').locator(':scope > .nav-item').click();
        const again = await grounds(side, idOf('Systems design'));
        await side.screenshot({ path: `${out}/rowshade-${scheme}-${width}-side-again.png` });
        expect(`${said}: the row left unmarked`, (await side.locator(marked(idOf('GPU programming'))).count()) === 0);
        onlyItMarked(`${said}, pressed again in the side panel`, again, idOf('Systems design'));
      }
      await side.context().close();
    }
  }
  if (problems.length) throw new Error(`errors in the page:\n${problems.join('\n')}`);
} catch (err) {
  failure = err;
} finally {
  await browser?.close();
  daemon.kill();
}
if (failure) {
  console.error(failure);
  process.exit(1);
}
console.log('rowshade: a row opened from its table or from the side panel marks that row only, in dark and light, wide and on a phone');
