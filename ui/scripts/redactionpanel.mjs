// What a project redacts of its telemetry (card 1122, O8; `views/telemetryredaction.tsx`), in the details of its Spans
// row on the Pipelines page.
//
//   DAEMON=../target/debug/factory node scripts/redactionpanel.mjs [out-dir]
//
// Shop's telemetry is on and its environment `prod` keeps the secret `stripe`. A log sent with that secret and an
// email is a row with both masked, and the details of Spans say Redaction: every pattern on, the project's own secrets
// always masked, and the last request of Logs masked 1 secret and 1 email, never what. Ada turns Emails off, keeps only
// `user.id` and hashes it, and saves; the daemon's setting says so. The next log keeps its email, still masks the
// secret, and the line of Logs says so as its row is laid, read again by what the stream says. Loaded again, the
// setting is as saved. Laid out with nothing over anything at a desk's width in light and a phone's in dark
// (`redactionpanel-*-<width>-<scheme>.png`). The environment variables are those of walkthrough.mjs.
import { execFile, spawn } from 'node:child_process';
import { mkdir, readdir, rm, writeFile } from 'node:fs/promises';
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
const own = `redactionpanel-${process.pid}`;
const data = join(out, `${own}-data`);
const home = join(out, `${own}-home`);
const SECRET = 'sk_live_PLANTED_51Hx9Q';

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
  await cli('project', 'environment', 'shop', 'prod', 'add');
  const file = join(home, 'stripe');
  await writeFile(file, SECRET);
  await cli('secret', 'set', 'stripe', '--file', file, '--project', 'shop', '--environment', 'prod');
  await rm(file);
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
  /** The redaction part of the details of Spans' row, at rest in the drawer. */
  const redaction = async (page) => {
    await page.evaluate(() => (location.hash = '/pipelines/shop'));
    const list = page.locator('.view:not([hidden]) .pipelines-page');
    await list.locator('tr[data-row="fill:Spans"]').getByRole('button', { name: 'Details, for Spans' }).click();
    const drawer = page.locator('.drawer[data-rest]');
    await drawer.getByText('Details of Spans').first().waitFor();
    const part = drawer.locator('.telemetry-redaction');
    await part.waitFor();
    await part.scrollIntoViewIfNeeded();
    return part;
  };
  const logsLine = (part) => part.locator('.telemetry-redacted [data-signal="logs"] dd');
  const laid = async (page, what) => {
    const wrong = await pageCrowded(page, '.drawer');
    expect(`nothing over anything else ${what}: ${wrong.join('; ')}`, wrong.length === 0);
    const sideways = await page.evaluate(() => document.documentElement.scrollWidth - document.documentElement.clientWidth);
    expect(`nothing to scroll sideways ${what}, got ${sideways}px`, sideways <= 0);
  };
  const rows = async () => JSON.parse((await cli('api', 'GET', '/api/collections/shop/logs/records')).stdout).records.map((one) => one.data.body);

  // ── A secret and an email sent, masked; the part says how many, never what ──
  expect('a log sent with the key taken', (await send(token, `charge with ${SECRET} for ada@example.com failed`)) === 200);
  const desk = await signedIn({ viewport: { width: 1280, height: 860 } }, 'light');
  let part = await redaction(desk);
  for (const one of ['Bearer tokens', 'Authorization and Cookie headers', 'Private keys', 'Card numbers', 'Emails']) {
    expect(`${one} on`, await part.getByRole('checkbox', { name: new RegExp(one) }).isChecked());
  }
  expect('the project’s own secrets always masked', (await part.innerText()).includes('always masked as'));
  await logsLine(part).filter({ hasText: 'masked 1 secret, 1 email' }).waitFor();
  expect('the counts say nothing of what was found', !(await desk.content()).includes(SECRET) && !(await part.innerText()).includes('ada@'));
  await laid(desk, 'at 1280 wide, light');
  await desk.screenshot({ path: `${out}/redactionpanel-1-on-1280-light.png` });

  // ── Emails off, only user.id kept and hashed: saved ─────────────────
  await part.getByRole('checkbox', { name: /Emails/ }).uncheck();
  await part.getByRole('checkbox', { name: 'Keep only the attribute keys named' }).check();
  await part.locator('textarea[name="allowed"]').fill('user.id');
  await part.locator('textarea[name="hashed"]').fill('user.id');
  await laid(desk, 'changed, at 1280 wide, light');
  await desk.screenshot({ path: `${out}/redactionpanel-2-changed-1280-light.png` });
  await part.locator('.telemetry-redaction-save').click();
  await part.locator('.telemetry-redaction-save[disabled]').waitFor();
  const kept = JSON.parse((await cli('api', 'GET', '/api/otlp/shop')).stdout).setting.redaction;
  expect(`the daemon's setting as saved, got ${JSON.stringify(kept)}`, kept.patterns.emails === false && kept.patterns.cards === true && JSON.stringify(kept.allowed) === '["user.id"]' && JSON.stringify(kept.hashed) === '["user.id"]');

  // ── The next log keeps its email, masks the secret, and the line follows ──
  expect('a second log taken', (await send(token, `retry with ${SECRET} for grace@example.com`)) === 200);
  await logsLine(part).filter({ hasText: /^masked 1 secret ·/ }).waitFor();
  const bodies = await rows();
  expect(`the rows masked as each was sent, got ${bodies}`, bodies.includes('charge with ‹secret› for ‹email› failed') && bodies.includes('retry with ‹secret› for grace@example.com'));

  // ── Loaded again: as saved ───────────────────────────────────────────
  await desk.reload();
  await desk.locator('.panes').waitFor();
  part = await redaction(desk);
  expect('Emails still off', !(await part.getByRole('checkbox', { name: /Emails/ }).isChecked()));
  expect('the keys kept as saved', (await part.locator('textarea[name="allowed"]').inputValue()) === 'user.id');
  expect('the keys hashed as saved', (await part.locator('textarea[name="hashed"]').inputValue()) === 'user.id');
  await desk.screenshot({ path: `${out}/redactionpanel-3-saved-1280-light.png` });

  // ── A phone's width, dark ────────────────────────────────────────────
  const phone = await signedIn({ viewport: { width: 390, height: 844 }, isMobile: true, hasTouch: true, deviceScaleFactor: 2 }, 'dark');
  await redaction(phone);
  await laid(phone, 'at 390 wide, dark');
  await phone.screenshot({ path: `${out}/redactionpanel-3-saved-390-dark.png`, fullPage: true });

  if (problems.length) throw new Error(`errors in the page:\n${problems.join('\n')}`);
} catch (err) {
  failed = err;
  for (const [nth, page] of pages.entries()) await page.screenshot({ path: `${out}/redactionpanel-failed-${nth}.png` }).catch(() => undefined);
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
