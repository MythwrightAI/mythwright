// The About page's Docs as wide as the window lets them be (card 1297): at
// 1920, 1280, 900 and a phone's 390, Docs › A library and a guide with a
// wide table (the fleet's), held by the boxes. The guide's column takes the
// room beside the list of guides, its right edge near the window's; its
// prose is held to the reading width (`--column`) while its blocks of code
// and its tables take the width beside it, so the long `mw apply std/docs`
// line is shown whole, with nothing scrolling in its box, at 1280 and above;
// nothing of a guide's page is past its column. Where the guide beside the
// list would be narrower than its reading width (1280 and 900 beside the side
// panel, a phone) the list is a menu over the guide, a guide is chosen there,
// and nothing scrolls the page sideways; at 1280 with the side panel put away
// the list stands beside it again, the long line still whole. With the pointer over other guides of the list, exactly one is
// marked as the one read, and its mark is the strongest of the list: a
// pointer's mark never reads as a second chosen one. No word of a table's
// cell is broken over two lines to make its column narrow: a table too wide
// for its room scrolls in its own box. What is and Technical
// at the same widths: What is read the same way, nothing past the window.
//
// Every width's picture is taken before anything is held to it, so that a
// run that fails still shows each (`aboutwide-<width>-<guide>.png`).

import { execFile, spawn } from 'node:child_process';
import { mkdir, readdir, rm } from 'node:fs/promises';
import { homedir } from 'node:os';
import { join, resolve } from 'node:path';
import { promisify } from 'node:util';
import { chromium } from 'playwright-core';
import { pageCrowded } from './crowded.mjs';
import { endsWithThis } from './ends.mjs';
import { saysWhere } from './where.ts';

const run = promisify(execFile);
const out = resolve(process.argv[2] ?? 'shots');
const binary = resolve(process.env.DAEMON ?? '../target/debug/factory');
const repo = resolve('..');
const data = join(out, 'aboutwide-data');
const home = join(out, 'aboutwide-home');

await mkdir(out, { recursive: true });
for (const dir of [data, home]) await rm(dir, { recursive: true, force: true });
await mkdir(home, { recursive: true });
const env = { ...process.env, HOME: home, XDG_CONFIG_HOME: join(home, 'config'), XDG_DATA_HOME: join(home, 'share') };
const daemon = spawn(binary, ['serve', '--workspace', 'off', '--data', data, '--listen', '127.0.0.1:0', '--adapter', 'builtin'], { cwd: repo, env, stdio: ['ignore', 'pipe', 'inherit'] });
endsWithThis(daemon);
const url = await saysWhere(daemon);
const cli = (...args) => run(binary, [...args, '--url', url], { cwd: repo, env });

/** What was found wrong, each a sentence; the run fails at its end where there is any. */
const wrong = [];
const hold = (what, ok) => {
  if (!ok) wrong.push(what);
};
// What a box of the guide's own page is, in the window's terms: the frame's box plus the box within it.
const LONG = 'fields_kept=beside';
// The prose is at most the reading width, `--column` of `page.css`.
const READING = 720;

let failed = null;
try {
  await cli('register', '--email', 'ada@example.com', '--name', 'Ada', '--password', 'correct horse');
  const said = await (await fetch(`${url}/api/meta`)).json();
  const cache = `${homedir()}/.cache/ms-playwright`;
  const shells = (await readdir(cache)).filter((entry) => entry.startsWith('chromium_headless_shell')).sort();
  const browser = await chromium.launch({
    executablePath: process.env.BROWSER ?? `${cache}/${shells.at(-1)}/chrome-headless-shell-linux64/chrome-headless-shell`,
    args: (process.env.BROWSER_FLAGS ?? '').split(' ').filter(Boolean),
    env: process.env.BROWSER_LIBS ? { ...process.env, LD_LIBRARY_PATH: process.env.BROWSER_LIBS } : process.env,
  });
  const problems = [];
  const opened = async (options) => {
    const context = await browser.newContext({ colorScheme: 'dark', ...options });
    const page = await context.newPage();
    page.setDefaultTimeout(20_000);
    page.on('pageerror', (err) => problems.push(err.message));
    await page.goto(`${url}/about#docs/library`);
    await page.getByLabel('Email').fill('ada@example.com');
    await page.getByLabel('Password').fill('correct horse');
    await page.getByRole('button', { name: 'Sign in', exact: true }).last().click();
    await page.locator('.about-page [role="tabpanel"][data-about-tab="docs"]').waitFor();
    return page;
  };
  /** The guide read now, measured: the frame and its page's boxes, in the window's terms. */
  const measured = (page) =>
    page.evaluate(
      ([long]) => {
        const frame = document.querySelector('.about-page .about-read iframe.page-frame');
        const box = (one) => one.getBoundingClientRect().toJSON();
        if (!frame?.contentDocument) return null;
        const inside = frame.contentDocument;
        const at = box(frame);
        const moved = (one) => {
          const b = box(one);
          return { left: b.left + at.left, right: b.right + at.left, width: b.width };
        };
        const main = inside.querySelector('main');
        const prose = [...inside.querySelectorAll('main > p')].map((one) => one.getBoundingClientRect().width);
        const codes = [...inside.querySelectorAll('pre')];
        const longCode = codes.find((one) => one.textContent.includes(long));
        const tables = [...inside.querySelectorAll('table')];
        return {
          window: window.innerWidth,
          frame: at,
          main: main && moved(main),
          widestProse: Math.max(0, ...prose),
          long: longCode && { ...moved(longCode), scroll: longCode.scrollWidth, client: longCode.clientWidth },
          // Each block of code and table past its page's main column, by how far.
          past: [...codes, ...tables].map((one) => moved(one).right - moved(main).right).filter((by) => by > 1).length,
          widestCode: Math.max(0, ...codes.map((one) => one.getBoundingClientRect().width)),
          widestTable: Math.max(0, ...tables.map((one) => one.getBoundingClientRect().width)),
          // Each cell of one word drawn on more than one line: a word broken in the middle to make its column narrow. A
          // word with a hyphen may be broken after it, as anywhere.
          brokenWords: [...inside.querySelectorAll('td, th')].filter((cell) => {
            const words = cell.textContent.trim();
            if (!words || /[\s-]/.test(words)) return false;
            // Its letters' boxes, not those of a code span round them: more than one line's height of them is two lines.
            const walk = inside.createTreeWalker(cell, NodeFilter.SHOW_TEXT);
            const lines = [];
            for (let text = walk.nextNode(); text; text = walk.nextNode()) {
              const range = inside.createRange();
              range.selectNodeContents(text);
              lines.push(...[...range.getClientRects()].filter((line) => line.width > 0));
            }
            if (lines.length === 0) return false;
            const tall = Math.max(...lines.map((line) => line.height));
            return Math.max(...lines.map((line) => line.bottom)) - Math.min(...lines.map((line) => line.top)) > tall * 1.5;
          }).map((cell) => cell.textContent.trim()),
          pageSideways: inside.documentElement.scrollWidth - inside.documentElement.clientWidth,
          sideways: document.documentElement.scrollWidth - window.innerWidth,
          list: (() => {
            const nav = document.querySelector('.about-page nav.about-guides');
            const shown = nav && nav.getBoundingClientRect().width > 0 && getComputedStyle(nav).display !== 'none';
            return { shown: Boolean(shown), right: shown ? nav.getBoundingClientRect().right : 0 };
          })(),
          menu: (() => {
            const menu = document.querySelector('.about-page select.about-guides-menu');
            return Boolean(menu && menu.getBoundingClientRect().width > 0);
          })(),
        };
      },
      [LONG],
    );
  const read = async (page, name) => {
    await page.locator(`.about-read[data-reading="${name}"] iframe.page-frame`).waitFor();
    await page.frameLocator('.about-page .about-read iframe.page-frame').locator('main h1').first().waitFor();
    // The frame is as tall as its page once it is measured; a frame that changed its width is measured again.
    await page.waitForFunction(() => {
      const frame = document.querySelector('.about-page .about-read iframe.page-frame');
      const inner = frame?.contentDocument?.documentElement;
      return inner && Math.abs(inner.getBoundingClientRect().height - frame.getBoundingClientRect().height) <= 1;
    });
  };
  // From the menu where the list is one, else from the list.
  const choose = async (page, name) => {
    const menu = page.locator('.about-page select.about-guides-menu');
    await page.locator('.about-page .about-docs').waitFor();
    if (await menu.isVisible()) await menu.selectOption(name);
    else await page.locator(`.about-page .about-guide[data-guide="${name}"]`).click();
    await read(page, name);
  };

  for (const [width, height, phone] of [
    [1920, 1080, false],
    [1280, 860, false],
    [900, 800, false],
    [390, 844, true],
  ]) {
    const page = await opened(phone ? { viewport: { width, height }, isMobile: true, hasTouch: true } : { viewport: { width, height } });
    for (const name of ['library', 'fleet']) {
      await choose(page, name);
      await page.screenshot({ path: `${out}/aboutwide-${width}-${name}.png`, fullPage: false });
      if (name === 'fleet') {
        await page.frameLocator('.about-page .about-read iframe.page-frame').locator('table').first().scrollIntoViewIfNeeded();
        await page.screenshot({ path: `${out}/aboutwide-${width}-fleet-table.png`, fullPage: false });
      }
      const m = await measured(page);
      const told = JSON.stringify(m);
      hold(`a guide's page read at ${width}: ${told}`, m !== null);
      if (!m) continue;
      hold(`nothing scrolling the page sideways at ${width} with ${name} read: ${told}`, m.sideways <= 0);
      hold(`nothing of ${name}'s page scrolling sideways in its frame at ${width}: ${told}`, m.pageSideways <= 0);
      hold(`no block of code or table of ${name} past its page's column at ${width}: ${told}`, m.past === 0);
      hold(`no word of a table of ${name} broken over two lines at ${width}: ${m.brokenWords.join(', ')}`, m.brokenWords.length === 0);
      if (width >= 1280) {
        // The column takes the room up to the window's edge, less the page's own inset.
        hold(`${name}'s column using the room at ${width}, its right edge within 48px of the window's: ${told}`, m.frame.right >= width - 48);
        hold(`${name}'s prose at most the reading width at ${width}: ${told}`, m.widestProse <= READING + 1);
      }
      // Beside the side panel at 1920 the list stands beside the guide; at 1280 the guide would be narrower than its
      // reading width beside it, and the list is a menu over it.
      if (width === 1920) hold(`the guides listed beside ${name} at ${width}, no menu: ${told}`, m.list.shown && !m.menu);
      if (width < 1920 && !phone) hold(`the guides a menu over ${name} at ${width} beside the side panel, the list put away: ${told}`, m.menu && !m.list.shown);
      if (width >= 1280 && name === 'library') {
        hold(`the long command line shown whole, not scrolling in its box, at ${width}: ${told}`, m.long && m.long.scroll <= m.long.client);
        hold(`the code of A library wider than its prose at ${width}: ${told}`, m.long && m.long.width > m.widestProse);
      }
      if (width >= 1920 && name === 'fleet') hold(`a table of the fleet's guide wider than its prose at ${width}: ${told}`, m.widestTable > m.widestProse + 1);
      if (phone) {
        hold(`the guides a menu over the guide on a phone, the list put away: ${told}`, m.menu && !m.list.shown);
        hold(`the guide taking the phone's width: ${told}`, m.frame.width >= width - 48);
      }
      const crowded = await pageCrowded(page, '.about-page .view-head');
      hold(`nothing of the page's head over anything else at ${width}: ${crowded.join('; ')}`, crowded.length === 0);
    }
    // ---- at 1280 with the side panel put away: the list beside the guide again, the long line whole ----------------
    if (width === 1280) {
      await choose(page, 'library');
      await page.getByRole('button', { name: 'Collapse the side panel', exact: true }).click();
      await page.locator('.about-page nav.about-guides').waitFor();
      await read(page, 'library');
      await page.screenshot({ path: `${out}/aboutwide-1280-library-sideless.png` });
      const m = await measured(page);
      const told = JSON.stringify(m);
      hold(`the guides listed beside A library at 1280 with the side panel put away: ${told}`, m && m.list.shown && !m.menu);
      hold(`the long command line whole at 1280 with the list beside it: ${told}`, m?.long && m.long.scroll <= m.long.client && m.frame.right >= width - 48);
      await page.getByRole('button', { name: 'Expand the side panel', exact: true }).click();
      await choose(page, 'fleet');
    }
    // ---- one marked as read, whatever the pointer is over --------------------------------------------------------
    if (width === 1920) {
      const entries = page.locator('.about-page .about-guide');
      const others = (await entries.evaluateAll((all) => all.map((one) => one.dataset.guide))).filter((name) => name !== 'fleet').slice(0, 3);
      for (const other of others) {
        await page.locator(`.about-page .about-guide[data-guide="${other}"]`).hover();
        const marks = await entries.evaluateAll((all) => {
          // How far an entry's wash stands from the list's ground, by luminance: what reads as marked.
          const rgb = (colour) => (colour.match(/[\d.]+/g) ?? []).map(Number);
          const lum = ([r, g, b]) => 0.2126 * r + 0.7152 * g + 0.0722 * b;
          let ground = null;
          for (let up = all[0].parentElement; up && !ground; up = up.parentElement) {
            const [r, g, b, a = 1] = rgb(getComputedStyle(up).backgroundColor);
            if (a > 0) ground = [r, g, b];
          }
          ground ??= [0, 0, 0];
          return all.map((one) => {
            const style = getComputedStyle(one);
            const [r, g, b, a = 1] = rgb(style.backgroundColor);
            const over = [r * a + ground[0] * (1 - a), g * a + ground[1] * (1 - a), b * a + ground[2] * (1 - a)];
            return { name: one.dataset.guide, current: one.getAttribute('aria-current') === 'page', wash: Math.abs(lum(over) - lum(ground)), weight: Number(style.fontWeight) };
          });
        });
        const chosen = marks.filter((one) => one.current);
        const pointed = marks.find((one) => one.name === other);
        const told = JSON.stringify({ chosen, pointed });
        hold(`exactly one guide marked as read with the pointer over ${other} at ${width}: ${told}`, chosen.length === 1 && chosen[0].name === 'fleet');
        hold(`the pointer's mark on ${other} weaker than the one read's at ${width}, and not bold: ${told}`, chosen.length === 1 && pointed.wash < chosen[0].wash && pointed.weight < chosen[0].weight);
        hold(`only the one read in bold at ${width}: ${told}`, marks.filter((one) => one.weight >= 600).length === 1);
      }
      await page.screenshot({ path: `${out}/aboutwide-${width}-pointed.png`, clip: { x: 0, y: 0, width: Math.min(width, 900), height: Math.min(height, 700) } });
    }
    // ---- What is and Technical at the same width ------------------------------------------------------------------
    for (const word of ['about', 'technical']) {
      await page.locator(`.about-page [role="tab"][data-about-tab="${word}"]`).click();
      await page.locator(`.about-page [role="tabpanel"][data-about-tab="${word}"]`).waitFor();
      if (word === 'about') await page.frameLocator('.about-page iframe.page-frame').getByRole('heading', { level: 1 }).waitFor();
      else await page.locator('.about-page .about-technical .about-report').waitFor();
      await page.screenshot({ path: `${out}/aboutwide-${width}-${word}.png` });
      const crowded = await pageCrowded(page, '.about-page');
      hold(`nothing of ${word} over anything else or past the window at ${width}: ${crowded.join('; ')}`, crowded.length === 0);
      const sideways = await page.evaluate(() => document.documentElement.scrollWidth - window.innerWidth);
      hold(`nothing scrolling sideways at ${width} with ${word}`, sideways <= 0);
      if (word === 'about' && width >= 1280) {
        const prose = await page.evaluate(() => {
          const frame = document.querySelector('.about-page iframe.page-frame');
          return { frame: frame.getBoundingClientRect().right, widest: Math.max(0, ...[...frame.contentDocument.querySelectorAll('main > p')].map((one) => one.getBoundingClientRect().width)) };
        });
        hold(`What is ${said.name} in a column as wide as the room, its prose at the reading width, at ${width}: ${JSON.stringify(prose)}`, prose.frame >= width - 48 && prose.widest <= READING + 1);
      }
    }
    await page.context().close();
  }
  await browser.close();
  if (problems.length) wrong.push(`errors in the page: ${problems.join('; ')}`);
} catch (err) {
  failed = err;
} finally {
  daemon.kill('SIGTERM');
  await new Promise((gone) => daemon.on('exit', gone));
  for (const dir of [data, home]) await rm(dir, { recursive: true, force: true });
}
if (failed) {
  console.error(failed);
  process.exit(1);
}
if (wrong.length) {
  console.error(`expected:\n- ${wrong.join('\n- ')}`);
  process.exit(1);
}
console.log(`pictures are in ${out}`);
