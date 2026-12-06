// A board's insights (card 946; the owner, 2026-12-05): its cards counted by each label (a card with three labels
// counted in each), by kind and by status, each with how many and its share of every card, over all time or the cards
// added in the last 7, 30 or 90 days; read as a table with a bar for each share, with a chart to switch to; and held
// to what the view is filtered to, by column or assignee, as any view is. None of it is the board's own: it is the
// Chart of a table's Tools panel (`rowschart.tsx`), which counts a list by each of its values, names what a field
// names, says each value's share and reads as a table (`counttable.tsx`), for every table alike.
//
//   DAEMON=../target/debug/factory node scripts/boardinsights.mjs [out-dir]
//
// Shop's six cards: Crates (bug, ui, docs; a feature; Ada's), Shelving (bug; a bug; done), Ladders (ui; a bug; Ada's;
// done), Tills (nothing; a task), Signs (bug) and Bags (docs). Pictures are `boardinsights-*.png`. The environment
// variables are those of walkthrough.mjs.
import { execFile, spawn } from 'node:child_process';
import { mkdir, readdir, rm } from 'node:fs/promises';
import { homedir } from 'node:os';
import { join, resolve } from 'node:path';
import { promisify } from 'node:util';
import { chromium } from 'playwright-core';
import { endsWithThis } from './ends.mjs';
import { saysWhere } from './where.ts';

const run = promisify(execFile);
const out = resolve(process.argv[2] ?? 'shots');
const binary = resolve(process.env.DAEMON ?? '../target/debug/factory');
const repo = resolve('..');
const own = `boardinsights-${process.pid}`;
const data = join(out, `${own}-data`);
const home = join(out, `${own}-home`);

await mkdir(out, { recursive: true });
for (const dir of [data, home]) await rm(dir, { recursive: true, force: true });
await mkdir(home, { recursive: true });
const env = { ...process.env, HOME: home, XDG_CONFIG_HOME: join(home, 'config'), XDG_DATA_HOME: join(home, 'share') };
const daemon = spawn(binary, ['serve', '--workspace', 'off', '--data', data, '--listen', '127.0.0.1:0', '--adapter', 'builtin'], { cwd: repo, env, stdio: ['ignore', 'pipe', 'inherit'] });
endsWithThis(daemon);
const url = await saysWhere(daemon);
const cli = (...args) => run(binary, [...args, '--url', url], { cwd: repo, env, maxBuffer: 1 << 24 });

let failure = null;
let browser = null;
try {
  await cli('register', '--email', 'ada@example.com', '--name', 'Ada', '--password', 'correct horse');
  await cli('project', 'create', '--bare', 'Shop');
  await cli('apply', 'std/board', '--project', 'shop');
  const cards = [
    ['Crates', ['bug', 'ui', 'docs'], 'Feature'],
    ['Shelving', ['bug'], 'Bug'],
    ['Ladders', ['ui'], 'Bug'],
    ['Tills', [], 'Task'],
    ['Signs', ['bug'], null],
    ['Bags', ['docs'], null],
  ];
  for (const [title, labels, kind] of cards) await cli('board', 'add', 'shop', title, ...labels.flatMap((one) => ['--label', one]), ...(kind ? ['--field', `kind=${kind}`] : []));
  for (const card of ['shop-2', 'shop-3']) await cli('board', 'move', card, 'done');
  for (const card of ['shop-1', 'shop-3']) await cli('board', 'give', card, 'ada@example.com');
  const ada = (await cli('whoami')).stdout.match(/\((user:[^)]+)\)/)?.[1];
  if (!ada) throw new Error('expected whoami to say who Ada is');
  // A view of the board held to Ada's cards, as any view is filtered.
  await cli('api', 'POST', '/api/collections/shop/board/views', '--body', JSON.stringify({ name: "Ada's", kind: 'board', by: 'status', filter: [{ field: 'assignee', is: 'any', value: [ada] }] }));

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
  const page = await browser.newPage({ viewport: { width: 1280, height: 900 }, colorScheme: process.env.SCHEME ?? 'dark' });
  page.setDefaultTimeout(20_000);
  page.on('pageerror', (err) => problems.push(err.message));
  await page.goto(`${url}/shop/board`);
  await page.getByLabel('Email').fill('ada@example.com');
  await page.getByLabel('Password').fill('correct horse');
  await page.getByRole('button', { name: 'Sign in', exact: true }).last().click();
  await page.locator('.board [data-card]').first().waitFor();

  // The Chart of its Tools panel: what is counted, read as a table at first, by its status.
  await page.locator('.view .split > .view-head .head-acts').getByRole('button', { name: 'Page settings', exact: true }).click();
  const tools = page.locator('.table-with > .table-tools[data-rest]');
  await tools.waitFor();
  await tools.locator('.table-detail[data-line="chart"]').click();
  const table = tools.locator('.count-table');
  await table.waitFor();
  expect('the counts read as a table at first', (await tools.getByRole('radiogroup', { name: 'Shown as' }).getByRole('radio', { name: 'Table', exact: true }).getAttribute('aria-checked')) === 'true');
  /** Each line of the table as it reads: the value, how many, and its share; and how long its bar is of the whole. */
  const lines = () =>
    table.locator('tbody tr').evaluateAll((all) =>
      all.map((row) => {
        const bar = row.querySelector('.count-bar');
        const filled = bar?.firstElementChild;
        return {
          value: row.querySelector('th')?.textContent ?? '',
          count: row.querySelector('td')?.textContent ?? '',
          share: row.querySelector('.count-share .count-number')?.textContent ?? '',
          bar: bar && filled ? Math.round((filled.getBoundingClientRect().width / bar.getBoundingClientRect().width) * 100) : null,
        };
      }),
    );
  const said = async () => (await lines()).map((one) => `${one.value} ${one.count} ${one.share}`).join(' | ');
  const reads = async (what, wanted) => {
    await page.waitForFunction(([want]) => [...document.querySelectorAll('.table-tools .count-table tbody tr')].map((row) => `${row.querySelector('th')?.textContent} ${row.querySelector('td')?.textContent} ${row.querySelector('.count-share .count-number')?.textContent}`).join(' | ') === want, [wanted], { timeout: 10_000 }).catch(async () => expect(`${what}: ${wanted}, got ${await said()}`, false));
  };
  const by = tools.getByLabel('By');
  expect(`the cards counted by their status at first, got ${await by.inputValue()}`, (await by.inputValue()) === 'Status');
  await reads('by status', 'backlog 4 66.7% | ready 0 0% | doing 0 0% | review 0 0% | done 2 33.3%');
  await page.screenshot({ path: `${out}/boardinsights-1-status.png` });

  // By label: a card in each it has, so the shares come to more than the whole; each bar as long as its share.
  await by.selectOption('Labels');
  await reads('by label', 'bug 3 50% | ui 2 33.3% | docs 2 33.3% | (none) 1 16.7%');
  const bars = await lines();
  expect(`each bar as long as its share, got ${JSON.stringify(bars)}`, bars.every((one) => Math.abs(one.bar - parseFloat(one.share)) <= 2));
  await page.screenshot({ path: `${out}/boardinsights-2-labels.png` });

  // By kind and by assignee: each by what it is called, not its id.
  await by.selectOption('Kind');
  await reads('by kind', 'Feature 1 16.7% | Bug 2 33.3% | Task 1 16.7% | (none) 2 33.3%');
  await by.selectOption('Assignee');
  await reads('by assignee', 'Ada 2 33.3% | (none) 4 66.7%');

  // A chart to switch to: the same counts drawn as bars.
  await by.selectOption('Labels');
  await tools.getByRole('radiogroup', { name: 'Shown as' }).getByRole('radio', { name: 'Chart', exact: true }).click();
  await tools.locator('.chart-view svg[data-kind="bars"]').waitFor();
  const drawn = await tools.locator('.chart-bar').evaluateAll((all) => all.map((one) => one.dataset.value).join(' '));
  expect(`a bar for each label's cards, got ${drawn}`, drawn === '3 2 2 1');
  await page.screenshot({ path: `${out}/boardinsights-3-chart.png` });
  await tools.getByRole('radiogroup', { name: 'Shown as' }).getByRole('radio', { name: 'Table', exact: true }).click();
  await reads('by label as a table again', 'bug 3 50% | ui 2 33.3% | docs 2 33.3% | (none) 1 16.7%');

  // Ten days on, none of the cards was added in the last 7 days, and every one in the last 30 and 90.
  await page.clock.setFixedTime(Date.now() + 10 * 86_400_000);
  const added = tools.getByLabel('Added');
  await added.selectOption({ label: 'Last 7 days' });
  await table.waitFor({ state: 'detached' });
  await tools.getByText('There are no cards to count.').waitFor();
  await added.selectOption({ label: 'Last 30 days' });
  await reads('added in the last 30 days', 'bug 3 50% | ui 2 33.3% | docs 2 33.3% | (none) 1 16.7%');
  await added.selectOption({ label: 'Last 90 days' });
  await reads('added in the last 90 days', 'bug 3 50% | ui 2 33.3% | docs 2 33.3% | (none) 1 16.7%');
  await added.selectOption({ label: 'All time' });

  // Held to what a view is filtered to: Ada's cards alone.
  await page.getByRole('tablist', { name: 'Views' }).getByRole('tab', { name: "Ada's", exact: true }).click();
  await by.selectOption('Labels');
  await reads("Ada's cards by label", 'bug 1 50% | ui 2 100% | docs 1 50%');
  await page.screenshot({ path: `${out}/boardinsights-4-filtered.png` });

  if (problems.length) throw new Error(`errors in the page:\n${problems.join('\n')}`);
} catch (err) {
  failure = err;
} finally {
  await browser?.close().catch(() => {});
  daemon.kill('SIGTERM');
  await new Promise((gone) => daemon.on('exit', gone));
  for (const dir of [data, home]) await rm(dir, { recursive: true, force: true });
}
if (failure) {
  console.error(failure);
  process.exit(1);
}
console.log(`a board's cards counted by label, kind, status and assignee, as a table and a chart; pictures are in ${out}`);
