// A row's properties changed in place (card 1131, `views/docprops.tsx`): as Notion's database pages, and as a library
// document's peek (card 872), each property of a table's row is changed where it is and kept at once, with no Save.
//
//   DAEMON=../target/debug/factory node scripts/rowprops.mjs [out-dir]
//
// Shop's `ideas` table has a field of each kind a row's cell changes (words, a number, a choice, a list, a yes or no,
// a day, somebody, a row of another table, words over a line under a group's heading), and two rows, one whose page
// says something. Its line, and only its line, carries the page's mark. The other row opened in the drawer has its
// properties over its page and no Save: each is changed in place, one kind at a time, and kept in the row as it is
// left; read again (the browser's reload), each is as it was left. Its title emptied, which every row has to have, is
// refused, said, and put back. Escape leaves a property as it was and the drawer open. A row of `tasks`, which asks
// somebody of every row, is made from + New without Save: its title typed in its line, the drawer holds it, saying
// what it still has to say, and the row is there the moment somebody is chosen. The same row's properties at 390
// wide, within the screen; and once in the light. The environment variables are those of walkthrough.mjs.
import { execFile, spawn } from 'node:child_process';
import { mkdir, readdir, rm } from 'node:fs/promises';
import { homedir } from 'node:os';
import { join, resolve } from 'node:path';
import { promisify } from 'node:util';
import { chromium } from 'playwright-core';
import { blueprint, loaded } from './behaved.mjs';
import { drawerAtRest } from './drawer.mjs';
import { endsWithThis } from './ends.mjs';
import { saysWhere } from './where.ts';

const run = promisify(execFile);
const out = resolve(process.argv[2] ?? 'shots');
const binary = resolve(process.env.DAEMON ?? '../target/debug/factory');
const repo = resolve('..');
const own = `rowprops-${process.pid}`;
const data = join(out, `${own}-data`);
const home = join(out, `${own}-home`);
const scheme = process.env.SCHEME ?? 'dark';
const TABLES = blueprint({
  name: 'ideas',
  description: 'A table of ideas with a field of every kind, and a table of tasks that asks somebody of every row.',
  holds: ['projects', 'records'],
  steps: [
    {
      key: 'sources',
      do: 'collection.ensure',
      with: { name: 'sources', fields: { title: { type: 'text', required: true } }, views: { rows: { kind: 'table' } } },
    },
    {
      key: 'ideas',
      do: 'collection.ensure',
      with: {
        name: 'ideas',
        fields: {
          title: { type: 'text', required: true },
          status: { type: 'choice', of: ['idea', 'draft'] },
          tags: { type: 'list' },
          size: { type: 'number' },
          done: { type: 'flag' },
          due: { type: 'date' },
          who: { type: 'actor' },
          source: { type: 'record', of: 'sources' },
          notes: { type: 'text' },
        },
        groups: [{ More: ['source', 'notes'] }],
        views: { rows: { kind: 'table' } },
      },
    },
    {
      key: 'tasks',
      do: 'collection.ensure',
      with: { name: 'tasks', fields: { title: { type: 'text', required: true }, who: { type: 'actor', required: true } }, views: { rows: { kind: 'table' } } },
    },
  ],
});
const LONG = 'The watchers came down on Hermon.\nThey taught the making of mirrors, and the reading of the stars.';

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
  await cli('agent', 'add', 'helper', '--template', 'helper', '--yes');
  await loaded(cli, home, TABLES);
  await cli('apply', 'ideas', '--project', 'shop');
  await cli('record', 'add', 'shop', 'sources', 'title=Enoch');
  await cli('record', 'add', 'shop', 'ideas', 'title=Watchers', 'page=Something is written on this page.');
  await cli('record', 'add', 'shop', 'ideas', 'title=Mirrors');
  const id = 'shop-ideas-2';
  const held = async (of = id) => JSON.parse((await cli('record', 'show', of, '--json')).stdout).data ?? {};
  const until = async (what, test) => {
    let last;
    for (let tries = 0; tries < 100; tries += 1) {
      last = await test();
      if (last === true) return;
      await new Promise((go) => setTimeout(go, 100));
    }
    throw new Error(`expected ${what}, and it is ${JSON.stringify(last)}`);
  };
  const kept = (field, wanted) => until(`${field} kept in the row as ${JSON.stringify(wanted)}`, async () => JSON.stringify((await held())[field]) === JSON.stringify(wanted) || (await held())[field]);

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
  const opened = async (width, height, colorScheme, at) => {
    const context = await browser.newContext({ viewport: { width, height }, colorScheme });
    const page = await context.newPage();
    pages.push(page);
    page.on('pageerror', (err) => problems.push(err.message));
    await page.goto(at);
    await page.getByLabel('Email').fill('ada@example.com');
    await page.getByLabel('Password').fill('correct horse');
    await page.getByRole('button', { name: 'Sign in', exact: true }).last().click();
    return page;
  };

  // ── The mark of a page that says something, on its line alone ─────────
  const page = await opened(1280, 900, scheme, `${url}/shop/ideas`);
  const line = (title) => page.locator('table.grid tr[data-row]', { hasText: title });
  await line('Mirrors').waitFor();
  await line('Watchers').locator('.grid-paged').waitFor({ timeout: 10000 }).catch(() => {
    throw new Error("expected the line of the row whose page says something to carry the page's mark");
  });
  expect('no mark on the line of a row whose page says nothing', (await line('Mirrors').locator('.grid-paged').count()) === 0);
  await page.screenshot({ path: `${out}/rowprops-0-marked-1280-${scheme}.png` });

  // ── Opened: its properties over its page, and no Save ──────────────────
  await line('Mirrors').hover();
  await line('Mirrors').locator('.grid-open').click();
  const drawer = drawerAtRest(page);
  const props = drawer.locator('.row-props');
  await props.waitFor({ timeout: 15000 }).catch(() => {
    throw new Error("expected the row opened in the drawer to show its properties, each changed in place");
  });
  const prop = (name) => props.locator(`[data-prop="${name}"]`);
  await drawer.locator('.row-page').waitFor();
  const laid = await page.evaluate(() => {
    const box = (one) => one?.getBoundingClientRect().toJSON() ?? null;
    return { props: box(document.querySelector('.drawer .row-props')), page: box(document.querySelector('.drawer .row-page')) };
  });
  expect(`its properties over its page, got ${JSON.stringify(laid)}`, laid.props.bottom <= laid.page.top + 0.5);
  expect('no Save on a row', (await drawer.getByRole('button', { name: 'Save', exact: true }).count()) === 0);
  expect('the group said over its fields', (await props.locator('.doc-prop-band', { hasText: 'More' }).count()) === 1);
  // Left by pressing beside it (its name, which takes no caret), what was chosen is written.
  const leave = (name) => prop(name).locator('dt').click();

  // A number, written in place and kept as Enter is pressed.
  await prop('size').getByRole('button', { name: 'Size: Empty' }).click();
  await prop('size').getByLabel('Size', { exact: true }).fill('5');
  await prop('size').getByLabel('Size', { exact: true }).press('Enter');
  await kept('size', 5);
  // A choice, one press of its options, kept as it is left.
  await prop('status').getByRole('button', { name: 'Status: Empty' }).click();
  await prop('status').getByRole('option', { name: 'draft' }).click();
  await leave('status');
  await kept('status', 'draft');
  // A list, a new tag typed in.
  await prop('tags').getByRole('button', { name: 'Tags: Empty' }).click();
  await prop('tags').locator('.doc-prop-pick input').fill('angels');
  await prop('tags').locator('.doc-prop-pick input').press('Enter');
  await leave('tags');
  await kept('tags', ['angels']);
  // A yes or no, a switch kept as it is turned.
  await prop('done').getByRole('switch', { name: 'Done' }).click();
  await kept('done', true);
  // A day, from the calendar.
  await prop('due').getByRole('button', { name: /^Due: / }).click();
  await page.locator('.popover.day-pop').getByLabel('Type a date').fill('2026-12-24');
  await page.locator('.popover.day-pop').getByLabel('Type a date').press('Enter');
  await kept('due', '2026-12-24');
  // Somebody, chosen from the factory's agents as a cell chooses them.
  await prop('who').getByRole('button', { name: 'Who: Empty' }).click();
  await prop('who').getByLabel('Who', { exact: true }).selectOption('agent:helper');
  await kept('who', 'agent:helper');
  // A row of another table, chosen by what it is called.
  await prop('source').getByRole('button', { name: 'Change Source' }).click();
  await prop('source').getByRole('combobox', { name: 'Source' }).fill('Eno');
  await prop('source').getByRole('option').filter({ hasText: 'Enoch' }).first().click();
  await kept('source', 'shop-sources-1');
  // Words over a line, in the box a document is written in, kept as it is left and not a letter at a time.
  await cli('record', 'set', id, `notes=${LONG.replace('\n', ' ')}`);
  await prop('notes').locator('.doc-prop-words').waitFor();
  await prop('notes').getByRole('button', { name: 'Notes: change it' }).click();
  const box = prop('notes').locator('.doc-prop-long [contenteditable="true"]');
  await box.waitFor();
  await box.click();
  await page.keyboard.press('Control+End');
  await page.keyboard.type(' Kept.');
  expect('nothing written while the words are being typed', !String((await held()).notes).endsWith('Kept.'));
  await leave('notes');
  await until('the words kept as the box was left', async () => String((await held()).notes).endsWith('Kept.') || (await held()).notes);
  await page.screenshot({ path: `${out}/rowprops-1-changed-1280-${scheme}.png` });

  // Escape leaves a property as it was, and the drawer open.
  await prop('size').getByRole('button', { name: 'Size: change it' }).click();
  await prop('size').getByLabel('Size', { exact: true }).fill('9');
  await prop('size').getByLabel('Size', { exact: true }).press('Escape');
  await prop('size').getByRole('button', { name: 'Size: change it' }).waitFor();
  expect('the drawer still open after Escape left the property', await drawer.isVisible());
  expect(`the number as it was after Escape, got ${(await held()).size}`, (await held()).size === 5);

  // Its title emptied: refused, said, and put back.
  await prop('title').getByRole('button', { name: 'Title: change it' }).click();
  await prop('title').getByLabel('Title', { exact: true }).fill('');
  await prop('title').getByLabel('Title', { exact: true }).press('Enter');
  await page.locator('.toast.bad', { hasText: 'is needed' }).waitFor({ timeout: 10000 }).catch(() => {
    throw new Error('expected an emptied title, which every row has, to be refused and said');
  });
  await prop('title').getByRole('button', { name: 'Title: change it' }).filter({ hasText: 'Mirrors' }).waitFor();
  expect('the title kept as it was', (await held()).title === 'Mirrors');
  await page.screenshot({ path: `${out}/rowprops-2-refused-1280-${scheme}.png` });

  // ── Read again: each as it was left ────────────────────────────────────
  await page.reload();
  await line('Mirrors').waitFor();
  await line('Mirrors').hover();
  await line('Mirrors').locator('.grid-open').click();
  await props.waitFor({ timeout: 15000 });
  // What each says, the first line of it: a relation has its Change under what it names.
  const shown = async (name) => (await prop(name).locator('dd').innerText()).trim().split('\n')[0];
  await until('the properties shown as they were left', async () => {
    const now = [await shown('size'), await shown('status'), await shown('tags'), await shown('who'), await shown('source')];
    return now.join('|') === '5|draft|angels|helper|Enoch' || now.join('|');
  });
  expect('the switch on after reading again', await prop('done').getByRole('switch', { name: 'Done' }).isChecked());
  expect(`the day after reading again, got ${await shown('due')}`, /Dec 24, 2026/.test(await shown('due')));

  // ── A row made from + New without Save, where every row asks somebody ─
  await page.goto(`${url}/shop/tasks`);
  await page.locator('table.grid').waitFor();
  await page.locator('table.grid .grid-new').click();
  const typed = page.locator('table.grid td.grid-title.editing input');
  await typed.fill('Lay the floor');
  await typed.press('Enter');
  const making = drawerAtRest(page).locator('.row-making');
  await making.waitFor({ timeout: 15000 }).catch(() => {
    throw new Error('expected a row that has to say more than its title to be held in the drawer as it is made');
  });
  const unsaid = making.locator('[data-prop="who"] .doc-prop-unsaid');
  expect(`somebody said to be asked of every task, got ${await unsaid.count()}`, (await unsaid.count()) === 1);
  expect('no Save on a row being made', (await drawerAtRest(page).getByRole('button', { name: 'Save', exact: true }).count()) === 0);
  // The first task, as the daemon holds it, or nothing where there is none.
  const task = () => cli('record', 'show', 'shop-tasks-1', '--json').then((done) => JSON.parse(done.stdout).data, () => null);
  expect('nothing made before it says what every row has to', (await task()) === null);
  await page.screenshot({ path: `${out}/rowprops-3-making-1280-${scheme}.png` });
  await making.locator('[data-prop="who"]').getByRole('button', { name: 'Who: Empty' }).click();
  await making.locator('[data-prop="who"]').getByLabel('Who', { exact: true }).selectOption('agent:helper');
  await until('the task made the moment somebody was chosen', async () => {
    const made = await task();
    return (made?.title === 'Lay the floor' && made?.who === 'agent:helper') || made;
  });
  // The drawer is then the row, with its page.
  await drawerAtRest(page).locator('.row-props:not(.row-making) [data-prop="who"]', { hasText: 'helper' }).waitFor({ timeout: 15000 });
  await drawerAtRest(page).locator('.row-page').waitFor();
  await page.locator('table.grid tr[data-row]', { hasText: 'Lay the floor' }).waitFor();
  await page.screenshot({ path: `${out}/rowprops-4-made-1280-${scheme}.png` });

  // ── At 390 wide, and once in the light ─────────────────────────────────
  const narrow = await opened(390, 844, scheme, `${url}/shop/ideas/${id}`);
  await narrow.locator('.row-tab .row-props [data-prop="size"]', { hasText: '5' }).waitFor({ timeout: 15000 });
  const fits = await narrow.evaluate(() => [...document.querySelectorAll('.row-tab .row-props .doc-prop > dd')].every((one) => one.getBoundingClientRect().right <= window.innerWidth + 0.5));
  expect('every property within the screen at 390 wide', fits);
  expect('no Save on its tab', (await narrow.getByRole('button', { name: 'Save', exact: true }).count()) === 0);
  await narrow.screenshot({ path: `${out}/rowprops-5-tab-390-${scheme}.png`, fullPage: true });
  const light = await opened(1280, 900, 'light', `${url}/shop/ideas/${id}`);
  await light.locator('.row-tab .row-props [data-prop="size"]', { hasText: '5' }).waitFor({ timeout: 15000 });
  await light.screenshot({ path: `${out}/rowprops-6-tab-1280-light.png` });

  if (problems.length) throw new Error(`errors in the page:\n${problems.join('\n')}`);
} catch (err) {
  failed = err;
  for (const [nth, page] of pages.entries()) await page.screenshot({ path: `${out}/rowprops-failed-${nth}.png` }).catch(() => undefined);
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
