// A new tab, as a browser opens one (`src/blanktab.ts`): the + after the
// last tab of a row, the palette's New tab, and Ctrl and T in the window.
//
// The page is framed as the desktop window frames it where the client draws
// the window's buttons (`frame: 'page'`, as `corner.mjs` does). Ada has a
// project and many topics. The + is quiet grey, says New tab, and opens a
// tab at the end of the row at the start page with its search taking the
// keyboard; what is found there and opened takes that tab's place, and one
// already open is shown where it is with the new tab gone. Searched from the
// start page there always was, what is opened opens beside it. The
// palette's New tab and Ctrl and T open one too, and pressed while a new
// tab shows, give its search the keyboard again and open no other. With
// many tabs, the row scrolled to its start and to its end, the + stays in
// sight at the row's end (where the mark and the bell stood until card 1255), clear of the window's
// buttons, and a new tab opened there is in sight beside it; while the side
// panel's edge is dragged out and back (the corner check's case) it does
// not move across. At a phone's width (390 by 844, touched) the same row
// scrolls with a finger and the + stays in sight at its end, and a tap on
// it opens a new tab with its search taking the keyboard. Pictures are
// `newtab-*.png`.
//
//   DAEMON=../target/debug/factory node scripts/newtab.mjs [out-dir]
//
// The environment variables are those of walkthrough.mjs.
//
// As the list of checks said it (docs/working/client-checks.md, moved here by card 1331):
// a new tab (card 746), framed as `corner.mjs` frames the window: the + after the last tab quiet
// grey (not the accent), called New tab with Ctrl T, right against the last tab while the row has
// room, drawn under the tab shown so that its right foot is whole; pressed, a tab New tab at the
// end of the row showing the start page with its search taking the keyboard; what is found there
// and opened by Enter in the new tab's place, and one already open shown where it is with the new
// tab gone; from the start page there always was, opened beside it with it staying; the palette's
// New tab and Ctrl and T opening one, and opening no other while one shows; Alt and W closing the
// tab that shows; sixteen tabs, the row scrolled to its start, half way and its end, the + on top
// where it is, against the row's end (where the mark and the bell stood until card 1255), clear of
// the window's buttons and not moved across, and a new tab opened there in sight clear of it; the
// side panel's edge dragged out and back with the + still at every frame; at 390 by 844, touched,
// the row moved by a finger (touch events) and scrolled to each end with the + in sight, a finger
// wide, and a tap opening a new tab with its search taking the keyboard. `SCHEME=light` for its
// pictures in the light theme.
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
const data = join(out, 'newtab-data');
const home = join(out, 'newtab-home');
const scheme = process.env.SCHEME ?? 'dark';

await mkdir(out, { recursive: true });
for (const dir of [data, home]) await rm(dir, { recursive: true, force: true });
await mkdir(home, { recursive: true });
const env = { ...process.env, HOME: home, XDG_CONFIG_HOME: join(home, 'config'), XDG_DATA_HOME: join(home, 'share') };
const daemon = spawn(binary, ['serve', '--workspace', 'off', '--data', data, '--listen', '127.0.0.1:0', '--adapter', 'builtin'], { cwd: repo, env, stdio: ['ignore', 'pipe', 'inherit'] });
endsWithThis(daemon);
const url = await saysWhere(daemon);

const FRUITS = ['quince', 'damson', 'medlar', 'loquat', 'sloe', 'rowan', 'bullace', 'greengage', 'mulberry', 'jostaberry', 'cloudberry', 'whitebeam', 'service', 'cornel', 'barberry', 'sea buckthorn'];

let failed = null;
let browser = null;
try {
  const cli = (...args) => run(binary, [...args, '--url', url], { cwd: repo, env, maxBuffer: 1 << 24 });
  await cli('register', '--email', 'ada@example.com', '--name', 'Ada', '--password', 'correct horse');
  await cli('project', 'create', '--bare', 'Shop');
  await cli('apply', 'std/board', '--project', 'shop');
  // A topic for each fruit, each opened as a tab of its own: a row of them is more than a window is wide.
  const ids = {};
  for (const fruit of FRUITS) ids[fruit] = JSON.parse((await cli('page', 'make', `The ${fruit} ledger`, '--body', `How the ${fruit} crop is weighed, crate by crate.`, '--json')).stdout).id;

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
  /** Waits, a frame at a time, for `test` in the page to be true; says `what` was not where it never is. */
  const until = async (page, what, test, arg) => {
    try {
      await page.waitForFunction(test, arg, { timeout: 20_000, polling: 'raf' });
    } catch (err) {
      throw new Error(`expected ${what} (${err.message.split('\n')[0]})`);
    }
  };
  const frame = (page) => page.evaluate(() => new Promise((drawn) => requestAnimationFrame(() => requestAnimationFrame(drawn))));
  const signIn = async (page) => {
    await page.goto(url);
    await page.getByLabel('Email').fill('ada@example.com');
    await page.getByLabel('Password').fill('correct horse');
    await page.getByRole('button', { name: 'Sign in', exact: true }).last().click();
    // On a phone the side panel starts put away, and the rail with it.
    await page.locator('.rail').waitFor({ state: 'attached' });
    if (page.viewportSize().width > 600) await sideAtRest(page).waitFor();
    await page.locator('.tabs .tabs-new').first().waitFor();
  };
  /** The keys of the first row's tabs, in order, and the one showing. */
  const row = (page) =>
    page.evaluate(() => {
      const strip = document.querySelector('.panes > .tabs');
      const tabs = [...strip.querySelectorAll('.tab[data-key]')];
      return { keys: tabs.map((one) => one.dataset.key), showing: tabs.find((one) => one.getAttribute('aria-selected') === 'true')?.dataset.key ?? null, titles: tabs.map((one) => one.querySelector('.truncate').textContent) };
    });
  /** Whether the keyboard is in the search of the start page that is tab `key`. */
  const searchHas = (page, key) => until(page, `the search of ${key} taking the keyboard`, (key) => document.activeElement?.matches(`.view[data-tab="${CSS.escape(key)}"] .start-search-box`) === true, key);
  const open = (page, hash) => page.evaluate((to) => (location.hash = to), hash);
  const topicKey = (fruit) => `topic:${ids[fruit]}`;
  /** Searches the start page that is tab `key` for `words`, and opens the first thing found by Enter. */
  const searchAndOpen = async (page, key, words, title) => {
    const view = page.locator(`.view[data-tab="${key}"]`);
    await view.locator('.start-search-box').fill(words);
    await until(page, `"${title}" found from the start page`, ([key, title]) => document.querySelector(`.view[data-tab="${CSS.escape(key)}"] .start-search-hits .hit[aria-selected="true"]`)?.textContent.includes(title), [key, title]);
    await page.keyboard.press('Enter');
  };

  // The boxes at the end of the first row, as drawn now: the +, the row's end (the tail), the room kept for the window's
  // buttons, the buttons, and the row.
  const corner = (page) =>
    page.evaluate(() => {
      const of = (selector) => {
        const box = document.querySelector(selector)?.getBoundingClientRect();
        return box ? { left: box.left, right: box.right, top: box.top, bottom: box.bottom } : null;
      };
      const plus = document.querySelector('.panes > .tabs .tabs-new');
      const box = plus.getBoundingClientRect();
      // What is drawn at the middle of the +: the + itself, and nothing over it.
      const hit = document.elementFromPoint(box.left + box.width / 2, box.top + box.height / 2);
      return {
        plus: of('.panes > .tabs .tabs-new'),
        tail: of('.panes > .tabs'),
        corner: of('.tabs-corner'),
        buttons: of('.window-controls'),
        row: of('.panes > .tabs'),
        onTop: hit !== null && plus.contains(hit),
        // What is drawn there instead, where it is not the +: named, so that a check that fails says what covered it.
        over: hit === null || plus.contains(hit) ? null : `${hit.tagName.toLowerCase()}${hit.id ? `#${hit.id}` : ''}${[...hit.classList].map((one) => `.${one}`).join('')} in ${hit.parentElement?.className ?? ''}`,
        scrolls: (() => {
          const strip = document.querySelector('.panes > .tabs');
          return { left: strip.scrollLeft, most: strip.scrollWidth - strip.clientWidth };
        })(),
        wide: innerWidth,
      };
    });
  const r = (value) => Math.round(value * 10) / 10;
  /** The + in sight at the row's end: on top where it is, inside the row, at its end, clear of the corner and the window's buttons. */
  const inSight = (at, what) => {
    const said = `${what}: ${JSON.stringify({ plus: at.plus, tail: at.tail, corner: at.corner, buttons: at.buttons, row: at.row, onTop: at.onTop, over: at.over, wide: at.wide })}`;
    expect(`the + drawn on top of what is under it ${said}`, at.onTop);
    expect(`the + inside the row ${said}`, at.plus.left >= at.row.left - 0.5 && at.plus.right <= at.row.right + 0.5);
    expect(`the + within the window ${said}`, at.plus.left >= 0 && at.plus.right <= at.wide + 0.5);
    if (at.tail) expect(`the + inside the row's end ${said}`, at.plus.right <= at.tail.right + 0.5);
    if (at.corner) expect(`the + clear of the room kept for the window's buttons ${said}`, at.plus.right <= at.corner.left + 0.5);
    if (at.buttons) expect(`the + clear of the window's buttons ${said}`, at.plus.right <= at.buttons.left + 0.5 || at.plus.top >= at.buttons.bottom);
  };

  // ── The window, framed where the client draws its buttons ──
  const page = await browser.newPage({ viewport: { width: 1360, height: 860 }, colorScheme: scheme });
  page.setDefaultTimeout(20_000);
  page.on('pageerror', (err) => problems.push(err.message));
  await page.addInitScript(() => {
    window.ipc = { postMessage: () => undefined };
    window.desktop = { frame: 'page' };
  });
  await signIn(page);
  const plus = page.locator('.panes > .tabs .tabs-new');

  // Quiet grey, never the accent, and saying what it does.
  const look = await plus.evaluate((one) => {
    const probe = document.createElement('span');
    probe.style.color = 'var(--accent)';
    document.body.append(probe);
    const accent = getComputedStyle(probe).color;
    probe.remove();
    const channels = (colour) => (colour.match(/[\d.]+/g) ?? []).slice(0, 3).map(Number);
    return { colour: getComputedStyle(one).color, accent, rgb: channels(getComputedStyle(one).color), label: one.getAttribute('aria-label'), title: one.getAttribute('title') };
  });
  expect(`the + not in the accent, got ${JSON.stringify(look)}`, look.colour !== look.accent);
  expect(`the + grey (its channels alike), got ${JSON.stringify(look)}`, Math.max(...look.rgb) - Math.min(...look.rgb) <= 24);
  expect(`the + called New tab, with Ctrl and T, got ${JSON.stringify(look)}`, look.label === 'New tab' && look.title === 'New tab (Ctrl T)');
  const atStart = await row(page);
  expect(`the start page alone at first, got ${JSON.stringify(atStart)}`, atStart.keys.join() === 'home');
  // The page settled with nothing drawn over the + before it is measured (card 952): once, under a full walk's load,
  // something was drawn over it for a moment just after signing in, and is waited out as the page shows it gone. What
  // stays over it is named by the check that follows (`over`).
  await until(page, 'the + with nothing drawn over it', () => {
    const plus = document.querySelector('.panes > .tabs .tabs-new');
    const box = plus?.getBoundingClientRect();
    const hit = box && document.elementFromPoint(box.left + box.width / 2, box.top + box.height / 2);
    return Boolean(hit && plus.contains(hit));
  }).catch(() => undefined);
  const first = await corner(page);
  inSight(first, 'with one tab');
  // Right after the last tab, as a browser has it, while the row has room, the tab shown drawn over it so that its right
  // foot is whole.
  const last = await page.locator('.panes > .tabs .tab').last().boundingBox();
  // The shown tab's right foot, as wide as it is drawn.
  const foot = await page.locator('.panes > .tabs .tab[aria-selected="true"]').last().evaluate((tab) => parseFloat(getComputedStyle(tab, '::after').width));
  expect(`the shown tab's right foot drawn, got ${foot}`, foot > 4);
  // Right against it, and drawn under the tab shown, whose foot is then whole over it (card 831).
  const under = await page.evaluate(() => Number(getComputedStyle(document.querySelector('.panes > .tabs .tab[aria-selected="true"]')).zIndex) > (Number(getComputedStyle(document.querySelector('.panes > .tabs .tabs-new')).zIndex) || 0));
  expect(`the + right against the last tab, got the tab ending at ${r(last.x + last.width)}, its foot ${r(foot)} and the + at ${r(first.plus.left)}`, Math.abs(first.plus.left - (last.x + last.width)) <= 3 && under);

  // Pressed: a new tab at the end of the row, showing, at the start page, its search taking the keyboard.
  await plus.click();
  await until(page, 'a new tab showing at the end of the row', () => {
    const tabs = [...document.querySelectorAll('.panes > .tabs .tab[data-key]')];
    return tabs.length === 2 && tabs.at(-1).dataset.key.startsWith('home:') && tabs.at(-1).getAttribute('aria-selected') === 'true';
  });
  let now = await row(page);
  const blank = now.keys.at(-1);
  expect(`the new tab called New tab, got ${JSON.stringify(now)}`, now.titles.at(-1) === 'New tab');
  await searchHas(page, blank);
  await page.locator(`.view[data-tab="${blank}"] .panel-head`).getByText('Setup Guide').waitFor();
  await page.screenshot({ path: `${out}/newtab-1-new-${scheme}.png` });

  // What is found and opened takes the new tab's place: the row as long as it was, the topic where the new tab stood.
  await searchAndOpen(page, blank, 'quince', 'The quince ledger');
  await until(page, 'the quince ledger in the new tab\'s place, showing', (key) => {
    const tabs = [...document.querySelectorAll('.panes > .tabs .tab[data-key]')].map((one) => one.dataset.key);
    return tabs.join() === `home,${key}` && document.querySelector('.panes > .tabs .tab[aria-selected="true"]')?.dataset.key === key;
  }, topicKey('quince'));

  // Pointed at, a tab says what it is called whole: a tab is cut to its room, and a narrow one shows a few letters.
  const tipped = page.locator(`.panes > .tabs .tab[data-key="${topicKey('quince')}"]`);
  await tipped.hover();
  await page.locator('.tip-said').filter({ hasText: 'The quince ledger' }).waitFor();
  expect('pointing at a tab to say its name whole', (await page.locator('.tip-said').innerText()).trim() === 'The quince ledger');
  await page.mouse.move(5, 400);
  await page.locator('.tip-said').waitFor({ state: 'detached' });

  // From the start page there always was, what is opened opens beside it, and it stays.
  await page.locator('.panes > .tabs .tab[data-key="home"]').click();
  await searchAndOpen(page, 'home', 'damson', 'The damson ledger');
  await until(page, 'the damson ledger opened beside the start page, which stays', (keys) => [...document.querySelectorAll('.panes > .tabs .tab[data-key]')].map((one) => one.dataset.key).join() === keys, ['home', topicKey('quince'), topicKey('damson')].join());

  // The palette's New tab, from the keyboard: a new tab at the end, its search taking the keyboard.
  const palette = page.locator('.commands-dialog');
  await page.keyboard.press('Control+Shift+P');
  await palette.waitFor();
  await page.keyboard.type('new tab');
  await until(page, 'New tab chosen in the palette, with Ctrl T beside it', () => {
    const line = document.querySelector('.command-line[aria-selected="true"]');
    return line?.getAttribute('data-command') === 'tab.new' && /Ctrl\s*\+?\s*T/.test(line.textContent);
  });
  await page.keyboard.press('Enter');
  await palette.waitFor({ state: 'detached' });
  await until(page, 'a new tab from the palette at the end of the row, showing', () => {
    const tabs = [...document.querySelectorAll('.panes > .tabs .tab[data-key]')];
    return tabs.length === 4 && tabs.at(-1).dataset.key.startsWith('home:') && tabs.at(-1).getAttribute('aria-selected') === 'true';
  });
  now = await row(page);
  const fromPalette = now.keys.at(-1);
  await searchHas(page, fromPalette);

  // Ctrl and T while a new tab shows opens no other: the keyboard is in its search again.
  await page.locator(`.view[data-tab="${fromPalette}"] .panel-head`).click();
  await until(page, 'the keyboard out of the search', (key) => !document.activeElement?.matches(`.view[data-tab="${CSS.escape(key)}"] .start-search-box`), fromPalette);
  await page.keyboard.press('Control+t');
  await searchHas(page, fromPalette);
  expect('no other new tab beside one that shows', (await row(page)).keys.length === 4);

  // Something already open, found from a new tab: shown where it is, and the new tab goes, as "Switch to this tab" does.
  await searchAndOpen(page, fromPalette, 'quince', 'The quince ledger');
  await until(page, 'the quince ledger shown where it was, the new tab gone', (keys) => {
    const tabs = [...document.querySelectorAll('.panes > .tabs .tab[data-key]')];
    return tabs.map((one) => one.dataset.key).join() === keys[0] && tabs.find((one) => one.getAttribute('aria-selected') === 'true')?.dataset.key === keys[1];
  }, [['home', topicKey('quince'), topicKey('damson')].join(), topicKey('quince')]);

  // Ctrl and T with something else showing: a new tab at the end.
  await page.keyboard.press('Control+t');
  await until(page, 'a new tab by Ctrl and T at the end of the row', () => {
    const tabs = [...document.querySelectorAll('.panes > .tabs .tab[data-key]')];
    return tabs.length === 4 && tabs.at(-1).dataset.key.startsWith('home:') && tabs.at(-1).getAttribute('aria-selected') === 'true';
  });
  await searchHas(page, (await row(page)).keys.at(-1));

  // Alt and W close the tab that shows, from wherever the keyboard is, and the one before it shows.
  const closing = (await row(page)).keys.at(-1);
  await page.keyboard.press('Alt+w');
  await until(page, 'the tab that showed closed by Alt and W, the one before it showing', (gone) => {
    const tabs = [...document.querySelectorAll('.panes > .tabs .tab[data-key]')];
    return tabs.length === 3 && !tabs.some((one) => one.dataset.key === gone) && tabs.some((one) => one.getAttribute('aria-selected') === 'true');
  }, closing);

  // ── Many tabs: the row more than the window is wide ──
  for (const fruit of FRUITS.slice(2)) {
    await open(page, `#/topic/${encodeURIComponent(ids[fruit])}`);
    await page.locator(`.panes > .tabs .tab[data-key="${topicKey(fruit)}"][aria-selected="true"]`).waitFor();
  }
  const many = await corner(page);
  expect(`the row to scroll with so many tabs, got ${JSON.stringify(many.scrolls)}`, many.scrolls.most > 200);
  inSight(many, 'with the row scrolled to the tab opened last');
  expect(`the + against the row's end, got the + ending at ${r(many.plus.right)} and the row at ${r(many.tail.right)}`, Math.abs(many.plus.right - many.tail.right) <= 1);
  const end = many.wide - many.plus.right;
  for (const [to, what] of [[0, 'the row scrolled to its start'], [many.scrolls.most / 2, 'the row scrolled half way'], [many.scrolls.most, 'the row scrolled to its end']]) {
    await page.evaluate((left) => (document.querySelector('.panes > .tabs').scrollLeft = left), to);
    await frame(page);
    const there = await corner(page);
    inSight(there, `with ${what}`);
    expect(`the + where it was with ${what}: ${r(end)} from the window's right, got ${r(there.wide - there.plus.right)}`, Math.abs(there.wide - there.plus.right - end) <= 1);
  }
  await page.evaluate(() => (document.querySelector('.panes > .tabs').scrollLeft = 0));
  await frame(page);
  await page.screenshot({ path: `${out}/newtab-2-many-${scheme}.png` });
  // A new tab opened with the row scrolled to its start: at the end, brought into sight beside the +, and clear of it.
  await plus.click();
  await until(page, 'a new tab at the end of a long row, showing', () => {
    const tabs = [...document.querySelectorAll('.panes > .tabs .tab[data-key]')];
    return tabs.at(-1).dataset.key.startsWith('home:') && tabs.at(-1).getAttribute('aria-selected') === 'true';
  });
  const longKey = (await row(page)).keys.at(-1);
  await searchHas(page, longKey);
  await frame(page);
  const tabBox = await page.locator(`.panes > .tabs .tab[data-key="${longKey}"]`).boundingBox();
  const withNew = await corner(page);
  inSight(withNew, 'with a new tab at the end of a long row');
  expect(`the new tab in sight and clear of the +, got the tab ${r(tabBox.x)}..${r(tabBox.x + tabBox.width)} and the + from ${r(withNew.plus.left)}`, tabBox.x >= withNew.row.left && tabBox.x + tabBox.width <= withNew.plus.left + 0.5);
  await page.screenshot({ path: `${out}/newtab-3-long-${scheme}.png` });

  // ── The side panel's edge dragged out and back: the + stays where it is at every frame ──
  const edge = page.getByRole('separator', { name: 'Make the side panel wider or narrower' });
  const rest = await corner(page);
  const away = rest.wide - rest.plus.right;
  await page.evaluate(() => {
    const seen = { rows: [], going: true };
    window.__plus = seen;
    const tick = () => {
      const of = (selector) => {
        const box = document.querySelector(selector)?.getBoundingClientRect();
        return box ? { left: box.left, right: box.right } : null;
      };
      seen.rows.push({ plus: of('.panes > .tabs .tabs-new'), tail: of('.panes > .tabs'), buttons: of('.window-controls'), wide: innerWidth });
      if (seen.going) requestAnimationFrame(tick);
    };
    requestAnimationFrame(tick);
  });
  const grip = await edge.boundingBox();
  const [x0, y] = [grip.x + grip.width / 2, grip.y + 300];
  await page.mouse.move(x0, y);
  await page.mouse.down();
  for (let x = x0; x <= x0 + 200; x += 8) {
    await page.mouse.move(x, y);
    await frame(page);
  }
  await page.screenshot({ path: `${out}/newtab-4-held-${scheme}.png` });
  for (let x = x0 + 200; x >= x0 - 60; x -= 8) {
    await page.mouse.move(x, y);
    await frame(page);
  }
  await page.mouse.up();
  for (let nth = 0; nth < 4; nth += 1) await frame(page);
  const dragged = await page.evaluate(() => {
    window.__plus.going = false;
    return window.__plus.rows;
  });
  expect(`frames read while the edge was dragged, got ${dragged.length}`, dragged.length > 10);
  for (const [nth, one] of dragged.entries()) {
    const said = `at frame ${nth} of ${dragged.length}: + ${r(one.plus.left)}..${r(one.plus.right)}, tail ${r(one.tail.left)}..${r(one.tail.right)}, buttons ${r(one.buttons.left)}..${r(one.buttons.right)}, window ${one.wide}`;
    expect(`the + against the row's end ${said}`, Math.abs(one.plus.right - one.tail.right) <= 1);
    expect(`the + clear of the window's buttons ${said}`, one.plus.right <= one.buttons.left + 0.5);
    expect(`the + not moved across (it was ${r(away)} from the right) ${said}`, Math.abs(one.wide - one.plus.right - away) <= 1);
  }
  inSight(await corner(page), 'with the edge let go');
  await edge.dblclick();
  await page.close();

  // ── A phone's width, touched: one row scrolled with a finger ──
  const phone = await browser.newPage({ viewport: { width: 390, height: 844 }, isMobile: true, hasTouch: true, deviceScaleFactor: 2, colorScheme: scheme });
  phone.setDefaultTimeout(20_000);
  phone.on('pageerror', (err) => problems.push(err.message));
  await signIn(phone);
  for (const fruit of FRUITS.slice(0, 6)) {
    await open(phone, `#/topic/${encodeURIComponent(ids[fruit])}`);
    await phone.locator(`.panes > .tabs .tab[data-key="${topicKey(fruit)}"][aria-selected="true"]`).waitFor();
  }
  const narrow = await corner(phone);
  expect(`the row to scroll at a phone's width, got ${JSON.stringify(narrow.scrolls)}`, narrow.scrolls.most > 100);
  const narrowEnd = narrow.wide - narrow.plus.right;
  // As a finger moves it: a touch along the row, and the row scrolled to each end.
  const strip = await phone.locator('.panes > .tabs').boundingBox();
  const cdp = await phone.context().newCDPSession(phone);
  const [fx, fy] = [Math.round(strip.x + strip.width * 0.3), Math.round(strip.y + strip.height / 2)];
  await cdp.send('Input.dispatchTouchEvent', { type: 'touchStart', touchPoints: [{ x: fx, y: fy }] });
  for (let moved = 12; moved <= 240; moved += 12) {
    await cdp.send('Input.dispatchTouchEvent', { type: 'touchMove', touchPoints: [{ x: fx + moved, y: fy }] });
    await frame(phone);
  }
  await cdp.send('Input.dispatchTouchEvent', { type: 'touchEnd', touchPoints: [] });
  await frame(phone);
  const swiped = await corner(phone);
  expect(`the row scrolled by a finger, got ${JSON.stringify(swiped.scrolls)} from ${JSON.stringify(narrow.scrolls)}`, swiped.scrolls.left < narrow.scrolls.left - 50);
  inSight(swiped, 'with the row scrolled by a finger, at a phone\'s width');
  for (const to of [0, narrow.scrolls.most]) {
    await phone.evaluate((left) => (document.querySelector('.panes > .tabs').scrollLeft = left), to);
    await frame(phone);
    const there = await corner(phone);
    inSight(there, `with the row scrolled to ${to}, at a phone's width`);
    expect(`the + where it was at a phone's width: ${r(narrowEnd)} from the right, got ${r(there.wide - there.plus.right)}`, Math.abs(there.wide - there.plus.right - narrowEnd) <= 1);
  }
  const touchBox = await phone.locator('.panes > .tabs .tabs-new').boundingBox();
  expect(`the + as wide as a finger at a phone's width, got ${JSON.stringify(touchBox)}`, touchBox.width >= 40 && touchBox.height >= 40);
  await phone.locator('.panes > .tabs .tabs-new').tap();
  await until(phone, 'a new tab at a phone\'s width, showing', () => {
    const tabs = [...document.querySelectorAll('.panes > .tabs .tab[data-key]')];
    return tabs.at(-1).dataset.key.startsWith('home:') && tabs.at(-1).getAttribute('aria-selected') === 'true';
  });
  const phoneKey = (await row(phone)).keys.at(-1);
  await searchHas(phone, phoneKey);
  await frame(phone);
  const phoneTab = await phone.locator(`.panes > .tabs .tab[data-key="${phoneKey}"]`).boundingBox();
  const phoneAt = await corner(phone);
  inSight(phoneAt, 'with a new tab at a phone\'s width');
  expect(`the new tab in sight and clear of the + at a phone's width, got the tab ${r(phoneTab.x)}..${r(phoneTab.x + phoneTab.width)} and the + from ${r(phoneAt.plus.left)}`, phoneTab.x >= phoneAt.row.left - 0.5 && phoneTab.x + phoneTab.width <= phoneAt.plus.left + 0.5);
  await phone.screenshot({ path: `${out}/newtab-5-phone-${scheme}.png` });
  await phone.close();

  if (problems.length) throw new Error(`errors in the page:\n${problems.join('\n')}`);
  console.log('newtab ok');
} catch (err) {
  failed = err;
} finally {
  await browser?.close().catch(() => undefined);
  daemon.kill('SIGTERM');
  await new Promise((gone) => daemon.on('exit', gone));
  for (const dir of [data, home]) await rm(dir, { recursive: true, force: true });
}
if (failed) {
  console.error(failed);
  process.exit(1);
}
console.log(`pictures are in ${out}`);
