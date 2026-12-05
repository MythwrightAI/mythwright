// A board's releases, and the release a card goes out in.
//
//   DAEMON=../target/debug/factory node scripts/cardreleases.mjs [out-dir]
//
// A new project's board has no release, and nothing on it says one: no card's face, no Release in a card's form, and
// laid out as a table no Release column; its Details list the table of them beside the board, with none in it. Once a
// release is made (0.3.0) the table has the column at once, and a card's form
// has a Release, chosen by its name, and saved, the card's face says 0.3.0 and the terminal reads it. A card given
// the release from the terminal says it on its face without the page being read again. Held to 0.3.0 from the
// board's Filter, the board shows its two cards; gathered by Release, a band for it and one for the rest. From a
// card's Release, Go to release opens the release's own page over its form: "1 of 2 done", its cards under the column
// each is in, and Mark released, which takes the day and a git tag and writes them; the terminal reads them back.
// The environment variables are those of walkthrough.mjs.
import { execFile, spawn } from 'node:child_process';
import { mkdir, readdir, rm } from 'node:fs/promises';
import { homedir } from 'node:os';
import { join, resolve } from 'node:path';
import { promisify } from 'node:util';
import { chromium } from 'playwright-core';
import { drawerAtRest } from './drawer.mjs';
import { endsWithThis } from './ends.mjs';
import { detailTables, openGroup, openLayout } from './gear.mjs';
import { unfoldAll } from './folded.mjs';
import { saysWhere } from './where.ts';

const run = promisify(execFile);
const out = resolve(process.argv[2] ?? 'shots');
const binary = resolve(process.env.DAEMON ?? '../target/debug/factory');
const repo = resolve('..');
const data = join(out, 'cardreleases-data');
const home = join(out, 'cardreleases-home');

await mkdir(out, { recursive: true });
for (const dir of [data, home]) await rm(dir, { recursive: true, force: true });
await mkdir(home, { recursive: true });
const env = { ...process.env, HOME: home, XDG_CONFIG_HOME: join(home, 'config'), XDG_DATA_HOME: join(home, 'share') };
const daemon = spawn(binary, ['serve', '--workspace', 'off', '--data', data, '--listen', '127.0.0.1:0', '--adapter', 'builtin'], { cwd: repo, env, stdio: ['ignore', 'pipe', 'inherit'] });
endsWithThis(daemon);
const url = await saysWhere(daemon);
const cli = (...args) => run(binary, [...args, '--url', url], { cwd: repo, env });

let failed = null;
try {
  await cli('register', '--email', 'ada@example.com', '--name', 'Ada', '--password', 'correct horse');
  await cli('project', 'create', 'Shop', '--without', 'docs');
  await cli('board', 'add', 'shop', 'A cart');
  await cli('board', 'add', 'shop', 'A wheel');
  await cli('board', 'add', 'shop', 'A bell');

  const cache = `${homedir()}/.cache/ms-playwright`;
  const shells = (await readdir(cache)).filter((entry) => entry.startsWith('chromium_headless_shell')).sort();
  const browser = await chromium.launch({
    executablePath: process.env.BROWSER ?? `${cache}/${shells.at(-1)}/chrome-headless-shell-linux64/chrome-headless-shell`,
    args: (process.env.BROWSER_FLAGS ?? '').split(' ').filter(Boolean),
    env: process.env.BROWSER_LIBS ? { ...process.env, LD_LIBRARY_PATH: process.env.BROWSER_LIBS } : process.env,
  });
  const page = await browser.newPage({ viewport: { width: 1400, height: 1000 }, colorScheme: process.env.SCHEME ?? 'dark' });
  const problems = [];
  page.on('pageerror', (err) => problems.push(err.message));
  const expect = (what, ok) => {
    if (!ok) throw new Error(`expected ${what}`);
  };
  await page.goto(url);
  await page.getByLabel('Email').fill('ada@example.com');
  await page.getByLabel('Password').fill('correct horse');
  await page.getByRole('button', { name: 'Sign in', exact: true }).last().click();
  await page.locator('.rail').waitFor();
  const resources = page.getByRole('button', { name: 'Resources', exact: true });
  if ((await resources.getAttribute('aria-pressed')) !== 'true') await resources.click();
  await unfoldAll(page);
  await page.locator('.nav [data-project="shop"]').getByText('Board', { exact: true }).click();
  await page.locator('.board .card').first().waitFor();
  const face = (title) => page.locator('.board .card', { has: page.locator('.card-name', { hasText: new RegExp(`^${title}$`) }) });
  const relation = (drawer) => drawer.locator('.field-relation', { has: page.getByRole('combobox', { name: 'Release', exact: true }) });

  // No release: nothing of one on the board, and none in a card's form; the table of them is listed beside the board, empty.
  expect('no card to say a release', (await page.locator('.board .card-release').count()) === 0);
  await face('A cart').click();
  let drawer = drawerAtRest(page);
  await drawer.getByLabel('Title', { exact: true }).waitFor();
  await drawer.getByRole('combobox', { name: 'Part of', exact: true }).waitFor();
  expect("a card's form to have no Release while the board has none", (await relation(drawer).count()) === 0);
  await page.keyboard.press('Escape');
  await drawer.waitFor({ state: 'detached' });
  const empty = await detailTables(page);
  expect(`the board's Details to list its releases, none yet, got ${empty.join(' | ')}`, empty.includes('Releases no releases yet'));
  await page.screenshot({ path: `${out}/cardreleases-0-none.png`, animations: 'disabled' });

  // Laid out as a table, the board has no Release column until a release is made, and has one at once after.
  await (await openLayout(page)).getByRole('radio', { name: 'Table' }).click();
  await page.locator('.view .table-main table.grid').waitFor();
  const columnHeads = () => page.locator('.table-main table.grid thead th[data-column] .grid-head .truncate').allInnerTexts();
  expect(`no Release column while the board has no release, got ${(await columnHeads()).join()}`, !(await columnHeads()).includes('Release') && (await columnHeads()).includes('Title'));
  await cli('record', 'add', 'shop', 'releases', 'title=0.3.0', 'target=2026-12-20');
  await page.waitForFunction(() => [...document.querySelectorAll('.table-main table.grid thead th[data-column] .grid-head .truncate')].some((one) => one.textContent === 'Release'));
  await page.screenshot({ path: `${out}/cardreleases-1-table.png`, animations: 'disabled' });
  await (await openLayout(page)).getByRole('radio', { name: 'Board' }).click();
  await page.locator('.board .card').first().waitFor();

  // A release made, the cart is given it in its form, chosen by its name.
  await face('A cart').click();
  drawer = drawerAtRest(page);
  await drawer.getByLabel('Title', { exact: true }).waitFor();
  await relation(drawer).waitFor();
  await relation(drawer).getByRole('combobox', { name: 'Release', exact: true }).click();
  const options = relation(drawer).getByRole('listbox').getByRole('option');
  await options.first().waitFor({ timeout: 10_000 });
  await options.filter({ hasText: '0.3.0' }).first().click();
  await relation(drawer).locator('.link-pick-one', { hasText: '0.3.0' }).waitFor();
  await page.screenshot({ path: `${out}/cardreleases-1-chosen.png`, animations: 'disabled' });
  await drawer.getByRole('button', { name: 'Save', exact: true }).click();
  await drawer.waitFor({ state: 'detached' });
  const { stdout: cart } = await cli('record', 'show', 'shop-1', '--json');
  expect(`the cart to go out in 0.3.0, got ${cart}`, JSON.parse(cart).data.release === 'shop-releases-1');
  await face('A cart').locator('.card-kind .card-release', { hasText: '0.3.0' }).waitFor();

  // Given from the terminal by its name, the wheel says it too, and is done, without the board being read again.
  await page.evaluate(() => (window.asItWas = true));
  await cli('board', 'set', 'shop-2', 'release=0.3.0');
  await cli('board', 'move', 'shop-2', 'done');
  await face('A wheel').locator('.card-kind .card-release', { hasText: '0.3.0' }).waitFor();
  expect('the bell to say no release', (await face('A bell').locator('.card-release').count()) === 0);
  expect('the board not to have been read again whole', await page.evaluate(() => window.asItWas === true));
  await page.screenshot({ path: `${out}/cardreleases-2-faces.png`, animations: 'disabled' });

  // Held to 0.3.0 from the board's Filter, its two cards alone are shown.
  const dropdown = page.locator('.dropdown[role="dialog"]');
  await page.locator('.view .view-filter-open').first().click();
  await dropdown.locator('.tune-pick-box').fill('Release');
  await page.keyboard.press('Enter');
  const held = dropdown.locator('.tune-thing', { hasText: /^0\.3\.0$/ }).locator('input');
  await held.check();
  await page.locator('.view-chips', { hasText: '0.3.0' }).waitFor();
  await page.waitForFunction(() => document.querySelectorAll('.board .card').length === 2);
  await page.screenshot({ path: `${out}/cardreleases-3-held.png`, animations: 'disabled' });
  await held.uncheck();
  await page.keyboard.press('Escape');
  await page.waitForFunction(() => document.querySelectorAll('.board .card').length === 3);

  // Gathered by Release: a band for 0.3.0 and one for the rest.
  await (await openGroup(page)).getByRole('radio', { name: 'Release', exact: true }).click();
  const bands = page.locator('.bands-head');
  await bands.first().waitFor();
  const heads = await bands.allInnerTexts();
  expect(`a band for 0.3.0 and one for the rest, got ${JSON.stringify(heads)}`, heads.length === 2 && /0\.3\.0/.test(heads[0]) && /Ungrouped|nothing/i.test(heads[1]));
  await page.screenshot({ path: `${out}/cardreleases-4-bands.png`, animations: 'disabled' });

  // From the cart's Release, its own page: how far its cards have come, its cards by column, and Mark released.
  await face('A cart').click();
  drawer = drawerAtRest(page);
  const chip = relation(drawer).locator('.link-pick-linked').getByRole('button', { name: '0.3.0', exact: true });
  await chip.click();
  await page.locator('.row-menu[role="menu"]').getByRole('menuitem', { name: 'Go to release', exact: true }).click();
  const release = drawerAtRest(page).locator('.release-cards');
  await release.locator('.release-said', { hasText: '1 of 2 done' }).waitFor();
  const columns = await release.locator('.release-column').evaluateAll((all) => all.map((one) => one.dataset.column));
  expect(`its cards under backlog and done, in the board's order, got ${columns.join()}`, columns.join() === 'backlog,done');
  expect('it to say it is planned', (await release.locator('.release-state').innerText()).trim() === 'Planned');
  await page.screenshot({ path: `${out}/cardreleases-5-page.png`, animations: 'disabled' });
  await release.getByRole('button', { name: 'Mark released', exact: true }).click();
  const marking = release.getByRole('group', { name: 'Mark released' });
  // The client's own calendar (card 849): pressed, a day typed in its box, and Enter.
  await marking.getByLabel('Released on').click();
  await page.locator('.day-pop').getByLabel('Type a date').fill('2026-12-19');
  await page.locator('.day-pop').getByLabel('Type a date').press('Enter');
  await marking.getByLabel('Git tag').fill('v0.3.0');
  await marking.getByRole('button', { name: 'Mark released', exact: true }).click();
  await marking.waitFor({ state: 'detached' });
  const { stdout: marked } = await cli('record', 'show', 'shop-releases-1', '--json');
  const said = JSON.parse(marked).data;
  expect(`the release to be out on its day as its tag, got ${marked}`, said.state === 'released' && said.released === '2026-12-19' && said.tag === 'v0.3.0');
  await drawerAtRest(page).locator('.release-state', { hasText: 'Released' }).waitFor();
  await page.screenshot({ path: `${out}/cardreleases-6-released.png`, animations: 'disabled' });

  await browser.close();
  if (problems.length) throw new Error(`errors in the page:\n${problems.join('\n')}`);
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
console.log(`pictures are in ${out}`);
