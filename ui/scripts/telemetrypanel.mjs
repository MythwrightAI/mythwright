// A project's Telemetry (card 951 O5, `views/telemetry.tsx`), as rows of its Pipelines page (card 1100).
//
//   DAEMON=../target/debug/factory node scripts/telemetrypanel.mjs [out-dir]
//
// Ada opens Shop's Pipelines page at a desk's width: no Telemetry in its head, and the table's New offers Telemetry….
// Its dialog switches it on and shows the key once, in a box with Copy, with the three addresses to send to and the
// lines an exporter is given. Spans, Metrics and Logs are rows of the table, and New offers Telemetry no more. Loaded
// again, the gear of Spans' row opens its details in the drawer: no key, only that one is out, with its settings and
// contract. A span sent with the key to the address shown becomes a row of Spans, which the details' Spans opens.
// Withdraw there asks first, saying the key stops working at once; switched off, the next span sent with it is
// refused, the rows stay Paused and New offers Telemetry again. The dialog and the details, switched on and off again,
// are laid out with nothing over anything at a desk's width and a phone's, dark and light
// (`telemetrypanel-*-<width>-<scheme>.png`). The environment variables are those of walkthrough.mjs.
import { execFile, spawn } from 'node:child_process';
import { mkdir, readdir, rm } from 'node:fs/promises';
import { homedir } from 'node:os';
import { join, resolve } from 'node:path';
import { promisify } from 'node:util';
import { chromium } from 'playwright-core';
import { pageCrowded } from './crowded.mjs';
import { endsWithThis } from './ends.mjs';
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
  const switchOn = async (page, list) => {
    const { menu } = await offered(page, list);
    await menu.getByRole('menuitem', { name: /^Telemetry…/ }).click();
    await dialog(page).getByRole('button', { name: 'Switch on', exact: true }).click();
    await dialog(page).locator('.telemetry-token').waitFor();
  };
  /** The details of Spans' row, opened by the gear of its Actions. */
  const details = async (page, list) => {
    await list.locator('tr[data-row="fill:Spans"]').getByRole('button', { name: 'Details, for Spans' }).click();
    // At rest, as it is laid out and pictured: not while it slides in.
    const drawer = page.locator('.drawer[data-rest]');
    await drawer.getByText('Details of Spans').first().waitFor();
    return drawer.locator('.telemetry-said');
  };
  const dialog = (page) => page.locator('.scrim .modal.telemetry-dialog');
  const laid = async (page, what, within) => {
    const wrong = await pageCrowded(page, within);
    expect(`nothing over anything else ${what}: ${wrong.join('; ')}`, wrong.length === 0);
    const sideways = await page.evaluate(() => document.documentElement.scrollWidth - document.documentElement.clientWidth);
    expect(`nothing to scroll sideways ${what}, got ${sideways}px`, sideways <= 0);
  };

  // ── Off, then on from the table's New: the key shown once ───────────
  const desk = await signedIn({ viewport: { width: 1280, height: 860 } }, 'dark');
  let list = await pipelines(desk);
  expect('no Telemetry in the head', (await list.locator('.view-head .telemetry-open').count()) === 0);
  let { menu, lines } = await offered(desk, list);
  expect(`New offering Telemetry…, got ${lines}`, lines.includes('Telemetry…'));
  await desk.keyboard.press('Escape');
  await menu.waitFor({ state: 'detached' });
  await switchOn(desk, list);
  const token = (await dialog(desk).locator('.telemetry-token').innerText()).trim();
  expect(`a key shown, got ${token}`, token.length > 10);
  const shown = await dialog(desk).locator('.telemetry-addresses code').allInnerTexts();
  const traces = `${url}/api/otlp/shop/v1/traces`;
  expect(`the three addresses, got ${shown}`, shown.join(' ') === `${traces} ${url}/api/otlp/shop/v1/metrics ${url}/api/otlp/shop/v1/logs`);
  expect('the lines an exporter is given, saying the key', (await dialog(desk).locator('.telemetry-lines').innerText()).includes(`Bearer%20${token}`));
  await laid(desk, 'with its key shown', '.telemetry-dialog');
  await desk.screenshot({ path: `${out}/telemetrypanel-1-key-1280-dark.png` });
  await dialog(desk).getByRole('button', { name: 'Done', exact: true }).click();
  await dialog(desk).waitFor({ state: 'detached' });
  for (const name of ['Spans', 'Metrics', 'Logs']) await list.locator(`tr[data-row="fill:${name}"]`).waitFor();
  ({ menu, lines } = await offered(desk, list));
  expect(`New offering Telemetry no more once on, got ${lines}`, !lines.includes('Telemetry…'));
  await desk.keyboard.press('Escape');
  await menu.waitFor({ state: 'detached' });

  // ── Loaded again: the details of a row, no key ──────────────────────
  await desk.reload();
  await desk.locator('.panes').waitFor();
  list = await pipelines(desk);
  let part = await details(desk, list);
  await part.locator('.telemetry-key', { hasText: 'is out' }).waitFor();
  await desk.locator('.drawer .pipeline-contract', { hasText: 'name = "Spans"' }).waitFor();
  expect('no key shown once the dialog was closed', (await desk.locator('.telemetry-token').count()) === 0);
  expect('the key nowhere in the page', !(await desk.content()).includes(token));
  await desk.screenshot({ path: `${out}/telemetrypanel-2-out-1280-dark.png` });

  // ── A span sent where it says, with the key, is a row of Spans ────────
  expect('a span sent with the key taken', (await send(traces, token, 'GET /items')) === 200);
  await part.locator('.telemetry-tables').getByRole('button', { name: 'Spans', exact: true }).click();
  await desk.locator('.view:not([hidden]) table.grid tbody tr', { hasText: 'GET /items' }).first().waitFor();
  await desk.screenshot({ path: `${out}/telemetrypanel-3-spans-1280-dark.png` });

  // ── Withdrawn from the details: asked first, then the next span refused ──
  list = await pipelines(desk);
  part = await details(desk, list);
  await part.getByRole('button', { name: 'Withdraw', exact: true }).click();
  const sure = part.locator('.telemetry-sure');
  expect('Withdraw asks first, saying the key stops at once', (await sure.innerText()).includes('The key stops working at once'));
  await desk.screenshot({ path: `${out}/telemetrypanel-4-sure-1280-dark.png` });
  await sure.getByRole('button', { name: 'Switch off', exact: true }).click();
  await part.locator('.telemetry-key', { hasText: 'Telemetry is off' }).waitFor();
  expect('the next span sent with the key refused', (await send(traces, token, 'GET /later')) === 401);
  await list.locator('tr[data-row="fill:Spans"] td').filter({ hasText: /^Paused$/ }).first().waitFor();
  ({ menu, lines } = await offered(desk, list));
  expect(`New offering Telemetry again once off, got ${lines}`, lines.includes('Telemetry…'));
  await desk.keyboard.press('Escape');

  // ── Laid out at a desk's width and a phone's, dark and light ──────────
  const ways = [
    [{ viewport: { width: 1280, height: 860 } }, 1280, 'light'],
    [{ viewport: { width: 390, height: 844 }, isMobile: true, hasTouch: true, deviceScaleFactor: 2 }, 390, 'dark'],
    [{ viewport: { width: 390, height: 844 }, isMobile: true, hasTouch: true, deviceScaleFactor: 2 }, 390, 'light'],
  ];
  for (const [how, width, scheme] of ways) {
    const page = await signedIn(how, scheme);
    const here = await pipelines(page);
    await switchOn(page, here);
    await laid(page, `at ${width} wide, ${scheme}`, '.telemetry-dialog');
    await page.screenshot({ path: `${out}/telemetrypanel-1-key-${width}-${scheme}.png`, fullPage: true });
    await dialog(page).getByRole('button', { name: 'Done', exact: true }).click();
    await dialog(page).waitFor({ state: 'detached' });
    const mine = await details(page, here);
    await mine.locator('.telemetry-key', { hasText: 'is out' }).waitFor();
    await laid(page, `its details at ${width} wide, ${scheme}`, '.drawer');
    await page.screenshot({ path: `${out}/telemetrypanel-2-out-${width}-${scheme}.png`, fullPage: true });
    await mine.getByRole('button', { name: 'Withdraw', exact: true }).click();
    await mine.locator('.telemetry-sure').getByRole('button', { name: 'Switch off', exact: true }).click();
    await mine.locator('.telemetry-key', { hasText: 'Telemetry is off' }).waitFor();
    await laid(page, `switched off at ${width} wide, ${scheme}`, '.drawer');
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
