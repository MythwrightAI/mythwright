// What a project captures of its telemetry (card 1120, O6; `views/telemetrycaptured.tsx`), in the details of its Spans
// row on the Pipelines page.
//
//   DAEMON=../target/debug/factory node scripts/capturedpanel.mjs [out-dir]
//
// Shop's telemetry is on; a log sent before capture is on is not kept, and the part says Nothing kept, with capture
// off and a warning that what is kept carries what an application sent. Ada switches it on for 3 days and saves; the
// daemon's setting says so. The next log is kept: the part says how much and since when, read again by what the
// stream says. Download Logs saves a file of one line, the request in OpenTelemetry's JSON with its body. Read again
// says, once the daemon has said it is done, that it read 1 request. Laid out with nothing over anything at a desk's
// width in light and a phone's in dark (`capturedpanel-*-<width>-<scheme>.png`). The environment variables are those
// of walkthrough.mjs.
import { execFile, spawn } from 'node:child_process';
import { mkdir, readdir, readFile, rm } from 'node:fs/promises';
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
const own = `capturedpanel-${process.pid}`;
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

/** A log record at ERROR, said in OTLP's JSON. */
const log = (body) => ({
  resourceLogs: [{ resource: { attributes: [{ key: 'service.name', value: { stringValue: 'shop' } }] }, scopeLogs: [{ scope: { name: 'app' }, logRecords: [{ timeUnixNano: String(Date.now()) + '000000', severityNumber: 17, body: { stringValue: body } }] }] }],
});
const send = (token, body) =>
  fetch(`${url}/api/otlp/shop/v1/logs`, { method: 'POST', headers: { 'content-type': 'application/json', authorization: `Bearer ${token}` }, body: JSON.stringify(log(body)) }).then((answer) => answer.status);

let failed = null;
let browser = null;
const pages = [];
try {
  await cli('register', '--email', 'ada@example.com', '--name', 'Ada', '--password', 'correct horse');
  await cli('project', 'create', 'Shop', '--without', 'board', '--without', 'docs');
  const on = JSON.parse((await cli('api', 'PUT', '/api/projects/shop/telemetry', '--body', '{"on":true}')).stdout);
  const token = on.token;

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
    const context = await browser.newContext({ ...how, colorScheme: scheme, acceptDownloads: true });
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
  /** The captured exports part of the details of Spans' row, at rest in the drawer. */
  const captured = async (page) => {
    await page.evaluate(() => (location.hash = '/pipelines/shop'));
    const list = page.locator('.view:not([hidden]) .pipelines-page');
    await list.locator('tr[data-row="fill:Spans"]').getByRole('button', { name: 'Details, for Spans' }).click();
    const drawer = page.locator('.drawer[data-rest]');
    await drawer.getByText('Details of Spans').first().waitFor();
    const part = drawer.locator('.telemetry-captured');
    await part.waitFor();
    await part.scrollIntoViewIfNeeded();
    return part;
  };
  const laid = async (page, what) => {
    const wrong = await pageCrowded(page, '.drawer');
    expect(`nothing over anything else ${what}: ${wrong.join('; ')}`, wrong.length === 0);
    const sideways = await page.evaluate(() => document.documentElement.scrollWidth - document.documentElement.clientWidth);
    expect(`nothing to scroll sideways ${what}, got ${sideways}px`, sideways <= 0);
  };
  const setting = async () => JSON.parse((await cli('api', 'GET', '/api/otlp/shop')).stdout);

  // ── Off: nothing kept, and why to keep it short ─────────────────────
  expect('a log sent before capture is on', (await send(token, 'before')) === 200);
  const desk = await signedIn({ viewport: { width: 1280, height: 860 } }, 'light');
  let part = await captured(desk);
  expect('capture off', !(await part.getByRole('checkbox', { name: 'Keep each request as it came' }).isChecked()));
  await part.locator('.telemetry-captured-held').filter({ hasText: 'Nothing kept.' }).waitFor();
  expect('the warning said where it is switched on', (await part.locator('.telemetry-captured-warning').innerText()).includes('carry what an application sent'));
  await laid(desk, 'off, at 1280 wide, light');
  await desk.screenshot({ path: `${out}/capturedpanel-1-off-1280-light.png` });

  // ── On, for 3 days: saved ───────────────────────────────────────────
  await part.getByRole('checkbox', { name: 'Keep each request as it came' }).check();
  await part.locator('input[name="capture-days"]').fill('3');
  await part.locator('.telemetry-capture-save').click();
  await part.locator('.telemetry-capture-save[disabled]').waitFor();
  const capture = (await setting()).setting.capture;
  expect(`the daemon's setting as saved, got ${JSON.stringify(capture)}`, capture.on === true && capture.days === 3);

  // ── A log kept; the part says so as it is laid ──────────────────────
  expect('a log sent once capture is on', (await send(token, 'disk full')) === 200);
  await part.locator('.telemetry-captured-held').filter({ hasText: /kept since .*3 days at most/ }).waitFor();
  expect('one file kept', (await setting()).captured.files === 1);
  await laid(desk, 'kept, at 1280 wide, light');
  await desk.screenshot({ path: `${out}/capturedpanel-2-kept-1280-light.png` });

  // ── Downloaded: a request a line ────────────────────────────────────
  const [download] = await Promise.all([desk.waitForEvent('download'), part.getByRole('link', { name: 'Download Logs' }).click()]);
  const file = await readFile(await download.path(), 'utf8');
  const lines = file.split('\n').filter(Boolean);
  expect(`one request downloaded, got ${lines.length}`, lines.length === 1);
  const request = JSON.parse(lines[0]);
  expect('the request as OpenTelemetry says it', request.resourceLogs[0].scopeLogs[0].logRecords[0].body.stringValue === 'disk full');
  expect(`named for the project and signal, got ${download.suggestedFilename()}`, download.suggestedFilename() === 'shop-logs.jsonl');

  // ── Read again: said once the daemon is done ────────────────────────
  await part.locator('.telemetry-read-again').click();
  await part.locator('.telemetry-reading').filter({ hasText: 'Read again: 1 request, said as 1 event.' }).waitFor();
  await desk.screenshot({ path: `${out}/capturedpanel-3-read-1280-light.png` });

  // ── A phone's width, dark ────────────────────────────────────────────
  const phone = await signedIn({ viewport: { width: 390, height: 844 }, isMobile: true, hasTouch: true, deviceScaleFactor: 2 }, 'dark');
  part = await captured(phone);
  await part.locator('.telemetry-captured-held').filter({ hasText: 'kept since' }).waitFor();
  await laid(phone, 'at 390 wide, dark');
  await phone.screenshot({ path: `${out}/capturedpanel-3-read-390-dark.png`, fullPage: true });

  if (problems.length) throw new Error(`errors in the page:\n${problems.join('\n')}`);
} catch (err) {
  failed = err;
  for (const [nth, page] of pages.entries()) await page.screenshot({ path: `${out}/capturedpanel-failed-${nth}.png` }).catch(() => undefined);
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
