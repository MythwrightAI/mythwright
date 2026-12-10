// A page's discussion switched on and off from its Comments (card 1242):
// where its discussion is off, Comments says so and, to whoever may change
// the page, offers the switch its Details have.
//
//   DAEMON=../target/debug/factory node scripts/discussionswitch.mjs [out-dir]
//
// Ada owns the factory and writes an article with no discussion. Its
// Comments say the discussion is off and hold the switch, reached by Tab and
// switched on by Space: the tab is the discussion at once, the box to reply
// to the page in it, and the switch where it was, which switches it off
// again. Switched on from a terminal while Comments are open, the box comes
// as the daemon says; Details agree, and switched off there, Comments say so
// again with the reply said meanwhile kept away. At a phone's width the
// switch is there and crowds nothing. Somebody who may only read is told the
// discussion is off and offered no switch. The environment variables are
// those of walkthrough.mjs (`SCHEME`, `LOOK` among them).
import { execFile, spawn } from 'node:child_process';
import { mkdir, readdir, rm } from 'node:fs/promises';
import { homedir } from 'node:os';
import { join, resolve } from 'node:path';
import { promisify } from 'node:util';
import { chromium } from 'playwright-core';
import { pageCrowded } from './crowded.mjs';
import { endsWithThis } from './ends.mjs';
import { openPane, paneTab } from './topicdrawer.mjs';
import { saysWhere } from './where.ts';

const run = promisify(execFile);
const out = resolve(process.argv[2] ?? 'shots');
const binary = resolve(process.env.DAEMON ?? '../target/debug/factory');
const repo = resolve('..');
const data = join(out, 'discussionswitch-data');
const home = join(out, 'discussionswitch-home');
const looked = `${process.env.LOOK ? '-looked' : ''}${process.env.SCHEME === 'light' ? '-light' : ''}`;
const shot = (name) => `${out}/discussionswitch-${name}${looked}.png`;

await mkdir(out, { recursive: true });
for (const dir of [data, home]) await rm(dir, { recursive: true, force: true });
await mkdir(home, { recursive: true });
const env = { ...process.env, HOME: home, XDG_CONFIG_HOME: join(home, 'config'), XDG_DATA_HOME: join(home, 'share') };
const daemon = spawn(binary, ['serve', '--workspace', 'off', '--data', data, '--listen', '127.0.0.1:0', '--adapter', 'builtin'], { cwd: repo, env, stdio: ['ignore', 'pipe', 'inherit'] });
endsWithThis(daemon);
const url = await saysWhere(daemon);
const cli = (...args) => run(binary, [...args, '--url', url], { cwd: repo, env });
const discussionOf = async (id) => JSON.parse((await cli('page', 'show', id, '--json')).stdout).page?.data?.discussion;

/** What somebody who may only read holds: the client is told so of its session, as `cited.mjs` tells it. */
const READS = ['projects:read', 'channels', 'records:read', 'board:read', 'search'];

let failed = null;
let shownLast = null;
try {
  await cli('register', '--email', 'ada@example.com', '--name', 'Ada', '--password', 'correct horse');
  await cli('page', 'make', 'Handbook', '--body', 'Where everything is.');
  // Its post says something, so it is an article: its replies are in its drawer's Comments.
  const made = (await cli('page', 'make', 'Naming branches', '--body', 'A branch is named for its card.')).stdout;
  const id = made.match(/@-topics-[0-9]+/)?.[0];
  if (!id) throw new Error(`expected the page made, got ${made}`);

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
  const shown = async (locator, what, state = 'visible') => {
    await locator.waitFor({ state, timeout: 10000 }).catch(() => {
      throw new Error(`expected ${what}`);
    });
  };
  /** Ada at the page, at `width`; with `holds`, the client is told she holds only those, as somebody who may only read. */
  const signedIn = async (width, holds = null) => {
    const context = await browser.newContext({ viewport: { width, height: 860 }, colorScheme: process.env.SCHEME ?? 'dark' });
    const page = await context.newPage();
    shownLast = page;
    page.on('pageerror', (err) => problems.push(err.message));
    if (holds) {
      await page.route('**/api/me', async (route) => {
        const answer = await route.fetch();
        const me = await answer.json();
        if (!me.principal) return route.fulfill({ response: answer });
        me.principal.scopes = holds;
        await route.fulfill({ response: answer, json: me });
      });
    }
    await page.goto(url);
    await page.getByLabel('Email').fill('ada@example.com');
    await page.getByLabel('Password').fill('correct horse');
    await page.getByRole('button', { name: 'Sign in', exact: true }).last().click();
    await page.locator('.rail').waitFor({ state: 'attached' });
    await page.goto(`${url}/topic/${encodeURIComponent(id)}`);
    await page.locator(`.topic-page[data-topic="${id}"]`).waitFor();
    return page;
  };
  /** Waits for what a tab showed to have faded out (`.pane-leaving`) and nothing of the drawer to be fading, before it is looked at. */
  const still = (page) =>
    page.waitForFunction(
      () => !document.querySelector('.pane-leaving, .drawer-leaving') && [...document.querySelectorAll('.drawer, .drawer *')].every((one) => one.getAnimations().length === 0),
      null,
      { timeout: 10000 },
    );
  const crowded = async (page, what) => {
    await still(page);
    const wrong = await pageCrowded(page, '.drawer');
    expect(`nothing of the drawer over anything else ${what}: ${wrong.join('; ')}`, wrong.length === 0);
  };

  // ── Comments with its discussion off: the sentence and the switch ───────
  const page = await signedIn(1280);
  let comments = await openPane(page, 'comments', 'its Comments');
  const off = () => comments.locator('.topic-discussion-off');
  const toggle = () => comments.getByRole('switch', { name: 'Discussion', exact: true });
  const box = () => comments.getByRole('textbox', { name: 'Reply to the page', exact: true });
  await shown(off(), 'Comments saying its discussion is off');
  await shown(toggle(), 'the switch in Comments for whoever may change the page');
  expect('the switch off', !(await toggle().isChecked()));
  expect('no box to reply to the page while it is off', (await box().count()) === 0);
  expect(`Comments no longer sending anybody to Details, got ${await off().innerText()}`, !(await off().innerText()).includes('Details'));
  await crowded(page, 'with its discussion off');
  await page.screenshot({ path: shot('01-off') });

  // ── Reached by Tab from the tab, switched on by Space ───────────────────
  await paneTab(page, 'comments').focus();
  for (let tabs = 0; tabs < 12 && !(await toggle().evaluate((one) => one === document.activeElement)); tabs++) await page.keyboard.press('Tab');
  expect('the switch reached by Tab from the Comments tab', await toggle().evaluate((one) => one === document.activeElement));
  await page.keyboard.press('Space');
  await shown(box(), 'the box to reply to the page once it is switched on, with no reload');
  await shown(off(), 'the sentence gone once it is on', 'detached');
  expect('the switch where it was, and on', await toggle().isChecked());
  expect('the terminal to read it on', (await discussionOf(id)) === true);
  await crowded(page, 'with its discussion switched on in Comments');
  await page.screenshot({ path: shot('02-on') });

  // ── Off again from Comments ─────────────────────────────────────────────
  await toggle().click();
  await shown(off(), 'Comments saying its discussion is off again');
  await shown(box(), 'the box gone once it is off again', 'detached');
  expect('the switch off again', !(await toggle().isChecked()));
  expect('the terminal to read it off again', (await discussionOf(id)) === false);

  // ── On from a terminal while Comments are open: followed, not read again ─
  await cli('page', 'discussion', id, 'on');
  await shown(box(), 'the box once a terminal switched it on, as the page is told');
  await cli('page', 'reply', id, 'Card number first, then two words.');
  await shown(comments.locator('.topic-reply', { hasText: 'Card number first' }).first(), 'the reply said while it is on');

  // ── Details agree, and switched off there, Comments say so ──────────────
  const details = await openPane(page, 'details', 'its Details');
  const detailsToggle = details.getByRole('switch', { name: 'Discussion', exact: true });
  await shown(detailsToggle, 'the switch in Details');
  expect('Details agreeing it is on', await detailsToggle.isChecked());
  await detailsToggle.click();
  await page.waitForFunction(() => document.querySelector('.drawer .topic-details [role="switch"][aria-label="Discussion"]')?.checked === false);
  comments = await openPane(page, 'comments', 'Comments again');
  await shown(off(), 'Comments saying it is off once Details switched it off');
  expect('the switch in Comments agreeing it is off', !(await toggle().isChecked()));
  expect('the reply as a whole kept away while it is off', (await comments.locator('.topic-reply', { hasText: 'Card number first' }).count()) === 0);
  expect('the terminal to read it off', (await discussionOf(id)) === false);

  await page.context().close();

  // ── At a phone's width ──────────────────────────────────────────────────
  const phone = await signedIn(390);
  comments = await openPane(phone, 'comments', "Comments at a phone's width");
  await shown(toggle(), "the switch in Comments at a phone's width");
  await crowded(phone, "at a phone's width");
  await phone.screenshot({ path: shot('03-phone') });
  await phone.context().close();

  // ── Somebody who may only read: the sentence, and no switch ─────────────
  for (const width of [1280, 390]) {
    const reader = await signedIn(width, READS);
    comments = await openPane(reader, 'comments', `a reader's Comments at ${width}`);
    await shown(off(), `a reader told its discussion is off at ${width}`);
    expect(`no switch in Comments for a reader at ${width}`, (await comments.getByRole('switch').count()) === 0);
    expect(`no box for a reader at ${width}`, (await box().count()) === 0);
    await crowded(reader, `for a reader at ${width}`);
    await reader.screenshot({ path: shot(`04-reader-${width}`) });
    await reader.context().close();
  }

  expect(`no errors on the page: ${problems.join('; ')}`, problems.length === 0);
  await browser.close();
} catch (error) {
  failed = error;
  if (shownLast) await shownLast.screenshot({ path: `${out}/discussionswitch-failed${looked}.png` }).catch(() => {});
} finally {
  daemon.kill('SIGTERM');
  await new Promise((gone) => daemon.on('exit', gone));
  for (const dir of [data, home]) await rm(dir, { recursive: true, force: true });
}
if (failed) {
  console.error(failed);
  process.exit(1);
}
console.log(`discussionswitch: all good; pictures in ${out}`);
