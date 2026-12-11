// A channel squeezed to a phone's width (card 1071; the owner, 2026-12-07, of #lifeos on a phone, where a table's
// cell stood a letter a line and the composer's bar was cut off: "when we squish content like this to mobile size we
// should ensure we have better table handling for one and also make sure we make the composer bar responsive").
//
//   DAEMON=../target/debug/factory node scripts/squeezed.mjs [out-dir]
//
// Ada says in #general, from a terminal, a table of four columns whose cells hold whole sentences and long words, and
// one of two columns. At a desk (1280 wide) the bar has everything on its line and nothing under "…", and no word of a
// table is broken. At 390 and 320 wide, by touch: no word of either table is broken over lines (so no letter stands
// alone on one); the wide table scrolls across in its own box, the page does not, and scrolled to its end its first
// column is where it was; nothing of the composer's bar is past the window, and attaching, Bold, Link, Bulleted list
// and Send are on its one line, with "…" (More tools) beside them; the box where one writes is as wide as the composer.
// "…" pressed opens a menu wholly on the screen of what is off the bar, in the bar's own order, and each tool pressed
// from it does to words chosen in the box what its button does (`format.ts`), Emoji there opening its picker on the
// screen and putting what is chosen where the caret was; moving the box into the panel, where it
// is offered, moves it, and the way back brings it back. By the keys: Tab from the box reaches "…", Enter opens it with
// the keyboard on its first line, the arrows go down it and Enter uses the tool, and Escape puts it away with the
// keyboard back on "…". The environment variables are those of walkthrough.mjs (`SCHEME` among them).
import { execFile, spawn } from 'node:child_process';
import { mkdir, readdir, rm } from 'node:fs/promises';
import { homedir } from 'node:os';
import { join, resolve } from 'node:path';
import { promisify } from 'node:util';
import { chromium } from 'playwright-core';
import { format } from '../src/format.ts';
import { sideSettled } from './drawer.mjs';
import { endsWithThis } from './ends.mjs';
import { offScreen } from './touched.mjs';
import { saysWhere } from './where.ts';

const run = promisify(execFile);
const out = resolve(process.argv[2] ?? 'shots');
const binary = resolve(process.env.DAEMON ?? '../target/debug/factory');
const repo = resolve('..');
const data = join(out, 'squeezed-data');
const home = join(out, 'squeezed-home');
const scheme = process.env.SCHEME ?? 'dark';
const looked = scheme === 'light' ? '-light' : '';

await mkdir(out, { recursive: true });
for (const dir of [data, home]) await rm(dir, { recursive: true, force: true });
await mkdir(home, { recursive: true });
const env = { ...process.env, HOME: home, XDG_CONFIG_HOME: join(home, 'config'), XDG_DATA_HOME: join(home, 'share') };
const daemon = spawn(binary, ['serve', '--workspace', 'off', '--data', data, '--listen', '127.0.0.1:0', '--adapter', 'builtin'], { cwd: repo, env, stdio: ['ignore', 'pipe', 'inherit'] });
endsWithThis(daemon);
const url = await saysWhere(daemon);
const cli = (...args) => run(binary, [...args, '--url', url], { cwd: repo, env });

const WIDE = [
  'Where the reading notes stand:',
  '',
  '| Card | What it does | Status | Notes |',
  '|------|--------------|--------|-------|',
  '| 1071 | Adds notes on articles | Ready | Keeps highlights beside the paragraph they came from |',
  '| 1072 | Imports bookmarks from the browser | Waiting | Needs the internationalisation of dates first |',
  '| 1073 | Summarises a week of reading | Done | Implementation reviewed and merged |',
].join('\n');
const PAIRS = ['Two columns:', '', '| Word | Meaning |', '|------|---------|', '| Marginalia | Notes written in the margins of a book |', '| Palimpsest | A page written over what was scraped off it |'].join('\n');
/** The bar's things in the order a person sees them, between attaching and Send (as `toolsfold.ts` names them). */
const BAR = ['emoji', 'bold', 'italic', 'underline', 'strike', 'lines', 'link', 'numbers', 'bullets', 'quote', 'code', 'block', 'widen'];
/** What the box's tools are called, as their buttons are: those always on the bar. */
const KEPT = ['Attach a file', 'Bold', 'Link', 'Bulleted list', 'Send'];

let failed = null;
let lastPage = null;
try {
  await cli('register', '--email', 'ada@example.com', '--name', 'Ada', '--password', 'correct horse');
  await cli('channel', 'create', 'general');
  await cli('post', 'general', WIDE);
  await cli('post', 'general', PAIRS);
  const read = JSON.parse((await cli('read', 'general', '--json')).stdout);
  await cli('post', 'general', '--thread', read.messages.find((one) => one.body.startsWith('Two columns')).id, 'In the thread.');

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
    const context = await browser.newContext({ ...how, colorScheme: scheme });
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
  const general = (page) => page.getByRole('navigation', { name: 'Channels' }).locator('.grouped-channel', { has: page.locator('.nav-item .truncate', { hasText: /^general$/ }) }).locator('.nav-item').first();
  const wideTable = (page) => page.locator('.message', { hasText: 'Where the reading notes stand' }).first().locator('.prose-table-frame');

  // Each word of each table's cells, as laid out: one broken over lines is said, with how many lines it took.
  const broken = (page) =>
    page.evaluate(() => {
      const said = [];
      for (const cell of document.querySelectorAll('.message .prose-table :is(th, td)')) {
        const walker = document.createTreeWalker(cell, NodeFilter.SHOW_TEXT);
        for (let node = walker.nextNode(); node; node = walker.nextNode()) {
          for (const word of node.data.matchAll(/\S+/g)) {
            const range = document.createRange();
            range.setStart(node, word.index);
            range.setEnd(node, word.index + word[0].length);
            const lines = new Set([...range.getClientRects()].filter((one) => one.width > 0).map((one) => Math.round(one.top)));
            if (lines.size > 1) said.push(`"${word[0]}" over ${lines.size} lines`);
          }
        }
      }
      return said;
    });

  // The composer's bar: each of its parts' box, what it is called, and the bar's, the box's and the window's measures.
  const bar = (page) =>
    page.evaluate(() => {
      const foot = document.querySelector('.channel .composer:not(.wide) .composer-foot');
      const area = document.querySelector('.channel .composer:not(.wide) textarea');
      const composer = area.closest('.composer-box');
      const parts = [...foot.querySelectorAll('button, .format-rule')]
        .map((one) => ({ name: one.getAttribute('aria-label') ?? '', box: one.getBoundingClientRect().toJSON() }))
        .filter((one) => one.box.width > 0);
      const style = getComputedStyle(composer);
      return {
        parts,
        window: document.documentElement.clientWidth,
        area: area.getBoundingClientRect().width,
        room: composer.clientWidth - parseFloat(style.paddingLeft) - parseFloat(style.paddingRight),
      };
    });

  // ── A desk: everything on the bar, no word broken ────────────────────────
  const desk = await signedIn({ viewport: { width: 1280, height: 860 } });
  await general(desk).click();
  await wideTable(desk).waitFor();
  const atDesk = await bar(desk);
  const offBar = await desk.getByRole('button', { name: 'More tools', exact: true }).count();
  const pastBar = atDesk.parts.filter((one) => one.box.left < -0.5 || one.box.right > atDesk.window + 0.5);
  expect(`nothing off the bar at a desk, and nothing past the window, got ${offBar} "…" and ${JSON.stringify(pastBar)}`, offBar === 0 && pastBar.length === 0);
  expect(`no word of a table broken at a desk, got ${await broken(desk)}`, (await broken(desk)).length === 0);
  await desk.screenshot({ path: `${out}/squeezed-1280${looked}.png` });

  for (const [width, height] of [
    [390, 844],
    [320, 568],
  ]) {
    const phone = await signedIn({ viewport: { width, height }, isMobile: true, hasTouch: true, deviceScaleFactor: 2 });
    await phone.getByRole('button', { name: 'Expand the side panel', exact: true }).tap();
    await sideSettled(phone);
    await general(phone).tap();
    // The channel shown already, the panel stays: it is put away to see it.
    const away = phone.getByRole('button', { name: 'Collapse the side panel', exact: true });
    if ((await away.count()) > 0) await away.first().tap();
    await phone.locator('.shell > .sidebar').waitFor({ state: 'detached' });
    await sideSettled(phone);
    const frame = wideTable(phone);
    await frame.waitFor();

    // The tables: no word broken, the wide one scrolling in its own box and holding its first column.
    const words = await broken(phone);
    expect(`no word of a table broken over lines at ${width}, got ${words.join(', ')}`, words.length === 0);
    const page = await phone.evaluate(() => ({ scroll: document.scrollingElement.scrollWidth, window: window.innerWidth }));
    expect(`the page not to scroll sideways at ${width}, got ${JSON.stringify(page)}`, page.scroll <= page.window);
    const across = await frame.evaluate((one) => {
      const box = one.querySelector('.prose-table-box');
      const first = () => one.querySelector('tbody tr td:first-child').getBoundingClientRect().left;
      const last = () => one.querySelector('tbody tr td:last-child').getBoundingClientRect().left;
      const before = { first: first(), last: last(), box: box.getBoundingClientRect().toJSON(), wide: box.scrollWidth, shown: box.clientWidth };
      box.scrollLeft = box.scrollWidth;
      const after = { first: first(), last: last() };
      box.scrollLeft = 0;
      return { before, after };
    });
    expect(`the wide table to scroll across in its own box, inside the window, at ${width}, got ${JSON.stringify(across)}`, across.before.wide > across.before.shown + 1 && across.before.box.left >= 0 && across.before.box.right <= width + 0.5);
    expect(`its first column held as it scrolls, at ${width}, got ${JSON.stringify(across)}`, Math.abs(across.after.first - across.before.first) < 1 && across.after.last < across.before.last - 20);
    await frame.scrollIntoViewIfNeeded();
    await phone.screenshot({ path: `${out}/squeezed-${width}${looked}.png` });
    await frame.evaluate((one) => (one.querySelector('.prose-table-box').scrollLeft = 10000));
    await phone.screenshot({ path: `${out}/squeezed-${width}-scrolled${looked}.png` });
    await frame.evaluate((one) => (one.querySelector('.prose-table-box').scrollLeft = 0));
    await phone.locator('.message', { hasText: 'Two columns' }).first().scrollIntoViewIfNeeded();
    await phone.screenshot({ path: `${out}/squeezed-${width}-pairs${looked}.png` });

    // The bar: on its one line, inside the window, what is used most on it, "…" beside them, the box its whole width.
    const seen = await bar(phone);
    const past = seen.parts.filter((one) => one.box.left < -0.5 || one.box.right > seen.window + 0.5);
    expect(`nothing of the bar past the window at ${width}, got ${JSON.stringify(past)}`, past.length === 0);
    for (const name of [...KEPT, 'More tools']) expect(`${name} on the bar at ${width}, got ${seen.parts.map((one) => one.name).join(', ')}`, seen.parts.some((one) => one.name === name));
    const middles = seen.parts.filter((one) => one.name).map((one) => one.box.top + one.box.height / 2);
    expect(`the bar on one line at ${width}, got ${JSON.stringify(seen.parts)}`, Math.max(...middles) - Math.min(...middles) < 4);
    expect(`the box where one writes as wide as the composer at ${width}, got ${seen.area} of ${seen.room}`, seen.area >= seen.room - 1);

    // "…" by a press: wholly on the screen, what is off the bar in the bar's own order, each doing what its button does.
    const area = phone.locator('.channel .composer:not(.wide) textarea');
    const more = phone.locator('.channel .composer:not(.wide)').getByRole('button', { name: 'More tools', exact: true });
    const menu = phone.getByRole('menu', { name: 'More tools' });
    await more.tap();
    await menu.waitFor();
    const offered = await menu.locator('[role="menuitem"]').evaluateAll((items) => items.map((one) => one.dataset.tool));
    const place = (tool) => BAR.indexOf(['text', 'h1', 'h2', 'h3'].includes(tool) ? 'lines' : tool);
    expect(`"…" to offer what is off the bar in the bar's order at ${width}, got ${offered}`, offered.length > 0 && offered.every((one, n) => n === 0 || place(offered[n - 1]) <= place(one)));
    const shownOn = await offScreen(phone, menu, 'the menu of more tools');
    expect(shownOn.join('; ') || 'the menu on the screen', shownOn.length === 0);
    const all = await menu.evaluate((one) => one.scrollHeight <= one.clientHeight + 0.5 || getComputedStyle(one).overflowY === 'auto');
    expect(`every line of the menu reachable inside it at ${width}`, all);
    await phone.screenshot({ path: `${out}/squeezed-${width}-menu${looked}.png` });
    // Put away by a touch beside it: on a short screen it lies over "…".
    await phone.touchscreen.tap(4, 260);
    await menu.waitFor({ state: 'detached' });
    const chosen = async (text) => {
      await area.fill(text);
      await area.evaluate((box) => box.setSelectionRange(0, box.value.length));
    };
    const startOf = (tool) => (tool === 'text' ? '## word' : 'word');
    const madeBy = (tool) => format(tool, { text: startOf(tool), from: 0, to: startOf(tool).length }).text;
    for (const tool of offered) {
      if (tool === 'widen') continue;
      if (tool === 'emoji') {
        // The emoji picker, under "…" where the bar has no room for its button: opened on the screen, and what is
        // chosen in it put in where the caret was.
        await chosen('word');
        await area.evaluate((box) => box.setSelectionRange(box.value.length, box.value.length));
        await more.tap();
        await menu.locator('[data-tool="emoji"]').tap();
        const picker = phone.getByRole('dialog', { name: 'Emoji' });
        await picker.waitFor();
        const pickerOn = await offScreen(phone, picker, 'the emoji picker opened from "…"');
        expect(pickerOn.join('; ') || 'the emoji picker on the screen', pickerOn.length === 0);
        const first = picker.getByRole('option').first();
        const emoji = await first.getAttribute('data-emoji');
        await first.tap();
        await picker.waitFor({ state: 'detached' });
        expect(`the emoji chosen from "…" at ${width} put in after the word, got ${JSON.stringify(await area.inputValue())}`, (await area.inputValue()) === `word${emoji}`);
        continue;
      }
      await chosen(startOf(tool));
      await more.tap();
      await menu.locator(`[data-tool="${tool}"]`).scrollIntoViewIfNeeded();
      await menu.locator(`[data-tool="${tool}"]`).tap();
      await menu.waitFor({ state: 'detached' });
      const got = await area.inputValue();
      expect(`${tool} pressed under "…" at ${width} to make ${JSON.stringify(madeBy(tool))}, got ${JSON.stringify(got)}`, got === madeBy(tool));
    }
    if (offered.includes('widen')) {
      await more.tap();
      await menu.locator('[data-tool="widen"]').tap();
      await phone.locator('.composer.wide').waitFor();
      const back = phone.locator('.composer.wide');
      const way = back.getByRole('button', { name: 'Write under the channel again', exact: true });
      if ((await way.count()) > 0) await way.tap();
      else {
        await back.getByRole('button', { name: 'More tools', exact: true }).tap();
        await menu.locator('[data-tool="widen"]').tap();
      }
      await phone.locator('.composer.wide').waitFor({ state: 'detached' });
    }

    // "…" by the keys.
    await chosen('word');
    let reached = false;
    for (let n = 0; n < 30 && !reached; n++) {
      await phone.keyboard.press('Tab');
      reached = await more.evaluate((one) => one === document.activeElement);
    }
    expect(`Tab from the box to reach "…" at ${width}`, reached);
    await phone.keyboard.press('Enter');
    await menu.waitFor();
    const firstFocused = await menu.locator('[role="menuitem"]').first().evaluate((one) => one === document.activeElement);
    expect(`the keyboard on the menu's first line as Enter opens it at ${width}`, firstFocused);
    await phone.keyboard.press('Escape');
    await menu.waitFor({ state: 'detached' });
    expect(`Escape to give the keyboard back to "…" at ${width}`, await more.evaluate((one) => one === document.activeElement));
    await area.evaluate((box) => box.setSelectionRange(0, box.value.length));
    await more.focus();
    await phone.keyboard.press('Enter');
    await menu.waitFor();
    await phone.keyboard.press('ArrowDown');
    const keyed = await menu.locator('[role="menuitem"]:focus').getAttribute('data-tool');
    expect(`the arrow to go to the menu's second line at ${width}, got ${keyed}`, keyed === offered[1]);
    await phone.keyboard.press('Enter');
    await menu.waitFor({ state: 'detached' });
    if (keyed !== 'widen') {
      const got = await area.inputValue();
      expect(`${keyed} used by the keys at ${width} to make ${JSON.stringify(madeBy(keyed))}, got ${JSON.stringify(got)}`, got === madeBy(keyed));
    }
    await phone.context().close();
  }

  // ── A desk again: a thread's box, in the panel beside the channel ────────
  // A thread's box, in the panel beside the channel: its bar on one line inside the panel, what does not fit under "…".
  const pairs = desk.locator('.message', { hasText: 'Two columns' }).first();
  await pairs.hover();
  await pairs.locator('button.replies').click();
  await desk.locator('.thread .message', { hasText: 'In the thread.' }).waitFor();
  const threaded = await desk.locator('.thread .composer-foot').evaluate((foot) => {
    const panel = foot.closest('.composer').getBoundingClientRect();
    const parts = [...foot.querySelectorAll('button')].map((one) => one.getBoundingClientRect()).filter((one) => one.width > 0);
    const middles = parts.map((one) => one.top + one.height / 2);
    return { inside: parts.every((one) => one.left >= panel.left - 0.5 && one.right <= panel.right + 0.5), line: Math.max(...middles) - Math.min(...middles) };
  });
  expect(`a thread's bar on one line inside its panel, got ${JSON.stringify(threaded)}`, threaded.inside && threaded.line < 4);
  await desk.screenshot({ path: `${out}/squeezed-1280-thread${looked}.png` });
  await desk.context().close();

  await browser.close();
  if (problems.length) throw new Error(`errors in the page:\n${problems.join('\n')}`);
} catch (err) {
  failed = err;
  await lastPage?.screenshot({ path: `${out}/squeezed-failed${looked}.png` }).catch(() => {});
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
