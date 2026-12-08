// A project's service keys in its Telemetry (card 1121, O7, `views/telemetrykeys.tsx`).
//
//   DAEMON=../target/debug/factory node scripts/servicekeys.mjs [out-dir]
//
// Shop's telemetry is switched on. Ada opens the details of Spans' row from its gear: Service keys says the project's
// key sends as any service and lists none. New service key… asks the service's name, refuses one a key cannot be made
// for, and Make shows the key once, in a box with Copy, with the lines its exporter is given saying OTEL_SERVICE_NAME.
// Done hides it, and the key is nowhere in the page; the service is listed, made just now by Ada, never used. A span sent
// with the key as checkout is taken, and the list says it was last used; one sent as payments is refused. Withdraw asks
// first, saying the project's key goes on; withdrawn, the list is empty and the next span is refused. The part is laid
// out with nothing over anything at a desk's width and a phone's, dark and light (`servicekeys-*-<width>-<scheme>.png`).
// The environment variables are those of walkthrough.mjs.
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
const own = `servicekeys-${process.pid}`;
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

/** A span of a server of `service`, said in OTLP's JSON. */
const span = (service, name) => ({
  resourceSpans: [
    {
      resource: { attributes: [{ key: 'service.name', value: { stringValue: service } }] },
      scopeSpans: [{ scope: { name: 'web' }, spans: [{ traceId: '0a'.repeat(16), spanId: '0b'.repeat(8), name, kind: 2, startTimeUnixNano: '1700000000000000000', endTimeUnixNano: '1700000000250000000' }] }],
    },
  ],
});
const send = (address, token, service, name) => fetch(address, { method: 'POST', headers: { 'content-type': 'application/json', authorization: `Bearer ${token}` }, body: JSON.stringify(span(service, name)) }).then((answer) => answer.status);

let failed = null;
let browser = null;
const pages = [];
try {
  await cli('register', '--email', 'ada@example.com', '--name', 'Ada', '--password', 'correct horse');
  await cli('project', 'create', 'Shop', '--without', 'board', '--without', 'docs');
  await cli('api', 'PUT', '/api/projects/shop/telemetry', '--body', '{"on": true}');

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

  /** The details of Spans' row, opened by the gear of its Actions, and their Service keys. */
  const keys = async (page) => {
    const list = await pipelines(page);
    await list.locator('tr[data-row="fill:Spans"]').getByRole('button', { name: 'Details, for Spans' }).click();
    const drawer = page.locator('.drawer[data-rest]');
    await drawer.getByText('Details of Spans').first().waitFor();
    const part = drawer.locator('.telemetry-services');
    await part.waitFor();
    return part;
  };
  /** A key made for `service` from the part: what it shows once. */
  const make = async (part, service) => {
    await part.getByRole('button', { name: 'New service key…', exact: true }).click();
    await part.locator('input[name="service"]').fill(service);
    await part.getByRole('button', { name: 'Make', exact: true }).click();
    await part.locator('.telemetry-service-token').waitFor();
    return (await part.locator('.telemetry-service-token').innerText()).trim();
  };
  const laid = async (page, what, within) => {
    const wrong = await pageCrowded(page, within);
    expect(`nothing over anything else ${what}: ${wrong.join('; ')}`, wrong.length === 0);
    const sideways = await page.evaluate(() => document.documentElement.scrollWidth - document.documentElement.clientWidth);
    expect(`nothing to scroll sideways ${what}, got ${sideways}px`, sideways <= 0);
  };
  const traces = `${url}/api/otlp/shop/v1/traces`;

  // ── None yet; a name a key cannot be made for is refused as it is typed ──
  const desk = await signedIn({ viewport: { width: 1280, height: 860 } }, 'dark');
  let part = await keys(desk);
  expect('it says the project key sends as any service', (await part.innerText()).includes('sends as any service'));
  expect('no service key listed', (await part.locator('.telemetry-service').count()) === 0);
  await part.getByRole('button', { name: 'New service key…', exact: true }).click();
  await part.locator('input[name="service"]').fill('unknown_service:java');
  await part.locator('.telemetry-wrong').waitFor();
  expect('Make held back for a name refused', await part.getByRole('button', { name: 'Make', exact: true }).isDisabled());
  await part.getByRole('button', { name: 'Cancel', exact: true }).click();

  // ── Made: shown once, with Copy and its exporter's lines ─────────────
  const token = await make(part, 'checkout');
  expect(`a key shown, got ${token}`, token.length > 10);
  const lines = await part.locator('.telemetry-service-lines').innerText();
  expect(`its lines saying its key and service, got ${lines}`, lines.includes(`Bearer%20${token}`) && lines.includes('OTEL_SERVICE_NAME=checkout'));
  await part.locator('.telemetry-copy-service-key').waitFor();
  await laid(desk, 'with its key shown', '.drawer');
  await desk.screenshot({ path: `${out}/servicekeys-1-shown-1280-dark.png` });
  await part.getByRole('button', { name: 'Done', exact: true }).click();
  await part.locator('.telemetry-service-token').waitFor({ state: 'detached' });
  expect('the key nowhere in the page once Done', !(await desk.content()).includes(token));
  const row = part.locator('.telemetry-service[data-service="checkout"]');
  await row.getByText('never used').waitFor();
  expect('who made it', (await row.innerText()).includes('by Ada'));

  // ── Sent as its service, taken and said used; as another, refused ────
  expect('a span sent as checkout taken', (await send(traces, token, 'checkout', 'GET /cart')) === 200);
  await row.getByText(/last used/).waitFor();
  expect('a span sent as payments refused', (await send(traces, token, 'payments', 'GET /pay')) === 403);
  await desk.screenshot({ path: `${out}/servicekeys-2-listed-1280-dark.png` });

  // ── Withdrawn alone, asked first ─────────────────────────────────────
  await row.getByRole('button', { name: 'Withdraw', exact: true }).click();
  const sure = row.locator('.telemetry-sure');
  expect('Withdraw asks first, saying the project key goes on', (await sure.innerText()).includes('The project’s key and every other service’s go on'));
  await desk.screenshot({ path: `${out}/servicekeys-3-sure-1280-dark.png` });
  await sure.getByRole('button', { name: 'Withdraw', exact: true }).click();
  await row.waitFor({ state: 'detached' });
  expect('the next span sent with it refused', (await send(traces, token, 'checkout', 'GET /later')) === 401);

  // ── Laid out at a desk's width and a phone's, dark and light ──────────
  const ways = [
    [{ viewport: { width: 1280, height: 860 } }, 1280, 'light'],
    [{ viewport: { width: 390, height: 844 }, isMobile: true, hasTouch: true, deviceScaleFactor: 2 }, 390, 'dark'],
    [{ viewport: { width: 390, height: 844 }, isMobile: true, hasTouch: true, deviceScaleFactor: 2 }, 390, 'light'],
  ];
  for (const [how, width, scheme] of ways) {
    const page = await signedIn(how, scheme);
    const mine = await keys(page);
    const service = `web-${width}-${scheme}`;
    await make(mine, service);
    await laid(page, `its key shown at ${width} wide, ${scheme}`, '.drawer');
    await page.screenshot({ path: `${out}/servicekeys-1-shown-${width}-${scheme}.png`, fullPage: true });
    await mine.getByRole('button', { name: 'Done', exact: true }).click();
    const listed = mine.locator(`.telemetry-service[data-service="${service}"]`);
    await listed.getByRole('button', { name: 'Withdraw', exact: true }).click();
    await laid(page, `asked at ${width} wide, ${scheme}`, '.drawer');
    await page.screenshot({ path: `${out}/servicekeys-3-sure-${width}-${scheme}.png`, fullPage: true });
    await listed.locator('.telemetry-sure').getByRole('button', { name: 'Withdraw', exact: true }).click();
    await listed.waitFor({ state: 'detached' });
  }

  if (problems.length) throw new Error(`errors in the page:\n${problems.join('\n')}`);
} catch (err) {
  failed = err;
  for (const [nth, page] of pages.entries()) await page.screenshot({ path: `${out}/servicekeys-failed-${nth}.png` }).catch(() => undefined);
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
