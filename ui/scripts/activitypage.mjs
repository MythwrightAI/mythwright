// Activity's page as it is laid out, and its rows opened (cards 1101, 1102, 1104, 1103; the owner, 2026-12-07:
// "put the Views/Members/etc under the title / make the same way our other tabbed collections are setup", "the pills
// are supposed to be above the Processes card", "when we have an open button like this it should default open a drawer
// instead of going to a new page").
//
//   DAEMON=../target/debug/factory node scripts/activitypage.mjs [out-dir]
//
// Shop has sixty processes of a blueprint of the check's own, more than a page of Processes. Held here, by what the
// page shows, by the boxes and by what is painted:
//
//   - card 1101: Activity's tabs (Processes, Recent runs, Log, History) are a row of their own under its title, at its
//     left, above the Processes card; what narrows the page (the workspace, Running and All) stays on the title's line
//     at its right; Members' tabs under its title too; at 390 the tabs under the title and inside the screen;
//   - card 1102: the Processes card's edges, left and right, are its own ground from the row of its tools to its foot:
//     no line of the page's darker ground at its left edge (nor at its right) where its table begins;
//   - card 1104: in a window 1,100 tall the card reaches the window's foot, and its count and page controls are held at
//     its bottom, in sight with the table at its top;
//   - card 1103: a process's Open opens its page in the drawer, Activity staying the tab, the drawer's head offering
//     Open in new tab; Down and Up take the drawer to the row after and back; Ctrl and the Open, and the middle
//     button, open it in a tab at once; Open in new tab opens it in a tab, the drawer put away; a run of Recent runs
//     pressed is peeked at in the drawer too; and on a phone a process's Open opens its page.
//
// Run with SCHEME=light too (`activitypage-*.png`).
import { execFile, spawn } from 'node:child_process';
import { mkdir, readdir, rm } from 'node:fs/promises';
import { homedir } from 'node:os';
import { join, resolve } from 'node:path';
import { promisify } from 'node:util';
import { chromium } from 'playwright-core';
import { blueprint, loaded } from './behaved.mjs';
import { drawerAtRest } from './drawer.mjs';
import { endsWithThis } from './ends.mjs';
import { saysWhere } from './where.ts';

const run = promisify(execFile);
const out = resolve(process.argv[2] ?? 'shots');
const binary = resolve(process.env.DAEMON ?? '../target/debug/factory');
const repo = resolve('..');
const own = `activitypage-${process.pid}`;
const data = join(out, `${own}-data`);
const home = join(out, `${own}-home`);
const scheme = process.env.SCHEME ?? 'dark';
const MANY = 60;

const KEPT = blueprint({
  name: 'kept',
  description: 'Keeps a table of notes.',
  holds: ['projects'],
  steps: [{ key: 'notes', do: 'collection.ensure', with: { name: 'notes', fields: { title: { type: 'text', required: true } } } }],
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
try {
  await cli('register', '--email', 'ada@example.com', '--name', 'Ada', '--password', 'correct horse');
  await cli('project', 'create', 'Shop', '--bare');
  await loaded(cli, home, KEPT);
  for (let nth = 1; nth <= MANY; nth += 1) await cli('apply', 'kept', '--project', 'shop', '--key', `kept-${String(nth).padStart(2, '0')}`);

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
  const context = await browser.newContext({ viewport: { width: 1280, height: 860 }, colorScheme: scheme });
  const page = await context.newPage();
  page.on('pageerror', (err) => problems.push(err.message));
  await page.goto(url);
  await page.getByLabel('Email').fill('ada@example.com');
  await page.getByLabel('Password').fill('correct horse');
  await page.getByRole('button', { name: 'Sign in', exact: true }).last().click();
  await page.locator('.rail').waitFor();
  const view = page.locator('.view:not([data-away])');
  const panel = view.locator('.processes-panel');
  const rows = panel.locator('table.grid tbody tr[data-row]');
  const activity = async (on = page) => {
    await on.goto(`${url}/activity`);
    await on.locator('.view:not([data-away]) .processes-panel table.grid tbody tr[data-row]').nth(3).waitFor();
  };
  await activity();

  // ── Card 1101: the tabs under the title, at its left, above the card; what narrows on the title's line ──
  /** Where the head's parts stand: the title, the row of tabs, what narrows the page, and the card under them. */
  const laidOut = (on, tabs, under) =>
    on.evaluate(
      ([tabs, under]) => {
        const view = document.querySelector('.view:not([data-away])');
        const box = (el) => {
          const one = el.getBoundingClientRect();
          return { left: one.left, right: one.right, top: one.top, bottom: one.bottom, middle: (one.top + one.bottom) / 2 };
        };
        const head = view.querySelector('.view-head');
        const title = box(head.querySelector('h1'));
        const row = box(view.querySelector(`${tabs} > .view-tabs-list`));
        const card = under ? view.querySelector(under) : null;
        const narrowing = [...head.querySelectorAll(':scope > select.narrow, :scope > .pills, :scope > .narrow')].map(box);
        const inner = head.getBoundingClientRect().right - parseFloat(getComputedStyle(head).paddingRight);
        return { title, row, card: card && box(card), narrowing, inner, room: innerWidth };
      },
      [tabs, under],
    );
  const tabsUnder = (at, what) => {
    expect(`${what}: the tabs on a row of their own under the title, at its left, got ${JSON.stringify(at)}`, at.row.top >= at.title.bottom - 0.5 && Math.abs(at.row.left - at.title.left) <= 2);
    if (at.card) expect(`${what}: the tabs above the card they show, got ${JSON.stringify(at)}`, at.row.bottom <= at.card.top + 0.5);
  };
  const desk = await laidOut(page, '.activity-tabs', '.processes-panel');
  tabsUnder(desk, 'Activity');
  expect(`Activity: the workspace, Running and All on the title's line, after it, at its right, got ${JSON.stringify(desk)}`, desk.narrowing.length === 2 && desk.narrowing.every((one) => Math.abs(one.middle - desk.title.middle) <= 6 && one.left > desk.title.right) && Math.abs(Math.max(...desk.narrowing.map((one) => one.right)) - desk.inner) <= 2);
  await page.screenshot({ path: `${out}/activitypage-head-${scheme}.png`, clip: { x: 296, y: 37, width: 984, height: 260 } });
  // Members' tabs under its title too, at its Agents, whose choice of whose agents is on the title's line.
  await page.goto(`${url}/agents`);
  await view.locator('.members-tabs').waitFor();
  tabsUnder(await laidOut(page, '.members-tabs', '.members-panel'), 'Members');
  await page.screenshot({ path: `${out}/activitypage-members-${scheme}.png`, clip: { x: 296, y: 37, width: 984, height: 260 } });
  await activity();

  // ── Card 1102: the card's edges are its own ground, no darker line where its table begins ──
  const painted = await (async () => {
    const shot = await page.screenshot();
    return page.evaluate(async (data) => {
      const card = document.querySelector('.view:not([data-away]) .processes-panel');
      const tools = card.querySelector('.view-tools').getBoundingClientRect();
      const edge = card.getBoundingClientRect();
      const image = new Image();
      image.src = `data:image/png;base64,${data}`;
      await image.decode();
      const canvas = document.createElement('canvas');
      [canvas.width, canvas.height] = [image.width, image.height];
      const pen = canvas.getContext('2d');
      pen.drawImage(image, 0, 0);
      const at = (x, y) => [...pen.getImageData(Math.round(x), Math.round(y), 1, 1).data.slice(0, 3)].join(',');
      const ground = at(edge.left + 6, edge.top + 6);
      // The right edge read inside the room at its right and short of the scrollbar, which is the table's own.
      const off = [];
      for (const x of [edge.left + 4, edge.left + 10, edge.right - 14, edge.right - 18]) {
        for (let y = tools.bottom - 4; y < Math.min(edge.bottom - 4, innerHeight - 2); y += 1) if (at(x, y) !== ground) off.push(`${Math.round(x)},${Math.round(y)}=${at(x, y)}`);
      }
      return { ground, off: off.slice(0, 8), count: off.length };
    }, shot.toString('base64'));
  })();
  expect(`the card's ground at its left and right edges from its tools to its foot, nothing darker, got ${JSON.stringify(painted)}`, painted.count === 0);
  const card = await panel.boundingBox();
  await page.screenshot({ path: `${out}/activitypage-edge-${scheme}.png`, clip: { x: card.x - 4, y: card.y + 60, width: 220, height: 160 } });

  // ── Card 1104: the card reaches the window's foot, its count and pages held at its bottom ──
  await page.setViewportSize({ width: 1280, height: 1100 });
  await page.waitForFunction(() => innerHeight === 1100);
  const footed = await page.evaluate(() => {
    const view = document.querySelector('.view:not([data-away])');
    const card = view.querySelector('.processes-panel').getBoundingClientRect();
    const pager = view.querySelector('.processes-panel .pager');
    const count = view.querySelector('.processes-panel .grid-count');
    const box = (el) => el && { top: el.getBoundingClientRect().top, bottom: el.getBoundingClientRect().bottom };
    return { foot: view.getBoundingClientRect().bottom, card: { top: card.top, bottom: card.bottom }, pager: box(pager), count: box(count), scrolled: view.querySelector('.processes-panel .grid-scroll').scrollTop };
  });
  expect(`the card within 32px of the window's foot, got ${JSON.stringify(footed)}`, footed.foot - footed.card.bottom <= 32 && footed.card.bottom <= footed.foot);
  expect(`its count and pages held in sight at its bottom with the table at its top, got ${JSON.stringify(footed)}`, footed.pager && footed.count && footed.scrolled === 0 && footed.pager.bottom <= footed.card.bottom && footed.pager.top >= footed.card.bottom - 64 && footed.count.top >= footed.card.bottom - 64);
  await page.screenshot({ path: `${out}/activitypage-foot-${scheme}.png` });
  await page.setViewportSize({ width: 1280, height: 860 });
  await page.waitForFunction(() => innerHeight === 860);

  // ── Card 1103: a process's Open peeks at its page in the drawer ──
  const tabCount = () => page.locator('.panes > .tabs [role="tab"]').count();
  const tabsBefore = await tabCount();
  const drawer = drawerAtRest(page);
  const rowOf = (key) => rows.filter({ hasText: key }).first();
  const peeked = async (key, what) => {
    await drawer.locator('.process-peek').waitFor({ timeout: 15_000 }).catch(() => expect(`${what}: the process's page in the drawer`, false));
    await page.waitForFunction((key) => document.querySelector('.drawer[data-rest] .process-peek')?.textContent.includes(key), key, { timeout: 15_000 }).catch(async () => expect(`${what}: the drawer on ${key}, got ${(await drawer.innerText()).slice(0, 200)}`, false));
  };
  await rowOf('kept-58').hover();
  await rowOf('kept-58').locator('.cell-opens').first().click();
  await peeked('kept-58', 'Open');
  expect('Activity still the tab, and no tab more', (await tabCount()) === tabsBefore && (await view.locator('.activity-tabs').count()) === 1);
  expect("the drawer's head offering Open in new tab", (await drawer.getByRole('button', { name: 'Open in new tab', exact: true }).count()) === 1);
  await page.screenshot({ path: `${out}/activitypage-peek-${scheme}.png` });
  // Down and Up go to the row after and back, in the order the table shows them.
  const order = await rows.evaluateAll((all) => all.map((one) => one.textContent));
  const at = order.findIndex((one) => one.includes('kept-58'));
  const after = order[at + 1].match(/kept-\d\d/)?.[0];
  await page.locator('body').press('ArrowDown');
  await peeked(after, 'Down');
  await page.locator('body').press('ArrowUp');
  await peeked('kept-58', 'Up');
  // Open in new tab opens the page in a tab, the drawer put away.
  await drawer.getByRole('button', { name: 'Open in new tab', exact: true }).click();
  await drawer.waitFor({ state: 'detached' });
  await page.locator('.panes > .tabs [role="tab"][aria-selected="true"]', { hasText: 'kept' }).waitFor();
  expect('a tab more for the process', (await tabCount()) === tabsBefore + 1);
  // Ctrl and the Open, and the middle button, open it in a tab at once.
  await activity();
  const before = await tabCount();
  await rowOf('kept-55').hover();
  await rowOf('kept-55').locator('.cell-opens').first().click({ modifiers: ['Control'] });
  await page.waitForFunction((n) => document.querySelectorAll('.panes > .tabs [role="tab"]').length === n, before + 1, { timeout: 15_000 }).catch(() => expect('Ctrl and Open to open a tab at once', false));
  expect('no drawer for Ctrl and Open', (await page.locator('.drawer').count()) === 0);
  await activity();
  const middle = await tabCount();
  await rowOf('kept-54').hover();
  await rowOf('kept-54').locator('.cell-opens').first().click({ button: 'middle' });
  await page.waitForFunction((n) => document.querySelectorAll('.panes > .tabs [role="tab"]').length === n, middle + 1, { timeout: 15_000 }).catch(() => expect('the middle button on Open to open a tab at once', false));
  // A run of Recent runs is peeked at in the drawer too.
  await activity();
  await view.locator('.activity-tabs').getByRole('tab', { name: 'Recent runs', exact: true }).click();
  const runRow = view.locator('tr[data-run]').first();
  await runRow.click();
  await drawer.locator('.run-peek').waitFor({ timeout: 15_000 }).catch(() => expect('a run pressed peeked at in the drawer', false));
  expect('Activity still on Recent runs under the drawer', (await view.locator('.activity-tabs [aria-selected="true"]').innerText()).trim() === 'Recent runs');
  await page.keyboard.press('Escape');
  await drawer.waitFor({ state: 'detached' });

  // ── At a phone's width ──
  const small = await (await browser.newContext({ storageState: await context.storageState(), viewport: { width: 390, height: 844 }, isMobile: true, hasTouch: true, colorScheme: scheme })).newPage();
  small.on('pageerror', (err) => problems.push(err.message));
  await activity(small);
  const phone = await laidOut(small, '.activity-tabs', '.processes-panel');
  tabsUnder(phone, 'Activity at 390');
  expect(`at 390 the tabs inside the screen, got ${JSON.stringify(phone)}`, phone.row.left >= 0 && phone.row.right <= phone.room + 0.5);
  await small.screenshot({ path: `${out}/activitypage-phone-${scheme}.png` });
  // A process's Open there opens its page, as the drawer would have the whole screen.
  const smallRow = small.locator('.view:not([data-away]) .processes-panel table.grid tbody tr[data-row]').filter({ hasText: 'kept-56' }).first();
  await smallRow.locator('.cell-opens').first().tap();
  await small.locator('.view:not([data-away]) .blueprint-page, .view:not([data-away]) [data-process]').first().waitFor({ timeout: 15_000 }).catch(() => expect('on a phone, the process opened as its page', false));
  expect('no drawer on a phone', (await small.locator('.drawer').count()) === 0);
  await small.screenshot({ path: `${out}/activitypage-phone-opened-${scheme}.png` });

  if (problems.length) throw new Error(`errors in the page:\n${problems.join('\n')}`);
} catch (err) {
  failed = err;
  await browser?.contexts()[0]?.pages()[0]?.screenshot({ path: `${out}/activitypage-failed-${scheme}.png` }).catch(() => {});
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
console.log(`pictures are in ${out}`);
