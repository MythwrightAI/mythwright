// Rows of a table chosen and acted on together (card 1091; the owner, 2026-12-07: "users need to be able to select
// multiple table rows"), as Notion has it.
//
//   DAEMON=../target/debug/factory node scripts/rowschosen.mjs [out-dir]
//
// Ada's shop has a table of notes, `ROWS` of them (450 unless said), more than one window of them is drawn, read a window
// at a time. 1280 wide: a row's box is shown as the row is pointed at and not on the others; a press on it chooses that
// row and every box is shown; Shift with a press on a box five rows down chooses the run; Ctrl with a press on a row's
// cell adds a row and takes one; Escape lets go of all. By the keys alone: into the table, Shift and Space chooses the
// row the keyboard is on, Shift and Down twice carries the run, Ctrl and A chooses every row, Escape lets go. The head's
// box chooses every row the view shows, all of them and not only those drawn: the bar says so; Copy puts a line of heads
// and a line for every one of them on the clipboard, and Export CSV writes the same rows; Set… gives every one a value of
// a column in one request to the daemon and none a row. Two rows chosen are deleted in one request, into the Trash, and
// Undo gives both back. Two chosen are opened each in turn, the drawer's head going from one to the next. At a phone's
// width (390, by touch): a finger resting on a row chooses it, a tap then chooses another, the head's box all of them, and
// the bar's × lets go; the bar is inside the window. The environment variables are those of walkthrough.mjs.
import { execFile, spawn } from 'node:child_process';
import { mkdir, readdir, readFile, rm } from 'node:fs/promises';
import { homedir } from 'node:os';
import { join, resolve } from 'node:path';
import { promisify } from 'node:util';
import { chromium } from 'playwright-core';
import { blueprint, loaded } from './behaved.mjs';
import { drawerAtRest } from './drawer.mjs';
import { endsWithThis } from './ends.mjs';
import { unpaged } from './unpaged.mjs';
import { saysWhere } from './where.ts';

const run = promisify(execFile);
const out = resolve(process.argv[2] ?? 'shots');
const binary = resolve(process.env.DAEMON ?? '../target/debug/factory');
const repo = resolve('..');
const ROWS = Number(process.env.ROWS ?? 450);
const own = `rowschosen-${process.pid}`;
const data = join(out, `${own}-data`);
const home = join(out, `${own}-home`);

const TABLES = blueprint({
  name: 'notes',
  description: 'A table of notes.',
  holds: ['projects'],
  steps: [{ key: 'notes', do: 'collection.ensure', with: { name: 'notes', fields: { title: { type: 'text', required: true }, kind: { type: 'choice', of: ['open', 'done'] }, points: { type: 'number' } } } }],
});
const pad = (n) => String(n).padStart(3, '0');

await mkdir(out, { recursive: true });
for (const dir of [data, home]) await rm(dir, { recursive: true, force: true });
await mkdir(home, { recursive: true });
const env = { ...process.env, HOME: home, XDG_CONFIG_HOME: join(home, 'config'), XDG_DATA_HOME: join(home, 'share') };
const daemon = spawn(binary, ['serve', '--workspace', 'off', '--data', data, '--listen', '127.0.0.1:0', '--adapter', 'builtin'], { cwd: repo, env, stdio: ['ignore', 'pipe', 'inherit'] });
endsWithThis(daemon);
const url = await saysWhere(daemon);
const cli = (...args) => run(binary, [...args, '--url', url], { cwd: repo, env });

let failure = null;
let browser = null;
let lastPage = null;
try {
  await cli('register', '--email', 'ada@example.com', '--name', 'Ada', '--password', 'correct horse');
  await unpaged(url, cli);
  await cli('project', 'create', '--bare', 'Shop');
  await loaded(cli, home, TABLES);
  await cli('apply', 'notes', '--project', 'shop');
  const key = JSON.parse((await cli('key', 'filler', '--json')).stdout).token;
  const api = async (method, path, body) => {
    const answer = await fetch(`${url}/api${path}`, { method, headers: { authorization: `Bearer ${key}`, 'content-type': 'application/json' }, body: body && JSON.stringify(body) });
    if (!answer.ok) throw new Error(`${method} ${path}: ${answer.status} ${await answer.text()}`);
    return answer.json();
  };
  // Made one after another, so that the table's order (by number) is the order of their titles.
  for (let n = 1; n <= ROWS; n++) await api('POST', '/collections/shop/notes/records', { fields: { title: `Note ${pad(n)}`, kind: 'open', points: n } });
  const every = async () => (await api('GET', '/collections/shop/notes/records')).records;
  const ids = new Map((await every()).map((row) => [row.data.title, row.id]));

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
  /** What the page asked the daemon that writes, in order. */
  const writes = [];

  const signedIn = async (width) => {
    const phone = width < 600;
    const context = await browser.newContext(phone ? { viewport: { width, height: 844 }, isMobile: true, hasTouch: true, acceptDownloads: true } : { viewport: { width, height: 900 }, acceptDownloads: true });
    // What is copied is kept where the check reads it: a headless browser has no clipboard of its own to read back.
    await context.addInitScript(() => {
      window.__copied = [];
      Object.defineProperty(navigator, 'clipboard', { value: { writeText: async (text) => void window.__copied.push(text), readText: async () => window.__copied.at(-1) ?? '' } });
    });
    const page = await context.newPage();
    lastPage = page;
    page.setDefaultTimeout(30_000);
    page.on('pageerror', (err) => problems.push(err.message));
    page.on('request', (request) => request.method() !== 'GET' && writes.push(`${request.method()} ${new URL(request.url()).pathname}`));
    await page.goto(url);
    await page.getByLabel('Email').fill('ada@example.com');
    await page.getByLabel('Password').fill('correct horse');
    const signIn = page.getByRole('button', { name: 'Sign in', exact: true }).last();
    await (phone ? signIn.tap() : signIn.click());
    await page.locator('.rail').waitFor({ state: 'attached' });
    await page.evaluate(() => (location.hash = '/table/shop/notes'));
    await page.getByRole('heading', { name: /notes$/i, level: 1 }).or(page.locator('.view table.grid')).first().waitFor();
    await page.locator('.view table.grid tbody tr[data-row]').first().waitFor();
    return page;
  };
  const rowOf = (page, title) => page.locator(`.view table.grid tbody tr[data-row="${ids.get(title)}"]`);
  const boxOf = (page, title) => rowOf(page, title).locator('.grid-choose');
  const bar = (page) => page.locator('.chosen-bar');
  const saysChosen = async (page, words) => bar(page).locator('.chosen-count', { hasText: new RegExp(`^${words}$`) }).waitFor();
  const none = async (page) => {
    await bar(page).waitFor({ state: 'detached' });
    expect('no row chosen once let go of', (await page.locator('.view table.grid tbody tr[aria-selected="true"]').count()) === 0);
  };
  const chosenTitles = async (page) => (await page.locator('.view table.grid tbody tr[aria-selected="true"] td.grid-title .cell-words').allInnerTexts()).map((one) => one.trim());
  const shown = (locator) => locator.evaluate((element) => getComputedStyle(element).visibility === 'visible');
  const inWindow = async (page, locator) => {
    const box = await locator.boundingBox();
    const width = page.viewportSize().width;
    expect(`the bar inside the window, got ${JSON.stringify(box)} of ${width}`, box && box.x >= 0 && box.x + box.width <= width + 0.5);
  };
  const toastSaying = (page, words) => page.locator('.toast', { hasText: words });
  const batches = () => writes.filter((one) => one.endsWith('/records/batch')).length;
  const oneByOne = () => writes.filter((one) => /^(PATCH|DELETE) \/api\/records\//.test(one)).length;

  // ── 1280 wide, by the pointer and by the keys ──
  {
    const page = await signedIn(1280);
    const drawnRows = await page.locator('.view table.grid tbody tr[data-row]').count();
    expect(`fewer rows drawn than the table has, got ${drawnRows} of ${ROWS}`, drawnRows < ROWS);
    await rowOf(page, 'Note 001').hover();
    expect("the box of the row pointed at shown", await shown(boxOf(page, 'Note 001')));
    expect('the box of a row not pointed at hidden', !(await shown(boxOf(page, 'Note 003'))));
    await page.screenshot({ path: `${out}/rowschosen-1280-pointed.png` });

    await boxOf(page, 'Note 001').click();
    await saysChosen(page, '1 note chosen');
    expect('every box shown once a row is chosen', await shown(boxOf(page, 'Note 004')));
    await boxOf(page, 'Note 005').click({ modifiers: ['Shift'] });
    await saysChosen(page, '5 notes chosen');
    expect(`the run 1 to 5 chosen, got ${await chosenTitles(page)}`, (await chosenTitles(page)).join() === 'Note 001,Note 002,Note 003,Note 004,Note 005');
    const cellOf = (title) => rowOf(page, title).locator('td.grid-title > .cell');
    await cellOf('Note 007').click({ modifiers: ['Control'], position: { x: 60, y: 12 } });
    await saysChosen(page, '6 notes chosen');
    await cellOf('Note 003').click({ modifiers: ['Control'], position: { x: 60, y: 12 } });
    await saysChosen(page, '5 notes chosen');
    expect('no cell opened to be changed by a press with Ctrl', (await page.locator('.view td.editing').count()) === 0);
    expect(`1, 2, 4, 5 and 7 chosen, got ${await chosenTitles(page)}`, (await chosenTitles(page)).join() === 'Note 001,Note 002,Note 004,Note 005,Note 007');
    await page.screenshot({ path: `${out}/rowschosen-1280-run.png` });
    await page.keyboard.press('Escape');
    await none(page);

    // By the keys alone.
    await page.locator('.view .grid-scroll').focus();
    await page.keyboard.press('ArrowDown');
    await page.waitForFunction(() => document.activeElement?.closest('tr[data-row]') !== null);
    const first = await page.evaluate(() => document.activeElement.closest('tr[data-row]').dataset.row);
    await page.keyboard.press('Shift+Space');
    await saysChosen(page, '1 note chosen');
    await page.keyboard.press('Shift+ArrowDown');
    await saysChosen(page, '2 notes chosen');
    await page.keyboard.press('Shift+ArrowDown');
    await saysChosen(page, '3 notes chosen');
    const keyed = await page.evaluate(() => [...document.querySelectorAll('.view table.grid tbody tr[aria-selected="true"]')].map((tr) => tr.dataset.row));
    expect(`the run begun by Shift and Space from ${first}, got ${keyed}`, keyed.length === 3 && keyed[0] === first);
    await page.keyboard.press('Escape');
    await none(page);
    await page.keyboard.press('Control+a');
    await saysChosen(page, `${ROWS} notes chosen`);
    await page.keyboard.press('Escape');
    await none(page);

    // The head's box, shown as the table is pointed at: every row the view shows, not only those drawn.
    await rowOf(page, 'Note 001').hover();
    expect("the head's box shown while the table is pointed at", await shown(page.locator('.view table.grid thead .grid-choose-all')));
    await page.locator('.view table.grid thead .grid-choose-all').click();
    await saysChosen(page, `${ROWS} notes chosen`);
    await page.screenshot({ path: `${out}/rowschosen-1280-all.png` });
    await bar(page).getByRole('button', { name: 'Copy', exact: true }).click();
    await toastSaying(page, `Copied ${ROWS} notes as text.`).waitFor();
    const copied = await page.evaluate(() => window.__copied.at(-1));
    const lines = copied.trim().split('\n');
    expect(`a line of heads and one a row copied, got ${lines.length}`, lines.length === ROWS + 1 && lines[0].startsWith('Title\t') && lines.some((line) => line.startsWith(`Note ${pad(ROWS)}\t`)));
    const [download] = await Promise.all([page.waitForEvent('download'), bar(page).getByRole('button', { name: 'Export CSV', exact: true }).click()]);
    const csv = (await readFile(await download.path(), 'utf8')).trim().split(/\r?\n/);
    expect(`a CSV of every chosen row, got ${csv.length} lines`, csv.length === ROWS + 1 && csv[0].startsWith('id,'));

    // Set… gives every one of them a column's value, in one request.
    const [batchesBefore, singlesBefore] = [batches(), oneByOne()];
    await bar(page).getByRole('button', { name: 'Set…', exact: true }).click();
    await bar(page).getByRole('combobox', { name: 'Column', exact: true }).selectOption('kind');
    await bar(page).locator('.chosen-set').getByRole('combobox').last().selectOption('done');
    await bar(page).getByRole('button', { name: `Set on ${ROWS} notes`, exact: true }).click();
    await toastSaying(page, `Kind set on ${ROWS} notes.`).waitFor();
    expect(`one request set them all, got ${batches() - batchesBefore} and ${oneByOne() - singlesBefore} a row`, batches() - batchesBefore === 1 && oneByOne() === singlesBefore);
    expect('every note done', (await every()).every((row) => row.data.kind === 'done'));
    await page.screenshot({ path: `${out}/rowschosen-1280-set.png` });
    await bar(page).getByRole('button', { name: 'Let go of the chosen rows', exact: true }).click();
    await none(page);

    // Two chosen and deleted, in one request, into the Trash; Undo gives both back.
    await rowOf(page, 'Note 002').hover();
    await boxOf(page, 'Note 002').click();
    await boxOf(page, 'Note 004').click();
    await saysChosen(page, '2 notes chosen');
    const deletesBefore = batches();
    await bar(page).getByRole('button', { name: 'Delete', exact: true }).click();
    const moved = toastSaying(page, '2 notes: Moved to Trash');
    await moved.waitFor();
    await rowOf(page, 'Note 002').waitFor({ state: 'detached' });
    expect(`one request deleted both, got ${batches() - deletesBefore}`, batches() - deletesBefore === 1 && oneByOne() === singlesBefore);
    expect('both gone from the table', (await every()).length === ROWS - 2);
    await page.screenshot({ path: `${out}/rowschosen-1280-deleted.png` });
    await moved.getByRole('button', { name: 'Undo', exact: true }).click();
    await toastSaying(page, '2 notes are back.').waitFor();
    await rowOf(page, 'Note 002').waitFor();
    await rowOf(page, 'Note 004').waitFor();
    expect('both back', (await every()).length === ROWS);

    // Open each: the first chosen row's form, and the way to the next.
    await rowOf(page, 'Note 006').hover();
    await boxOf(page, 'Note 006').click();
    await boxOf(page, 'Note 008').click();
    await bar(page).getByRole('button', { name: 'Open each', exact: true }).click();
    const drawer = drawerAtRest(page);
    await drawer.locator('.row-steps', { hasText: '1 of 2' }).waitFor();
    await drawer.getByRole('button', { name: 'Next chosen row', exact: true }).click();
    await drawer.locator('.row-steps', { hasText: '2 of 2' }).waitFor();
    await page.locator('.drawer').getByText('Note 008').first().waitFor();
    await page.screenshot({ path: `${out}/rowschosen-1280-open-each.png` });
    await page.context().close();
  }

  // ── A phone's width, by touch ──
  {
    const page = await signedIn(390);
    const cdp = await page.context().newCDPSession(page);
    const centre = async (locator) => {
      const box = await locator.boundingBox();
      return { x: Math.round(box.x + Math.min(40, box.width / 2)), y: Math.round(box.y + box.height / 2) };
    };
    // A finger resting on a row chooses it: held until the page says so, then lifted.
    const at = await centre(rowOf(page, 'Note 001').locator('td.grid-title'));
    await cdp.send('Input.dispatchTouchEvent', { type: 'touchStart', touchPoints: [at] });
    await saysChosen(page, '1 note chosen');
    await cdp.send('Input.dispatchTouchEvent', { type: 'touchEnd', touchPoints: [] });
    expect('nothing opened to be changed by the finger resting', (await page.locator('.view td.editing').count()) === 0);
    await rowOf(page, 'Note 002').locator('td.grid-title').tap({ position: { x: 40, y: 12 } });
    await saysChosen(page, '2 notes chosen');
    await inWindow(page, bar(page));
    await page.screenshot({ path: `${out}/rowschosen-390-two.png` });
    await page.locator('.view table.grid thead .grid-choose-all').tap();
    await saysChosen(page, `${ROWS} notes chosen`);
    await inWindow(page, bar(page));
    await page.screenshot({ path: `${out}/rowschosen-390-all.png` });
    await bar(page).getByRole('button', { name: 'Let go of the chosen rows', exact: true }).tap();
    await none(page);
    await page.context().close();
  }
  if (problems.length) throw new Error(`errors in the page:\n${problems.join('\n')}`);
} catch (err) {
  failure = err;
  await lastPage?.screenshot({ path: `${out}/rowschosen-failed.png` }).catch(() => {});
} finally {
  await browser?.close();
  daemon.kill();
}
if (failure) {
  console.error(failure);
  process.exit(1);
}
console.log(`rowschosen: rows chosen by box, run, Ctrl, keys, the head's box over ${ROWS} rows and a resting finger; copied, written out, set, deleted with Undo and opened each, each in one request; at 1280 and 390 wide`);
