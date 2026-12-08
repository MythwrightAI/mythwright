// A table's page head and what is under it (cards 1112, 1111, 1088, 1089; the owner, 2026-12-07: "we also appear to
// show the name of the table in the menu item link and in the page cover (see how nephilim is there twice)").
//
//   DAEMON=../target/debug/factory node scripts/tablehead.mjs [out-dir]
//
// Nephilim (a project) has a table called nephilim, a table cast called Nephilim for people, and a table of builds,
// wide enough to scroll across. Held here, by what the page shows and by the boxes, at 1280 and at 390:
//
//   - card 1112: a table's head says its name alone, as Notion's database title does, never its project's before it;
//     the project is the path above it. A table named as its project, or called only what its project is called,
//     counts and adds its rows as rows (`1 row`, `+ New row`), and its tab says the name once.
//
// Run with SCHEME=light too (`tablehead-*.png`).
import { execFile, spawn } from 'node:child_process';
import { mkdir, readdir, rm } from 'node:fs/promises';
import { homedir } from 'node:os';
import { join, resolve } from 'node:path';
import { promisify } from 'node:util';
import { chromium } from 'playwright-core';
import { blueprint, loaded } from './behaved.mjs';
import { endsWithThis } from './ends.mjs';
import { resourcesOf, unfold } from './folded.mjs';
import { saysWhere } from './where.ts';

const run = promisify(execFile);
const out = resolve(process.argv[2] ?? 'shots');
const binary = resolve(process.env.DAEMON ?? '../target/debug/factory');
const repo = resolve('..');
const own = `tablehead-${process.pid}`;
const data = join(out, `${own}-data`);
const home = join(out, `${own}-home`);
const scheme = process.env.SCHEME ?? 'dark';

const WIDE = Object.fromEntries(Array.from({ length: 9 }, (_, nth) => [`column_${nth + 1}`, { type: 'text' }]));
const TABLES = blueprint({
  name: 'nephilim-tables',
  holds: ['projects'],
  steps: [
    { key: 'nephilim', do: 'collection.ensure', with: { name: 'nephilim', fields: { title: { type: 'text', required: true } }, views: { all: { kind: 'table' } } } },
    { key: 'cast', do: 'collection.ensure', with: { name: 'cast', title: 'Nephilim', fields: { title: { type: 'text', required: true } }, views: { all: { kind: 'table' } } } },
    { key: 'builds', do: 'collection.ensure', with: { name: 'builds', fields: { title: { type: 'text', required: true }, ...WIDE }, views: { all: { kind: 'table' } } } },
  ],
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
try {
  await cli('register', '--email', 'ada@example.com', '--name', 'Ada', '--password', 'correct horse');
  await cli('project', 'create', 'Nephilim', '--bare');
  await loaded(cli, home, TABLES);
  await cli('apply', 'nephilim-tables', '--project', 'nephilim');
  await cli('record', 'add', 'nephilim', 'nephilim', 'title=Shemyaza');
  await cli('record', 'add', 'nephilim', 'cast', 'title=Azazel');
  for (const name of ['Cart', 'Checkout']) await cli('record', 'add', 'nephilim', 'builds', `title=${name}`, ...Object.keys(WIDE).map((one) => `${one}=${name} ${one}`));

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
  const context = await browser.newContext({ viewport: { width: 1280, height: 800 }, colorScheme: scheme });
  const page = await context.newPage();
  page.on('pageerror', (err) => problems.push(err.message));
  await page.goto(url);
  await page.getByLabel('Email').fill('ada@example.com');
  await page.getByLabel('Password').fill('correct horse');
  await page.getByRole('button', { name: 'Sign in', exact: true }).last().click();
  const rail = page.locator('.rail').getByRole('button', { name: 'Resources', exact: true });
  await rail.waitFor();
  if ((await rail.getAttribute('aria-pressed')) !== 'true') await rail.click();
  await unfold(page, 'Nephilim');
  const head = page.locator('.split .view-head').first();
  const title = head.locator('h1');
  const said = (locator) => locator.evaluate((one) => one.textContent.replace(/\s+/g, ' ').trim());
  // Each table by its address, as a link to it opens it.
  const opened = async (name) => {
    await page.goto(`${url}/nephilim/${name}`);
    await page.locator('.split table.grid tbody tr[data-row]').first().waitFor();
    await head.locator('h1 + .muted').waitFor();
  };
  const shot = async (name) => {
    const box = await head.boundingBox();
    await page.screenshot({ path: `${out}/tablehead-${name}-${scheme}.png`, clip: { x: 0, y: 0, width: page.viewportSize().width, height: Math.min(page.viewportSize().height, box.y + box.height + 160) } });
  };

  // ── Card 1112: the head says the table's name alone; rows that would only repeat the project are rows ──
  for (const [line, name, count, adds] of [
    ['nephilim', 'Nephilim', '1 row', '+ New row'],
    ['builds', 'Builds', '2 builds', '+ New build'],
  ]) {
    await opened(line);
    const heading = await said(title);
    expect(`the head of ${line} to say its name alone (${name}), got "${heading}"`, heading === name);
    const counting = await said(head.locator('h1 + .muted'));
    expect(`${line} to count "${count}", got "${counting}"`, counting === count);
    const foot = page.locator('.split table.grid').getByRole('button', { name: adds, exact: true });
    expect(`${line}'s foot to say "${adds}"`, (await foot.count()) === 1);
    // Its project is the path above it, pressed to open the project.
    const path = page.locator('.sametab-trail').first();
    const crumbs = await path.evaluate((nav) => ({ project: nav.querySelector('.sametab-project')?.textContent.trim(), here: nav.querySelector('[aria-current="page"]')?.textContent.trim(), above: nav.getBoundingClientRect().bottom <= document.querySelector('.split .view-head h1').getBoundingClientRect().top + 1 }));
    expect(`the path above ${line}'s head to say Nephilim › ${name}, got ${JSON.stringify(crumbs)}`, crumbs.project === 'Nephilim' && crumbs.here === name && crumbs.above);
  }
  // Called only what its project is called (the owner's table): its rows are rows.
  await opened('cast');
  const cast = await said(head.locator('h1 + .muted'));
  expect(`a table called only what its project is to count "1 row", got "${cast}"`, cast === '1 row');
  expect('its foot to say "+ New row"', (await page.locator('.split table.grid').getByRole('button', { name: '+ New row', exact: true }).count()) === 1);
  await shot('named');
  const tab = await said(page.locator('.tab[aria-selected="true"], .tab.active').first());
  expect(`the tab of a table named as its project to say the name once, got "${tab}"`, (tab.match(/nephilim/gi) ?? []).length === 1);

  // At a phone's width (a page of its own, by touch) the path and the head are inside the screen, the name whole.
  const small = await (await browser.newContext({ storageState: await context.storageState(), viewport: { width: 390, height: 844 }, isMobile: true, hasTouch: true, colorScheme: scheme })).newPage();
  small.on('pageerror', (err) => problems.push(err.message));
  await small.goto(`${url}/nephilim/cast`);
  await small.locator('.split table.grid tbody tr[data-row], .split .card-row, .split [data-row]').first().waitFor();
  const narrow = await small.evaluate(() => {
    const box = (el) => el.getBoundingClientRect();
    const [path, title] = [box(document.querySelector('.sametab-trail')), document.querySelector('.split .view-head h1')];
    return { path: { left: path.left, right: path.right }, title: { left: box(title).left, right: box(title).right, said: title.textContent.trim(), whole: title.scrollWidth <= title.clientWidth + 1 }, room: innerWidth };
  });
  expect(`the path and the head inside the screen at 390px, the head Nephilim, got ${JSON.stringify(narrow)}`, narrow.path.left >= 0 && narrow.path.right <= narrow.room && narrow.title.left >= 0 && narrow.title.right <= narrow.room && narrow.title.whole && narrow.title.said === 'Nephilim');
  await small.screenshot({ path: `${out}/tablehead-phone-${scheme}.png` });

  if (problems.length) throw new Error(`errors in the page:\n${problems.join('\n')}`);
} catch (err) {
  failed = err;
  await browser?.contexts()[0]?.pages()[0]?.screenshot({ path: `${out}/tablehead-failed-${scheme}.png` }).catch(() => {});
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
