// Trying a route of the factory's own API from the page: the API page
// (Factory, in Resources; `views/apipage.tsx`) and Try in the drawer
// (`views/tryroute.tsx`, over `src/tryroute.ts` and `src/trysent.ts`).
//
//   DAEMON=../target/debug/factory node scripts/tryroute.mjs [out-dir]
//
// Ada opens the API page from its line under Factory, which lists every
// route by area, and narrows it to `GET /api/meta` by its box. Try opens
// it in the drawer; sent, the answer says 200 OK with how long it took and
// how large it was, and its body is drawn folded, what is deep in it
// folded until it is unfolded. The stream of events, tried, ends at its
// first frame and says so. She pastes the token of a key that holds
// only `board:read`, which the page then offers to send as and never
// shows, and tries moving a card (`PATCH /api/board/items/{id}`, its `{id}`
// and body filled from the guide's worked example): it is refused, and
// the panel says the key does not hold `board:write` beside the API's own
// sentence. Copied as the guide writes a request out (with the program
// it sends with, as the daemon says it), the token is `$TOKEN` and never the key's;
// copied as the command line, it is `mw api …`. What was sent is kept on the
// page, newest first, and the first is opened again into Try from there.
// And the guide's table of every route, read as a page in a library, has
// Try at the end of each row, which opens that route. Pictures are taken of
// each. The environment variables are those of walkthrough.mjs.
import { execFile, spawn } from 'node:child_process';
import { mkdir, readdir, rm } from 'node:fs/promises';
import { homedir } from 'node:os';
import { join, resolve } from 'node:path';
import { promisify } from 'node:util';
import { chromium } from 'playwright-core';
import { drawerAtRest } from './drawer.mjs';
import { endsWithThis } from './ends.mjs';
import { unfoldAll } from './folded.mjs';
import { saysWhere } from './where.ts';

const run = promisify(execFile);
const out = resolve(process.argv[2] ?? 'shots');
const binary = resolve(process.env.DAEMON ?? '../target/debug/factory');
const repo = resolve('..');
const data = join(out, 'tryroute-data');
const home = join(out, 'tryroute-home');

await mkdir(out, { recursive: true });
for (const dir of [data, home]) await rm(dir, { recursive: true, force: true });
await mkdir(home, { recursive: true });
// The daemon and the command line are given a home of their own, so that
// nothing here reads or writes what a factory already on this machine keeps.
const env = { ...process.env, HOME: home, XDG_CONFIG_HOME: join(home, 'config'), XDG_DATA_HOME: join(home, 'share') };
const daemon = spawn(binary, ['serve', '--workspace', 'off', '--data', data, '--listen', '127.0.0.1:0', '--adapter', 'builtin'], { cwd: repo, env, stdio: ['ignore', 'pipe', 'inherit'] });
endsWithThis(daemon);
const url = await saysWhere(daemon);
const cli = (...args) => run(binary, [...args, '--url', url], { cwd: repo, env });

let failed = null;
let lastPage = null;
try {
  await cli('register', '--email', 'ada@example.com', '--name', 'Ada', '--password', 'correct horse');
  await cli('project', 'create', 'shop');
  await cli('board', 'add', 'shop', 'Write a README for the shop');
  // A key that may read the board and do nothing else: its token is printed once, here.
  const token = (await cli('key', 'reader', '--scope', 'board:read')).stdout.split('\n')[0].trim();
  if (!token.startsWith('key_')) throw new Error(`expected a key's token, got ${token}`);
  // The guide's table of every route, as a document of the project's library.
  await cli('file', 'write', 'shop', 'docs/routes.md', '--from', join(repo, 'docs/api/routes.md'));

  const cache = `${homedir()}/.cache/ms-playwright`;
  const shells = (await readdir(cache)).filter((entry) => entry.startsWith('chromium_headless_shell')).sort();
  const browser = await chromium.launch({
    executablePath: process.env.BROWSER ?? `${cache}/${shells.at(-1)}/chrome-headless-shell-linux64/chrome-headless-shell`,
    args: (process.env.BROWSER_FLAGS ?? '').split(' ').filter(Boolean),
    env: process.env.BROWSER_LIBS ? { ...process.env, LD_LIBRARY_PATH: process.env.BROWSER_LIBS } : process.env,
  });
  const problems = [];
  const expect = (what, ok) => {
    if (!ok) throw new Error(`expected ${what}`);
  };
  const context = await browser.newContext({ viewport: { width: 1280, height: 860 }, colorScheme: process.env.SCHEME ?? 'dark' });
  await context.grantPermissions(['clipboard-read', 'clipboard-write'], { origin: url });
  const page = await context.newPage();
  lastPage = page;
  page.on('pageerror', (err) => problems.push(err.message));
  // Every request the page sends goes to its own origin.
  const elsewhere = [];
  page.on('request', (request) => {
    if (!request.url().startsWith(url) && !request.url().startsWith('data:') && !request.url().startsWith('about:')) elsewhere.push(request.url());
  });
  await page.goto(url);
  await page.getByLabel('Email').fill('ada@example.com');
  await page.getByLabel('Password').fill('correct horse');
  await page.getByRole('button', { name: 'Sign in', exact: true }).last().click();
  await page.locator('.rail').waitFor({ state: 'attached' });
  const clipboard = () => page.evaluate(() => navigator.clipboard.readText());

  // The API page, from its line under Factory: every route, by area.
  const button = page.getByRole('button', { name: 'Resources', exact: true });
  if ((await button.getAttribute('aria-pressed')) !== 'true') await button.click();
  await unfoldAll(page);
  await page.locator('.nav').getByText('API', { exact: true }).click();
  await page.getByRole('heading', { name: 'API', level: 1 }).waitFor();
  const rows = page.locator('.api-route');
  await rows.first().waitFor();
  const all = await rows.count();
  expect(`every route listed, got ${all}`, all > 300);
  expect('the areas as the guide has them', (await page.locator('.api-area h2').first().innerText()) === 'Signing in, and who is asking');
  await page.screenshot({ path: `${out}/tryroute-1-page.png` });

  // Narrowed by its box to one route, and tried.
  const find = page.getByRole('searchbox', { name: 'Find a route' });
  await find.fill('GET /api/meta');
  await page.locator('.api-route[data-route="GET /api/meta"]').waitFor();
  expect(`only that route left, got ${await rows.count()}`, (await rows.count()) === 1);
  await page.getByRole('button', { name: 'Try GET /api/meta', exact: true }).click();
  const drawer = drawerAtRest(page);
  await drawer.waitFor();
  expect('the drawer to be titled by the route', (await drawer.innerText()).includes('Try GET /api/meta'));
  expect('no address to type: the path is the only place it goes', (await drawer.locator('input[type="url"], input[name="url"]').count()) === 0);
  await drawer.getByRole('button', { name: 'Send', exact: true }).click();
  const status = drawer.locator('.try-status');
  await status.waitFor();
  expect(`200 OK, got ${await status.innerText()}`, (await status.innerText()) === '200 OK');
  const line = await drawer.locator('.try-answer .try-line').innerText();
  expect(`how long it took and how large it was, got ${line}`, / ms/.test(line) && /\d+(\.\d+)? (B|kB|MB)/.test(line));
  // Folded: the answer is a tree, open at its top and folded deeper down.
  const fold = drawer.locator('.json-fold');
  await fold.waitFor();
  const folded = fold.locator('button.json-turn[aria-expanded="false"]');
  expect('something deep in the answer folded', (await folded.count()) > 0);
  expect('its top open', (await fold.locator('button.json-turn').first().getAttribute('aria-expanded')) === 'true');
  const before = await fold.locator('.json-line').count();
  await folded.first().click();
  expect('a fold opened to show what is in it', (await fold.locator('.json-line').count()) > before);
  await drawer.getByRole('tab', { name: 'Headers', exact: false }).click();
  expect('the headers shown', (await drawer.locator('.try-headers th', { hasText: 'content-type' }).count()) === 1);
  await drawer.getByRole('tab', { name: 'Body', exact: true }).click();
  await page.screenshot({ path: `${out}/tryroute-2-meta.png` });

  // A stream that stays open is tried to its first frame, and closed.
  await find.fill('GET /api/events');
  await page.getByRole('button', { name: 'Try GET /api/events', exact: true }).click();
  await page.waitForFunction(() => document.querySelector('.drawer[data-rest]')?.textContent?.includes('Try GET /api/events'));
  await drawer.getByRole('button', { name: 'Send', exact: true }).click();
  await drawer.locator('.try-note', { hasText: 'A stream, which stays open' }).waitFor();
  expect(`the stream's first frame, got ${await status.innerText()}`, (await status.innerText()) === '200 OK');
  await find.fill('GET /api/meta');

  // A key's token pasted: offered to send as, and never shown.
  await drawer.getByLabel("A key's token").fill(token);
  await drawer.getByRole('button', { name: 'Use this key', exact: true }).click();
  const sentAs = drawer.getByRole('combobox', { name: 'Sent as' });
  await page.waitForFunction(() => document.querySelector('select[aria-label="Sent as"]')?.selectedOptions[0]?.textContent?.includes('reader'));
  expect('the token gone from the field', (await drawer.getByLabel("A key's token").inputValue()) === '');
  expect('the token nowhere on the page', !(await page.content()).includes(token));
  expect('the key offered by its name and what it holds', (await sentAs.locator('option').allInnerTexts()).some((one) => one.includes('reader') && one.includes('board:read')));

  // A board write, as that key: refused by scope, said as such and as the API says it.
  await find.fill('patch board items');
  await page.getByRole('button', { name: 'Try PATCH /api/board/items/{id}', exact: true }).click();
  await page.waitForFunction(() => document.querySelector('.drawer[data-rest]')?.textContent?.includes('Try PATCH /api/board/items/{id}'));
  const id = drawer.locator('.try-field', { hasText: '{id}' }).locator('input');
  expect(`{id} filled from the guide's example, got ${await id.inputValue()}`, (await id.inputValue()) === 'shop-1');
  expect('the body begun from the example', JSON.parse(await drawer.getByLabel('Body', { exact: true }).inputValue()).status === 'ready');
  expect('still sent as the key', (await sentAs.inputValue()) !== 'you');
  // A body that is no JSON is said so, and nothing is sent.
  await drawer.getByLabel('Body', { exact: true }).fill('{"status": ');
  await drawer.locator('.try-wrong', { hasText: 'The body is not JSON' }).first().waitFor();
  await drawer.getByLabel('Body', { exact: true }).fill('{"status": "ready"}');
  // A query parameter, added and taken away again.
  await drawer.getByRole('button', { name: '+ Add a parameter', exact: true }).click();
  await drawer.getByLabel("Parameter's name").fill('note');
  await drawer.getByLabel("Parameter's value").fill('a b');
  expect('the query written in the path', (await drawer.locator('.try-path').innerText()) === '/api/board/items/shop-1?note=a%20b');
  await drawer.getByRole('button', { name: 'Remove note', exact: true }).click();
  expect('the query gone again', (await drawer.locator('.try-path').innerText()) === '/api/board/items/shop-1');
  await drawer.getByRole('button', { name: 'Send', exact: true }).click();
  await drawer.locator('.try-status', { hasText: '403' }).waitFor();
  expect(`403 Forbidden, got ${await status.innerText()}`, (await status.innerText()) === '403 Forbidden');
  const refused = await drawer.locator('.try-refused').innerText();
  expect(`the refusal by scope, got ${refused}`, refused === 'Refused by scope: the key reader does not hold board:write.');
  const sentence = await drawer.locator('.try-error').innerText();
  expect(`the API's own sentence, got ${sentence}`, sentence.startsWith('denied') && sentence.includes('board:write'));
  const card = JSON.parse((await cli('record', 'show', 'shop-1', '--json')).stdout);
  expect('the card not moved', JSON.stringify(card).includes('"backlog"'));
  await page.screenshot({ path: `${out}/tryroute-3-refused.png` });

  // Copied as the guide writes a request out: the token as $TOKEN, never the key's; and as the command line.
  const { sender } = JSON.parse((await cli('api', 'GET', '/api/routes')).stdout);
  await drawer.getByRole('button', { name: `Copy as ${sender}`, exact: true }).click();
  await page.locator('.toast', { hasText: `Copied as ${sender}.` }).waitFor();
  const copied = await clipboard();
  const written = `${sender} -s -X PATCH -H "Authorization: Bearer $TOKEN" -H 'Content-Type: application/json' -d '{"status":"ready"}' "$URL/api/board/items/shop-1"`;
  expect(`it written with $TOKEN, got ${copied}`, copied === written);
  expect('no token in it', !copied.includes(token));
  await drawer.getByRole('button', { name: /^Copy as mw/ }).click();
  await page.locator('.toast', { hasText: 'Copied as mw api.' }).waitFor();
  expect(`the command line's, got ${await clipboard()}`, (await clipboard()) === `mw api PATCH /api/board/items/shop-1 --body '{"status":"ready"}'`);

  // What was sent, newest first, the first opened again into Try.
  const history = drawer.locator('.try-history .try-again');
  expect(`all three kept, got ${await history.count()}`, (await history.count()) === 3);
  expect('the newest first', (await history.first().innerText()).includes('PATCH'));
  await page.screenshot({ path: `${out}/tryroute-4-history.png` });
  await history.nth(2).click();
  await page.waitForFunction(() => document.querySelector('.drawer[data-rest]')?.textContent?.includes('Try GET /api/meta'));
  expect('opened again as it was sent', (await drawer.locator('.try-path').innerText()) === '/api/meta');
  expect('the API page keeps it too', (await page.locator('.api-page .try-history .try-again').count()) === 3);
  await page.screenshot({ path: `${out}/tryroute-5-again.png` });
  await page.keyboard.press('Escape');
  await page.locator('.drawer').waitFor({ state: 'detached' });

  // The guide's table of every route, read as a page in the library: Try at the end of each row.
  await page.goto(`${url}/shop/docs/routes.md`);
  // Seen as the page it would be published as: a line of Details in the gear's drawer (a library's document is a page, card 735).
  await page.locator('.topic-page[data-file="docs/routes.md"] .topic-drawer-open').click();
  await page.locator('.drawer[data-rest]').getByRole('button', { name: 'Preview as published', exact: true }).click();
  await page.locator('.drawer[data-rest]').getByRole('button', { name: 'Close', exact: true }).click();
  await page.locator('.drawer').waitFor({ state: 'detached' });
  const frame = page.frameLocator('iframe.page-frame');
  const tries = frame.locator('button.try-route');
  await tries.first().waitFor();
  expect(`a Try on each route's row, got ${await tries.count()}`, (await tries.count()) > 300);
  await tries.first().scrollIntoViewIfNeeded();
  await page.screenshot({ path: `${out}/tryroute-6-library.png` });
  await frame.getByRole('button', { name: 'Try GET /api/me', exact: true }).click();
  await page.waitForFunction(() => document.querySelector('.drawer[data-rest]')?.textContent?.includes('Try GET /api/me'));
  await drawer.getByRole('button', { name: 'Send', exact: true }).click();
  await drawer.locator('.try-status', { hasText: '200 OK' }).waitFor();
  await page.screenshot({ path: `${out}/tryroute-7-from-page.png` });

  expect(`nothing asked of anywhere but the factory, got ${elsewhere.join(', ')}`, elsewhere.length === 0);
  expect(`no error on the page, got ${problems.join('; ')}`, problems.length === 0);
  await browser.close();
} catch (err) {
  failed = err;
  await lastPage?.screenshot({ path: `${out}/tryroute-failed.png` }).catch(() => {});
} finally {
  daemon.kill('SIGTERM');
  await new Promise((gone) => daemon.on('exit', gone));
  for (const dir of [data, home]) await rm(dir, { recursive: true, force: true });
}
if (failed) {
  console.error(failed);
  process.exit(1);
}
console.log(`tryroute: the API page, Try, a refusal by scope, copies and history, pictures in ${out}`);
