// A table's Telemetry (card 1206, T2 and T3; `views/tabletelemetry.tsx`, `docs/design/telemetry-tables.md`): the part
// of a table's gear that says and changes what a table filled from telemetry keeps, and New table from telemetry.
//
//   DAEMON=../target/debug/factory node scripts/tabletelemetry.mjs [out-dir]
//
// Shop's telemetry is switched on and two spans sent, one a failed checkout. At a desk's width, light: Spans' gear lists
// Telemetry, `Spans · all · 7 days`, which opens its part: Fills from Spans, every service, every item, its columns,
// 7 days and what it costs. A filter added (status is error, a rule of the filter builder, card 1227) and saved holds from the next batch: of two spans sent
// then, only the failed one is a row. At a phone's width, dark, the part laid out with nothing over anything else nor
// sideways. New table from telemetry in the project's Telemetry makes Checkout errors (Spans; storefront; route starts
// with /checkout; status is error; 30 days), which opens with its gear at Telemetry and is filled by the next span
// that fails at checkout; Slow batches (Spans; ms is at least 20), made the same way, receives only spans of 20 ms or
// more, and refuses a word for ms before it is made (card 1219); at the most tables a signal may have, New table from
// telemetry says so and makes none.
// With BEFORE=1 it pictures only Spans' gear as it is, for a picture of before (`tabletelemetry-*-<width>-<scheme>.png`).
//
// As the list of checks said it (docs/working/client-checks.md, moved here by card 1331):
// (card 1206, T2, T3, T7) Shop's telemetry on and two spans sent, one a failed checkout; Spans' gear listing
// Telemetry, `Spans · all · 7 days`, whose part says it fills from Spans at `/api/otlp/shop`, every item, its columns
// name first, 7 days and 86,400 rounds a day at most; a filter added (status is error) and saved holding from the
// next batch (of two spans only the failed one a row) and the line then saying 1 filter; the part at 390 wide, dark;
// New table from telemetry, from New table in the side panel, making Checkout errors (storefront, route starts with
// /checkout, 30 days), opened at its gear's Telemetry, a second filter saved there, and of three spans only the
// failed checkout a row of it; the attribute keys of the next batch offered, customer.tier and customer.email added
// as columns, the email kept Hashed, and the next span's tier a column and its email a hash, no email anywhere in the
// rows; Slow batches made the same way with ms is at least 20 (card 1219: the filter offering is at least and is at
// most, a word for ms refused in a sentence with Create closed), of spans of 5, 19, 20 and 300 ms only the last two
// rows; the project's Telemetry at 390 wide listing each table that fills from it with what it keeps (`Checkout
// errors Spans · 3 filters · 30 days`), saying that what each table keeps is set in its gear, Tables a signal and
// that the least severe any logs table asks is what comes in; at the most tables a signal may have (2), New table
// from telemetry saying so with Create closed, and open again for Logs; each laid out with nothing over anything else
// nor sideways. With `BEFORE=1` it pictures Spans' gear alone, with no Telemetry in it
// (`tabletelemetry-<before|after>-*-<width>-<scheme>.png`).
import { execFile, spawn } from 'node:child_process';
import { mkdir, readdir, rm } from 'node:fs/promises';
import { homedir } from 'node:os';
import { join, resolve } from 'node:path';
import { promisify } from 'node:util';
import { chromium } from 'playwright-core';
import { pageCrowded } from './crowded.mjs';
import { endsWithThis } from './ends.mjs';
import { resourcesOf, unfoldAll } from './folded.mjs';
import { openDetails, openPart } from './gear.mjs';
import { saysWhere } from './where.ts';

const run = promisify(execFile);
const out = resolve(process.argv[2] ?? 'shots');
const binary = resolve(process.env.DAEMON ?? '../target/debug/factory');
const before = process.env.BEFORE === '1';
const repo = resolve('..');
const own = `tabletelemetry-${process.pid}`;
const data = join(out, `${own}-data`);
const home = join(out, `${own}-home`);
/** The part of the panel beside the page that shows in its list's place. */
const toolsOfPart = (page) => page.locator('.view:not([hidden]) .table-with > .table-tools .table-tools-body.tools-at-part').first();
const named = (what) => `${out}/tabletelemetry-${before ? 'before' : 'after'}-${what}.png`;

await mkdir(out, { recursive: true });
for (const dir of [data, home]) await rm(dir, { recursive: true, force: true });
await mkdir(home, { recursive: true });
const env = { ...process.env, HOME: home, XDG_CONFIG_HOME: join(home, 'config'), XDG_DATA_HOME: join(home, 'share') };
const daemon = spawn(binary, ['serve', '--workspace', 'off', '--data', data, '--listen', '127.0.0.1:0', '--adapter', 'builtin'], { cwd: repo, env, stdio: ['ignore', 'pipe', 'inherit'] });
endsWithThis(daemon);
const url = await saysWhere(daemon);
const cli = (...args) => run(binary, [...args, '--url', url], { cwd: repo, env });

/** Spans of the storefront, said in OTLP's JSON: each its id, its name, its route and whether it failed. */
const spans = (all) => ({
  resourceSpans: [
    {
      resource: { attributes: [{ key: 'service.name', value: { stringValue: 'storefront' } }] },
      scopeSpans: [
        {
          scope: { name: 'web' },
          spans: all.map(([nth, name, route, failed, attrs = {}, ms = 250]) => ({
            traceId: nth.repeat(16),
            spanId: nth.repeat(8),
            name,
            kind: 2,
            startTimeUnixNano: '1700000000000000000',
            endTimeUnixNano: String(1700000000000000000n + BigInt(ms) * 1000000n),
            attributes: [{ key: 'http.route', value: { stringValue: route } }, ...Object.entries(attrs).map(([key, value]) => ({ key, value: { stringValue: value } }))],
            ...(failed ? { status: { code: 2, message: 'card declined' } } : {}),
          })),
        },
      ],
    },
  ],
});

let failed = null;
let browser = null;
const pages = [];
try {
  await cli('register', '--email', 'ada@example.com', '--name', 'Ada', '--password', 'correct horse');
  await cli('project', 'create', 'Shop', '--without', 'board', '--without', 'docs');
  const switched = JSON.parse((await cli('api', 'PUT', '/api/projects/shop/telemetry', '--body', JSON.stringify({ on: true }))).stdout);
  const send = async (all) => {
    const answer = await fetch(`${url}/api/otlp/shop/v1/traces`, { method: 'POST', headers: { 'content-type': 'application/json', authorization: `Bearer ${switched.token}` }, body: JSON.stringify(spans(all)) });
    if (answer.status !== 200) throw new Error(`expected the spans taken, got ${answer.status}`);
  };
  await send([
    ['0a', 'POST /checkout', '/checkout', true],
    ['0b', 'GET /cart', '/cart', false],
  ]);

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
    page.on('pageerror', (err) => problems.push(err.message));
    await page.goto(url);
    await page.getByLabel('Email').fill('ada@example.com');
    await page.getByLabel('Password').fill('correct horse');
    await page.getByRole('button', { name: 'Sign in', exact: true }).last().click();
    await page.locator('.panes').waitFor();
    return page;
  };
  const laid = async (page, what, within = '.table-tools') => {
    const wrong = await pageCrowded(page, within);
    expect(`nothing over anything else ${what}: ${wrong.join('; ')}`, wrong.length === 0);
    const sideways = await page.evaluate(() => document.documentElement.scrollWidth - document.documentElement.clientWidth);
    expect(`nothing to scroll sideways ${what}, got ${sideways}px`, sideways <= 0);
  };
  const table = async (page, name, rows) => {
    await page.evaluate((name) => (location.hash = `/table/shop/${name}`), name);
    await page.locator('.view:not([hidden]) .grid-count', { hasText: String(rows) }).first().waitFor();
  };
  /** The gear's line called Telemetry, by what it says after its name; none where there is none. */
  const telemetryLine = async (page) => {
    const list = await openDetails(page);
    const line = list.locator('.table-detail[data-line]').filter({ has: page.locator('.truncate', { hasText: /^Telemetry$/ }) });
    return (await line.count()) === 0 ? null : (await line.first().innerText()).replace(/\s+/g, ' ').trim();
  };

  // ── Spans' gear, at a desk's width ──────────────────────────────────
  const desk = await signedIn({ viewport: { width: 1280, height: 860 } }, 'light');
  await table(desk, 'spans', 2);
  const line = await telemetryLine(desk);
  await desk.screenshot({ path: named('1-list-1280-light') });
  if (before) {
    expect(`no Telemetry in Spans' gear before, got ${line}`, line === null);
    const phone = await signedIn({ viewport: { width: 390, height: 844 }, isMobile: true, hasTouch: true, deviceScaleFactor: 2 }, 'dark');
    await table(phone, 'spans', 2);
    await openDetails(phone);
    await phone.screenshot({ path: named('1-list-390-dark') });
  } else {
    expect(`Spans' gear listing Telemetry, Spans · all · 7 days, got ${line}`, line !== null && line.includes('Spans · all · 7 days'));
    let part = await openPart(desk, /^Telemetry$/);
    const telemetry = part.locator('.table-telemetry');
    await telemetry.locator('.table-telemetry-costs').waitFor();
    const said = (await telemetry.innerText()).replace(/\s+/g, ' ');
    expect(`its part saying it fills from Spans, every service, every item, 7 days, got ${said}`, said.includes('Spans, as they come to /api/otlp/shop') && said.includes('Every item that comes'));
    expect('its keep 7 days', (await telemetry.locator('.table-telemetry-keep').inputValue()) === '7');
    expect('its columns listed, name first', (await telemetry.locator('.table-telemetry-columns li').first().innerText()).startsWith('name'));
    expect(`what it costs, at 60 events a minute, got ${said}`, said.includes('86,400 a day at most'));
    await laid(desk, "Spans' Telemetry at 1280 wide, light");
    await desk.screenshot({ path: named('2-part-1280-light') });

    // ── A filter set holds from the next batch ─────────────────────────
    // A rule of the filter builder (card 1227): Add a filter rule, its three boxes filled.
    await telemetry.locator('.filter-group-add').click();
    await telemetry.locator('input[name="filter-field"]').fill('status');
    await telemetry.locator('input[name="filter-value"]').fill('error');
    await telemetry.locator('.filter-group-line[data-line="1"] .filter-group-join', { hasText: 'Where' }).waitFor();
    expect('Save open once the rule is one', !(await telemetry.locator('.table-telemetry-save').isDisabled()));
    await laid(desk, 'a filter added at 1280 wide');
    await desk.screenshot({ path: named('3-filtered-1280-light') });
    await telemetry.locator('.table-telemetry-save').click();
    await telemetry.locator('.table-telemetry-saved').waitFor();
    await send([
      ['0c', 'POST /checkout/pay', '/checkout', true],
      ['0d', 'GET /', '/', false],
    ]);
    await desk.locator('.view:not([hidden]) .grid-count', { hasText: '3' }).first().waitFor();
    const kept = JSON.parse((await cli('api', 'GET', '/api/collections/shop/spans/records')).stdout).records.map((row) => row.data.name).sort();
    expect(`the failed span a row and the other not, got ${kept.join(' | ')}`, kept.join(' | ') === 'GET /cart | POST /checkout | POST /checkout/pay');
    expect('the list saying 1 filter', ((await telemetryLine(desk)) ?? '').includes('Spans · 1 filter · 7 days'));

    // ── At a phone's width, dark ───────────────────────────────────────
    const phone = await signedIn({ viewport: { width: 390, height: 844 }, isMobile: true, hasTouch: true, deviceScaleFactor: 2 }, 'dark');
    await table(phone, 'spans', 3);
    part = await openPart(phone, /^Telemetry$/);
    await part.locator('.table-telemetry .table-telemetry-costs').waitFor();
    await laid(phone, "Spans' Telemetry at 390 wide, dark");
    await phone.screenshot({ path: named('2-part-390-dark'), fullPage: true });

    // ── New table from telemetry, from New table in the side panel ─────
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
    await asked.locator('input[name="table-name"]').fill('Checkout errors');
    await asked.locator('input[name="services"]').fill('storefront');
    await asked.locator('.filter-group-add').click();
    await asked.locator('input[name="filter-field"]').fill('route');
    await asked.locator('select[name="filter-word"]').selectOption('starts');
    await asked.locator('input[name="filter-value"]').fill('/checkout');
    await asked.locator('input[name="keep"]').fill('30');
    await laid(desk, 'New table from telemetry at 1280 wide', '.modal');
    await desk.screenshot({ path: named('4-new-1280-light') });
    await asked.getByRole('button', { name: 'Create', exact: true }).click();
    await modal.waitFor({ state: 'detached' });
    // Opened with its gear at Telemetry, where a second filter is added.
    const made = toolsOfPart(desk);
    await made.locator('.table-telemetry .table-telemetry-costs').waitFor();
    const rule = [await made.locator('input[name="filter-field"]').first().inputValue(), await made.locator('select[name="filter-word"]').first().inputValue(), await made.locator('input[name="filter-value"]').first().inputValue()];
    expect(`Checkout errors keeping the storefront's spans whose route starts /checkout, 30 days, got ${rule}`, rule.join(' ') === 'route starts /checkout' && (await made.locator('.table-telemetry-keep').inputValue()) === '30' && (await made.locator('.table-telemetry-services').inputValue()) === 'storefront');
    await made.locator('.filter-group-add').click();
    await made.locator('input[name="filter-field"]').nth(1).fill('status');
    await made.locator('input[name="filter-value"]').nth(1).fill('error');
    await made.locator('.table-telemetry-save').click();
    await made.locator('.table-telemetry-saved').waitFor();
    await send([
      ['0e', 'POST /checkout', '/checkout', true],
      ['0f', 'POST /checkout/ok', '/checkout', false],
      ['1a', 'GET /cart', '/cart', true],
    ]);
    await desk.locator('.view:not([hidden]) .grid-count', { hasText: '1' }).first().waitFor();
    const errors = JSON.parse((await cli('api', 'GET', '/api/collections/shop/checkout-errors/records')).stdout).records.map((row) => row.data.name);
    expect(`only the failed checkout a row of Checkout errors, got ${errors}`, errors.join() === 'POST /checkout');
    await laid(desk, 'Checkout errors made, at 1280 wide');
    await desk.screenshot({ path: named('5-made-1280-light') });

    // ── Attributes as columns, one kept hashed (T4, T6) ───────────────
    await send([['1b', 'POST /checkout', '/checkout', true, { 'customer.tier': 'gold', 'customer.email': 'ada@example.com' }]]);
    await desk.locator('.view:not([hidden]) .grid-count', { hasText: '2' }).first().waitFor();
    const seen = made.locator('.table-telemetry-seen');
    await seen.filter({ hasText: 'customer.tier' }).waitFor();
    expect(`the keys that came offered, got ${await seen.innerText()}`, (await seen.innerText()).includes('customer.email'));
    for (const key of ['customer.tier', 'customer.email']) {
      await made.locator('input[name="attribute"]').fill(key);
      await made.locator('.table-telemetry-attribute-add').click();
      await made.locator('.table-telemetry-columns li', { hasText: key }).waitFor();
    }
    await made.getByLabel('How customer_email is kept').selectOption('hash');
    await laid(desk, 'attributes added at 1280 wide');
    await desk.screenshot({ path: named('5b-attributes-1280-light') });
    await made.locator('.table-telemetry-save').click();
    await made.locator('.table-telemetry-saved').waitFor();
    await send([['1c', 'POST /checkout/card', '/checkout', true, { 'customer.tier': 'silver', 'customer.email': 'bo@example.com' }]]);
    await desk.locator('.view:not([hidden]) .grid-count', { hasText: '3' }).first().waitFor();
    const rowsNow = JSON.parse((await cli('api', 'GET', '/api/collections/shop/checkout-errors/records')).stdout).records.map((row) => row.data);
    const card = rowsNow.find((one) => one.name === 'POST /checkout/card');
    expect(`its tier a column and its email kept hashed, after the project's masking, got ${JSON.stringify(card)}`, card?.customer_tier === 'silver' && String(card?.customer_email).startsWith('hash:') && !JSON.stringify(rowsNow).includes('example.com'));

    // ── Slow batches: spans of 20 ms or more (card 1219) ─────────────
    await resourcesOf(desk).getByRole('button', { name: 'More for Shop', exact: true }).click();
    await desk.locator('.row-menu:not(.row-beside)').getByRole('menuitem', { name: 'New…', exact: true }).click();
    await desk.locator('.row-menu.row-beside').getByRole('menuitem', { name: 'Table…', exact: true }).click();
    await modal.locator('.table-made-from-telemetry').click();
    await asked.waitFor();
    await asked.locator('input[name="table-name"]').fill('Slow batches');
    await asked.locator('.filter-group-add').click();
    const how = asked.locator('select[name="filter-word"]');
    const words = (await how.locator('option').allInnerTexts()).map((one) => one.trim());
    expect(`the filter offering is at least and is at most, got ${words.join(' | ')}`, words.includes('is at least') && words.includes('is at most'));
    await asked.locator('input[name="filter-field"]').fill('ms');
    await how.selectOption({ label: 'is at least' });
    await asked.locator('input[name="filter-value"]').fill('warn');
    const refused = (await asked.innerText()).replace(/\s+/g, ' ');
    expect(`a word for ms refused in a sentence, got ${refused}`, refused.includes('ms is a number: say one, as 20.'));
    expect('Create closed while ms is given a word', await asked.getByRole('button', { name: 'Create', exact: true }).isDisabled());
    await asked.locator('input[name="filter-value"]').fill('20');
    await laid(desk, 'Slow batches asked for at 1280 wide', '.modal');
    await desk.screenshot({ path: named('5c-slow-new-1280-light') });
    await asked.getByRole('button', { name: 'Create', exact: true }).click();
    await modal.waitFor({ state: 'detached' });
    const slow = toolsOfPart(desk);
    await slow.locator('.telemetry-rule').first().waitFor();
    const slowRule = [await slow.locator('input[name="filter-field"]').first().inputValue(), await slow.locator('select[name="filter-word"]').first().inputValue(), await slow.locator('input[name="filter-value"]').first().inputValue()];
    expect(`Slow batches keeping ms at least 20, got ${slowRule}`, slowRule.join(' ') === 'ms at_least 20');
    await send([
      ['2a', 'batch of 5 ms', '/batch', false, {}, 5],
      ['2b', 'batch of 19 ms', '/batch', false, {}, 19],
      ['2c', 'batch of 20 ms', '/batch', false, {}, 20],
      ['2d', 'batch of 300 ms', '/batch', false, {}, 300],
    ]);
    await desk.locator('.view:not([hidden]) .grid-count', { hasText: '2' }).first().waitFor();
    const slowRows = JSON.parse((await cli('api', 'GET', '/api/collections/shop/slow-batches/records')).stdout).records.map((row) => row.data);
    expect(`only the spans of 20 ms or more rows of Slow batches, got ${JSON.stringify(slowRows)}`, slowRows.map((one) => one.name).sort().join(' | ') === 'batch of 20 ms | batch of 300 ms' && slowRows.every((one) => one.ms >= 20));
    await laid(desk, 'Slow batches made, at 1280 wide');
    await desk.screenshot({ path: named('5d-slow-made-1280-light') });

    // ── At the most tables a signal may have, at a phone's width ───────
    await cli('api', 'PUT', '/api/otlp/shop', '--body', JSON.stringify({ tables_per_signal: 2 }));
    await phone.evaluate(() => (location.hash = '/pipelines/shop'));
    await phone.locator('.view:not([hidden]) .pipelines-page h1', { hasText: 'Shop pipelines' }).waitFor();
    const project = await openPart(phone, /^Telemetry$/);
    const listed = project.locator('.telemetry-tables-part');
    await listed.locator('li', { hasText: 'Checkout errors' }).waitFor();
    const lines = (await listed.locator('li').allInnerTexts()).map((one) => one.replace(/\s+/g, ' ').trim());
    expect(`the tables that fill from it, each with what it keeps, got ${lines.join(' | ')}`, lines.some((one) => one.startsWith('Checkout errors Spans · 3 filters · 30 days')) && lines.some((one) => one.startsWith('Spans Spans · 1 filter · 7 days')));
    // The project's own section says who may send, and that each table keeps its own (T7).
    // Read once what each signal may send is drawn: that part reads the project's setting on its own, after the rest,
    // and is drawn only once it has it (crowded: 2 of 16 read the section before it, and missed what it says of logs).
    await project.locator('.telemetry-setting .telemetry-levels').waitFor();
    const own = (await project.locator('.telemetry-settings').innerText()).replace(/\s+/g, ' ');
    expect(`the project's section narrowed to who may send, got ${own}`, own.includes("What each table keeps is set in that table's gear, at Telemetry") && !own.includes('A row not written for a week'));
    expect('how many tables a signal may fill said and changed here', (await project.locator('input[name="tables_per_signal"]').inputValue()) === '2');
    expect(`the logs kept as the tables ask, got ${own}`, own.includes('The least severe any logs table asks is what comes in'));
    await laid(phone, "the project's Telemetry at 390 wide, dark");
    await phone.screenshot({ path: named('6-project-390-dark'), fullPage: true });
    await listed.locator('.telemetry-table-new').tap();
    const full = phone.locator('.modal .telemetry-new');
    await full.waitFor();
    await full.locator('input[name="table-name"]').fill('More errors');
    const told = (await full.innerText()).replace(/\s+/g, ' ');
    expect(`New table from telemetry saying Spans has its most, got ${told}`, told.includes('2 tables fill from Spans already'));
    expect('Create closed', await full.getByRole('button', { name: 'Create', exact: true }).isDisabled());
    await laid(phone, 'New table from telemetry at its most, at 390 wide', '.modal');
    await phone.screenshot({ path: named('7-full-390-dark') });
    // Logs has room: chosen, it may be made.
    await full.locator('select[name="signal"]').selectOption('logs');
    expect('Create open for Logs', !(await full.getByRole('button', { name: 'Create', exact: true }).isDisabled()));
    expect(`no error on the page, and there were: ${problems.join('; ')}`, problems.length === 0);
  }
  console.log(`tabletelemetry: ${before ? 'before' : 'after'}, pictures are in ${out}`);
} catch (err) {
  failed = err;
  for (const [nth, page] of pages.entries()) await page.screenshot({ path: `${out}/tabletelemetry-failed-${nth}.png` }).catch(() => undefined);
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
