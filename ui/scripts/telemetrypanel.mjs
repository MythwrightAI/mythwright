// A project's Telemetry (card 951 O5, `views/telemetry.tsx`), set up in its Settings (card 1191): the gear of its Pipelines
// page opens Settings beside it, whose Telemetry opens in the list's place; the gear of the project's own page has a
// line that opens the same.
//
//   DAEMON=../target/debug/factory node scripts/telemetrypanel.mjs [out-dir]
//
// Ada opens Shop's Pipelines page at a desk's width: no Telemetry in its head, and the table's New never offers it.
// Settings lists Telemetry, Off, under Project settings; it opens with its switch, labelled Telemetry, off (card 1196:
// no Switch on nor Withdraw button), saying what switching on makes, and the switch turned on shows the key once, in a box with Copy, with the three addresses to send to and the lines an exporter is given, while
// Spans, Metrics and Logs come as rows of the table beside it. Done leaves only that a key is out. Loaded again, the
// key is nowhere in the page; the gear of Spans' row opens its details in the drawer, its contract and a link to
// Telemetry in Settings, which opens it there. A span sent with the key to the address shown becomes a row of Spans,
// which Telemetry's Spans opens. From the project's page, its gear's Telemetry opens the Pipelines page's Settings at
// Telemetry; its switch turned off asks first, saying the key stops working at once, the switch on until it is
// answered (Cancel leaves it on); switched off, the next span sent with it is refused, the rows stay Paused, the switch
// is off and New still offers no Telemetry. Each address and the exporter's lines break only after a slash, an `=` or a
// `%20` (card 1194). Telemetry on, its key shown, asked whether to switch off and switched off again, is laid out with nothing over anything at a desk's width and a phone's, dark and light
// (`telemetrypanel-*-<width>-<scheme>.png`). The environment variables are those of walkthrough.mjs.
//
// As the list of checks said it (docs/working/client-checks.md, moved here by card 1331):
// (card 951 O5, card 1100, card 1191, card 1194, card 1196) no Telemetry in Shop's Pipelines page's head, and the
// table's New never offering it (off, on, off again); its gear's Settings listing Telemetry, Off, under Project
// settings, which opens with its switch labelled Telemetry, off, and no Switch on nor Withdraw button, saying what
// switching on makes (the tables Spans, Metrics and Logs, each filled by a pipeline of its own, card 1206); the
// switch turned on showing the key once with Copy, the three addresses at the factory as the page reached it and the
// lines an exporter is given, while Spans, Metrics and Logs come as rows of the table beside; Done leaving only that
// a key is out; loaded again, no key in the page, the gear of Spans' row opening its details with its contract and
// Telemetry in Settings, which brings the panel at Telemetry as the drawer gives way; a span sent with the key to the
// address shown a row of Spans, which Telemetry's Spans opens; the gear of Shop's own page, Telemetry, opening the
// Pipelines page's Settings there; the switch turned off asking first, saying the key stops working at once, and
// staying on until answered (Cancel leaves it on); switched off, the next span refused, the rows Paused and the
// switch off; on, its key shown, asked and off again at 1280 and 390 wide, dark and light, nothing over anything else
// nor sideways; each address and the exporter's lines broken over lines only after a slash, an `=` or a `%20`, or
// inside the key, never inside a word, and none spilling out of its box (card 1194)
// (`telemetrypanel-*-<width>-<scheme>.png`). Card 1183: what the log level leaves out said off and on; the key kept
// in the environment `prod` with Keep it there (its secret `otel-exporter-headers` handed by its builder as
// `OTEL_EXPORTER_OTLP_HEADERS`, the address and protocol its variables, as `mw` lists them, the key nowhere in them);
// Spans called by its Name first, its Start a date.
import { execFile, spawn } from 'node:child_process';
import { mkdir, readdir, rm } from 'node:fs/promises';
import { homedir } from 'node:os';
import { join, resolve } from 'node:path';
import { promisify } from 'node:util';
import { chromium } from 'playwright-core';
import { pageCrowded } from './crowded.mjs';
import { endsWithThis } from './ends.mjs';
import { detailGroups, gearLine, openDetails, openPart, toolsOf } from './gear.mjs';
import { saysWhere } from './where.ts';

const run = promisify(execFile);
const out = resolve(process.argv[2] ?? 'shots');
const binary = resolve(process.env.DAEMON ?? '../target/debug/factory');
const repo = resolve('..');
const own = `telemetrypanel-${process.pid}`;
const data = join(out, `${own}-data`);
const home = join(out, `${own}-home`);

await mkdir(out, { recursive: true });
for (const dir of [data, home]) await rm(dir, { recursive: true, force: true });
await mkdir(home, { recursive: true });
const env = { ...process.env, HOME: home, XDG_CONFIG_HOME: join(home, 'config'), XDG_DATA_HOME: join(home, 'share') };
const daemon = spawn(binary, ['serve', '--workspace', 'off', '--data', data, '--listen', '127.0.0.1:0', '--adapter', 'builtin'], { cwd: repo, env, stdio: ['ignore', 'pipe', 'inherit'] });
endsWithThis(daemon);
const url = await saysWhere(daemon);
const cli = (...args) => run(binary, [...args, '--url', url], { cwd: repo, env });

/** A span of a server, said in OTLP's JSON. */
const span = (name) => ({
  resourceSpans: [
    {
      resource: { attributes: [{ key: 'service.name', value: { stringValue: 'shop' } }] },
      scopeSpans: [{ scope: { name: 'web' }, spans: [{ traceId: '0a'.repeat(16), spanId: '0b'.repeat(8), name, kind: 2, startTimeUnixNano: '1700000000000000000', endTimeUnixNano: '1700000000250000000' }] }],
    },
  ],
});
const send = (address, token, name) => fetch(address, { method: 'POST', headers: { 'content-type': 'application/json', authorization: `Bearer ${token}` }, body: JSON.stringify(span(name)) }).then((answer) => answer.status);

let failed = null;
let browser = null;
const pages = [];
try {
  await cli('register', '--email', 'ada@example.com', '--name', 'Ada', '--password', 'correct horse');
  await cli('project', 'create', 'Shop', '--without', 'board', '--without', 'docs');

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
  const pipelines = async (page) => {
    await page.evaluate(() => (location.hash = '/pipelines/shop'));
    const list = page.locator('.view:not([hidden]) .pipelines-page');
    await list.locator('h1', { hasText: 'Shop pipelines' }).waitFor();
    return list;
  };
  /** What the table's New offers, by the first line of each, and the menu left open. */
  const offered = async (page, list) => {
    await list.locator('.view-new').click();
    const menu = page.getByRole('menu', { name: 'New pipeline' });
    await menu.waitFor();
    return { menu, lines: (await menu.getByRole('menuitem').allInnerTexts()).map((one) => one.split('\n')[0].trim()) };
  };
  /** Telemetry in the Pipelines page's Settings: the gear of its head, then Telemetry in the list. */
  const telemetry = async (page) => {
    await openPart(page, /^Telemetry$/);
    const part = toolsOf(page).locator('.telemetry-settings');
    await part.waitFor();
    return part;
  };
  /** Telemetry's own switch at the head of the section (card 1196), and no button that switches it. */
  const switchOf = (part) => part.getByRole('switch', { name: 'Telemetry', exact: true });
  const buttonless = async (part, when) => {
    const buttons = await part.getByRole('button', { name: /^(Switch on|Withdraw)$/ }).count();
    expect(`no Switch on nor Withdraw ${when}, only the switch, got ${buttons}`, buttons === 0);
  };
  const switchOn = async (page) => {
    const part = await telemetry(page);
    const toggle = switchOf(part);
    expect('the switch off', !(await toggle.isChecked()));
    await buttonless(part, 'while it is off');
    await toggle.click();
    await part.locator('.telemetry-token').waitFor();
    expect('the switch on', await toggle.isChecked());
    return part;
  };
  /** Switched off by its switch: asked first, the switch on until it is answered, then off. */
  const switchOff = async (part) => {
    const toggle = switchOf(part);
    await toggle.click();
    const sure = part.locator('.telemetry-sure');
    await sure.waitFor();
    expect('the switch still on while it asks', await toggle.isChecked());
    return sure;
  };
  const switchedOff = async (part) => {
    await part.locator('.telemetry-sure').getByRole('button', { name: 'Switch off', exact: true }).click();
    await part.locator('.telemetry-sure').waitFor({ state: 'detached' });
    await part.locator('input[role="switch"]:not(:checked)').waitFor();
  };
  /** The details of Spans' row, opened by the gear of its Actions. */
  const details = async (page, list) => {
    await list.locator('tr[data-row="fill:Spans"]').getByRole('button', { name: 'Details, for Spans' }).click();
    // At rest, as it is laid out and pictured: not while it slides in.
    const drawer = page.locator('.drawer[data-rest]');
    await drawer.getByText('Details of Spans').first().waitFor();
    return drawer;
  };
  const noTelemetryNew = async (page, list, when) => {
    const { menu, lines } = await offered(page, list);
    expect(`New offering no Telemetry ${when}, got ${lines}`, !lines.some((one) => one.startsWith('Telemetry')));
    await page.keyboard.press('Escape');
    await menu.waitFor({ state: 'detached' });
  };
  /**
   * Where each address and the exporter's lines break over lines (card 1194: '.../v1/trace' stood over a lone 's'):
   * every break after a slash, or after the `=` or the `%20` of a line, never inside a word; a part wider than its box
   * scrolls within it. The key is no word, and may break anywhere, in its box and in its line.
   */
  const unbroken = async (page, what) => {
    const wrong = await page.locator('.telemetry-shown').evaluate((shown) => {
      const found = [];
      for (const box of shown.querySelectorAll('.telemetry-addresses code, .telemetry-lines')) {
        let top = null;
        let before = '';
        const walker = document.createTreeWalker(box, NodeFilter.SHOW_TEXT);
        for (let node = walker.nextNode(); node; node = walker.nextNode()) {
          for (let at = 0; at < node.data.length; at += 1) {
            const letter = node.data[at];
            if (letter === '\n') {
              top = null;
              continue;
            }
            const range = document.createRange();
            range.setStart(node, at);
            range.setEnd(node, at + 1);
            const rect = range.getClientRects()[0];
            if (!rect) continue;
            const between = '/='.includes(before.at(-1)) || before.endsWith('%20') || node.parentElement.closest('.telemetry-loose');
            if (top !== null && rect.top > top + 2 && !between) found.push(`${box.className || 'an address'}: '${before}' then '${letter}' on the next line`);
            top = rect.top;
            before = (before + letter).slice(-3);
          }
        }
        const style = getComputedStyle(box);
        if (box.scrollWidth > box.clientWidth + 1 && !['auto', 'scroll'].includes(style.overflowX)) found.push(`${box.className || 'an address'} spills out of its box`);
      }
      return found;
    });
    expect(`the key, the addresses and the lines broken only after a slash ${what}: ${wrong.join('; ')}`, wrong.length === 0);
  };
  const laid = async (page, what, within) => {
    const wrong = await pageCrowded(page, within);
    expect(`nothing over anything else ${what}: ${wrong.join('; ')}`, wrong.length === 0);
    const sideways = await page.evaluate(() => document.documentElement.scrollWidth - document.documentElement.clientWidth);
    expect(`nothing to scroll sideways ${what}, got ${sideways}px`, sideways <= 0);
  };

  // ── Off, then on from Settings › Telemetry: the key shown once ──────
  const desk = await signedIn({ viewport: { width: 1280, height: 860 } }, 'dark');
  let list = await pipelines(desk);
  expect('no Telemetry in the head', (await list.locator('.view-head .telemetry-open').count()) === 0);
  await noTelemetryNew(desk, list, 'while it is off');
  await openDetails(desk);
  const said = (await detailGroups(desk)).find((group) => group.heading === 'Project settings')?.lines ?? [];
  expect(`Telemetry, Off, under Project settings, got ${said}`, said.includes('Telemetry Off'));
  // An environment to keep the key in, made before telemetry is on (card 1183).
  await cli('project', 'environment', 'shop', 'prod', 'add');
  let part = await telemetry(desk);
  expect('what switching on makes said', (await part.innerText()).includes('Switching it on makes the tables Spans, Metrics and Logs, each filled by a pipeline of its own'));
  // That info logs are left out unless the level is lowered, said before it is on and once it is (card 1183).
  const levels = 'Logs are kept from warn up: trace, debug and info logs are left out as they come and never kept.';
  expect('the logs the level leaves out said while it is off', (await part.innerText()).includes(levels));
  await laid(desk, 'off', '.table-tools');
  await desk.screenshot({ path: `${out}/telemetrypanel-0-off-1280-dark.png` });
  part = await switchOn(desk);
  const token = (await part.locator('.telemetry-token').innerText()).trim();
  expect(`a key shown, got ${token}`, token.length > 10);
  const shown = await part.locator('.telemetry-addresses code').allInnerTexts();
  const traces = `${url}/api/otlp/shop/v1/traces`;
  expect(`the three addresses, got ${shown}`, shown.join(' ') === `${traces} ${url}/api/otlp/shop/v1/metrics ${url}/api/otlp/shop/v1/logs`);
  expect('the lines an exporter is given, saying the key', (await part.locator('.telemetry-lines').innerText()).includes(`Bearer%20${token}`));
  for (const name of ['Spans', 'Metrics', 'Logs']) await list.locator(`tr[data-row="fill:${name}"]`).waitFor();
  await part.locator('.telemetry-setting .telemetry-levels', { hasText: levels }).waitFor();
  await laid(desk, 'with its key shown', '.table-tools');
  await unbroken(desk, 'at 1280 wide');
  await desk.screenshot({ path: `${out}/telemetrypanel-1-key-1280-dark.png` });
  // The key kept in an environment, beside it, for the service its builder starts (card 1183): a secret its builder
  // hands as the exporter reads it, with the address and protocol as its variables; never shown again there either.
  await part.getByRole('button', { name: 'Keep it there', exact: true }).click();
  await part.locator('.telemetry-kept', { hasText: 'Kept in prod.' }).waitFor();
  await desk.screenshot({ path: `${out}/telemetrypanel-1-kept-1280-dark.png` });
  const secrets = (await cli('secret', 'list', '--project', 'shop', '--environment', 'prod')).stdout;
  expect(`the key kept as a secret its builder hands, got ${secrets}`, secrets.includes('otel-exporter-headers') && secrets.includes('by its builder as OTEL_EXPORTER_OTLP_HEADERS') && !secrets.includes(token));
  const prod = (await cli('project', 'environment', 'shop', 'prod')).stdout;
  expect(`the address beside it as a variable, got ${prod}`, prod.includes(`${url}/api/otlp/shop`) && prod.includes('http/protobuf'));
  await part.getByRole('button', { name: 'Done', exact: true }).click();
  await part.locator('.telemetry-key', { hasText: 'is out' }).waitFor();
  expect('no key shown once Done was pressed', (await desk.locator('.telemetry-token').count()) === 0);
  await noTelemetryNew(desk, list, 'once on');

  // ── Loaded again: the key nowhere; a row's details link to Settings › Telemetry ──
  await desk.reload();
  await desk.locator('.panes').waitFor();
  list = await pipelines(desk);
  const drawer = await details(desk, list);
  await drawer.locator('.pipeline-contract', { hasText: 'name = "Spans"' }).waitFor();
  expect('the key nowhere in the page', !(await desk.content()).includes(token));
  await desk.screenshot({ path: `${out}/telemetrypanel-2-details-1280-dark.png` });
  await drawer.getByRole('button', { name: /Telemetry in Settings/ }).click();
  // The panel comes at Telemetry, and the drawer gives way to it (one at a time, card 881).
  await desk.locator('.table-tools[data-rest]').waitFor();
  await desk.locator('.drawer').waitFor({ state: 'detached' });
  expect('the panel at Telemetry', (await toolsOf(desk).locator('.tools-title').innerText()).trim() === 'Telemetry');
  part = toolsOf(desk).locator('.telemetry-settings');
  await part.locator('.telemetry-key', { hasText: 'is out' }).waitFor();
  expect('no key shown once loaded again', (await desk.locator('.telemetry-token').count()) === 0);
  await desk.screenshot({ path: `${out}/telemetrypanel-2-out-1280-dark.png` });

  // ── A span sent where it says, with the key, is a row of Spans ────────
  expect('a span sent with the key taken', (await send(traces, token, 'GET /items')) === 200);
  await part.locator('.telemetry-tables').getByRole('button', { name: 'Open Spans', exact: true }).click();
  await desk.locator('.view:not([hidden]) table.grid tbody tr', { hasText: 'GET /items' }).first().waitFor();
  // A span is called by its name, the first column, never by its Error (card 1183).
  const heads = (await desk.locator('.view:not([hidden]) table.grid thead th').allInnerTexts()).map((head) => head.trim()).filter(Boolean);
  expect(`Spans called by its Name first, got ${heads}`, heads[0] === 'Name');
  // When it began is a date with its time, not milliseconds since 1970 (card 1183).
  const began = await desk.locator('.view:not([hidden]) table.grid tbody tr', { hasText: 'GET /items' }).first().innerText();
  expect(`its start a date, got ${began}`, began.includes('2023') && !began.includes('1700000000000'));
  await desk.screenshot({ path: `${out}/telemetrypanel-3-spans-1280-dark.png` });

  // ── From the project's own gear, then withdrawn: asked first, then the next span refused ──
  await desk.evaluate(() => (location.hash = '/project/shop'));
  await desk.locator('.view:not([hidden]) .view-head h1', { hasText: 'Shop' }).waitFor();
  await gearLine(desk, /^Telemetry/);
  list = desk.locator('.view:not([hidden]) .pipelines-page');
  await list.locator('h1', { hasText: 'Shop pipelines' }).waitFor();
  part = toolsOf(desk).locator('.telemetry-settings');
  await buttonless(part, 'while it is on');
  // Cancelled, it stays on; switched off again and answered, it is off.
  await (await switchOff(part)).getByRole('button', { name: 'Cancel', exact: true }).click();
  await part.locator('.telemetry-sure').waitFor({ state: 'detached' });
  expect('the switch still on once Cancel was pressed', await switchOf(part).isChecked());
  const sure = await switchOff(part);
  expect('switching off asks first, saying the key stops at once', (await sure.innerText()).includes('The key stops working at once'));
  await desk.screenshot({ path: `${out}/telemetrypanel-4-sure-1280-dark.png` });
  await switchedOff(part);
  expect('the next span sent with the key refused', (await send(traces, token, 'GET /later')) === 401);
  await list.locator('tr[data-row="fill:Spans"] td').filter({ hasText: /^Paused$/ }).first().waitFor();
  await noTelemetryNew(desk, list, 'once off again');

  // ── Laid out at a desk's width and a phone's, dark and light ──────────
  const ways = [
    [{ viewport: { width: 1280, height: 860 } }, 1280, 'light'],
    [{ viewport: { width: 390, height: 844 }, isMobile: true, hasTouch: true, deviceScaleFactor: 2 }, 390, 'dark'],
    [{ viewport: { width: 390, height: 844 }, isMobile: true, hasTouch: true, deviceScaleFactor: 2 }, 390, 'light'],
  ];
  for (const [how, width, scheme] of ways) {
    const page = await signedIn(how, scheme);
    await pipelines(page);
    const mine = await switchOn(page);
    await laid(page, `at ${width} wide, ${scheme}`, '.table-tools');
    await unbroken(page, `at ${width} wide, ${scheme}`);
    await page.screenshot({ path: `${out}/telemetrypanel-1-key-${width}-${scheme}.png`, fullPage: true });
    await mine.getByRole('button', { name: 'Done', exact: true }).click();
    await mine.locator('.telemetry-key', { hasText: 'is out' }).waitFor();
    await laid(page, `on at ${width} wide, ${scheme}`, '.table-tools');
    await page.screenshot({ path: `${out}/telemetrypanel-2-out-${width}-${scheme}.png`, fullPage: true });
    await switchOff(mine);
    await laid(page, `asked whether to switch off at ${width} wide, ${scheme}`, '.table-tools');
    await page.screenshot({ path: `${out}/telemetrypanel-4-sure-${width}-${scheme}.png`, fullPage: true });
    await switchedOff(mine);
    await laid(page, `switched off at ${width} wide, ${scheme}`, '.table-tools');
    await page.screenshot({ path: `${out}/telemetrypanel-5-off-${width}-${scheme}.png`, fullPage: true });
  }
  await desk.screenshot({ path: `${out}/telemetrypanel-5-off-1280-dark.png` });

  if (problems.length) throw new Error(`errors in the page:\n${problems.join('\n')}`);
} catch (err) {
  failed = err;
  for (const [nth, page] of pages.entries()) await page.screenshot({ path: `${out}/telemetrypanel-failed-${nth}.png` }).catch(() => undefined);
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
