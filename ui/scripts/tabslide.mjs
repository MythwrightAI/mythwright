// The mark under the tab chosen, and beside the place pressed on the rail,
// slides to the one chosen next (`views/slidemark.tsx`, `slidemark.ts`).
//
//   DAEMON=../target/debug/factory node scripts/tabslide.mjs [out-dir]
//
// Ada, who owns the factory, with a card on a board. In the card's drawer
// the row of tabs has one mark, placed under Details as the drawer comes
// in without moving to get there. History pressed: the mark's box, read
// in the page at every frame, is part of the way between Details and
// History on its way, and comes to rest with its left and width those of
// History to within a pixel, while no tab moves as it goes. The same
// with the keys (Ctrl and Page Down, to Attachments). A file attached
// from the terminal makes Attachments wider by its count, and the mark is
// as wide; a comment from the terminal makes Comments wider, which moves
// History along, and the mark goes with it. With less motion asked for,
// it is never anywhere between. The tab chosen draws no line of its own,
// and the mark is the colour that line was. On the rail, Extensions pressed
// from Channels: the mark is part of the way down between, and comes to
// rest beside Extensions at its middle, clear of it; pressed again, the
// panel goes and so does the mark; Pages pressed then, it is beside
// Pages from the first frame it is seen. Every row of tabs on the page
// has one mark and no more. The drawer's tabs and the rail again on a
// phone. The environment variables are those of walkthrough.mjs, and `LOOK`.
//
// As the list of checks said it (docs/working/client-checks.md, moved here by card 1331):
// the mark of a row of tabs slides (*The mark of a row of tabs slides* in
// `client.md`): in a card's drawer it is under Details from the first frame,
// without moving; History pressed, and Attachments by Ctrl and Page Down, its
// box read in the page at every frame is part of the way between, at rest its
// left and width the tab's within a pixel, with no tab moving as it goes; a
// count from the terminal widening Attachments, and one widening Comments
// before History, it follows; with reduced motion it is never between; the tab
// chosen draws no line of its own and the mark is the words' colour, never the
// accent (card 811); one mark to every row of tabs and to the rail; on the rail
// it slides from Channels to Extensions and rests beside it, goes with the
// panel and is beside Topics from its first frame after; the drawer and the
// rail again at a phone's width.
import { execFile, spawn } from 'node:child_process';
import { mkdir, readdir, rm, writeFile } from 'node:fs/promises';
import { homedir } from 'node:os';
import { join, resolve } from 'node:path';
import { promisify } from 'node:util';
import { chromium } from 'playwright-core';
import { drawerAtRest, sideSettled } from './drawer.mjs';
import { endsWithThis } from './ends.mjs';
import { saysWhere } from './where.ts';

const run = promisify(execFile);
const out = resolve(process.argv[2] ?? 'shots');
const binary = resolve(process.env.DAEMON ?? '../target/debug/factory');
const repo = resolve('..');
const data = join(out, 'tabslide-data');
const home = join(out, 'tabslide-home');
const looked = process.env.LOOK ? '-looked' : '';

await mkdir(out, { recursive: true });
for (const dir of [data, home]) await rm(dir, { recursive: true, force: true });
await mkdir(home, { recursive: true });
const env = { ...process.env, HOME: home, XDG_CONFIG_HOME: join(home, 'config'), XDG_DATA_HOME: join(home, 'share') };
const daemon = spawn(binary, ['serve', '--workspace', 'off', '--data', data, '--listen', '127.0.0.1:0', '--adapter', 'builtin'], { cwd: repo, env, stdio: ['ignore', 'pipe', 'inherit'] });
endsWithThis(daemon);
const url = await saysWhere(daemon);
const cli = (...args) => run(binary, [...args, '--url', url], { cwd: repo, env });

/** The card's drawer's row of tabs, and the rail. */
const TABS = '.drawer .card-tabs [role="tablist"]';
const RAIL = '.shell > .rail';

/**
 * Starts reading, at every frame, where the mark of `row` is and where its tabs are, each in the row's own content
 * (so that a row scrolled as a tab is brought into sight reads the same), until the one `chosen` finds is chosen and
 * the mark has been at rest at it for three frames, or five seconds have gone. What it read is `window.slid`.
 */
const reading = (page, row, chosen, axis) =>
  page.evaluate(
    ([row, chosen, axis]) => {
      const list = document.querySelector(row);
      const mark = list.querySelector(':scope > .slide-mark');
      const inside = (one) => {
        const box = one.getBoundingClientRect();
        const frame = list.getBoundingClientRect();
        return { left: box.left - frame.left - list.clientLeft + list.scrollLeft, top: box.top - frame.top - list.clientTop + list.scrollTop, width: box.width, height: box.height };
      };
      const tabs = () => [...list.querySelectorAll('[role="tab"], .rail-button')].map(inside);
      const picked = (one) => one.getAttribute('aria-selected') === 'true' || one.getAttribute('aria-pressed') === 'true';
      const at = (box, tab) => (axis === 'x' ? Math.abs(box.left - tab.left) <= 1 && Math.abs(box.width - tab.width) <= 1 : Math.abs(box.top + box.height / 2 - (tab.top + tab.height / 2)) <= 1);
      const shown = () => getComputedStyle(mark).display !== 'none';
      const samples = [];
      const before = { mark: inside(mark), shown: shown() };
      window.slid = new Promise((done) => {
        const began = performance.now();
        let still = 0;
        const step = () => {
          const target = list.querySelector(chosen);
          const sample = { mark: inside(mark), shown: shown(), moving: mark.getAnimations().length, tabs: tabs(), chosen: !!target && picked(target), tab: target ? inside(target) : null };
          samples.push(sample);
          still = sample.chosen && sample.shown && !sample.moving && at(sample.mark, sample.tab) ? still + 1 : 0;
          if (still >= 3 || performance.now() - began > 5000) return done({ before, samples, rested: still >= 3 });
          requestAnimationFrame(step);
        };
        requestAnimationFrame(step);
      });
    },
    [row, chosen, axis],
  );

/** What `act` does to the mark of `row`, read frame by frame until it rests at the one `chosen` finds. */
async function slid(page, row, chosen, axis, act) {
  // From where it is at rest: a slide before this one, still going, is not where this one starts.
  await page.waitForFunction((row) => document.querySelector(row)?.querySelector(':scope > .slide-mark')?.getAnimations().length === 0, row, { timeout: 10000 });
  await reading(page, row, chosen, axis);
  await act();
  return page.evaluate(() => window.slid);
}

/** The frames in which the mark was part of the way between where it was and where it came to rest, clear of both. */
const between = ({ before, samples }, axis) => {
  const key = axis === 'x' ? 'left' : 'top';
  const last = samples.at(-1);
  const [from, to] = [before.mark[key], last.mark[key]];
  const [low, high] = [Math.min(from, to), Math.max(from, to)];
  return samples.filter((one) => one.shown && one.mark[key] > low + 1 && one.mark[key] < high - 1).length;
};

let failed = null;
let lastPage = null;
try {
  await cli('register', '--email', 'ada@example.com', '--name', 'Ada', '--password', 'correct horse');
  await cli('project', 'create', '--bare', 'Shop');
  await cli('apply', 'std/board', '--project', 'shop');
  await cli('board', 'add', 'shop', 'Fix the till');
  const log = join(home, 'till.log');
  await writeFile(log, 'the till said no\n');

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
  const signedIn = async (how) => {
    const context = await browser.newContext({ ...how, colorScheme: process.env.SCHEME ?? 'dark' });
    const page = await context.newPage();
    lastPage = page;
    page.on('pageerror', (err) => problems.push(err.message));
    await page.goto(url);
    await page.getByLabel('Email').fill('ada@example.com');
    await page.getByLabel('Password').fill('correct horse');
    await page.getByRole('button', { name: 'Sign in', exact: true }).last().click();
    await page.locator('.rail').waitFor({ state: 'attached' });
    return page;
  };
  /** Where the mark of the drawer's tabs is, from the moment it is put on the page until the drawer is at rest, against the tab chosen: the furthest apart, in pixels. */
  const watchFirst = (page) =>
    page.evaluate(() => {
      window.firstApart = null;
      const seen = new MutationObserver(() => {
        const list = document.querySelector('.drawer .card-tabs [role="tablist"]');
        const mark = list?.querySelector(':scope > .slide-mark');
        if (!mark) return;
        seen.disconnect();
        let most = 0;
        let frames = 0;
        const step = () => {
          const [box, tab] = [mark.getBoundingClientRect(), list.querySelector('[aria-selected="true"]').getBoundingClientRect()];
          most = Math.max(most, Math.abs(box.left - tab.left), Math.abs(box.width - tab.width), mark.getAnimations().length ? 99 : 0);
          frames += 1;
          if (frames >= 20) window.firstApart = most;
          else requestAnimationFrame(step);
        };
        step();
      });
      seen.observe(document.body, { childList: true, subtree: true });
    });
  const opened = async (page, tap = false) => {
    await page.evaluate(() => (location.hash = '#/board/shop'));
    const card = page.locator('.board .card', { hasText: 'Fix the till' });
    await card.waitFor();
    await watchFirst(page);
    await (tap ? card.tap() : card.click());
    const drawer = drawerAtRest(page);
    await drawer.getByRole('tab', { name: 'Details', exact: true }).waitFor();
    await page.waitForFunction(() => window.firstApart !== null, null, { timeout: 10000 });
    const apart = await page.evaluate(() => window.firstApart);
    expect(`the drawer's mark under Details from the first frame it is on the page, without moving to get there, got ${apart}px apart`, apart <= 1);
    return drawer;
  };
  const tab = (page, which) => page.locator(`${TABS} [role="tab"][data-tab="${which}"]`);
  /** Every row of tabs on the page has one mark and no more, and the tab chosen in it draws no line of its own. */
  const oneEach = async (page, what) => {
    const rows = await page.evaluate(() =>
      [...document.querySelectorAll('[role="tablist"]')]
        .filter((row) => row.querySelector('.view-tab, .iconpick-shelf'))
        .map((row) => ({ name: row.getAttribute('aria-label'), marks: row.querySelectorAll('.slide-mark').length, own: [...row.querySelectorAll('[aria-selected="true"]')].map((one) => getComputedStyle(one).boxShadow).filter((shadow) => shadow !== 'none') })),
    );
    expect(`rows of tabs ${what}`, rows.length > 0);
    for (const row of rows) {
      expect(`one mark in the row "${row.name}" ${what}, got ${row.marks}`, row.marks === 1);
      expect(`no line of its own under the tab chosen in "${row.name}" ${what}, got ${row.own.join(', ')}`, row.own.length === 0);
    }
    expect(`one mark on the rail ${what}`, (await page.locator(`${RAIL} .slide-mark`).count()) === 1);
  };
  /** The mark of a row came to rest at the tab chosen and, where it moved, went part of the way between on its way. */
  const sliding = (said, what, axis = 'x', { moves = true } = {}) => {
    const last = said.samples.at(-1);
    expect(`the mark to come to rest ${what}, got ${JSON.stringify(last?.mark)} for ${JSON.stringify(last?.tab)}`, said.rested);
    const part = between(said, axis);
    if (moves) expect(`the mark part of the way between ${what} in at least two frames, got ${part} of ${said.samples.length}`, part >= 2);
    else expect(`the mark never part of the way between ${what}, got ${part} frames of ${said.samples.length}`, part === 0);
    // No tab moves while the mark goes: from the first frame the tab is chosen to the last, each is where it was. With
    // less motion asked for there is no going, and every change of the page's style comes a frame late (`style.css`
    // makes every transition a hundredth of a millisecond long), the tab made bold as it is chosen among them.
    if (!moves) return;
    const from = said.samples.find((one) => one.chosen);
    const moved = from.tabs.findIndex((box, at) => Math.abs(box.left - last.tabs[at].left) > 0.5 || Math.abs(box.top - last.tabs[at].top) > 0.5 || Math.abs(box.width - last.tabs[at].width) > 0.5);
    expect(`no tab to move as the mark goes ${what}, but tab ${moved} moved, from ${JSON.stringify(from.tabs[moved])} to ${JSON.stringify(last.tabs[moved])}`, moved === -1);
  };
  /** The mark of the drawer's tabs at rest under the tab chosen, its left and width the tab's within a pixel. */
  const restsUnder = (page, which, what) =>
    page
      .waitForFunction(
        ([row, which]) => {
          const list = document.querySelector(row);
          const [mark, tab] = [list.querySelector(':scope > .slide-mark'), list.querySelector(`[data-tab="${which}"]`)];
          if (!tab || tab.getAttribute('aria-selected') !== 'true' || mark.getAnimations().length) return false;
          const [box, under] = [mark.getBoundingClientRect(), tab.getBoundingClientRect()];
          return Math.abs(box.left - under.left) <= 1 && Math.abs(box.width - under.width) <= 1;
        },
        [TABS, which],
        { timeout: 10000 },
      )
      .catch(() => {
        throw new Error(`expected the mark under ${which} ${what}`);
      });

  // ── The drawer's tabs, by the pointer, by the keys, as counts come, and with less motion ──
  const page = await signedIn({ viewport: { width: 1280, height: 860 } });
  const drawer = await opened(page);
  await oneEach(page, 'with the drawer open');
  // The mark is the colour the tab's own line is drawn in: the accent (the owner, 2026-12-03, bringing it back after card 811).
  const colours = await page.evaluate((row) => {
    const probe = document.createElement('span');
    probe.style.background = 'var(--accent)';
    document.body.append(probe);
    const accent = getComputedStyle(probe).backgroundColor;
    probe.remove();
    return { accent, mark: getComputedStyle(document.querySelector(`${row} > .slide-mark`)).backgroundColor };
  }, TABS);
  expect(`the mark in the accent, got ${colours.mark} for ${colours.accent}`, colours.mark === colours.accent);
  sliding(await slid(page, TABS, '[data-tab="@history"]', 'x', () => tab(page, '@history').click()), 'from Details to History');
  await page.screenshot({ path: `${out}/tabslide-1-history${looked}.png` });
  await tab(page, '@history').focus();
  sliding(await slid(page, TABS, '[data-tab="@attachments"]', 'x', () => page.keyboard.press('Control+PageDown')), 'from History to Attachments by the keys');
  expect('the keyboard on Attachments', await tab(page, '@attachments').evaluate((one) => document.activeElement === one));

  const narrow = (await tab(page, '@attachments').boundingBox()).width;
  await cli('record', 'attach', 'shop-1', log);
  await tab(page, '@attachments').filter({ hasText: 'Attachments (1)' }).waitFor();
  await restsUnder(page, '@attachments', 'once its count made Attachments wider');
  const wide = (await tab(page, '@attachments').boundingBox()).width;
  expect(`Attachments wider by its count, from ${narrow} to ${wide}`, wide > narrow + 4);

  await tab(page, '@history').click();
  await restsUnder(page, '@history', 'pressed');
  const was = (await tab(page, '@history').boundingBox()).x;
  await cli('record', 'comment', 'shop-1', 'The till is fixed.');
  await tab(page, '@comments').filter({ hasText: /\(1\)/ }).waitFor();
  await restsUnder(page, '@history', 'once a count made Comments wider and moved History along');
  const now = (await tab(page, '@history').boundingBox()).x;
  expect(`History moved along by Comments' count, from ${was} to ${now}`, now > was + 4);

  await page.emulateMedia({ reducedMotion: 'reduce' });
  sliding(await slid(page, TABS, '[data-tab="details"]', 'x', () => tab(page, 'details').click()), 'from History to Details with less motion asked for', 'x', { moves: false });
  expect('nothing sliding with less motion asked for', (await page.evaluate(() => window.slid)).samples.every((one) => one.moving === 0));
  await page.emulateMedia({ reducedMotion: 'no-preference' });

  // ── The rail ──
  const place = (page, name) => page.locator(RAIL).getByRole('button', { name, exact: true });
  const pressed = (name) => `.rail-button[aria-label="${name}"]`;
  if ((await place(page, 'Channels').getAttribute('aria-pressed')) !== 'true') await place(page, 'Channels').click();
  await sideSettled(page);
  const down = await slid(page, RAIL, pressed('Extensions'), 'y', () => place(page, 'Extensions').click());
  sliding(down, 'from Channels to Extensions on the rail', 'y');
  const [mark, packages] = [down.samples.at(-1).mark, down.samples.at(-1).tab];
  expect(`the rail's mark beside Extensions and clear of it, got ${JSON.stringify(mark)} for ${JSON.stringify(packages)}`, mark.left + mark.width <= packages.left + 0.5 && mark.top >= packages.top && mark.top + mark.height <= packages.top + packages.height);
  // The rail's mark is the accent, as a row of tabs' is (the owner,
  // 2026-12-03: "this accent bar on the side rail was changed to white, it was orange before?").
  const railColours = await page.evaluate((rail) => {
    const probe = document.createElement('div');
    probe.style.background = 'var(--accent)';
    document.body.append(probe);
    const accent = getComputedStyle(probe).backgroundColor;
    probe.remove();
    return { accent, mark: getComputedStyle(document.querySelector(`${rail} .slide-mark`)).backgroundColor };
  }, RAIL);
  expect(`the rail's mark in the accent, got ${railColours.mark} for ${railColours.accent}`, railColours.mark === railColours.accent);
  await page.screenshot({ path: `${out}/tabslide-2-rail${looked}.png` });
  await place(page, 'Extensions').click();
  await sideSettled(page);
  expect('no mark on the rail with nothing pressed', (await page.locator(`${RAIL} .slide-mark`).evaluate((one) => getComputedStyle(one).display)) === 'none');
  const back = await slid(page, RAIL, pressed('Pages'), 'y', () => place(page, 'Pages').click());
  expect(`the rail's mark to rest beside Pages`, back.rested);
  const away = back.samples.filter((one) => one.shown && one.tab && Math.abs(one.mark.top + one.mark.height / 2 - (one.tab.top + one.tab.height / 2)) > 1);
  expect(`the rail's mark beside Pages from the first frame it is seen, with nothing pressed before, got ${away.length} frames elsewhere`, away.length === 0);
  await sideSettled(page);
  await oneEach(page, 'with the rail and the drawer');
  expect('the drawer still open', await drawer.isVisible());

  // ── On a phone ──
  const phone = await signedIn({ viewport: { width: 390, height: 844 }, isMobile: true, hasTouch: true });
  await opened(phone, true);
  sliding(await slid(phone, TABS, '[data-tab="@attachments"]', 'x', () => tab(phone, '@attachments').tap()), 'from Details to Attachments on a phone');
  await phone.screenshot({ path: `${out}/tabslide-3-phone${looked}.png` });
  await phone.locator('.drawer .drawer-head .drawer-fold').tap();
  await phone.locator('.drawer').waitFor({ state: 'detached' });
  await phone.getByRole('button', { name: 'Expand the side panel', exact: true }).tap();
  await sideSettled(phone);
  if ((await place(phone, 'Channels').getAttribute('aria-pressed')) !== 'true') {
    await place(phone, 'Channels').tap();
    await sideSettled(phone);
  }
  sliding(await slid(phone, RAIL, pressed('Resources'), 'y', () => place(phone, 'Resources').tap()), 'from Channels to Resources on the rail on a phone', 'y');
  await phone.screenshot({ path: `${out}/tabslide-4-phone-rail${looked}.png` });

  await browser.close();
  if (problems.length) throw new Error(`errors in the page:\n${problems.join('\n')}`);
} catch (err) {
  failed = err;
  await lastPage?.screenshot({ path: `${out}/tabslide-failed${looked}.png` }).catch(() => {});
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
