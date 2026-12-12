// A library's document peeked at in the drawer beside its library, as Notion's side peek (card 872,
// `views/docpeek.tsx`).
//
//   DAEMON=../target/debug/factory node scripts/docpeek.mjs [out-dir]
//
// Shop's library has Opening hours and Price list, and declares Public and Tags. Its line pressed, Opening hours opens in
// the drawer: the page itself, the library beside it and never under it, its line marked; the drawer's head with no
// name of its own and Open in new tab. There it is written in: Public switched on is kept, its title changed in its
// path is the library's line's, and words typed in its text are kept in its file. The arrows from its line take the
// drawer to Price list and back; another line pressed takes it there. Open in new tab opens the document in a tab,
// the drawer put away; Ctrl and its line, and the middle button on it, open the tab at once. Laid out as a table, the
// library's Open reads as the row's other words, not in capitals, and opens the drawer too, the row marked. A table's
// row that is no page keeps its form in the drawer. The environment variables are those of walkthrough.mjs.
//
// As the list of checks said it (docs/working/client-checks.md, moved here by card 1331):
// (card 872) a library's document peeked at in the drawer: its line pressed, the page itself there, the library
// beside it and never under it, its line marked, the drawer's head with no name of its own, the » and Open in new tab
// first and its path after them (card 1218), no gear of the page's in the page, the library's head keeping its own
// buttons, clear of the drawer (`pageRowKept`, card 1241); Public switched on there kept, its title changed in its
// path the library's line's, words typed in its text kept in its file; the arrows from its line taking the drawer to
// the next document and back, another line pressed taking it there; Open in new tab opening the document's tab, the
// drawer put away; Ctrl and the middle button on a line opening the tab at once; laid out as a table, Open in the
// row's own words (not in capitals) opening the drawer, the row marked; a row of a table that is no page keeping its
// form (`docpeek-*-<scheme>.png`).
import { execFile, spawn } from 'node:child_process';
import { mkdir, readdir, readFile, rm, writeFile } from 'node:fs/promises';
import { homedir } from 'node:os';
import { join, resolve } from 'node:path';
import { promisify } from 'node:util';
import { chromium } from 'playwright-core';
import { blueprint, loaded } from './behaved.mjs';
import { drawerAtRest, pageRowKept } from './drawer.mjs';
import { endsWithThis } from './ends.mjs';
import { unfoldAll } from './folded.mjs';
import { saysWhere } from './where.ts';

const run = promisify(execFile);
const out = resolve(process.argv[2] ?? 'shots');
const binary = resolve(process.env.DAEMON ?? '../target/debug/factory');
const repo = resolve('..');
const own = `docpeek-${process.pid}`;
const data = join(out, `${own}-data`);
const home = join(out, `${own}-home`);
const scheme = process.env.SCHEME ?? 'dark';
const NOTES = blueprint({
  name: 'notes',
  description: 'A table of notes, which are no pages.',
  holds: ['projects', 'records'],
  steps: [{ key: 'notes', do: 'collection.ensure', with: { name: 'notes', fields: { title: { type: 'text', required: true } }, views: { rows: { kind: 'table' } } } }],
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
const pages = [];
try {
  await cli('register', '--email', 'ada@example.com', '--name', 'Ada', '--password', 'correct horse');
  await cli('project', 'create', '--bare', 'Shop');
  const docs = join(data, 'projects', 'shop', 'docs');
  await rm(docs, { recursive: true, force: true });
  await mkdir(docs, { recursive: true });
  // Long enough that the drawer scrolls it, for what is held at its top (card 1073).
  const days = Array.from({ length: 40 }, (_, nth) => `Week ${nth + 1}: as the week before.`).join('\n\n');
  await writeFile(join(docs, 'hours.md'), `# Opening hours\n\nNine to five, most days.\n\n${days}\n`);
  await writeFile(join(docs, 'prices.md'), '# Price list\n\nMugs are ten each.\n');
  await cli('apply', 'std/docs', '--project', 'shop', '--param', 'fields_kept=beside');
  await loaded(cli, home, NOTES);
  await cli('apply', 'notes', '--project', 'shop');
  await cli('record', 'add', 'shop', 'notes', 'title=Call the kiln man');
  const record = async (id) => JSON.parse((await cli('record', 'show', id, '--json')).stdout);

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
  const context = await browser.newContext({ viewport: { width: 1440, height: 900 }, colorScheme: scheme });
  const page = await context.newPage();
  pages.push(page);
  page.on('pageerror', (err) => problems.push(err.message));
  await page.goto(`${url}/shop/docs`);
  await page.getByLabel('Email').fill('ada@example.com');
  await page.getByLabel('Password').fill('correct horse');
  await page.getByRole('button', { name: 'Sign in', exact: true }).last().click();
  const line = (title) => page.locator('.library-line', { hasText: title });
  await line('Opening hours').waitFor();
  const drawer = drawerAtRest(page);
  const peek = drawer.locator('.doc-peek .topic-page[data-peek]');
  /** The document the drawer peeks at, by its title in its path. */
  const peekedAt = async (title, what) => {
    await drawer.locator('.drawer-head .topic-path-title', { hasText: title }).waitFor({ timeout: 10000 }).catch(() => {
      throw new Error(`expected ${title} peeked at ${what}`);
    });
  };

  // ── A line pressed: the document in the drawer, the library beside it ──
  await line('Opening hours').locator('.rows-line').click();
  await peekedAt('Opening hours', 'once its line is pressed');
  await peek.locator('.ProseMirror p', { hasText: 'Nine to five' }).waitFor();
  const boxes = await page.evaluate(() => ({ drawer: document.querySelector('.drawer').getBoundingClientRect().toJSON(), library: document.querySelector('.table-body').getBoundingClientRect().toJSON() }));
  expect(`the library beside the drawer, never under it: ${JSON.stringify(boxes)}`, boxes.library.right <= boxes.drawer.left + 0.5);
  expect('its line marked in the library', (await line('Opening hours').getAttribute('class')).includes('peeked'));
  expect("no name of the drawer's own in its head", (await drawer.locator('.drawer-head h2').count()) === 0);
  expect('Open in new tab in its head', (await drawer.locator('.drawer-head').getByRole('button', { name: 'Open in new tab', exact: true }).count()) === 1);
  expect('no drawer gear of its own in the page peeked at', (await peek.locator('.topic-drawer-open').count()) === 0);
  // Its path in the drawer's head, after the » and Open in new tab (card 1218), and its title the first of its properties (card 1077).
  const head = await page.evaluate(() => {
    const box = (one) => one.getBoundingClientRect().toJSON();
    const where = document.querySelector('.drawer .drawer-head .drawer-where .topic-path');
    const out = document.querySelector('.drawer .drawer-head .drawer-out');
    return { where: where && box(where), out: out && box(out), inPage: document.querySelectorAll('.drawer .doc-peek .topic-path').length };
  });
  expect(`its path in the drawer's head and not in the page, got ${JSON.stringify(head)}`, head.where && head.inPage === 0);
  const middle = (one) => one.y + one.height / 2;
  // The » and Open in new tab first, at the head's left, as a side peek's, its path after them (card 1218).
  expect(`its path on the line of Open in new tab, after it, got ${JSON.stringify(head)}`, Math.abs(middle(head.where) - middle(head.out)) < 2 && head.where.left >= head.out.right - 0.5);
  const firstProp = peek.locator('.doc-peek-props .doc-prop').first();
  expect(`Title the first of its properties, got ${await firstProp.getAttribute('data-prop')}`, (await firstProp.getAttribute('data-prop')) === 'title' && (await firstProp.innerText()).includes('Opening hours'));
  await page.screenshot({ path: `${out}/docpeek-1-peek-${scheme}.png` });
  // The library keeps its own head's buttons beside the peek, the peek its own row in the drawer's head (card 1241).
  await pageRowKept(page, 'with a document peeked at beside the library');

  // ── Written in there: a property, its title, its text ──────────────────
  const publicSwitch = peek.locator('.doc-peek-props [data-prop="public"]').getByRole('switch', { name: 'Public' });
  const switched = page.waitForResponse((response) => response.url().includes('/api/records/') && response.request().method() === 'PATCH');
  await publicSwitch.click();
  expect('Public switched on and kept', (await switched).ok() && (await record('shop-docs:hours')).data?.public === true);
  await drawer.locator('.drawer-head .topic-path-name').click();
  const naming = drawer.locator('.drawer-head .topic-path-title input');
  await naming.fill('Opening times');
  await naming.press('Enter');
  await line('Opening times').waitFor({ timeout: 10000 }).catch(() => {
    throw new Error("expected the library's line to say the title changed in the drawer");
  });
  await peek.locator('.doc-prop[data-prop="title"]', { hasText: 'Opening times' }).waitFor();
  await peek.locator('.ProseMirror p', { hasText: 'Nine to five' }).click();
  await page.keyboard.press('End');
  // Kept as the page keeps what is written in it: the save that carries the words, then its file.
  const saved = page.waitForResponse(async (response) => response.url().includes('/api/pages/') && response.request().method() === 'PATCH' && (response.request().postData() ?? '').includes('Closed on Sundays.'), { timeout: 20000 });
  await page.keyboard.type(' Closed on Sundays.');
  expect('the words typed in the drawer saved', (await saved).ok());
  const file = join(docs, 'hours.md');
  expect(`the words typed in the drawer kept in its file, got ${await readFile(file, 'utf8')}`, (await readFile(file, 'utf8')).includes('Closed on Sundays.'));
  await page.screenshot({ path: `${out}/docpeek-2-written-${scheme}.png` });

  // ── Scrolled while written: its path and its tools held flush at the drawer's top, on the drawer's ground (cards 1073, 1074) ──
  const held = await page.evaluate(() => {
    const top = document.querySelector('.drawer .doc-peek .topic-top');
    let scroller = top.parentElement;
    while (scroller && !/(auto|scroll)/.test(getComputedStyle(scroller).overflowY)) scroller = scroller.parentElement;
    scroller.scrollTop = scroller.scrollHeight;
    const writing = document.querySelector('.drawer .doc-peek .topic-page-head.is-writing');
    const ground = (one) => getComputedStyle(one).backgroundColor;
    return {
      gap: (writing ?? top).getBoundingClientRect().top - (scroller.getBoundingClientRect().top + scroller.clientTop),
      scrolled: scroller.scrollTop,
      drawer: ground(document.querySelector('.drawer')),
      top: ground(top),
      writing: writing ? ground(writing) : null,
    };
  });
  expect(`the document scrolled in the drawer, got ${held.scrolled}`, held.scrolled > 100);
  expect(`what is held at its top flush at the drawer's top, nothing showing over it, got ${held.gap.toFixed(1)} px between`, Math.abs(held.gap) < 0.5);
  expect(`its top row on the drawer's ground, got ${held.top} on ${held.drawer}`, held.top === held.drawer);
  expect(`its tools held while written, on the drawer's ground, got ${held.writing} on ${held.drawer}`, held.writing === held.drawer);
  await page.screenshot({ path: `${out}/docpeek-2b-held-${scheme}.png` });

  // ── The arrows, and another line pressed ───────────────────────────────
  await line('Opening times').locator('.rows-line').focus();
  await page.keyboard.press('ArrowDown');
  await peekedAt('Price list', 'by the down arrow');
  expect('Price list marked', (await line('Price list').getAttribute('class')).includes('peeked'));
  await page.keyboard.press('ArrowUp');
  await peekedAt('Opening times', 'by the up arrow');
  await line('Price list').locator('.rows-line').click();
  await peekedAt('Price list', 'once its line is pressed');

  // ── Open in new tab; Ctrl and the middle button open the tab at once ───
  await drawer.locator('.drawer-head').getByRole('button', { name: 'Open in new tab', exact: true }).click();
  await page.locator('.tab[aria-selected="true"]', { hasText: 'prices.md' }).or(page.locator('.tab[aria-selected="true"]', { hasText: 'Price list' })).first().waitFor();
  await page.locator('.drawer').waitFor({ state: 'detached' });
  await page.goto(`${url}/shop/docs`);
  await line('Opening times').waitFor();
  await line('Opening times').locator('.rows-line').click({ modifiers: ['Control'] });
  await page.locator('.tab[aria-selected="true"]', { hasText: /hours\.md|Opening times/ }).first().waitFor();
  expect('no drawer once Ctrl opens the tab', (await page.locator('.drawer').count()) === 0);
  await page.goto(`${url}/shop/docs`);
  await line('Price list').waitFor();
  await line('Price list').locator('.rows-line').click({ button: 'middle' });
  await page.locator('.tab[aria-selected="true"]', { hasText: /prices\.md|Price list/ }).first().waitFor();
  expect('no drawer once the middle button opens the tab', (await page.locator('.drawer').count()) === 0);

  // ── As a table: Open as the row's words, and the drawer ────────────────
  await page.goto(`${url}/shop/docs`);
  await line('Opening times').waitFor();
  await page.getByRole('button', { name: 'Add a view', exact: true }).click();
  await page.getByRole('menuitem', { name: /^Table/ }).click();
  const row = page.locator('table.grid tr[data-row]', { hasText: 'Price list' });
  await row.waitFor();
  await row.hover();
  const openButton = row.locator('.grid-open');
  await openButton.waitFor({ state: 'visible' });
  const said = await openButton.evaluate((one) => {
    const style = getComputedStyle(one);
    const cell = getComputedStyle(one.closest('td').querySelector('.cell-words') ?? one.closest('td'));
    return { transform: style.textTransform, spacing: style.letterSpacing, weight: style.fontWeight, size: style.fontSize, words: one.innerText.trim(), cellSize: cell.fontSize };
  });
  expect(`Open as the row's words, not in capitals: ${JSON.stringify(said)}`, said.transform === 'none' && (said.spacing === 'normal' || said.spacing === '0px') && Number(said.weight) <= 500 && said.words === 'Open' && parseFloat(said.size) >= 12);
  await page.screenshot({ path: `${out}/docpeek-3-table-${scheme}.png`, clip: { x: 280, y: 60, width: 1100, height: 260 } });
  await openButton.click();
  await peekedAt('Price list', "once a table row's Open is pressed");
  expect('its row marked', (await row.getAttribute('aria-current')) === 'true');
  await page.screenshot({ path: `${out}/docpeek-4-table-peek-${scheme}.png` });

  // ── A row that is no page keeps its form ───────────────────────────────
  await page.goto(`${url}/shop/notes`);
  const note = page.locator('table.grid tr[data-row]', { hasText: 'Call the kiln man' });
  await note.waitFor();
  await note.hover();
  await note.locator('.grid-open').click();
  await drawer.locator('.record-tabs, form, .whole').first().waitFor();
  expect('no page peeked at for a row that is no page', (await drawer.locator('.doc-peek').count()) === 0);

  if (problems.length) throw new Error(`errors in the page:\n${problems.join('\n')}`);
} catch (err) {
  failed = err;
  for (const [nth, page] of pages.entries()) await page.screenshot({ path: `${out}/docpeek-failed-${nth}.png` }).catch(() => undefined);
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
