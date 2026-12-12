// The top of the client in a browser (card 1255): no row of tabs and no
// bar over the page, no bell, and the program's mark the rail's last item.
//
//   DAEMON=../target/debug/factory node scripts/webchrome.mjs [out-dir]
//
// This check's pages are a browser's (`windowed.ts` leaves it out), at 1280
// wide and at a phone's 390, and one more is told it is the desktop window,
// as the window tells it (`window.desktop`, `src/desktop.ts`). In a browser
// there is no row of tabs, no bar over what shows and no bell: the page's
// own head is the top of the page. The mark is the rail's last item, under
// System's gear (card 1295; at its top from card 1255), and opens the About
// page as it did. The inbox's place on
// the rail has the grey dot of what waits in the box, one count of every
// line, what names her with the rest (card 1307: there is no notifications
// panel), each line opening what it is of. What a line of the side
// panel opens shows in place of what showed; with Ctrl it opens in a new
// tab of the browser's own at its address. At a phone's width the same
// holds, the rail coming with the side panel by its button. In the window
// the row of tabs is there as it was, with its + and no bell, and the mark
// is on the rail there too. Everything is found by element boxes and by
// what the page shows. The environment variables are those of
// walkthrough.mjs; `LOOK` as every check.
//
// As the list of checks said it (docs/working/client-checks.md, moved here by card 1331):
// (card 1255) in a browser at 1280 and at a phone's 390, no row of tabs, no bar
// over the page and no bell, the page's own head at the top of its place; the
// program's mark the rail's last place, under System, as wide as it and on its
// line, opening the About page with its name as its tip; the inbox's place
// counting a conversation and a message that names her as one count, its one
// dot grey over its own corner; no Notifications line at the inbox's head, the
// mention a line of the box, which opens its channel and is read; a board and
// then Activity opened from the side panel each in place of what showed, one
// view at its address; Ctrl-click opening a new browser page at the board's
// clean address, the first page unchanged; at 390 the side panel's button
// saying something waits and bringing the rail with the mark over Channels.
// Then a page told it is the desktop window as the window tells it: the row of
// tabs at the top with its + and no bell and no mark, the mark on the rail, and
// a board opened from the side panel adding a tab.
import { execFile, spawn } from 'node:child_process';
import { mkdir, readdir, rm } from 'node:fs/promises';
import { homedir } from 'node:os';
import { join, resolve } from 'node:path';
import { promisify } from 'node:util';
import { chromium } from 'playwright-core';
import { endsWithThis } from './ends.mjs';
import { unfold, unfoldAll } from './folded.mjs';
import { pageCrowded } from './crowded.mjs';
import { sideSettled } from './drawer.mjs';
import { showInbox, waitsUnread } from './notified.mjs';
import { saysWhere } from './where.ts';

const run = promisify(execFile);
const out = resolve(process.argv[2] ?? 'shots');
const binary = resolve(process.env.DAEMON ?? '../target/debug/factory');
const repo = resolve('..');
// Each run of this check has folders of its own, so that several can be run at once.
const own = `webchrome-${process.pid}`;
const data = join(out, `${own}-data`);
const home = join(out, `${own}-home`);
const hers = join(out, `${own}-home-nell`);
const shop = join(out, `${own}-shop`);

await mkdir(out, { recursive: true });
for (const dir of [data, home, hers, shop]) await rm(dir, { recursive: true, force: true });
for (const dir of [home, hers]) await mkdir(dir, { recursive: true });
const daemon = spawn(binary, ['serve', '--workspace', 'off', '--data', data, '--listen', '127.0.0.1:0', '--adapter', 'builtin'], {
  cwd: repo,
  stdio: ['ignore', 'pipe', 'inherit'],
});
endsWithThis(daemon);
const url = await saysWhere(daemon);
const as = (dir) => ({ ...process.env, HOME: dir, XDG_CONFIG_HOME: join(dir, 'config') });
const cli = (...args) => run(binary, [...args, '--url', url], { cwd: repo, env: as(home) });
const nell = (...args) => run(binary, [...args, '--url', url], { cwd: repo, env: as(hers) });

/** What the desktop window says to the page as it loads it, as `windowed.ts` says it for the checks run as the window. */
function asTheWindow() {
  if (globalThis.top !== globalThis) return;
  globalThis.ipc = { postMessage: () => undefined };
  globalThis.desktop = { frame: 'system', awake: 0 };
}

let failed = null;
let shown = null;
try {
  await cli('register', '--email', 'ada@example.com', '--name', 'Ada', '--password', 'correct horse');
  await cli('tier', 'premium');
  const code = (await cli('invite', 'nell@example.com')).stdout.split('\n')[0].replace('invitation code: ', '').trim();
  await nell('register', '--email', 'nell@example.com', '--name', 'Nell', '--password', 'correct horse', '--invite', code);
  await cli('project', 'create', 'Shop', '--bare', '--path', shop);
  await cli('apply', 'std/board', '--project', 'shop');
  await cli('channel', 'create', 'general');
  await cli('board', 'add', 'shop', 'Count the till');
  // What waits on Ada: a conversation Nell wrote to her, and a message that names her, both in her box.
  await nell('to', 'ada', '--subject', 'Quince', 'the', 'quince', 'is', 'in');
  await nell('post', 'general', '@ada', 'the', 'medlar', 'is', 'news');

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
  const signedIn = async (how, window = false) => {
    const context = await browser.newContext({ ...how, colorScheme: process.env.SCHEME ?? 'dark' });
    if (window) await context.addInitScript(asTheWindow);
    const page = await context.newPage();
    shown = page;
    page.on('pageerror', (err) => problems.push(err.message));
    await page.goto(url);
    await page.getByLabel('Email').fill('ada@example.com');
    await page.getByLabel('Password').fill('correct horse');
    await page.getByRole('button', { name: 'Sign in', exact: true }).last().click();
    await page.locator('.panes .view').first().waitFor();
    return { context, page };
  };
  const rail = (page, called) => page.locator('.rail').getByRole('button', { name: called, exact: true });
  // The Resources panel shown, everything in it unfolded, and the project's own fold open.
  const resourcesShown = async (page, press = 'click') => {
    const button = rail(page, 'Resources');
    if ((await button.getAttribute('aria-pressed')) !== 'true') await button[press]();
    await page.getByRole('navigation', { name: 'Resources' }).waitFor();
    await unfoldAll(page);
    await unfold(page, 'Shop');
  };
  // The program's mark on the rail: called About and the program's name, as its tip says.
  const about = async (page) => `About ${await page.evaluate(async () => (await (await fetch('/api/meta')).json()).name)}`;
  // No row of tabs, no bar over the page and no bell, in a browser: the first thing in the page's place is the page.
  const bare = async (page, width) => {
    const found = await page.evaluate(() => {
      const box = (one) => (one ? one.getBoundingClientRect() : null);
      return {
        rows: document.querySelectorAll('.panes > .tabs, .panes > [role="tablist"], .tabs-new, .tabs-tail, .tabs-split').length,
        bars: [...document.querySelectorAll('.placebar')].map((bar) => ({ marks: bar.querySelectorAll('.tabs-about, .bell, .rail-about').length })),
        bell: document.querySelectorAll('.bell, .bell-log, button[aria-label^="Notifications"]').length,
        main: box(document.querySelector('.main')),
        view: box(document.querySelector('.panes > .view')),
      };
    });
    expect(`no row of tabs in a browser at ${width} wide, got ${found.rows} of its parts`, found.rows === 0);
    expect(`no bell at ${width} wide, got ${found.bell}`, found.bell === 0);
    // At a phone's width what brings the side panel over the page stays over it (the rail goes with the panel there); it holds no mark and no bell.
    if (width > 600) expect(`no bar over the page at ${width} wide: the page's own head is its top, got ${JSON.stringify(found)}`, found.bars.length === 0 && Math.abs(found.view.top - found.main.top) <= 0.5);
    else expect(`no mark and no bell over the page at ${width} wide, got ${JSON.stringify(found.bars)}`, found.bars.every((bar) => bar.marks === 0));
  };
  // The mark the rail's last item, under System's gear (card 1295): as wide as the others and on their line, inside the rail.
  const markLast = async (page, where) => {
    const called = await about(page);
    const found = await page.evaluate(() => {
      const box = (one) => (one ? one.getBoundingClientRect().toJSON() : null);
      const strip = document.querySelector('.rail');
      const places = [...strip.querySelectorAll(':scope > button')];
      return {
        strip: box(strip),
        names: places.map((one) => one.getAttribute('aria-label')),
        mark: box(strip.querySelector('.rail-about')),
        drawn: strip.querySelector('.rail-about svg')?.querySelectorAll('path').length ?? 0,
        system: box(places.find((one) => one.getAttribute('aria-label') === 'System')),
        elsewhere: document.querySelectorAll('.tabs-about').length,
      };
    });
    const { mark, system, strip } = found;
    expect(`${where}: the mark the rail's last place and System the one before, got ${JSON.stringify(found.names)}`, found.names.at(-1) === called && found.names.at(-2) === 'System' && found.names[0] === 'Channels');
    expect(`${where}: the mark drawn, and nowhere else, got ${JSON.stringify(found)}`, found.drawn > 0 && found.elsewhere === 0);
    expect(
      `${where}: the mark under System, as wide as it and on its line, inside the rail, got ${JSON.stringify({ mark, system, strip })}`,
      mark.top >= system.bottom - 0.5 && mark.bottom <= strip.bottom + 0.5 && Math.abs(mark.left - system.left) < 0.5 && Math.abs(mark.width - system.width) < 0.5 && mark.left >= strip.left - 0.5 && mark.right <= strip.right + 0.5,
    );
    expect(`${where}: the mark's tip to say what it opens`, (await rail(page, called).getAttribute('data-tip')) === called);
  };
  // The inbox's place on the rail: what waits in the box, by its name and its grey dot, one count of every line (card
  // 1307): the conversation and, until it is read, what names her.
  const inboxDot = async (page, where, unread = 1) => {
    const tray = page.locator('.rail .rail-inbox');
    await waitsUnread(page);
    await page.waitForFunction((unread) => document.querySelector('.rail .rail-inbox')?.getAttribute('aria-label') === `Inbox, ${unread} unread`, unread, { timeout: 8000 }).catch(async () => {
      throw new Error(`${where}: expected the inbox's place to say ${unread} wait, got "${await tray.getAttribute('aria-label')}"`);
    });
    const dot = await tray.evaluate((place) => {
      const probe = document.createElement('span');
      probe.style.color = 'var(--unread)';
      document.body.append(probe);
      const unread = getComputedStyle(probe).color;
      probe.remove();
      const box = place.getBoundingClientRect();
      const dots = [...place.querySelectorAll('.inbox-dot')].map((one) => ({ ground: getComputedStyle(one).backgroundColor, box: one.getBoundingClientRect().toJSON() }));
      return { unread, box: box.toJSON(), dots, label: place.getAttribute('aria-label') };
    });
    expect(
      `${where}: one grey dot over the inbox's own corner, never orange, got ${JSON.stringify(dot)}`,
      dot.dots.length === 1 && dot.dots[0].ground !== dot.unread && dot.dots[0].box.left >= dot.box.left - 0.5 && dot.dots[0].box.right <= dot.box.right + 0.5 && dot.dots[0].box.top < dot.box.top + dot.box.height / 2,
    );
  };
  // What shows: the path of the address bar, and each view on the page by the key of what it is of.
  const showing = async (page, path, key, what) => {
    await page
      .waitForFunction(([path, key]) => location.pathname === path && [...document.querySelectorAll('.panes > .view')].map((view) => view.dataset.tab).join(' ') === key, [path, key], { timeout: 8000 })
      .catch(async () => {
        const got = await page.evaluate(() => ({ path: location.pathname, views: [...document.querySelectorAll('.panes > .view')].map((view) => view.dataset.tab) }));
        throw new Error(`${what}: expected ${path} showing ${key} alone, got ${JSON.stringify(got)}`);
      });
  };

  // ---- a browser at 1280 wide
  {
    const { context, page } = await signedIn({ viewport: { width: 1280, height: 800 } });
    expect("the page to be a browser's, told nothing of the window", await page.evaluate(() => window.desktop === undefined));
    await page.screenshot({ path: `${out}/webchrome-1-1280.png` });
    await bare(page, 1280);
    await markLast(page, 'at 1280 wide');
    await inboxDot(page, 'at 1280 wide', 2);
    expect(`nothing over anything else at 1280 wide: ${(await pageCrowded(page)).join('; ')}`, (await pageCrowded(page)).length === 0);

    // The mark opens the About page, in place.
    await rail(page, await about(page)).click();
    await showing(page, '/about', 'about', 'the mark pressed');

    // What names her is a line of the inbox with the rest (card 1307), no Notifications line at its head, and it
    // opens what it is of.
    await page.locator('.rail .rail-inbox').click();
    const box = page.getByRole('navigation', { name: 'Inbox' });
    await box.waitFor();
    expect('no Notifications line at the inbox\'s head', (await box.locator('.notices-entry').count()) === 0);
    await page.screenshot({ path: `${out}/webchrome-2-inbox.png` });
    const named = (await showInbox(page)).locator('.inbox-line.unread[data-kind="named"]', { hasText: 'medlar' });
    await named.waitFor();
    await page.screenshot({ path: `${out}/webchrome-3-named-in-the-inbox.png` });
    await named.locator('.inbox-open').click();
    await page.waitForFunction(() => /^\/channels\//.test(location.pathname) && document.querySelectorAll('.panes > .view').length === 1, null, { timeout: 8000 });
    await waitsUnread(page, false, 'named');

    // Opened from the side panel, a thing shows in place of what showed: one view, at its address.
    await resourcesShown(page);
    const resources = page.getByRole('navigation', { name: 'Resources' });
    const shopTree = resources.locator('[data-project="shop"]');
    await shopTree.getByRole('button', { name: /^\W*Board$/ }).click();
    await showing(page, '/shop/board', 'board:shop', 'the board opened from the side panel');
    await resources.getByRole('button', { name: /^\W*Activity$/ }).click();
    await showing(page, '/activity', 'activity', 'Activity opened in place of the board');
    await bare(page, 1280);
    await page.screenshot({ path: `${out}/webchrome-4-replaced.png` });

    // With Ctrl, in a new tab of the browser's own at the thing's clean address, the page it was pressed on unchanged.
    const [other] = await Promise.all([context.waitForEvent('page'), shopTree.getByRole('button', { name: /^\W*Board$/ }).click({ modifiers: ['Control'] })]);
    await other.waitForLoadState();
    await showing(other, '/shop/board', 'board:shop', 'the board opened by Ctrl in a new tab');
    expect(`the new tab at the board's clean address, got ${other.url()}`, new URL(other.url()).pathname === '/shop/board' && new URL(other.url()).search === '' && new URL(other.url()).hash === '');
    await bare(other, 1280);
    await showing(page, '/activity', 'activity', 'the page Ctrl was pressed on, unchanged');
    await other.close();
    await context.close();
  }

  // ---- a browser at a phone's width, Ada named once more, the first read at 1280: the conversation and the second wait
  await nell('post', 'general', '@ada', 'the', 'sloe', 'too');
  {
    const { context, page } = await signedIn({ viewport: { width: 390, height: 844 }, isMobile: true, hasTouch: true, deviceScaleFactor: 2 });
    await page.screenshot({ path: `${out}/webchrome-5-390.png` });
    await bare(page, 390);
    // The rail is away with the side panel there: their button brings both, and says something waits while anything does.
    const menu = page.getByRole('button', { name: 'Expand the side panel', exact: true });
    await page.locator('.tabs-side-waiting').waitFor();
    await menu.tap();
    await sideSettled(page);
    await markLast(page, 'at a phone\'s width');
    await inboxDot(page, 'at a phone\'s width', 2);
    await page.screenshot({ path: `${out}/webchrome-6-390-rail.png` });
    await resourcesShown(page, 'tap');
    await page.getByRole('navigation', { name: 'Resources' }).locator('[data-project="shop"]').getByRole('button', { name: /^\W*Board$/ }).tap();
    await showing(page, '/shop/board', 'board:shop', 'the board opened from the side panel at a phone\'s width');
    await sideSettled(page);
    await bare(page, 390);
    expect(`nothing over anything else at a phone's width: ${(await pageCrowded(page)).join('; ')}`, (await pageCrowded(page)).length === 0);
    await page.screenshot({ path: `${out}/webchrome-7-390-board.png` });
    await context.close();
  }

  // ---- the desktop window, which keeps its row of tabs
  {
    const { context, page } = await signedIn({ viewport: { width: 1280, height: 800 } }, true);
    expect('the page to be told it is the window', await page.evaluate(() => window.desktop?.frame === 'system'));
    const row = page.locator('.panes > .tabs[role="tablist"]');
    await row.locator('.tab').first().waitFor();
    const found = await page.evaluate(() => {
      const box = (one) => (one ? one.getBoundingClientRect().toJSON() : null);
      const strip = document.querySelector('.panes > .tabs');
      return {
        row: box(strip),
        main: box(document.querySelector('.main')),
        plus: box(strip.querySelector('.tabs-new')),
        bell: document.querySelectorAll('.bell').length,
        tail: strip.querySelectorAll('.tabs-about, .tabs-tail').length,
      };
    });
    expect(`the row of tabs at the top of the window, with its +, got ${JSON.stringify(found)}`, Math.abs(found.row.top - found.main.top) <= 0.5 && found.row.height > 20 && found.plus && found.plus.width > 0);
    expect(`no bell and no mark in the row, got ${JSON.stringify(found)}`, found.bell === 0 && found.tail === 0);
    await markLast(page, 'in the window');
    await inboxDot(page, 'in the window', 2);
    const tabs = await row.locator('.tab').count();
    await resourcesShown(page);
    await page.getByRole('navigation', { name: 'Resources' }).locator('[data-project="shop"]').getByRole('button', { name: /^\W*Board$/ }).click();
    await page.waitForFunction((before) => document.querySelectorAll('.panes > .tabs .tab').length === before + 1, tabs, { timeout: 8000 });
    await page.screenshot({ path: `${out}/webchrome-8-window.png` });
    await context.close();
  }
  expect(`no errors on the page: ${problems.join('; ')}`, problems.length === 0);
  await browser.close();
} catch (err) {
  failed = err;
  await shown?.screenshot({ path: `${out}/webchrome-failed.png` }).catch(() => undefined);
} finally {
  daemon.kill('SIGTERM');
  await new Promise((gone) => daemon.on('exit', gone));
  for (const dir of [data, home, hers, shop]) await rm(dir, { recursive: true, force: true });
}
if (failed) {
  console.error(failed);
  process.exit(1);
}
console.log(`pictures are in ${out}`);
