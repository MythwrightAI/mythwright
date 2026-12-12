// A Markdown file read formatted or as its source (card 1207; `views/peek.tsx`, over `ui/src/mdshown.ts`).
//
//   DAEMON=../target/debug/factory node scripts/mdview.mjs [out-dir]
//
// Ada, who owns the factory, with a card that has notes.md, steps.md, a picture and a log attached from a terminal.
// notes.md opened from the card's Attachments tab is shown formatted by the renderer pages use: its headings as
// headings, its table as a table, its lists, its code; a picture beside it (another of the card's) drawn, one that is not
// beside it said, one somewhere else a link that is never fetched; a link to a file beside it shows that one in the
// viewer, a link to a heading of it brings that heading into view, and a link to a file not beside it said. Formatted
// and Source are in the viewer's head, Formatted chosen; Source shows its text with its lines numbered, Save still
// there; the choice kept as the viewer is closed and opened again, and as the page is loaded again. Nothing the page
// asks for is anywhere but the factory. At a phone's width the table scrolls in its own box and the head's buttons are
// at least 40px tall. A project's Markdown file opened from Files is written in place, formatted, with Source beside.
// The environment variables are those of walkthrough.mjs.
//
// As the list of checks said it (docs/working/client-checks.md, moved here by card 1331):
// (card 1207) a Markdown file attached to a card read formatted or as its source: notes.md opened from the
// Attachments tab shown Formatted at first, by the renderer pages use, its title a heading of the first level, its
// two sections of the second, its table a table (Item and Price, its cells), its list a list, its words made strong
// and its code as code, with no line of the source and no mark of Markdown; a picture beside it (another of the
// card's) drawn from what is attached, one not beside it said, one on the web a link; a link to a file not beside it
// said by its title, one on the web opened in a window of its own; Formatted and Source within the viewer's head; a
// link to a heading of it bringing that heading to the top of the text with the page's address unchanged, and one to
// steps.md showing it ("2 of 4"), formatted too; Source showing its text with its lines numbered and Save of
// notes.md; a log offering neither; Escape closing the viewer with the drawer still open though what had the keyboard
// went with the Markdown file; Source kept as the viewer is closed and opened again and as the page is loaded again,
// and Formatted kept once chosen again; a project's Markdown file opened from Files written in place, formatted (its
// title and its table), with Source at its top; at 390 by touch Formatted the first time, the table within the
// screen, the text not scrolled sideways as a whole and every button in the head at least 40px tall; nothing asked of
// anywhere but the factory (`mdview-*.png`).
import { execFile, spawn } from 'node:child_process';
import { mkdir, readdir, rm, writeFile } from 'node:fs/promises';
import { homedir } from 'node:os';
import { join, resolve } from 'node:path';
import { promisify } from 'node:util';
import { chromium } from 'playwright-core';
import { drawerAtRest } from './drawer.mjs';
import { endsWithThis } from './ends.mjs';
import { saysWhere } from './where.ts';

const run = promisify(execFile);
const out = resolve(process.argv[2] ?? 'shots');
const binary = resolve(process.env.DAEMON ?? '../target/debug/factory');
const repo = resolve('..');
const data = join(out, 'mdview-data');
const home = join(out, 'mdview-home');

const FENCE = '```';
const NOTES = [
  '# Till notes',
  '',
  'What the till does, and what each thing **costs**.',
  '',
  '## Prices',
  '',
  '| Item | Price |',
  '| --- | ---: |',
  '| Coffee | 3.20 |',
  '| Tea | 2.80 |',
  '',
  '## Steps',
  '',
  '- Open the till',
  '- Count the coins',
  '',
  `${FENCE}sh`,
  'till open --count',
  FENCE,
  '',
  'See [the steps](steps.md), [the web](https://example.com/till) and [an old page](docs/gone.md).',
  '',
  '![The till](till.png)',
  '',
  '![Gone](missing.png)',
  '',
  '![Far away](https://example.com/far.png)',
  '',
  'Back to [the prices](#prices).',
  '',
].join('\n');
const STEPS = '# Steps\n\n1. Open it\n2. Count it\n';
const NAMES = ['notes.md', 'steps.md', 'till.png', 'till.log'];

await mkdir(out, { recursive: true });
for (const dir of [data, home]) await rm(dir, { recursive: true, force: true });
await mkdir(home, { recursive: true });
const daemon = spawn(binary, ['serve', '--workspace', 'off', '--data', data, '--listen', '127.0.0.1:0', '--adapter', 'builtin'], {
  cwd: repo,
  stdio: ['ignore', 'pipe', 'inherit'],
});
endsWithThis(daemon);
const url = await saysWhere(daemon);
const env = { ...process.env, HOME: home, XDG_CONFIG_HOME: join(home, 'config') };
const cli = (...args) => run(binary, [...args, '--url', url], { cwd: repo, env, maxBuffer: 16 * 1024 * 1024 });

let failed = null;
let lastPage = null;
let browser = null;
try {
  const cache = `${homedir()}/.cache/ms-playwright`;
  const shells = (await readdir(cache)).filter((entry) => entry.startsWith('chromium_headless_shell')).sort();
  browser = await chromium.launch({
    executablePath: process.env.BROWSER ?? `${cache}/${shells.at(-1)}/chrome-headless-shell-linux64/chrome-headless-shell`,
    args: (process.env.BROWSER_FLAGS ?? '').split(' ').filter(Boolean),
    env: process.env.BROWSER_LIBS ? { ...process.env, LD_LIBRARY_PATH: process.env.BROWSER_LIBS } : process.env,
  });
  const scheme = process.env.SCHEME ?? 'dark';
  const problems = [];
  const outside = [];
  const expect = (what, ok) => {
    if (!ok) throw new Error(`expected ${what}`);
  };

  // ── What is attached: two Markdown files, a picture drawn by the browser, a log ──────────────────────────────
  const painter = await browser.newPage();
  const b64 = await painter.evaluate(() => {
    const canvas = document.createElement('canvas');
    [canvas.width, canvas.height] = [480, 200];
    const draw = canvas.getContext('2d');
    draw.fillStyle = 'hsl(200 60% 35%)';
    draw.fillRect(0, 0, 480, 200);
    draw.fillStyle = '#fff';
    draw.font = 'bold 40px sans-serif';
    draw.fillText('the till', 30, 110);
    return canvas.toDataURL('image/png').split(',')[1];
  });
  await painter.close();
  await writeFile(join(home, 'till.png'), Buffer.from(b64, 'base64'));
  await writeFile(join(home, 'notes.md'), NOTES);
  await writeFile(join(home, 'steps.md'), STEPS);
  await writeFile(join(home, 'till.log'), '12:00 the till said yes\n');

  await cli('register', '--email', 'ada@example.com', '--name', 'Ada', '--password', 'correct horse');
  await cli('project', 'create', '--bare', 'Shop');
  await cli('apply', 'std/board', '--project', 'shop');
  await cli('board', 'add', 'shop', 'Read the till notes');
  for (const name of NAMES) {
    const id = /ratt_\w+/.exec((await cli('record', 'attach', 'shop-1', join(home, name))).stdout)?.[0];
    expect(`${name} attached, with its id said`, !!id);
  }

  const signedIn = async (how) => {
    const context = await browser.newContext({ ...how, colorScheme: scheme });
    const page = await context.newPage();
    lastPage = page;
    page.on('pageerror', (err) => problems.push(err.message));
    // Nothing the page asks for is anywhere but the factory: a picture somewhere else is a link, never fetched.
    page.on('request', (request) => {
      const to = request.url();
      if (!to.startsWith(url) && !/^(data|blob|about):/.test(to)) outside.push(to);
    });
    await page.goto(url);
    await page.getByLabel('Email').fill('ada@example.com');
    await page.getByLabel('Password').fill('correct horse');
    await page.getByRole('button', { name: 'Sign in', exact: true }).last().click();
    await page.locator('.rail').waitFor({ state: 'attached' });
    return page;
  };
  /** The card's drawer opened at its Attachments tab, with all four listed. */
  const attachments = async (page, tap = false) => {
    await page.evaluate(() => (location.hash = '#/board/shop'));
    const card = page.locator('.board .card', { hasText: 'Read the till notes' });
    await (tap ? card.tap() : card.click());
    const drawer = drawerAtRest(page);
    const tab = drawer.locator('.card-tabs [role="tab"][data-tab="@attachments"]');
    await tab.filter({ hasText: `Attachments (${NAMES.length})` }).waitFor();
    await (tap ? tab.tap() : tab.click());
    await drawer.locator('.record-file').nth(NAMES.length - 1).waitFor();
    return drawer;
  };
  const viewer = (page) => page.locator('.modal.carousel');
  const box = (locator) => locator.evaluate((one) => one.getBoundingClientRect().toJSON());
  /** notes.md opened over the window from its likeness. */
  const opened = async (page, drawer, tap = false) => {
    const thumb = drawer.locator('.record-file', { hasText: 'notes.md' }).locator('.record-file-thumb');
    await (tap ? thumb.tap() : thumb.click());
    await viewer(page).locator('.carousel-place', { hasText: /^1 of 4$/ }).waitFor();
  };
  const way = (page, name) => viewer(page).locator('.md-shown').getByRole('tab', { name, exact: true });
  const chosen = async (page, name) => (await way(page, name).getAttribute('aria-pressed')) === 'true';
  /** What is shown formatted: the headings, the table and the lists as such, and no numbered lines. */
  const formatted = async (page) => {
    const read = viewer(page).locator('.md-formatted');
    await read.locator('.prose-table').waitFor();
    expect('Formatted to be the one chosen', (await chosen(page, 'Formatted')) && !(await chosen(page, 'Source')));
    expect('the title a heading of the first level', (await read.locator('.prose-heading.level-1[role="heading"]').innerText()).trim() === 'Till notes');
    const second = (await read.locator('.prose-heading.level-2').allInnerTexts()).map((one) => one.trim());
    expect(`the two sections headings of the second level, got ${JSON.stringify(second)}`, JSON.stringify(second) === JSON.stringify(['Prices', 'Steps']));
    const head = (await read.locator('.prose-table th').allInnerTexts()).map((one) => one.trim());
    const cells = (await read.locator('.prose-table td').allInnerTexts()).map((one) => one.trim());
    expect(`the table's headings Item and Price, got ${JSON.stringify(head)}`, JSON.stringify(head) === JSON.stringify(['Item', 'Price']));
    expect(`the table's cells, got ${JSON.stringify(cells)}`, JSON.stringify(cells) === JSON.stringify(['Coffee', '3.20', 'Tea', '2.80']));
    expect('the list a list of two', (await read.locator('.prose-list [role="listitem"]').count()) === 2);
    expect('the words made strong', (await read.locator('strong', { hasText: 'costs' }).count()) === 1);
    await read.locator('pre, code', { hasText: 'till open --count' }).first().waitFor();
    expect('no line of the source shown', (await viewer(page).locator('.peek-lines').count()) === 0);
    expect('no mark of Markdown shown', !(await read.innerText()).includes('| --- |') && !(await read.innerText()).includes('# Till'));
    return read;
  };
  /** What is shown as its source: the text, each line numbered, as before. */
  const source = async (page) => {
    await viewer(page).locator('.peek-lines li', { hasText: /^# Till notes$/ }).waitFor();
    expect('Source to be the one chosen', (await chosen(page, 'Source')) && !(await chosen(page, 'Formatted')));
    expect('the table as it is written', (await viewer(page).locator('.peek-lines li', { hasText: /^\| --- \| ---: \|$/ }).count()) === 1);
    expect('the lines numbered', (await viewer(page).locator('.peek-lines').evaluate((list) => list.tagName)) === 'OL');
    expect('nothing formatted shown', (await viewer(page).locator('.md-formatted').count()) === 0);
  };
  /** What is shown come in whole, for a picture of the page: what fades it in is over. */
  const settled = (page) => page.waitForFunction(() => [...document.querySelectorAll('.carousel-stage > *')].every((one) => one.getAnimations().length === 0));
  const saved = async (page) => expect('Save of notes.md in the head', (await viewer(page).locator('a.carousel-save').getAttribute('download')) === 'notes.md');

  // ── Opened: formatted, by the renderer pages use ─────────────────────────────────────────────────────────────
  const page = await signedIn({ viewport: { width: 1280, height: 860 } });
  let drawer = await attachments(page);
  await opened(page, drawer);
  let read = await formatted(page);
  await saved(page);
  // A picture beside it drawn, from the card's own; one not beside it said; one somewhere else a link, never fetched.
  await page.waitForFunction(() => document.querySelector('.md-formatted img.picture-drawn')?.naturalWidth > 0);
  expect('the picture beside it drawn from what is attached', (await read.locator('img.picture-drawn').getAttribute('src')).includes('/api/attachments/'));
  await read.locator('.md-missing', { hasText: 'missing.png is not beside this file' }).waitFor();
  expect('a picture somewhere else a link to it', (await read.locator('a.picture-elsewhere').getAttribute('href')) === 'https://example.com/far.png');
  expect('a link to a file not beside it said', ((await read.locator('a.md-nowhere', { hasText: 'an old page' }).getAttribute('title')) ?? '').includes('docs/gone.md is not beside this file'));
  expect('a link somewhere else opened in a window of its own', (await read.locator('a', { hasText: 'the web' }).getAttribute('target')) === '_blank');
  // The head's words all in sight.
  const head = await box(viewer(page).locator('.carousel-head'));
  const pills = await box(viewer(page).locator('.md-shown'));
  expect(`Formatted and Source within the head, got ${JSON.stringify(pills)} in ${JSON.stringify(head)}`, pills.left >= head.left && pills.right <= head.right && pills.top >= head.top - 1 && pills.bottom <= head.bottom + 1);
  await settled(page);
  await page.screenshot({ path: `${out}/mdview-1-formatted-1280.png` });
  // A link to a heading of it brings that heading into view, and the page is where it was.
  const at = page.url();
  const scroll = viewer(page).locator('.md-formatted');
  await read.locator('a', { hasText: 'the prices' }).click();
  await page.waitForFunction(() => {
    const heading = document.querySelector('.md-formatted [data-section="prices"]');
    const room = document.querySelector('.md-formatted')?.getBoundingClientRect();
    const top = heading?.getBoundingClientRect().top;
    return room && top !== undefined && top >= room.top - 2 && top <= room.top + 80;
  });
  expect(`the page left where it was, got ${page.url()}`, page.url() === at);
  expect('the text scrolled within itself', (await scroll.evaluate((one) => one.scrollTop)) > 0);
  // A link to a file beside it shows that one in the viewer, formatted too.
  await read.locator('a', { hasText: 'the steps' }).click();
  await viewer(page).locator('.carousel-place', { hasText: /^2 of 4$/ }).waitFor();
  await viewer(page).locator('.md-formatted .prose-heading.level-1', { hasText: 'Steps' }).waitFor();
  await page.keyboard.press('ArrowLeft');
  read = await formatted(page);

  // ── Source: its text with its lines numbered, as before, and Save ────────────────────────────────────────────
  await way(page, 'Source').click();
  await source(page);
  await saved(page);
  await settled(page);
  await page.screenshot({ path: `${out}/mdview-2-source-1280.png` });
  // A log is its lines whichever is chosen, and offers neither.
  await page.keyboard.press('End');
  await viewer(page).locator('.peek-lines li', { hasText: 'the till said yes' }).waitFor();
  expect('a log offering neither Formatted nor Source', (await viewer(page).locator('.md-shown').count()) === 0);

  // ── The choice kept: closed and opened again, and the page loaded again ──────────────────────────────────────
  // Escape closes the viewer and only that, though what had the keyboard (Source) went with the Markdown file.
  await page.keyboard.press('Escape');
  await viewer(page).waitFor({ state: 'detached' });
  await drawer.locator('.card-tabs [role="tab"][data-tab="@attachments"][aria-selected="true"]').waitFor();
  expect('the drawer still open under the viewer closed', (await drawerAtRest(page).count()) === 1);
  await opened(page, drawer);
  await source(page);
  await page.reload();
  await page.locator('.rail').waitFor({ state: 'attached' });
  drawer = await attachments(page);
  await opened(page, drawer);
  await source(page);
  await way(page, 'Formatted').click();
  await formatted(page);
  await page.keyboard.press('Escape');
  await viewer(page).waitFor({ state: 'detached' });
  await opened(page, drawer);
  await formatted(page);
  await page.keyboard.press('Escape');

  // ── A project's Markdown file opened from Files: written in place, formatted, its source beside ──────────────
  await cli('api', 'PUT', '/api/projects/shop/file', '--body', JSON.stringify({ path: 'notes.md', content: NOTES }));
  await page.goto(`${url}/shop/repo/notes.md`);
  const doc = page.locator('.ProseMirror');
  await doc.locator('h1', { hasText: 'Till notes' }).waitFor();
  await doc.locator('table th', { hasText: 'Price' }).waitFor();
  expect('its Source at its top', (await page.getByRole('button', { name: 'Source', exact: true }).count()) >= 1);
  await page.screenshot({ path: `${out}/mdview-3-file-1280.png` });

  // ── At a phone's width: Formatted the first time, the table in a box of its own, the head's buttons large ─────
  const phone = await signedIn({ viewport: { width: 390, height: 844 }, isMobile: true, hasTouch: true });
  const small = await attachments(phone, true);
  await opened(phone, small, true);
  const narrow = await formatted(phone);
  const frame = await box(narrow.locator('.prose-table-frame'));
  const room = await box(narrow);
  expect(`the table within the screen, got ${JSON.stringify(frame)}`, frame.left >= room.left - 1 && frame.right <= room.right + 1 && frame.right <= 391);
  const wide = await narrow.evaluate((one) => one.scrollWidth - one.clientWidth);
  expect(`the text not scrolled sideways as a whole, ${wide}px over`, wide <= 1);
  const short = await viewer(phone)
    .locator('.carousel-head button:visible, .carousel-head a:visible')
    .evaluateAll((all) => all.map((one) => [one.textContent.trim(), Math.round(one.getBoundingClientRect().height)]).filter(([, height]) => height < 40));
  expect(`every button in the head at least 40px tall on a phone, got ${JSON.stringify(short)}`, short.length === 0);
  await settled(phone);
  await phone.screenshot({ path: `${out}/mdview-4-formatted-390.png` });
  await way(phone, 'Source').tap();
  await source(phone);
  await settled(phone);
  await phone.screenshot({ path: `${out}/mdview-5-source-390.png` });

  expect(`nothing asked of anywhere but the factory, got ${JSON.stringify(outside)}`, outside.length === 0);
  if (problems.length) throw new Error(`errors in the page:\n${problems.join('\n')}`);
} catch (err) {
  failed = err;
  await lastPage?.screenshot({ path: `${out}/mdview-failed.png` }).catch(() => {});
} finally {
  await browser?.close().catch(() => {});
  daemon.kill('SIGTERM');
  await new Promise((gone) => daemon.on('exit', gone));
  for (const dir of [data, home]) await rm(dir, { recursive: true, force: true });
}
if (failed) {
  console.error(failed);
  process.exit(1);
}
console.log(`pictures are in ${out}`);
