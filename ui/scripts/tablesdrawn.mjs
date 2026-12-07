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
// cell leaves it drawn, chosen whole, and a letter typed then is dropped;
// Edit as text at its top right shows its text, the caret where the cell
// pressed is written, with Done over it, which draws it again; so do Enter
// on it chosen and Escape, and a press elsewhere. Arrowing down chooses the
// table, then the diagram, and goes on past them, opening nothing; Ctrl,
// Shift and E (and the palette's command) show the text of the table beside
// the caret and draw it again. The diagram's Edit as text shows its text
// with its drawing under it. Words dragged over in a cell have Comment over
// them, the table still drawn. The diagram is drawn with its text out of sight; the info box,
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
  const topic = JSON.parse((await cli('page', 'make', '--discussion', 'Latency and throughput', '--body', ARTICLE, '--json')).stdout).id;
  const bodyNow = async () => JSON.parse((await cli('page', 'show', topic, '--json')).stdout).page?.data?.body ?? '';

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
    const table = document.querySelector('.topic-post .writer-drawn table.prose-table').getBoundingClientRect();
    return { editor: editor.width, frame: frame.width, text: paragraph.width, table: table.width };
  });
  expect(`the table as wide as the text, got ${JSON.stringify(widths)}`, widths.frame >= widths.text - 2);
  // Its rules run the whole width of the page, as a short table's did not (card 1009).
  expect(`the table's rules as wide as the text, got ${JSON.stringify(widths)}`, widths.table >= widths.text - 2);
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

  // ── A press leaves it drawn, chosen whole ───────────────────────────────
  const chosenTable = writer.locator('.writer-drawn.chosen[data-drawn="table"]');
  const edit = drawnTable.getByRole('button', { name: 'Edit as text', exact: true });
  const head = writer.locator('.writer-drawn-head');
  const done = head.getByRole('button', { name: 'Done', exact: true });
  await drawnTable.locator('td', { hasText: 'Main memory reference' }).click();
  await shown(chosenTable, 'the table chosen whole on a press on a cell');
  expect('its text still out of sight after a press', !(await source.isVisible()));
  expect('the table still drawn after a press', await drawnTable.locator('table.prose-table').isVisible());
  // Chosen, its Edit as text shows, quiet, at its top right.
  await page.mouse.move(5, 5);
  await page.waitForFunction(() => getComputedStyle(document.querySelector('.topic-post .writer-drawn[data-drawn="table"] .writer-drawn-edit')).opacity === '1');
  const placedEdit = await page.evaluate(() => {
    const host = document.querySelector('.topic-post .writer-drawn[data-drawn="table"]').getBoundingClientRect();
    const button = document.querySelector('.topic-post .writer-drawn[data-drawn="table"] .writer-drawn-edit').getBoundingClientRect();
    return { top: button.top - host.top, right: host.right - button.right };
  });
  expect(`Edit as text at the drawing's top right, got ${JSON.stringify(placedEdit)}`, placedEdit.top >= 0 && placedEdit.top <= 12 && placedEdit.right >= 0 && placedEdit.right <= 8);
  // A letter typed with it chosen is dropped, and nothing is written over it.
  await page.keyboard.type('q');
  expect('a letter typed over a chosen table written nowhere', (await source.textContent()) === TABLE);
  await page.screenshot({ path: `${out}/tablesdrawn-03-chosen${looked}.png` });

  // ── Edit as text shows its text, the caret at the cell pressed; Done draws it again ──
  await edit.click();
  await shown(source, "the table's text shown on Edit as text");
  await shown(done, 'Done over the text being written');
  const caret = await page.evaluate(() => {
    const selection = document.getSelection();
    const node = selection.anchorNode;
    return node?.textContent?.slice(selection.anchorOffset, selection.anchorOffset + 21) ?? '';
  });
  expect(`the caret where the cell pressed is written, got ${JSON.stringify(caret)}`, caret === 'Main memory reference');
  await page.screenshot({ path: `${out}/tablesdrawn-04-written${looked}.png` });
  await done.click();
  await shown(drawnTable.locator('table.prose-table'), 'the table drawn again on Done');
  expect('its text out of sight again after Done', !(await source.isVisible()));
  await shown(chosenTable, 'the table chosen whole after Done, the keyboard where it was');

  // ── Enter on it chosen shows its text; Escape draws it again ────────────
  await page.keyboard.press('Enter');
  await shown(source, "the table's text shown on Enter with it chosen");
  await page.keyboard.press('Escape');
  await shown(drawnTable.locator('table.prose-table'), 'the table drawn again on Escape');
  expect('its text out of sight after Escape', !(await source.isVisible()));
  // Leaving it draws it again too.
  await page.keyboard.press('Enter');
  await shown(source, "the table's text shown again on Enter");
  await writer.locator('p', { hasText: 'The end.' }).click();
  await shown(drawnTable.locator('table.prose-table'), 'the table drawn again once the caret leaves');
  expect('its text out of sight again', !(await source.isVisible()));

  // ── Arrowing onto it chooses it whole, and on past it; nothing opens ────
  // From words chosen at the end of the line above, as the editor has them (the bar over them is drawn from its own selection).
  const chooseAbove = () =>
    page.evaluate(() => {
      const text = [...document.querySelectorAll('.topic-post .ProseMirror > p')].find((one) => one.textContent.includes('Numbers worth knowing')).firstChild;
      text.parentElement.closest('.ProseMirror').focus();
      const range = document.createRange();
      range.setStart(text, text.textContent.indexOf('knowing'));
      range.setEnd(text, text.textContent.length);
      document.getSelection().removeAllRanges();
      document.getSelection().addRange(range);
    });
  await chooseAbove();
  await shown(page.locator('.select-bar:not([hidden])'), 'the bar over the words chosen above the table');
  await page.keyboard.press('ArrowDown');
  await shown(chosenTable, 'the table chosen whole on arrowing down onto it');
  expect('its text out of sight on arrowing onto it', !(await source.isVisible()));
  const chosenDiagram = writer.locator('.writer-drawn.chosen[data-drawn="mermaid"]');
  await page.keyboard.press('ArrowDown');
  await shown(chosenDiagram, 'the diagram chosen whole on arrowing on');
  expect('the table no longer chosen', (await chosenTable.count()) === 0);
  expect("the diagram's text out of sight on arrowing onto it", (await writer.locator('pre:has(code)', { hasText: 'Cache --> Memory' }).filter({ visible: true }).count()) === 0);
  await page.screenshot({ path: `${out}/tablesdrawn-05-arrowed${looked}.png` });
  await page.keyboard.press('ArrowDown');
  await hidden(chosenDiagram, 'the diagram let go on arrowing past it');
  const at = await page.evaluate(() => document.getSelection().anchorNode?.parentElement?.closest('p')?.textContent ?? '');
  expect(`the caret in the line under the diagram, got ${JSON.stringify(at)}`, at.startsWith('The end.'));
  await page.keyboard.press('ArrowUp');
  await shown(chosenDiagram, 'the diagram chosen whole on arrowing back up');
  await page.keyboard.press('ArrowUp');
  await shown(chosenTable, 'the table chosen whole on arrowing up again');
  expect('nothing shown as text by arrowing', !(await source.isVisible()));

  // ── The command, from its keys and from the palette ─────────────────────
  // At the line above the table, Ctrl, Shift and E shows the table's text, and again draws it.
  await chooseAbove();
  await shown(page.locator('.select-bar:not([hidden])'), 'the bar over the words chosen above the table again');
  await page.keyboard.press('Control+Shift+KeyE');
  await shown(source, "the table's text shown by the command's keys from the line above it");
  await page.keyboard.press('Control+Shift+KeyE');
  await shown(drawnTable.locator('table.prose-table'), 'the table drawn again by the same keys');
  await shown(chosenTable, 'chosen whole after');
  await page.keyboard.press('Control+Shift+KeyP');
  const palette = page.locator('.palette-input');
  await palette.waitFor();
  await palette.fill('Edit the table, diagram or box');
  await page.keyboard.press('Enter');
  await shown(source, "the table's text shown by the command from the palette");
  await page.keyboard.press('Escape');
  await shown(drawnTable.locator('table.prose-table'), 'drawn again after the palette');

  // ── The diagram's text, its drawing under it, and back ──────────────────
  const diagram = writer.locator('.writer-drawn[data-drawn="mermaid"]:not(.under)');
  await diagram.hover();
  await diagram.getByRole('button', { name: 'Edit as text', exact: true }).click();
  await shown(writer.locator('pre:has(code)', { hasText: 'Cache --> Memory' }).filter({ visible: true }), "the diagram's text shown on Edit as text");
  await shown(writer.locator('.writer-drawn.under[data-drawn="mermaid"] svg'), 'the diagram drawn under its text');
  await page.screenshot({ path: `${out}/tablesdrawn-06-diagram${looked}.png` });
  await done.click();
  await shown(writer.locator('.writer-drawn.chosen[data-drawn="mermaid"]:not(.under)'), 'the diagram drawn again on Done, chosen whole');
  expect("the diagram's text out of sight again", (await writer.locator('pre:has(code)', { hasText: 'Cache --> Memory' }).filter({ visible: true }).count()) === 0);

  // ── Words dragged over in a cell stay chosen, to be commented on ────────
  const cellWords = await drawnTable.locator('td', { hasText: 'Read 1 MB from an SSD' }).boundingBox();
  await page.mouse.move(cellWords.x + 2, cellWords.y + cellWords.height / 2);
  await page.mouse.down();
  await page.mouse.move(cellWords.x + cellWords.width - 2, cellWords.y + cellWords.height / 2, { steps: 8 });
  await page.mouse.up();
  const wordsBar = page.locator('.page-words-bar:not([hidden])');
  await shown(wordsBar.getByRole('button', { name: 'Comment', exact: true }), "Comment over words dragged over in the table's cell");
  expect('the table still drawn with words chosen in it', !(await source.isVisible()) && (await drawnTable.locator('table.prose-table').isVisible()));
  expect('the words chosen', (await page.evaluate(() => document.getSelection().toString())).includes('SSD'));
  await page.screenshot({ path: `${out}/tablesdrawn-07-words${looked}.png` });
  await page.keyboard.press('Escape');

  // ── Saved: the table's text byte for byte ───────────────────────────────
  await writer.locator('p', { hasText: 'The end.' }).click();
  await page.keyboard.press('End');
  await page.keyboard.type(' Really.');
  await page.waitForFunction(() => document.querySelector('.topic-top .topic-saved')?.dataset.said === 'Saved', null, { timeout: 15000 });
  const saved = await bodyNow();
  expect(`the word saved and the table kept as it was written, got ${JSON.stringify(saved)}`, saved.includes('The end. Really.') && saved.includes(TABLE) && saved.includes('```mermaid\ngraph LR\n  Cache --> Memory\n```'));

  // ── At a phone's width ──────────────────────────────────────────────────
  const phone = await signedIn({ viewport: { width: 390, height: 844 }, isMobile: true, hasTouch: true, deviceScaleFactor: 2 });
  await shown(phone.locator('.topic-post .writer-drawn[data-drawn="table"] table.prose-table'), 'the table drawn on a phone');
  await laid(phone, "at a phone's width");
  await phone.screenshot({ path: `${out}/tablesdrawn-08-phone${looked}.png` });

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
