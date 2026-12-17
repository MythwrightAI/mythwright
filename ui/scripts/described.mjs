// What a column and each option of a choice say of themselves beside their
// word (card 999, `described.ts`, `views/describing.tsx`,
// `typed::described`): a lane's `c` that says it is processors 16–23.
//
//   DAEMON=../target/debug/factory node scripts/described.mjs [out-dir]
//
// Ada, who owns the factory. A project has a table of runs (a title, its
// seconds, its day and its lane: a, b, c or d), whose blueprint declares
// what Lane is for, what a, c and d mean and that c is Lane C; seen as a
// table, a board by lane, a chart of the seconds over the days coloured by
// lane, and a form. Held here, by what the page shows and the words
// elements carry:
//
//   - the Lane column's head says what it is for, hovered; each `c` chip
//     in a cell says "Lane C: processors 16-23", hovered, and so does the
//     board's column of c and the band of c in the table grouped by lane;
//   - the chart's legend says "Lane C" after c, and hovered what it means;
//   - the column's menu has its description under its name, and Ada
//     changes it there: the head says the new one, the daemon keeps it;
//   - from the column's Options, the button beside b opens its longer name
//     and meaning over its colours; Ada calls it Lane B and says it is
//     processors 8-15, which every b chip then says hovered;
//   - a cell's dropdown and the filter's list put each longer name beside
//     its word;
//   - the form says what Lane is for under its question, and what the c
//     chosen means under it;
//   - at a phone's width the cell, the head and the legend say the same.
//
// A headless browser draws no tooltip of its own: the pictures show each
// element's `title` in a box the check puts under it (`.check-tip`), so
// that what hovering shows is seen.
//
// The environment variables are those of walkthrough.mjs. Several may be
// run at once, each with a folder of its own under `out-dir`.
import { execFile, spawn } from 'node:child_process';
import { mkdir, readdir, rm } from 'node:fs/promises';
import { homedir } from 'node:os';
import { join, resolve } from 'node:path';
import { promisify } from 'node:util';
import { chromium } from 'playwright-core';
import { blueprint, loaded } from './behaved.mjs';
import { sideSettled } from './drawer.mjs';
import { endsWithThis } from './ends.mjs';
import { unfoldAll } from './folded.mjs';
import { saysWhere } from './where.ts';

const run = promisify(execFile);
const out = resolve(process.argv[2] ?? 'shots');
const binary = resolve(process.env.DAEMON ?? '../target/debug/factory');
const repo = resolve('..');
const own = `described-${process.pid}`;
const data = join(out, `${own}-data`);
const home = join(out, `${own}-home`);
const LANE = 'Which processors the run was held to';

const TABLES = blueprint({
  name: 'described',
  description: 'A table of runs, each held to a lane of processors.',
  holds: ['projects'],
  steps: [
    {
      key: 'runs',
      do: 'collection.ensure',
      with: {
        name: 'runs',
        fields: {
          title: { type: 'text', required: true },
          seconds: { type: 'number' },
          date: { type: 'date' },
          lane: { type: 'choice', of: ['a', 'b', 'c', 'd'], colours: { c: 'blue' }, description: LANE, descriptions: { a: 'processors 0-7', c: 'processors 16-23', d: 'processors 24-31' }, labels: { c: 'Lane C' } },
        },
        views: { all: { kind: 'table' }, lanes: { kind: 'board', by: 'lane' }, chart: { kind: 'chart', chart: { kind: 'scatter', x: 'date', y: ['seconds'], colour: 'lane' } }, grouped: { kind: 'table', group: 'lane' } },
      },
    },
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

let failure = null;
let shown = null;
try {
  await cli('register', '--email', 'ada@example.com', '--name', 'Ada', '--password', 'correct horse');
  await cli('project', 'create', '--bare', 'Shop');
  await loaded(cli, home, TABLES);
  await cli('apply', 'described', '--project', 'shop');
  const LANES = ['c', 'a', 'b', 'c', 'd', 'a'];
  for (const [nth, lane] of LANES.entries()) {
    await cli('record', 'add', 'shop', 'runs', `title=Run ${nth + 1}`, `seconds=${60 + nth * 30}`, `date=2026-11-${20 + nth}`, `lane=${lane}`);
  }
  const token = JSON.parse((await cli('key', 'reader', '--json')).stdout).token;
  const api = async (method, path, body) => {
    const answer = await fetch(`${url}/api${path}`, { method, headers: { authorization: `Bearer ${token}`, 'content-type': 'application/json' }, body: body ? JSON.stringify(body) : undefined });
    return answer.json();
  };
  const lane = async () => (await api('GET', '/collections?project=shop')).collections.find((one) => one.name === 'runs')?.fields.find((one) => one.name === 'lane');
  // A form of the runs, asking a title and a lane, saved as Ada's views are.
  await api('POST', '/collections/shop/runs/views', { name: 'ask', kind: 'form', form: { title: 'A run', questions: [{ field: 'title', required: true }, { field: 'lane' }] } });

  const cache = `${homedir()}/.cache/ms-playwright`;
  const shells = (await readdir(cache)).filter((entry) => entry.startsWith('chromium_headless_shell')).sort();
  const browser = await chromium.launch({
    executablePath: process.env.BROWSER ?? `${cache}/${shells.at(-1)}/chrome-headless-shell-linux64/chrome-headless-shell`,
    args: (process.env.BROWSER_FLAGS ?? '').split(' ').filter(Boolean),
    env: process.env.BROWSER_LIBS ? { ...process.env, LD_LIBRARY_PATH: process.env.BROWSER_LIBS } : process.env,
  });
  const scheme = process.env.SCHEME ?? 'dark';
  const problems = [];
  const expect = (what, ok) => {
    if (!ok) throw new Error(`expected ${what}`);
  };

  const context = await browser.newContext({ viewport: { width: 1280, height: 860 }, colorScheme: scheme });
  const page = await context.newPage();
  shown = page;
  page.setDefaultTimeout(30_000);
  page.on('pageerror', (err) => problems.push(err.message));
  const signIn = async (on) => {
    await on.goto(url);
    await on.locator('.panes').or(on.getByLabel('Email')).first().waitFor();
    if (await on.getByLabel('Email').count()) {
      await on.getByLabel('Email').fill('ada@example.com');
      await on.getByLabel('Password').fill('correct horse');
      await on.getByRole('button', { name: 'Sign in', exact: true }).last().click();
    }
    await on.locator('.panes').waitFor();
  };
  await signIn(page);

  /** Opens the project's runs from the side panel. */
  const show = async () => {
    await sideSettled(page);
    const resources = page.locator('.rail').getByRole('button', { name: 'Resources', exact: true });
    if ((await resources.getAttribute('aria-pressed')) !== 'true') await resources.click();
    await unfoldAll(page);
    const nav = page.locator('.nav');
    await nav.getByText('Shop', { exact: true }).waitFor();
    const twist = nav.getByRole('button', { name: 'Unfold Shop', exact: true });
    if (await twist.count()) await twist.click();
    await nav.locator('[data-project="shop"]').getByRole('button', { name: 'Runs', exact: true }).first().click();
    await page.getByRole('heading', { name: 'Runs', level: 1 }).waitFor();
  };
  const grid = (on = page) => on.locator('.table-main table.grid');
  const head = (on = page) => grid(on).locator('thead th[data-column="lane"] .grid-head');
  const chip = (word, on = page) => grid(on).locator('tbody td .tag', { hasText: new RegExp(`^${word}$`) }).first();
  const legend = (word, on = page) => on.locator('.chart-legend li', { hasText: new RegExp(`^${word}`) }).first();
  const menu = () => page.locator('.headmenu:not(.colform)');
  const openMenu = async () => {
    await head().click();
    await menu().waitFor();
    await page.waitForFunction(() => document.querySelector('.headmenu')?.style.visibility !== 'hidden');
  };
  const closeMenu = async () => {
    for (let at = 0; at < 3 && (await menu().count()); at++) await page.keyboard.press('Escape');
    await menu().waitFor({ state: 'detached' });
  };
  const titleOf = (locator) => locator.getAttribute('title');
  // A column head says what it is for in a tip of its own over the head (card 1461), its words its description.
  const headSays = (locator) => locator.evaluate((head) => document.getElementById(head.getAttribute('aria-describedby') ?? '')?.textContent ?? null);
  /** Each element's `title` drawn in a box under it, as hovering shows it: a headless browser draws no tooltip of its own. */
  const tips = (on, ...placed) =>
    Promise.all(
      placed.map(([one, above]) =>
        one.evaluate((element, above) => {
          const box = element.getBoundingClientRect();
          const tip = document.createElement('div');
          tip.className = 'check-tip';
          tip.textContent = element.getAttribute('title') || '(no tooltip)';
          Object.assign(tip.style, { position: 'fixed', left: `${Math.max(4, Math.min(box.left, innerWidth - 244))}px`, top: above ? `${box.top - 4}px` : `${box.bottom + 4}px`, transform: above ? 'translateY(-100%)' : '', maxWidth: '240px', padding: '3px 7px', background: '#ffffe1', color: '#000', border: '1px solid #767676', font: '12px sans-serif', zIndex: '99999', pointerEvents: 'none' });
          document.body.append(tip);
        }, above),
      ),
    );
  const untip = (on) => on.evaluate(() => document.querySelectorAll('.check-tip').forEach((tip) => tip.remove()));
  /** The pictures of what hovering shows, at this width: a cell's chip and the head, then the chart's legend. */
  const pictures = async (on, width) => {
    await on.getByRole('tab', { name: /^All/ }).click();
    await grid(on).locator('tbody tr[data-row]').first().waitFor();
    await tips(on, [chip('c', on), false], [head(on), true]);
    await on.screenshot({ path: `${out}/described-cell-head-${width}.png` });
    await untip(on);
    await on.getByRole('tab', { name: /^Chart/ }).click();
    await legend('c', on).waitFor();
    await tips(on, [legend('c', on), false]);
    await on.screenshot({ path: `${out}/described-legend-${width}.png` });
    await untip(on);
    await on.getByRole('tab', { name: /^All/ }).click();
    await grid(on).locator('tbody tr[data-row]').first().waitFor();
  };

  // ---- what hovering shows, pictured first
  await show();
  await pictures(page, 1280);

  // ---- the head and a cell's chip, hovered
  expect(`the Lane head to say what it is for, got ${await headSays(head())}`, (await headSays(head())) === LANE);
  expect(`a c chip to say its longer name and meaning, got ${await titleOf(chip('c'))}`, (await titleOf(chip('c'))) === 'Lane C: processors 16-23');
  expect(`an a chip to say its meaning alone, got ${await titleOf(chip('a'))}`, (await titleOf(chip('a'))) === 'processors 0-7');
  expect('a b chip, which nothing describes, to say nothing', (await titleOf(chip('b'))) === null);

  // ---- the chart's legend: c's longer name after it, and what it means hovered
  await page.getByRole('tab', { name: /^Chart/ }).click();
  await legend('c').waitFor();
  expect(`the legend's c to say Lane C after it, got ${await legend('c').innerText()}`, (await legend('c').locator('.chart-legend-label').innerText()) === 'Lane C');
  expect(`the legend's c to say what it means hovered, got ${await titleOf(legend('c'))}`, (await titleOf(legend('c'))) === 'Lane C: processors 16-23');

  // ---- the board's column of c, and the band of c in the table grouped by lane
  await page.getByRole('tab', { name: /^Lanes/ }).click();
  const column = page.locator('.tag', { hasText: /^c$/ }).first();
  await column.waitFor();
  expect(`the board's column of c to say what it means, got ${await titleOf(column)}`, (await titleOf(column)) === 'Lane C: processors 16-23');
  await page.getByRole('tab', { name: /^Grouped/ }).click();
  const band = page.locator('.bands-head', { has: page.locator('.tag', { hasText: /^c$/ }) }).first();
  await band.waitFor();
  expect(`the band of c to say Lane C beside its word, got ${await band.innerText()}`, (await band.innerText()).includes('Lane C'));
  expect('the band\'s chip to say what c means', (await titleOf(band.locator('.tag').first())) === 'Lane C: processors 16-23');
  await page.screenshot({ path: `${out}/described-band.png` });

  // ---- the column's menu: its description under its name, changed there
  await page.getByRole('tab', { name: /^All/ }).click();
  await grid().locator('tbody tr[data-row]').first().waitFor();
  await openMenu();
  const said = menu().getByLabel('Description of Lane', { exact: true });
  expect(`the menu to have the description under the name, got ${await said.inputValue()}`, (await said.inputValue()) === LANE);
  await page.screenshot({ path: `${out}/described-menu.png` });
  await said.fill('Which cores the run was held to');
  await said.press('Enter');
  await page.waitForFunction(() => {
    const head = document.querySelector('th[data-column="lane"] .grid-head');
    return document.getElementById(head?.getAttribute('aria-describedby') ?? '')?.textContent === 'Which cores the run was held to';
  });
  expect('the daemon keeping the description chosen', (await lane())?.description_chosen === 'Which cores the run was held to');

  // ---- an option opened from Options: its longer name and meaning over its colours
  await menu().getByRole('menuitem', { name: /^Options/ }).click();
  await menu().getByRole('button', { name: 'Colour of b', exact: true }).click();
  const named = menu().getByLabel('Longer name of b', { exact: true });
  await named.fill('Lane B');
  await named.press('Enter');
  const means = menu().getByLabel('Description of b', { exact: true });
  await means.fill('processors 8-15');
  await means.press('Enter');
  await menu().getByRole('radiogroup', { name: 'Colour of b' }).waitFor();
  await page.screenshot({ path: `${out}/described-option.png` });
  await page.waitForFunction(() => document.querySelector('.table-main table.grid tbody td .tag[title="Lane B: processors 8-15"]') !== null);
  const kept = await lane();
  expect(`the daemon keeping b's longer name and meaning, got ${JSON.stringify(kept)}`, kept?.labels_chosen?.b === 'Lane B' && kept?.descriptions_chosen?.b === 'processors 8-15');
  await closeMenu();

  // ---- a cell's dropdown: each longer name beside its word
  await grid().getByRole('button', { name: 'Lane of Run 2', exact: true }).click();
  const dropdown = page.locator('.cell-edit .select-menu');
  await dropdown.getByRole('option', { name: 'c', exact: true }).waitFor();
  const besides = await dropdown.locator('.select-label').allInnerTexts();
  expect(`the dropdown to say Lane B and Lane C beside b and c, got ${besides.join(', ')}`, besides.join(', ') === 'Lane B, Lane C');
  expect('the dropdown\'s c to say what it means hovered', (await titleOf(dropdown.getByRole('option', { name: 'c', exact: true }).locator('.tag'))) === 'Lane C: processors 16-23');
  await page.screenshot({ path: `${out}/described-dropdown.png` });
  await page.keyboard.press('Escape');
  await page.locator('.cell-edit').waitFor({ state: 'detached' });

  // ---- the filter's list: each longer name beside its word
  await openMenu();
  await menu().getByRole('menuitem', { name: /^Filter/ }).click();
  const filter = page.locator('.dropdown[role="dialog"]');
  const thing = filter.locator('.tune-thing', { has: page.locator('.tag', { hasText: /^c$/ }) });
  await thing.waitFor();
  expect(`the filter's c to say Lane C beside it, got ${await thing.innerText()}`, (await thing.innerText()).includes('Lane C'));
  await page.screenshot({ path: `${out}/described-filter.png` });
  await page.keyboard.press('Escape');
  // The filter opened is only Ada's until saved: let go of it.
  await page.getByRole('button', { name: 'Reset', exact: true }).click();
  await page.locator('.view-chip').waitFor({ state: 'detached' });

  // ---- at a phone's width: the cell, the head and the legend say the same
  const phone = await browser.newContext({ storageState: await context.storageState(), viewport: { width: 390, height: 844 }, isMobile: true, hasTouch: true, deviceScaleFactor: 2, colorScheme: scheme });
  const small = await phone.newPage();
  shown = small;
  small.on('pageerror', (err) => problems.push(err.message));
  await signIn(small);
  await small.getByRole('tab', { name: /^All/ }).click();
  await pictures(small, 390);
  expect('the head to say what it is for at a phone\'s width', (await headSays(head(small))) === 'Which cores the run was held to');
  expect('a c chip to say what it means at a phone\'s width', (await titleOf(chip('c', small))) === 'Lane C: processors 16-23');

  await phone.close();
  shown = page;

  // ---- the form: what Lane is for under its question, and what the chosen lane means
  const shared = await api('POST', '/collections/shop/runs/views/ask/share', {});
  const id = shared.views.find((one) => one.name === 'ask').form.id;
  await page.goto(`${url}/form/shop/runs/${id}`);
  const question = page.locator('.form-page .form-fill .form-question', { has: page.locator('label', { hasText: /^lane/ }) });
  await question.waitFor();
  await question.locator('select').selectOption('c');
  await question.locator('.form-means').waitFor();
  expect(`the form to say what the lane chosen means, got ${await question.locator('.form-means').innerText()}`, (await question.locator('.form-means').innerText()) === 'processors 16-23');
  expect(`the form to say what Lane is for, got ${await question.innerText()}`, (await question.locator('.form-help').first().innerText()) === 'Which cores the run was held to');
  const options = await question.locator('select option').allInnerTexts();
  expect(`the form's lanes with their longer names, got ${options.join(', ')}`, options.includes('c · Lane C') && options.includes('b · Lane B'));
  await page.screenshot({ path: `${out}/described-form.png` });

  await context.close();
  await browser.close();
  if (problems.length) throw new Error(`errors in the page:\n${problems.join('\n')}`);
} catch (err) {
  failure = err;
  // Where it stood as it failed, to be looked at.
  await shown?.screenshot({ path: `${out}/described-failed.png` }).catch(() => {});
} finally {
  daemon.kill('SIGTERM');
  await new Promise((gone) => daemon.on('exit', gone));
  for (const dir of [data, home]) await rm(dir, { recursive: true, force: true });
}
if (failure) {
  console.error(failure);
  process.exit(1);
}
console.log(`each column and option of a choice says what it is where its word is read: a head, a chip, a band, a board, a legend, a dropdown, a filter and a form, at a desk's width and a phone's; pictures are in ${out}`);
