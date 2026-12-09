// A page's address: its title's words and its number (card 1236).
//
//   DAEMON=../target/debug/factory node scripts/pageaddress.mjs [out-dir]
//
// Ada owns the factory and makes from a terminal a page called "Card 1225:
// a film studio package (spec)", a wiki, Handbook, with Rolling back under
// it, and a page called "Release 2026-12". The page is opened by the
// address it had before, its title whole, and the bar then says its words
// and number (`/page/card-1225-a-film-studio-package-spec-<n>`), with no
// step of the browser's history for it; Copy link at its head copies the
// same, and so does `mw resource page:<id>`. Renamed in place, the bar
// follows the new title; the link copied before it was renamed opens the
// page still, and the bar is then said as it is now. Its number alone
// opens it. A page of a wiki opened by its wiki's title and its own is said
// by the same flat form, and the title that ends in digits opens by its
// title. At a phone's width the bar says the same. A picture of what the
// bar says is drawn over the page for each (`pageaddress-*-bar-*.png`),
// since a headless browser has no bar of its own. The environment
// variables are those of walkthrough.mjs, and `UI` serves a client built
// elsewhere (to run this check against the client before it).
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
const data = join(out, 'pageaddress-data');
const home = join(out, 'pageaddress-home');

await mkdir(out, { recursive: true });
for (const dir of [data, home]) await rm(dir, { recursive: true, force: true });
await mkdir(home, { recursive: true });
const env = { ...process.env, HOME: home, XDG_CONFIG_HOME: join(home, 'config'), XDG_DATA_HOME: join(home, 'share') };
const daemon = spawn(binary, ['serve', '--workspace', 'off', '--data', data, '--listen', '127.0.0.1:0', '--adapter', 'builtin', ...(process.env.UI ? ['--ui', resolve(process.env.UI)] : [])], {
  cwd: repo,
  env,
  stdio: ['ignore', 'pipe', 'inherit'],
});
endsWithThis(daemon);
const url = await saysWhere(daemon);
const cli = (...args) => run(binary, [...args, '--url', url], { cwd: repo, env });
const made = async (title, ...more) => JSON.parse((await cli('page', 'make', title, ...more, '--json')).stdout).id;
const number = (id) => id.replace('@-topics-', '');

let failed = null;
try {
  await cli('register', '--email', 'ada@example.com', '--name', 'Ada', '--password', 'correct horse');
  const TITLE = 'Card 1225: a film studio package (spec)';
  const spec = await made(TITLE, '--body', 'What a film studio package holds.');
  const handbook = await made('Handbook');
  const back = await made('Rolling back', '--under', handbook);
  const release = await made('Release 2026-12');
  const words = `card-1225-a-film-studio-package-spec-${number(spec)}`;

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
  const signedIn = async (to, how) => {
    const context = await browser.newContext({ ...how, colorScheme: scheme, permissions: ['clipboard-read', 'clipboard-write'] });
    const page = await context.newPage();
    page.on('pageerror', (err) => problems.push(err.message));
    await page.goto(to);
    await page.getByLabel('Email').fill('ada@example.com');
    await page.getByLabel('Password').fill('correct horse');
    await page.getByRole('button', { name: 'Sign in', exact: true }).last().click();
    return page;
  };
  const shown = async (locator, what) => {
    await locator.waitFor({ timeout: 10000 }).catch(() => {
      throw new Error(`expected ${what}`);
    });
  };
  /** The page `id` showing, called `title`. */
  const opened = async (on, id, title, what) => {
    const where = on.locator(`.topic-page[data-topic="${id}"]`);
    await shown(where.locator('.topic-top .topic-page-title', { hasText: title }), `${what}: the page called ${title}`);
    return where;
  };
  /** Whether the bar comes to say `path`: told by the page, never by waiting longer than it takes. */
  const comesTo = (on, path) =>
    on.waitForFunction((said) => location.pathname === said, path, { timeout: 10000 }).then(
      () => true,
      () => false,
    );
  /** What the bar says, drawn over the top of the page as a browser's bar is, and pictured at the page's width. */
  const barShot = async (on, name) => {
    await on.evaluate(() => {
      const bar = document.createElement('div');
      bar.id = 'drawn-bar';
      bar.textContent = decodeURI(location.href);
      bar.title = location.href;
      Object.assign(bar.style, { position: 'fixed', top: '0', left: '0', right: '0', zIndex: '99999', padding: '10px 16px', font: '14px system-ui, sans-serif', background: '#202124', color: '#e8eaed', borderBottom: '1px solid #5f6368', wordBreak: 'break-all' });
      document.body.append(bar);
    });
    const width = on.viewportSize().width;
    const { height } = await on.locator('#drawn-bar').boundingBox();
    await on.screenshot({ path: `${out}/${name}.png`, clip: { x: 0, y: 0, width, height: Math.ceil(height) } });
    await on.screenshot({ path: `${out}/${name}-page.png` });
    await on.evaluate(() => document.getElementById('drawn-bar')?.remove());
  };
  const steps = (on) => on.evaluate(() => history.length);

  // ── Opened by the address it had before: the bar says its words and its number, with no step of history ─────────
  const page = await signedIn(`${url}/page/${encodeURIComponent(TITLE)}`, { viewport: { width: 1280, height: 860 } });
  const spec1 = await opened(page, spec, TITLE, 'the page opened by its title whole');
  const before = await steps(page);
  const said = await comesTo(page, `/page/${words}`);
  const saidThere = await page.evaluate(() => location.pathname);
  await barShot(page, 'pageaddress-01-bar-1280');
  // The same at a phone's width, pictured before either is held to it.
  const PHONE = { viewport: { width: 390, height: 844 }, isMobile: true, hasTouch: true, deviceScaleFactor: 2 };
  const small = await signedIn(`${url}/page/${encodeURIComponent(TITLE)}`, PHONE);
  await opened(small, spec, TITLE, 'the page opened by its title whole on a phone');
  const saidSmall = await comesTo(small, `/page/${words}`);
  await barShot(small, 'pageaddress-01-bar-390');
  await small.context().close();
  expect(`the bar to say /page/${words}, got ${saidThere}`, said);
  expect(`the bar on a phone to say /page/${words}`, saidSmall);
  expect('no step of the history for the address said anew', (await steps(page)) === before);

  // ── Copy link, and the command line, say the same ──────────────────────────────────────────────────────────────
  await spec1.locator('.topic-top').getByRole('button', { name: 'Copy link', exact: true }).click();
  const copied = await page.evaluate(() => navigator.clipboard.readText());
  expect(`Copy link to copy ${url}/page/${words}, got ${copied}`, copied === `${url}/page/${words}`);
  const resolved = (await cli('resource', `page:${spec}`)).stdout;
  expect(`the command line to say the page opens at /page/${words}, got ${resolved}`, resolved.includes(`opens at /page/${words}\n`));

  // ── Renamed in place: the bar follows, and the link copied before still opens it, said as it is now ───────────
  await spec1.locator('.topic-top button.topic-path-name').click();
  const field = spec1.locator('.topic-top input.topic-path-field');
  await field.fill('Film studio package: the spec');
  await field.press('Enter');
  await opened(page, spec, 'Film studio package: the spec', 'the page renamed');
  const renamed = `/page/film-studio-package-the-spec-${number(spec)}`;
  expect(`the bar to follow the new title to ${renamed}, got ${await page.evaluate(() => location.pathname)}`, await comesTo(page, renamed));
  await barShot(page, 'pageaddress-02-renamed-1280');
  await page.goto(copied);
  await opened(page, spec, 'Film studio package: the spec', 'the page opened by the link copied before it was renamed');
  expect(`the old link to be said as it is now, ${renamed}, got ${await page.evaluate(() => location.pathname)}`, await comesTo(page, renamed));
  // Its number alone, and its id, open it too.
  for (const old of [`/page/${number(spec)}`, `/page/${encodeURIComponent(spec)}`, `/topic/${encodeURIComponent(spec)}`]) {
    await page.goto(`${url}${old}`);
    await opened(page, spec, 'Film studio package: the spec', `the page opened by ${old}`);
    expect(`${old} to be said as ${renamed}`, await comesTo(page, renamed));
  }

  // ── A page of a wiki by an address of before: said in the same flat form; a title that ends in digits by its title ─
  await page.goto(`${url}/page/Handbook/Rolling%20back`);
  await opened(page, back, 'Rolling back', 'the page of a wiki by its wiki and its title');
  expect(`a page of a wiki said as /page/rolling-back-${number(back)}`, await comesTo(page, `/page/rolling-back-${number(back)}`));
  await page.goto(`${url}/page/Release%202026-12`);
  await opened(page, release, 'Release 2026-12', 'the page whose title ends in digits, by its title');
  expect(`it said as /page/release-2026-12-${number(release)}`, await comesTo(page, `/page/release-2026-12-${number(release)}`));
  // With a part of it after the `#`: kept as it is.
  await page.goto(`${url}/page/release-2026-12-${number(release)}#comments`);
  await opened(page, release, 'Release 2026-12', 'the page at its comments');
  expect('the comments kept after the #', await page.waitForFunction(() => location.hash === '#comments', null, { timeout: 10000 }).then(() => true, () => false));

  // ── At a phone's width, the bar says the same ──────────────────────────────────────────────────────────────────
  const phone = await signedIn(`${url}/page/${encodeURIComponent('Film studio package: the spec')}`, PHONE);
  await opened(phone, spec, 'Film studio package: the spec', 'the page on a phone');
  const onPhone = await comesTo(phone, renamed);
  await barShot(phone, 'pageaddress-03-renamed-390');
  expect(`the bar on a phone to say ${renamed}`, onPhone);

  await browser.close();
  if (problems.length) throw new Error(`errors in the page:\n${problems.join('\n')}`);
} catch (err) {
  failed = err;
} finally {
  daemon.kill('SIGTERM');
  await new Promise((gone) => daemon.on('exit', gone));
  for (const dir of [data, home]) await rm(dir, { recursive: true, force: true });
}
if (failed) {
  console.error(failed);
  process.exit(1);
}
console.log(`pictures are in ${out}`);
