// Filters joined by and or by or, with the client's filter builder (card 1227; `views/filtergroup.tsx`,
// `filtergroups.ts`), as Notion's advanced filter is: in a view's filter, in New table from telemetry and in a table's
// Telemetry.
//
//   DAEMON=../target/debug/factory node scripts/viewgroups.mjs [out-dir]
//
// A shop with a table of builds (a title, points, a state) and its telemetry on. Held here, by what the page shows and
// by element boxes:
//
//   - Filter's list of columns ends with Add a filter group, which adds a group "any of" with one rule and opens its
//     builder under Filter: Where, then Or; the rule's column chosen in it (State, failed) and a second rule added
//     (Points is greater than 6) show the failed build and the big one; And instead shows none; Or again;
//   - a group inside it (Add a filter group, joined by and: State passed, Points less than 6) shows the small passed
//     build too, its box inside the outer group's; the chip says Any of 4 rules, its whole said where it is pointed at;
//   - saved for everyone, the view keeps `[{ any: [...] }]` and shows the same after the page is read again;
//   - New table from telemetry takes two rules joined by Or (ms is at least 200, status is error), makes the contract
//     `where = [{ any = [...] }]`, opens at its gear's Telemetry with the same lines, and of three spans keeps the slow
//     one and the failed one;
//   - each laid out with nothing over anything else nor sideways, at a desk's width and a phone's.
import { execFile, spawn } from 'node:child_process';
import { mkdir, readdir, rm } from 'node:fs/promises';
import { homedir } from 'node:os';
import { join, resolve } from 'node:path';
import { promisify } from 'node:util';
import { chromium } from 'playwright-core';
import { blueprint, loaded } from './behaved.mjs';
import { pageCrowded } from './crowded.mjs';
import { endsWithThis } from './ends.mjs';
import { resourcesOf, unfoldAll } from './folded.mjs';
import { pageErrors } from './networked.mjs';
import { saysWhere } from './where.ts';

const run = promisify(execFile);
const out = resolve(process.argv[2] ?? 'shots');
const binary = resolve(process.env.DAEMON ?? '../target/debug/factory');
const repo = resolve('..');
const own = `viewgroups-${process.pid}`;
const data = join(out, `${own}-data`);
const home = join(out, `${own}-home`);

const TABLES = blueprint({
  name: 'builds',
  description: 'A table of builds, filtered by rules joined by and or by or.',
  holds: ['projects'],
  steps: [
    {
      key: 'builds',
      do: 'collection.ensure',
      with: {
        name: 'builds',
        fields: { title: { type: 'text', required: true }, points: { type: 'number' }, state: { type: 'choice', of: ['queued', 'passed', 'failed'] } },
        views: { 'All builds': { kind: 'table' } },
      },
    },
  ],
});

/** Spans of the storefront in OTLP's JSON: each its id, its name, how long it took and whether it failed. */
const spans = (all) => ({
  resourceSpans: [
    {
      resource: { attributes: [{ key: 'service.name', value: { stringValue: 'storefront' } }] },
      scopeSpans: [
        {
          scope: { name: 'web' },
          spans: all.map(([nth, name, ms, failed]) => ({
            traceId: nth.repeat(16),
            spanId: nth.repeat(8),
            name,
            kind: 2,
            startTimeUnixNano: '1700000000000000000',
            endTimeUnixNano: String(1700000000000000000n + BigInt(ms) * 1000000n),
            attributes: [{ key: 'http.route', value: { stringValue: '/' } }],
            ...(failed ? { status: { code: 2, message: 'card declined' } } : {}),
          })),
        },
      ],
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

let failed = null;
let browser = null;
const pages = [];
try {
  await cli('register', '--email', 'ada@example.com', '--name', 'Ada', '--password', 'correct horse');
  await cli('project', 'create', 'Shop', '--without', 'board', '--without', 'docs');
  await loaded(cli, home, TABLES);
  await cli('apply', 'builds', '--project', 'shop');
  for (const one of [
    ['title=Small queued', 'points=1', 'state=queued'],
    ['title=Big passed', 'points=8', 'state=passed'],
    ['title=Broken', 'points=3', 'state=failed'],
    ['title=Small passed', 'points=5', 'state=passed'],
  ])
    await cli('record', 'add', 'shop', 'builds', ...one);
  const switched = JSON.parse((await cli('api', 'PUT', '/api/projects/shop/telemetry', '--body', JSON.stringify({ on: true }))).stdout);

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
  const signedIn = async (how, scheme) => {
    const context = await browser.newContext({ ...how, colorScheme: scheme });
    const page = await context.newPage();
    pages.push(page);
    page.setDefaultTimeout(20_000);
    pageErrors(page, problems);
    await page.goto(url);
    await page.getByLabel('Email').fill('ada@example.com');
    await page.getByLabel('Password').fill('correct horse');
    await page.getByRole('button', { name: 'Sign in', exact: true }).last().click();
    await page.locator('.panes').waitFor();
    return page;
  };
  const laid = async (page, what, within) => {
    const wrong = await pageCrowded(page, within);
    expect(`nothing over anything else ${what}: ${wrong.join('; ')}`, wrong.length === 0);
    const sideways = await page.evaluate(() => document.documentElement.scrollWidth - document.documentElement.clientWidth);
    expect(`nothing to scroll sideways ${what}, got ${sideways}px`, sideways <= 0);
  };
  const ALL = ['Small queued', 'Big passed', 'Broken', 'Small passed'];
  /** Waits until the table shows these builds, in any order. */
  const shows = async (page, what, wanted) => {
    const want = [...wanted].sort().join(' | ');
    const done = await page
      .waitForFunction(
        ([all, want]) => {
          const rows = [...document.querySelectorAll('.view:not([hidden]) .grid tbody tr[data-row]')].map((row) => all.find((title) => row.textContent.includes(title)) ?? '?');
          return rows.sort().join(' | ') === want;
        },
        [ALL, want],
        { timeout: 10_000 },
      )
      .then(() => true, () => false);
    if (!done) {
      const got = await page.locator('.view:not([hidden]) .grid tbody tr[data-row]').allInnerTexts();
      throw new Error(`expected ${what}: ${want}, got ${got.map((one) => one.replace(/\s+/g, ' ')).join(' | ')} (${problems.join('; ')})`);
    }
  };

  // ── A view's filter group, at a desk's width ─────────────────────────
  const desk = await signedIn({ viewport: { width: 1280, height: 860 } }, 'light');
  await desk.evaluate(() => (location.hash = '#/table/shop/builds'));
  await shows(desk, 'every build at first', ALL);
  const view = desk.locator('.view:not([hidden])').first();
  const dropdown = desk.locator('.dropdown[role="dialog"]');
  await view.locator('.view-filter-open').click();
  await dropdown.locator('.tune-pick-group').click();
  const outer = dropdown.locator('.filter-group[data-depth="1"]');
  await outer.waitFor();
  const line = (n) => outer.locator(`:scope > .filter-group-line[data-line="${n}"]`);
  expect('the first line saying Where', (await line(1).locator('.filter-group-join').innerText()).trim() === 'Where');
  // Its rule's column chosen in it: State, failed.
  await line(1).locator('.tune-field').selectOption('state');
  await line(1).locator('.tune-thing', { hasText: 'failed' }).locator('input').check();
  await shows(desk, 'the failed build alone', ['Broken']);
  await outer.locator(':scope > .filter-group-adds .filter-group-add').click();
  await line(2).locator('.tune-field').selectOption('points');
  await line(2).locator('.tune-is').selectOption('gt');
  await line(2).locator('input.tune-value').fill('6');
  await line(2).locator('input.tune-value').press('Enter');
  expect('the second line choosing Or, the group added as any of', (await line(2).locator('.filter-group-joined').inputValue()) === 'any');
  await shows(desk, 'the failed build or the big one', ['Broken', 'Big passed']);
  await line(2).locator('.filter-group-joined').selectOption('all');
  await shows(desk, 'none failed and big at once', []);
  await line(2).locator('.filter-group-joined').selectOption('any');
  await shows(desk, 'the failed build or the big one again', ['Broken', 'Big passed']);
  // A group inside it, joined the other way: passed and less than six points.
  await outer.locator(':scope > .filter-group-adds .filter-group-add-group').click();
  const inner = line(3).locator('.filter-group[data-depth="2"]');
  await inner.waitFor();
  expect('the third line saying Or', (await line(3).locator(':scope > .filter-group-join').innerText()).trim() === 'Or');
  const innerLine = (n) => inner.locator(`:scope > .filter-group-line[data-line="3.${n}"]`);
  await innerLine(1).locator('.tune-field').selectOption('state');
  await innerLine(1).locator('.tune-thing', { hasText: 'passed' }).locator('input').check();
  await inner.locator(':scope > .filter-group-adds .filter-group-add').click();
  await innerLine(2).locator('.tune-field').selectOption('points');
  await innerLine(2).locator('.tune-is').selectOption('lt');
  await innerLine(2).locator('input.tune-value').fill('6');
  await innerLine(2).locator('input.tune-value').press('Enter');
  expect('the inner group joined by and', (await innerLine(2).locator('.filter-group-joined').inputValue()) === 'all');
  await shows(desk, 'the failed, the big and the small passed builds', ['Broken', 'Big passed', 'Small passed']);
  const outerBox = await outer.boundingBox();
  const innerBox = await inner.boundingBox();
  expect(`the inner group's box inside the outer's, got ${JSON.stringify([outerBox, innerBox])}`, innerBox.x > outerBox.x && innerBox.x + innerBox.width <= outerBox.x + outerBox.width + 0.5);
  await laid(desk, 'the filter group at 1280 wide', '.dropdown');
  await dropdown.screenshot({ path: `${out}/viewgroups-builder-1280-light.png` });
  await desk.keyboard.press('Escape');
  await dropdown.waitFor({ state: 'detached' });
  const chip = view.locator('.view-chip[data-chip="group"] .view-chip-said');
  expect(`the chip saying Any of 4 rules, got ${await chip.innerText()}`, (await chip.innerText()).trim() === 'Any of 4 rules');
  const whole = (await chip.getAttribute('title')) ?? '';
  expect(`its whole said where it is pointed at, got ${whole}`, whole.startsWith('any of (State: failed; Points: ') && whole.includes('all of (State: passed;'));
  // Saved for everyone, kept as one group, and the same once read again.
  const bar = view.locator('.view-drafted');
  await bar.getByText('Only you see these changes').waitFor();
  await bar.getByRole('button', { name: 'Save for everyone', exact: true }).click();
  await bar.waitFor({ state: 'detached' });
  const kept = JSON.parse((await cli('api', 'GET', '/api/collections/shop/builds/views')).stdout).views.find((one) => one.name === 'All builds')?.filter;
  expect(`the view keeping one group any of, got ${JSON.stringify(kept)}`, Array.isArray(kept) && kept.length === 1 && Array.isArray(kept[0].any) && kept[0].any.length === 3 && Array.isArray(kept[0].any[2].all));
  await desk.reload();
  await shows(desk, 'the same builds after the page is read again', ['Broken', 'Big passed', 'Small passed']);
  await desk.screenshot({ path: `${out}/viewgroups-chip-1280-light.png` });

  // ── At a phone's width, dark: the builder inside the screen ──────────
  const phone = await signedIn({ viewport: { width: 390, height: 844 }, isMobile: true, hasTouch: true, deviceScaleFactor: 2 }, 'dark');
  await phone.evaluate(() => (location.hash = '#/table/shop/builds'));
  await shows(phone, 'the same builds on a phone', ['Broken', 'Big passed', 'Small passed']);
  await phone.locator('.view:not([hidden]) .view-chip[data-chip="group"] .view-chip-said').first().tap();
  const phoneDrop = phone.locator('.dropdown[role="dialog"]');
  await phoneDrop.locator('.filter-group[data-depth="2"]').waitFor();
  await laid(phone, 'the filter group at 390 wide', '.dropdown');
  await phone.screenshot({ path: `${out}/viewgroups-builder-390-dark.png` });

  // ── New table from telemetry, two rules joined by Or ─────────────────
  await unfoldAll(desk);
  const resources = desk.locator('.rail').getByRole('button', { name: 'Resources', exact: true });
  if ((await resources.getAttribute('aria-pressed')) !== 'true') await resources.click();
  await resourcesOf(desk).getByRole('button', { name: 'More for Shop', exact: true }).click();
  await desk.locator('.row-menu:not(.row-beside)').getByRole('menuitem', { name: 'New…', exact: true }).click();
  await desk.locator('.row-menu.row-beside').getByRole('menuitem', { name: 'Table…', exact: true }).click();
  const modal = desk.locator('.modal');
  await modal.locator('.table-made-from-telemetry').click();
  const asked = modal.locator('.telemetry-new');
  await asked.waitFor();
  await asked.locator('input[name="table-name"]').fill('Slow or failed');
  await asked.locator('.filter-group-add').click();
  await asked.locator('input[name="filter-field"]').nth(0).fill('ms');
  await asked.locator('select[name="filter-word"]').nth(0).selectOption('at_least');
  await asked.locator('input[name="filter-value"]').nth(0).fill('200');
  await asked.locator('.filter-group-add').click();
  expect('Create waiting while the second rule is none yet', await asked.getByRole('button', { name: 'Create', exact: true }).isDisabled());
  await asked.locator('input[name="filter-field"]').nth(1).fill('status');
  await asked.locator('input[name="filter-value"]').nth(1).fill('error');
  await asked.locator('.filter-group-joined').selectOption('any');
  await laid(desk, 'New table from telemetry with two rules at 1280 wide', '.modal');
  await desk.screenshot({ path: `${out}/viewgroups-new-1280-light.png` });
  await asked.getByRole('button', { name: 'Create', exact: true }).click();
  await modal.waitFor({ state: 'detached' });
  const contract = JSON.parse((await cli('api', 'GET', '/api/fills/shop/Slow%20or%20failed')).stdout).contract;
  expect(`the contract keeping any of the two, got ${JSON.stringify(contract.source.where)}`, contract.source.where?.length === 1 && contract.source.where[0].any?.length === 2 && contract.source.where[0].any[0].field === 'ms' && contract.source.where[0].any[0].at_least === 200 && contract.source.where[0].any[1].field === 'status' && contract.source.where[0].any[1].is === 'error');
  // Opened at its gear's Telemetry, the same lines.
  const part = desk.locator('.view:not([hidden]) .table-with > .table-tools .table-tools-body.tools-at-part').first();
  const built = part.locator('.table-telemetry .telemetry-filter');
  await built.locator('.telemetry-rule').nth(1).waitFor();
  expect('its gear joining the two by Or', (await built.locator('.filter-group-joined').inputValue()) === 'any');
  expect('its first rule ms', (await built.locator('input[name="filter-field"]').first().inputValue()) === 'ms');
  await laid(desk, "Slow or failed's Telemetry at 1280 wide", '.table-tools');
  await desk.screenshot({ path: `${out}/viewgroups-telemetry-1280-light.png` });
  const answer = await fetch(`${url}/api/otlp/shop/v1/traces`, {
    method: 'POST',
    headers: { 'content-type': 'application/json', authorization: `Bearer ${switched.token}` },
    body: JSON.stringify(spans([['0a', 'slow ok', 300, false], ['0b', 'quick failed', 5, true], ['0c', 'quick ok', 5, false]])),
  });
  expect(`the spans taken, got ${answer.status}`, answer.status === 200);
  await desk.locator('.view:not([hidden]) .grid-count', { hasText: '2' }).first().waitFor();
  const names = JSON.parse((await cli('api', 'GET', '/api/collections/shop/slow-or-failed/records')).stdout).records.map((row) => row.data.name).sort();
  expect(`the slow span and the failed one kept, got ${names}`, names.join(' | ') === 'quick failed | slow ok');
  expect(`no error on the page, and there were: ${problems.join('; ')}`, problems.length === 0);
  console.log(`viewgroups: pictures are in ${out}`);
} catch (err) {
  failed = err;
  for (const [nth, page] of pages.entries()) await page.screenshot({ path: `${out}/viewgroups-failed-${nth}.png` }).catch(() => undefined);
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
