// A yes or no's switch level with its property's name, wherever a property row holds one (the owner, 2026-12-17: "we
// need to make sure this dial is vertically aligned with its property").
//
//   DAEMON=../target/debug/factory node scripts/switchlevel.mjs [out-dir]
//
// Shop's `articles` table has Subjects (a row of another table), Read and Saved (each a yes or no); its library of
// documents declares Public. Each switch's middle is held, by the boxes, within a pixel of the middle of its name's
// capitals (its baseline less half a capital's height, by its font's own measures), at Compact, Balanced and Roomy: a
// row's properties in the drawer beside its table, and the same row in a tab of its own; a document's Details in its
// drawer (Public, its page's Web page and its Discussion); a new card's form, whose board keeps Urgent, a yes or no;
// and the row's tab at 390 wide. Each knob is in its track's middle; a switch turned on stays where it was. The
// environment variables are those of walkthrough.mjs; LOOK's size is worn, its density stood over by each of the three.
import { execFile, spawn } from 'node:child_process';
import { mkdir, readdir, rm, writeFile } from 'node:fs/promises';
import { homedir } from 'node:os';
import { join, resolve } from 'node:path';
import { promisify } from 'node:util';
import { chromium } from 'playwright-core';
import { blueprint, loaded } from './behaved.mjs';
import { drawerAtRest } from './drawer.mjs';
import { endsWithThis } from './ends.mjs';
import { unfoldAll } from './folded.mjs';
import { saysWhere } from './where.ts';

const run = promisify(execFile);
const out = resolve(process.argv[2] ?? 'shots');
const binary = resolve(process.env.DAEMON ?? '../target/debug/factory');
const repo = resolve('..');
const own = `switchlevel-${process.pid}`;
const data = join(out, `${own}-data`);
const home = join(out, `${own}-home`);
const scheme = process.env.SCHEME ?? 'dark';
const TABLES = blueprint({
  name: 'articles',
  description: 'A table of articles with two yes or no fields beside a row of another table.',
  holds: ['projects', 'records'],
  steps: [
    {
      key: 'subjects',
      do: 'collection.ensure',
      with: { name: 'subjects', fields: { title: { type: 'text', required: true } }, views: { rows: { kind: 'table' } } },
    },
    {
      key: 'articles',
      do: 'collection.ensure',
      with: {
        name: 'articles',
        fields: { title: { type: 'text', required: true }, subjects: { type: 'record', of: 'subjects' }, read: { type: 'flag' }, saved: { type: 'flag' } },
        views: { rows: { kind: 'table' } },
      },
    },
  ],
});
const HOURS = '# Opening hours\n\nNine to five, most days.\n';
// Each density as its look says it (`--density` in `looks.ts`).
const DENSITIES = [
  ['compact', '0.8'],
  ['balanced', '1'],
  ['roomy', '1.25'],
];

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
  await cli('apply', 'articles', '--project', 'shop');
  await cli('record', 'add', 'shop', 'subjects', 'title=Enoch');
  await cli('record', 'add', 'shop', 'articles', 'title=Mirrors', 'subjects=shop-subjects-1', 'read=true');
  const docs = join(data, 'projects', 'shop', 'docs');
  await rm(docs, { recursive: true, force: true });
  await mkdir(docs, { recursive: true });
  await writeFile(join(docs, 'hours.md'), HOURS);
  await cli('apply', 'std/docs', '--project', 'shop', '--param', 'fields_kept=beside');
  // A board whose cards keep a yes or no beside what every card has, asked in a new card's form.
  await cli('apply', 'std/board', '--project', 'shop');
  await cli('board', 'add', 'shop', 'Sweep the yard', '--status', 'backlog');
  await cli('table', 'columns', 'add', 'shop', 'board', 'Urgent', '--kind', 'flag');

  const cache = `${homedir()}/.cache/ms-playwright`;
  const shells = (await readdir(cache)).filter((entry) => entry.startsWith('chromium_headless_shell')).sort();
  browser = await chromium.launch({
    executablePath: process.env.BROWSER ?? `${cache}/${shells.at(-1)}/chrome-headless-shell-linux64/chrome-headless-shell`,
    args: (process.env.BROWSER_FLAGS ?? '').split(' ').filter(Boolean),
    env: process.env.BROWSER_LIBS ? { ...process.env, LD_LIBRARY_PATH: process.env.BROWSER_LIBS } : process.env,
  });
  const problems = [];
  const missed = [];
  const expect = (what, ok) => {
    if (!ok) throw new Error(`expected ${what}`);
  };
  const opened = async (width, height, at) => {
    const context = await browser.newContext({ viewport: { width, height }, colorScheme: scheme });
    const page = await context.newPage();
    pages.push(page);
    page.on('pageerror', (err) => problems.push(err.message));
    await page.goto(at);
    await page.getByLabel('Email').fill('ada@example.com');
    await page.getByLabel('Password').fill('correct horse');
    await page.getByRole('button', { name: 'Sign in', exact: true }).last().click();
    return page;
  };
  /** The page worn at a density, over whatever look it wears: the inline measure on the root stands over a sheet's. */
  const dense = (page, value) => page.evaluate((density) => document.documentElement.style.setProperty('--density', density, 'important'), value);
  /**
   * Every switch in a property row under `within`: the middle of its box, and the middle of its name's first line of
   * text (the text of its row's name, a grip or other button in it left out), each where the page draws it.
   */
  const levels = (page, within) =>
    page.evaluate((selector) => {
      const lines = [];
      for (const root of document.querySelectorAll(selector)) {
        for (const toggle of root.querySelectorAll('input[role="switch"]')) {
          if (!toggle.checkVisibility()) continue;
          // Its name: the `dt` of its row in a list of properties, else the words of the label it is in.
          const dd = toggle.closest('dd');
          const named = dd ? dd.previousElementSibling : toggle.closest('label');
          if (!named) continue;
          const walker = document.createTreeWalker(named, NodeFilter.SHOW_TEXT, { acceptNode: (node) => (node.textContent.trim() && !node.parentElement.closest('button') ? NodeFilter.FILTER_ACCEPT : NodeFilter.FILTER_REJECT) });
          const text = walker.nextNode();
          if (!text) continue;
          const range = document.createRange();
          range.selectNodeContents(text);
          const line = range.getClientRects()[0];
          // The middle of its capitals, which is what the eye reads as the middle of a name: its baseline (the top of
          // the text's box and the font's ascent) less half the height of a capital, by the font's own measures.
          const pen = document.createElement('canvas').getContext('2d');
          pen.font = getComputedStyle(text.parentElement).font;
          const measured = pen.measureText(text.textContent.trim());
          const baseline = line.top + measured.fontBoundingBoxAscent;
          const cap = pen.measureText('H').actualBoundingBoxAscent;
          const box = toggle.getBoundingClientRect();
          // The baseline is found so only where the text's box is the font's ascent and descent, as Chromium draws it.
          const font = measured.fontBoundingBoxAscent + measured.fontBoundingBoxDescent;
          // Its knob, by where it is drawn in the track: its middle from the track's top, beside the track's middle.
          const knob = getComputedStyle(toggle, '::after');
          const knobOff = parseFloat(knob.top) + parseFloat(knob.height) / 2 - box.height / 2;
          lines.push({ name: text.textContent.trim(), text: baseline - cap / 2, box: (line.top + line.bottom) / 2, switch: (box.top + box.bottom) / 2, knob: knobOff, measured: Math.abs(line.bottom - line.top - font) <= 1 });
        }
      }
      return lines;
    }, within);
  /** Each switch under `within` held level with its name at each density, each said in `missed` where it is not. */
  const level = async (page, where, within, count, picture) => {
    for (const [said, value] of DENSITIES) {
      await dense(page, value);
      const found = await levels(page, within);
      expect(`${count} switches in ${where} at ${said}, got ${JSON.stringify(found)}`, found.length >= count);
      for (const one of found) {
        expect(`${one.name}'s text box to be its font's ascent and descent, which its baseline is found by`, one.measured);
        const off = one.switch - one.text;
        console.log(`${where}, ${said}: ${one.name}'s switch ${off >= 0 ? 'below' : 'above'} the middle of its name's capitals by ${Math.abs(off).toFixed(2)}px (${(one.switch - one.box).toFixed(2)}px from its text's box), its knob ${one.knob.toFixed(2)}px from its track's middle`);
        if (Math.abs(one.knob) > 0.5) missed.push(`${where} at ${said}: ${one.name}'s knob ${one.knob.toFixed(2)}px from its track's middle`);
        if (Math.abs(off) > 1) missed.push(`${where} at ${said}: ${one.name}'s switch middle ${one.switch.toFixed(2)}, its name's line ${one.text.toFixed(2)}`);
      }
      if (picture) await page.screenshot({ path: `${out}/switchlevel-${picture}-${said}-${scheme}.png` });
    }
    await dense(page, '');
  };

  // ── A row's properties in the drawer beside its table ──────────────────
  const page = await opened(1280, 900, `${url}/shop/articles`);
  const line = page.locator('table.grid tr[data-row]', { hasText: 'Mirrors' });
  await line.waitFor();
  await line.hover();
  await line.locator('.grid-open').click();
  const props = drawerAtRest(page).locator('.row-props');
  await props.locator('[data-prop="saved"]').getByRole('switch', { name: 'Saved' }).waitFor({ timeout: 15000 });
  // Pointed at, as the owner's picture has it: its grip shown beside its name.
  await props.locator('[data-prop="read"] dt').hover();
  await level(page, "the row's drawer", '.drawer .row-props', 2, 'drawer-1280');
  // Turned on, it stays where it was.
  const before = await levels(page, '.drawer .row-props');
  await props.locator('[data-prop="saved"]').getByRole('switch', { name: 'Saved' }).click();
  await props.locator('[data-prop="saved"]').getByRole('switch', { name: 'Saved', checked: true }).waitFor();
  const after = await levels(page, '.drawer .row-props');
  expect(`each switch where it was as Saved is turned on, got ${JSON.stringify([before, after])}`, before.every((one, nth) => Math.abs(one.switch - after[nth].switch) <= 0.5));

  // ── The same row in a tab of its own ───────────────────────────────────
  const tab = await opened(1280, 900, `${url}/shop/articles/shop-articles-1`);
  await tab.locator('.row-tab .row-props [data-prop="saved"]').getByRole('switch', { name: 'Saved' }).waitFor({ timeout: 15000 });
  await level(tab, "the row's tab", '.row-tab .row-props', 2, 'tab-1280');

  // ── A document's Details in its drawer: Public, and its page's Web page ─
  const doc = await opened(1280, 900, url);
  await doc.locator('.rail').waitFor();
  const resources = doc.locator('.rail').getByRole('button', { name: 'Resources', exact: true });
  if ((await resources.getAttribute('aria-pressed')) !== 'true') await resources.click();
  await unfoldAll(doc);
  await doc.locator('.nav').getByRole('button', { name: 'Docs', exact: true }).first().click();
  await doc.locator('.library-line', { hasText: 'Opening hours' }).locator('.rows-line').click({ modifiers: ['Control'] });
  await doc.locator('.topic-post .ProseMirror p', { hasText: 'Nine to five' }).click();
  await doc.keyboard.press('Alt+Shift+R');
  const details = drawerAtRest(doc).locator('.topic-drawer[data-pane="details"]');
  await details.getByRole('switch', { name: 'Public' }).waitFor({ timeout: 15000 });
  await level(doc, "a document's Details", '.drawer .topic-drawer[data-pane="details"]', 1, 'details-1280');

  // ── A new card's form: its name and its switch a little past it ────────
  const board = await opened(1280, 900, url);
  await board.locator('.rail').waitFor({ state: 'attached' });
  await board.evaluate(() => (location.hash = '#/board/shop'));
  await board.locator('.board [data-card]').first().waitFor();
  await board.locator('.view-head .board-acts').getByRole('button', { name: 'Add card', exact: true }).click();
  const form = drawerAtRest(board).getByRole('form', { name: 'New card', exact: true });
  await form.locator('.flag-field', { hasText: 'Urgent' }).getByRole('switch').waitFor({ timeout: 15000 });
  await form.locator('.flag-field', { hasText: 'Urgent' }).scrollIntoViewIfNeeded();
  await level(board, "a new card's form", '.drawer form', 1, 'form-1280');

  // ── At 390 wide ────────────────────────────────────────────────────────
  const narrow = await opened(390, 844, `${url}/shop/articles/shop-articles-1`);
  await narrow.locator('.row-tab .row-props [data-prop="saved"]').getByRole('switch', { name: 'Saved' }).waitFor({ timeout: 15000 });
  await level(narrow, "the row's tab at 390 wide", '.row-tab .row-props', 2, 'tab-390');

  if (missed.length) throw new Error(`expected each switch's middle within a pixel of the middle of its name's capitals, and its knob in its track's middle:\n${missed.join('\n')}`);
  if (problems.length) throw new Error(`errors in the page:\n${problems.join('\n')}`);
} catch (err) {
  failed = err;
  for (const [nth, page] of pages.entries()) await page.screenshot({ path: `${out}/switchlevel-failed-${nth}.png` }).catch(() => undefined);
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
