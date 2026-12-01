// A topic's article written in place draws what the page read draws in
// place of a block's text, wherever the caret is not in it, as Notion and
// Obsidian's live preview do (`write/drawn.ts`).
//
//   DAEMON=../target/debug/factory node scripts/tablesdrawn.mjs [out-dir]
//
// Ada owns the factory and makes from a terminal an article (Latency and
// throughput) with a table of numbers, whose cells hold a link and bold
// words, a diagram and an info box. Written in place, the table is drawn
// as a table, as wide as the text, its link a link and its bold bold, its
// text out of sight; Chart draws it as a chart and Table back. A press on a
// cell shows its text with the caret where that cell's words are written,
// and a press elsewhere draws it again; arrowing down into it shows its
// text too. The diagram is drawn with its text out of sight; the info box,
// drawn beside the article, is a line saying so. A word typed elsewhere is
// saved, and the table's text is kept byte for byte. At a phone's width the
// table scrolls sideways in its own box and the page does not. The
// environment variables are those of walkthrough.mjs (`SCHEME`, `LOOK`
// among them).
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
const data = join(out, 'tablesdrawn-data');
const home = join(out, 'tablesdrawn-home');
const looked = `${process.env.LOOK ? '-looked' : ''}${process.env.SCHEME === 'light' ? '-light' : ''}`;

await mkdir(out, { recursive: true });
for (const dir of [data, home]) await rm(dir, { recursive: true, force: true });
await mkdir(home, { recursive: true });
const env = { ...process.env, HOME: home, XDG_CONFIG_HOME: join(home, 'config'), XDG_DATA_HOME: join(home, 'share') };
const daemon = spawn(binary, ['serve', '--workspace', 'off', '--data', data, '--listen', '127.0.0.1:0', '--adapter', 'builtin'], { cwd: repo, env, stdio: ['ignore', 'pipe', 'inherit'] });
endsWithThis(daemon);
const url = await saysWhere(daemon);
const cli = (...args) => run(binary, [...args, '--url', url], { cwd: repo, env });

const TABLE = [
  '| Operation | Time (ns) | Read more |',
  '|:----------|----------:|:----------|',
  '| L1 cache reference | 1 | [Caches](https://example.com/caches) |',
  '| Main memory reference | 100 | **slow** next to the cache |',
  '| Read 1 MB from an SSD | 49000 | sequential |',
].join('\n');
const ARTICLE = [
  '```infobox',
  'title: Latency',
  'Unit: nanoseconds',
  '```',
  '',
  'Numbers worth knowing.',
  '',
  TABLE,
  '',
  '```mermaid',
  'graph LR',
  '  Cache --> Memory',
  '```',
  '',
  'The end.',
  '',
].join('\n');

let failed = null;
let shownLast = null;
try {
  await cli('register', '--email', 'ada@example.com', '--name', 'Ada', '--password', 'correct horse');
  const topic = JSON.parse((await cli('topic', 'make', 'Latency and throughput', '--body', ARTICLE, '--json')).stdout).id;
  const bodyNow = async () => JSON.parse((await cli('topic', 'show', topic, '--json')).stdout).topic?.data?.body ?? '';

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
  const shown = async (locator, what) => {
    await locator.waitFor({ timeout: 10000 }).catch(() => {
      throw new Error(`expected ${what}`);
    });
  };
  const hidden = async (locator, what) => {
    await locator.waitFor({ state: 'hidden', timeout: 10000 }).catch(() => {
      throw new Error(`expected ${what}`);
    });
  };
  const laid = async (on, what) => {
    const wrong = await pageCrowded(on, '.topic-page');
    expect(`nothing of the page over anything else ${what}: ${wrong.join('; ')}`, wrong.length === 0);
    const sideways = await on.evaluate(() => [document.documentElement, document.querySelector('.topic-page')].map((one) => one.scrollWidth - one.clientWidth));
    expect(`nothing to scroll sideways ${what}, got ${sideways.join(', ')}px`, sideways.every((one) => one <= 0));
  };
  const signedIn = async (how) => {
    const context = await browser.newContext({ ...how, colorScheme: process.env.SCHEME ?? 'dark' });
    const page = await context.newPage();
    shownLast = page;
    page.on('pageerror', (err) => problems.push(err.message));
    await page.goto(`${url}/topic/${encodeURIComponent('Latency and throughput')}`);
    await page.getByLabel('Email').fill('ada@example.com');
    await page.getByLabel('Password').fill('correct horse');
    await page.getByRole('button', { name: 'Sign in', exact: true }).last().click();
    return page;
  };

  const page = await signedIn({ viewport: { width: 1280, height: 900 } });
  const writer = page.locator('.topic-post .ProseMirror');
  await shown(writer.locator('p', { hasText: 'Numbers worth knowing' }), 'the article, written in place');
  const drawnTable = writer.locator('.writer-drawn[data-drawn="table"]');
  const source = writer.locator('pre.writer-table');

  // ── Drawn as a table, as the page read draws it ─────────────────────────
  await shown(drawnTable.locator('table.prose-table'), 'the table drawn as a table in the editor');
  expect('its text out of sight', !(await source.isVisible()));
  await shown(drawnTable.locator('td a', { hasText: 'Caches' }), 'a link in a cell drawn as a link');
  await shown(drawnTable.locator('td strong', { hasText: 'slow' }), 'bold words in a cell drawn bold');
  const widths = await page.evaluate(() => {
    const editor = document.querySelector('.topic-post .ProseMirror').getBoundingClientRect();
    const frame = document.querySelector('.topic-post .writer-drawn .prose-table-frame').getBoundingClientRect();
    const paragraph = document.querySelector('.topic-post .ProseMirror > p').getBoundingClientRect();
    return { editor: editor.width, frame: frame.width, text: paragraph.width };
  });
  expect(`the table as wide as the text, got ${JSON.stringify(widths)}`, widths.frame >= widths.text - 2);
  // No lines between its columns, as a table read has none: what draws one is named where one is drawn.
  const ruled = await page.evaluate(() => {
    const cell = document.querySelector('.topic-post .writer-drawn td:nth-child(2)');
    const style = getComputedStyle(cell);
    if (style.borderLeftWidth === '0px' && style.borderRightWidth === '0px') return null;
    const rules = [...document.styleSheets].flatMap((sheet) => {
      try {
        return [...sheet.cssRules];
      } catch {
        return [];
      }
    });
    const by = rules.filter((rule) => rule.selectorText && cell.matches(rule.selectorText) && /border-(left|right)|border:/.test(rule.cssText)).map((rule) => rule.cssText.slice(0, 160));
    return { left: style.borderLeftWidth, right: style.borderRightWidth, by };
  });
  expect(`no lines between the columns of a table drawn, got ${JSON.stringify(ruled)}`, ruled === null);
  await shown(writer.locator('.writer-drawn[data-drawn="mermaid"]'), 'the diagram drawn in its place');
  expect("the diagram's text out of sight", (await writer.locator('pre:has(code)', { hasText: 'Cache --> Memory' }).filter({ visible: true }).count()) === 0);
  await shown(writer.locator('.writer-drawn-apart', { hasText: 'An info box, drawn beside the page' }), 'the info box a line saying it is drawn beside the page');
  await laid(page, 'with the table drawn');
  await page.screenshot({ path: `${out}/tablesdrawn-01-table${looked}.png` });

  // ── Chart and Table ─────────────────────────────────────────────────────
  await drawnTable.hover();
  await drawnTable.getByRole('button', { name: 'Chart', exact: true }).click();
  await shown(drawnTable.locator('.chart-view'), 'the table drawn as a chart on Chart');
  await page.screenshot({ path: `${out}/tablesdrawn-02-chart${looked}.png` });
  await drawnTable.getByRole('button', { name: 'Table', exact: true }).click();
  await shown(drawnTable.locator('table.prose-table'), 'the table again on Table');
  expect('the text still out of sight after Chart and Table', !(await source.isVisible()));

  // ── A press on a cell shows its text, the caret at that cell's words; elsewhere draws it again ──
  await drawnTable.locator('td', { hasText: 'Main memory reference' }).click();
  await shown(source, "the table's text shown on a press on a cell");
  await hidden(drawnTable, 'the drawing put away while its text is written');
  const caret = await page.evaluate(() => {
    const selection = document.getSelection();
    const node = selection.anchorNode;
    return node?.textContent?.slice(selection.anchorOffset, selection.anchorOffset + 21) ?? '';
  });
  expect(`the caret where the cell pressed is written, got ${JSON.stringify(caret)}`, caret === 'Main memory reference');
  await page.screenshot({ path: `${out}/tablesdrawn-03-written${looked}.png` });
  await writer.locator('p', { hasText: 'The end.' }).click();
  await shown(drawnTable.locator('table.prose-table'), 'the table drawn again once the caret leaves');
  expect('its text out of sight again', !(await source.isVisible()));

  // ── Arrowing in ──────────────────────────────────────────────────────────
  // From words chosen at the end of the line above, as the editor has them (the bar over them is drawn from its own selection).
  await page.evaluate(() => {
    const text = [...document.querySelectorAll('.topic-post .ProseMirror > p')].find((one) => one.textContent.includes('Numbers worth knowing')).firstChild;
    text.parentElement.closest('.ProseMirror').focus();
    const range = document.createRange();
    range.setStart(text, text.textContent.indexOf('knowing'));
    range.setEnd(text, text.textContent.length);
    document.getSelection().removeAllRanges();
    document.getSelection().addRange(range);
  });
  await shown(page.locator('.select-bar:not([hidden])'), 'the bar over the words chosen above the table');
  await page.keyboard.press('ArrowDown');
  await shown(source, "the table's text shown on arrowing down into it");
  await page.keyboard.press('ArrowUp');
  await shown(drawnTable.locator('table.prose-table'), 'drawn again on arrowing out');

  // ── Saved: the table's text byte for byte ───────────────────────────────
  await writer.locator('p', { hasText: 'The end.' }).click();
  await page.keyboard.press('End');
  await page.keyboard.type(' Really.');
  await page.waitForFunction(() => document.querySelector('.topic-page-head .topic-saved')?.textContent === 'Saved', null, { timeout: 15000 });
  const saved = await bodyNow();
  expect(`the word saved and the table kept as it was written, got ${JSON.stringify(saved)}`, saved.includes('The end. Really.') && saved.includes(TABLE) && saved.includes('```mermaid\ngraph LR\n  Cache --> Memory\n```'));

  // ── At a phone's width ──────────────────────────────────────────────────
  const phone = await signedIn({ viewport: { width: 390, height: 844 }, isMobile: true, hasTouch: true, deviceScaleFactor: 2 });
  await shown(phone.locator('.topic-post .writer-drawn[data-drawn="table"] table.prose-table'), 'the table drawn on a phone');
  await laid(phone, "at a phone's width");
  await phone.screenshot({ path: `${out}/tablesdrawn-04-phone${looked}.png` });

  await browser.close();
  if (problems.length) throw new Error(`errors in the page:\n${problems.join('\n')}`);
} catch (err) {
  failed = err;
  await shownLast?.screenshot({ path: `${out}/tablesdrawn-failed${looked}.png` }).catch(() => undefined);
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
