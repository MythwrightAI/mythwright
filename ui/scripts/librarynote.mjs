// Dated notes of a library, in folders inside folders, opened as their pages (card 1383): from the side panel, from
// the week's own note, by an address of before that named one by its title, after a note is written while the daemon
// runs, and at once after the daemon is started again.
//
//   DAEMON=../target/debug/factory node scripts/librarynote.mjs [out-dir]
//
// Ada's project LifeOS keeps its notes in a library, Docs, at `notes/`: `2026/Q4/December/Week 50/` holds a note a day,
// named by its date in digits and dashes, and `Week 50.md` beside that folder is the week's own note, with the days
// under it. They are made each way a note is made: written into the folder before the library is made, written as a
// file through the daemon (`mw file write`, one with no heading, named by its file), made as a page under the week
// (`mw page make --under`), and written straight into the folder while the daemon runs, as an editor or an automation
// writes one; a note of Week 49 is called what one of Week 50 is. `mw page show` reads each by its id.
//
// Each day pressed in the side panel opens as its page, its address its file's. The week's note lists its days, each
// link's address its file's and never the day's title, which no address reads back as a page (it said "there is no page
// `12-9-2026`" before); pressed, each opens its day, the Week 50 one of the two called alike. An address of before that
// named a day by its title (`/page/12-9-2026`, from a browser's history, its Recents or a bookmark) opens that day, and
// one that names the two called alike lists them, each opening its own. Today's note, written into the folder while
// the page is open, is a line at once and opens. The daemon is stopped and started again on the same data, a note
// written while it was away: right after it starts, signed in again, both that note and one from before open from
// the side panel. The environment variables are those of walkthrough.mjs (`SCHEME`, `LOOK` among them).
import { execFile, spawn } from 'node:child_process';
import { mkdir, readdir, rm, writeFile } from 'node:fs/promises';
import { homedir } from 'node:os';
import { join, resolve } from 'node:path';
import { promisify } from 'node:util';
import { chromium } from 'playwright-core';
import { endsWithThis } from './ends.mjs';
import { resourcesOf, unfold, unfoldAll } from './folded.mjs';
import { saysWhere } from './where.ts';

const run = promisify(execFile);
const out = resolve(process.argv[2] ?? 'shots');
const binary = resolve(process.env.DAEMON ?? '../target/debug/factory');
const repo = resolve('..');
const own = `librarynote-${process.pid}`;
const data = join(out, `${own}-data`);
const home = join(out, `${own}-home`);
const looked = `${process.env.LOOK ? '-looked' : ''}${process.env.SCHEME === 'light' ? '-light' : ''}`;

await mkdir(out, { recursive: true });
for (const dir of [data, home]) await rm(dir, { recursive: true, force: true });
await mkdir(home, { recursive: true });
const env = { ...process.env, HOME: home, XDG_CONFIG_HOME: join(home, 'config'), XDG_DATA_HOME: join(home, 'share') };
/** A daemon on the check's data, and where it answers. */
const started = async () => {
  const one = spawn(binary, ['serve', '--workspace', 'off', '--data', data, '--listen', '127.0.0.1:0', '--adapter', 'builtin', '--walls', 'off'], { cwd: repo, env, stdio: ['ignore', 'pipe', 'inherit'] });
  endsWithThis(one);
  return { one, url: await saysWhere(one) };
};
const stopped = async (one) => {
  if (one.exitCode !== null || one.signalCode !== null) return;
  const gone = new Promise((ended) => one.on('exit', ended));
  one.kill('SIGTERM');
  await gone;
};
let daemon = await started();
const cli = (...args) => run(binary, [...args, '--url', daemon.url], { cwd: repo, env });
/** A command given `text` on its standard input. */
const fed = (text, ...args) =>
  new Promise((done, failed) => {
    const child = execFile(binary, [...args, '--url', daemon.url], { cwd: repo, env }, (error, stdout) => (error ? failed(error) : done(stdout)));
    child.stdin.end(text);
  });
const expect = (what, ok) => {
  if (!ok) throw new Error(`expected ${what}`);
};
const shown = async (locator, what, state = 'visible') => {
  await locator.waitFor({ state, timeout: 15000 }).catch(() => {
    throw new Error(`expected ${what}`);
  });
};

const notes = join(data, 'projects', 'lifeos', 'notes');
const WEEK = '2026/Q4/December/Week 50';
const file = (day, week = WEEK) => `notes/${week}/${day}.md`;
const idOf = (day, week = WEEK) => `lifeos-docs:${week.replaceAll('/', ':')}:${day}`;

let failed = null;
let browser = null;
let shownLast = null;
try {
  await cli('register', '--email', 'ada@example.com', '--name', 'Ada', '--password', 'correct horse');
  await cli('project', 'create', '--bare', 'LifeOS');
  // Written into the folder before there is a library of it.
  await mkdir(join(notes, WEEK), { recursive: true });
  await mkdir(join(notes, '2026/Q4/December/Week 49'), { recursive: true });
  await writeFile(join(notes, '2026/Q4/December/Week 50.md'), '# Week 50\n\nThe week.\n');
  await writeFile(join(notes, WEEK, '12-7-2026.md'), '# 12-7-2026\n\nMonday.\n');
  await writeFile(join(notes, '2026/Q4/December/Week 49', '12-7-2026.md'), '# 12-7-2026\n\nA Monday of the week before.\n');
  await cli('apply', 'std/docs', '--project', 'lifeos', '--param', 'folder=notes');
  // Written through the daemon, one with no heading; made as a page under the week; written straight into the folder.
  await fed('# 12-8-2026\n\nTuesday.\n', 'file', 'write', 'lifeos', file('12-8-2026'));
  await fed('Wednesday, with no heading.\n', 'file', 'write', 'lifeos', file('12-9-2026'));
  await cli('page', 'make', '12-10-2026', '--under', 'lifeos-docs:2026:Q4:December:Week 50', '--body', 'Thursday.');
  await writeFile(join(notes, WEEK, '12-11-2026.md'), '# 12-11-2026\n\nFriday, written by an editor.\n');
  const DAYS = ['12-7-2026', '12-8-2026', '12-9-2026', '12-10-2026', '12-11-2026'];
  for (const day of DAYS) {
    const said = (await cli('page', 'show', idOf(day))).stdout;
    expect(`\`page show\` to read ${day} by its id, got ${said}`, said.includes(day));
  }

  const cache = `${homedir()}/.cache/ms-playwright`;
  const shells = (await readdir(cache)).filter((entry) => entry.startsWith('chromium_headless_shell')).sort();
  browser = await chromium.launch({
    executablePath: process.env.BROWSER ?? `${cache}/${shells.at(-1)}/chrome-headless-shell-linux64/chrome-headless-shell`,
    args: (process.env.BROWSER_FLAGS ?? '').split(' ').filter(Boolean),
    env: process.env.BROWSER_LIBS ? { ...process.env, LD_LIBRARY_PATH: process.env.BROWSER_LIBS } : process.env,
  });
  const problems = [];
  const context = await browser.newContext({ viewport: { width: 1280, height: 860 }, colorScheme: process.env.SCHEME ?? 'dark' });
  const page = await context.newPage();
  shownLast = page;
  page.on('pageerror', (err) => problems.push(err.message));
  const signIn = async () => {
    await page.goto(daemon.url);
    await page.getByLabel('Email').fill('ada@example.com');
    await page.getByLabel('Password').fill('correct horse');
    await page.getByRole('button', { name: 'Sign in', exact: true }).last().click();
    await page.locator('.rail').waitFor();
    const resources = page.locator('.rail').getByRole('button', { name: 'Resources', exact: true });
    if ((await resources.getAttribute('aria-pressed')) !== 'true') await resources.click();
    await unfoldAll(page);
    for (const fold of ['Docs', '2026', 'Q4', 'December', 'Week 50']) await unfold(page, fold);
  };
  /** The side panel's line of a day of Week 50. */
  const lineOf = (day) => resourcesOf(page).locator(`[data-outline="${idOf(day)}"] button.nav-item`).first();
  /** The page a day's note is open as, and the words it holds. */
  const opened = (day, words) => page.locator(`.topic-page[data-file="${file(day)}"]`).locator('.topic-post', { hasText: words });
  const addressNow = () => decodeURIComponent(new URL(page.url()).pathname);
  const noneSaid = page.locator('.topic-page-none');
  /** Presses a line by its name's start: what is at its end (its menu) may lie over the rest of a narrow panel. */
  const press = (line) => line.click({ position: { x: 8, y: 8 } });
  const WORDS = { '12-7-2026': 'Monday.', '12-8-2026': 'Tuesday.', '12-9-2026': 'Wednesday', '12-10-2026': 'Thursday.', '12-11-2026': 'Friday', '12-13-2026': 'Sunday', '12-12-2026': 'Saturday' };
  /** A day pressed in the side panel: its page, its address its file's. */
  const fromPanel = async (day) => {
    await shown(lineOf(day), `the line of ${day} in the side panel`);
    await press(lineOf(day));
    await shown(opened(day, WORDS[day]), `${day} opened from the side panel as its page`);
    expect(`no "there is no page" on ${day}`, (await noneSaid.count()) === 0);
    expect(`${day}'s address its file's, got ${addressNow()}`, addressNow() === `/lifeos/docs/${WEEK}/${day}.md`);
  };

  // ── Each day, made each way, pressed in the side panel ──────────────────────
  await signIn();
  for (const day of DAYS) await fromPanel(day);
  await page.screenshot({ path: `${out}/librarynote-01-panel${looked}.png` });

  // ── The week's note lists its days, each link its file's address, each opening its day ──
  const week = resourcesOf(page).locator(`[data-outline="lifeos-docs:2026:Q4:December:Week 50"] button.nav-item`).first();
  await press(week);
  const weekPage = page.locator('.topic-page[data-file="notes/2026/Q4/December/Week 50.md"]');
  await shown(weekPage.locator('.topic-post', { hasText: 'The week.' }), "the week's note opened");
  const links = weekPage.locator('a.topic-pages-line, a.page-block');
  await shown(links.filter({ hasText: '12-9-2026' }).first(), "the week's days listed on its page");
  const hrefs = await links.evaluateAll((all) => all.map((one) => decodeURIComponent(one.getAttribute('href') ?? '')));
  expect(`every day's link its file's address, never its title, got ${hrefs.join(', ')}`, hrefs.length === DAYS.length && hrefs.every((href) => href.startsWith(`/lifeos/docs/${WEEK}/`) && href.endsWith('.md')));
  await page.screenshot({ path: `${out}/librarynote-02-week${looked}.png` });
  for (const day of ['12-9-2026', '12-7-2026']) {
    await press(week);
    await shown(weekPage, "the week's note again");
    await links.filter({ hasText: day }).first().click();
    await shown(opened(day, WORDS[day]), `${day} opened from the week's note, the Week 50 one`);
    expect(`no "there is no page" on ${day} from the week`, (await noneSaid.count()) === 0);
  }

  // ── An address of before, by a day's title: that day, and the two called alike listed ──
  await page.goto(`${daemon.url}/page/12-9-2026`);
  await shown(opened('12-9-2026', 'Wednesday'), 'an address of before by the title of 12-9-2026 opening it');
  expect(`the address said again as the file's, got ${addressNow()}`, addressNow() === `/lifeos/docs/${WEEK}/12-9-2026.md`);
  await page.goto(`${daemon.url}/page/12-7-2026`);
  const several = page.locator('.topic-page-none', { hasText: '2 pages are called' });
  await shown(several, 'the two notes called 12-7-2026 said to be two');
  const which = page.locator('a.topic-pages-line');
  expect(`each of the two listed by where it is, got ${(await which.allTextContents()).join(' | ')}`, (await which.count()) === 2);
  await which.filter({ hasText: 'Week 49' }).click();
  await shown(page.locator('.topic-page[data-file="notes/2026/Q4/December/Week 49/12-7-2026.md"] .topic-post', { hasText: 'week before' }), "the Week 49 note opened from the two");
  await page.screenshot({ path: `${out}/librarynote-03-address${looked}.png` });

  // ── Today's note, written into the folder while the page is open: a line at once, and it opens ──
  await unfold(page, 'Week 50');
  await writeFile(join(notes, WEEK, '12-13-2026.md'), '# 12-13-2026\n\nSunday, written today.\n');
  await fromPanel('12-13-2026');

  // ── The daemon started again, a note written while it was away: both open at once after it starts ──
  await stopped(daemon.one);
  await writeFile(join(notes, WEEK, '12-12-2026.md'), '# 12-12-2026\n\nSaturday, written while it was away.\n');
  daemon = await started();
  await signIn();
  await fromPanel('12-12-2026');
  await fromPanel('12-9-2026');
  await page.screenshot({ path: `${out}/librarynote-04-again${looked}.png` });

  expect(`no errors on the page: ${problems.join('; ')}`, problems.length === 0);
} catch (error) {
  failed = error;
  if (shownLast) await shownLast.screenshot({ path: `${out}/librarynote-failed${looked}.png` }).catch(() => {});
} finally {
  await browser?.close().catch(() => {});
  await stopped(daemon.one);
  for (const dir of [data, home]) await rm(dir, { recursive: true, force: true });
}
if (failed) {
  console.error(failed);
  process.exit(1);
}
console.log(`librarynote: all good; pictures in ${out}`);
