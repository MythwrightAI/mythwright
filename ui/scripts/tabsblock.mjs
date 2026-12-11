// A page's tabs block (card 1275): each second-level heading of a block
// written ````tabs a tab, drawn as a row of tabs with one tab's words shown.
//
//   DAEMON=../target/debug/factory node scripts/tabsblock.mjs [out-dir]
//
// Ada owns the factory and makes from a terminal a day's page, Thursday, whose
// tabs are Notes, News and Markets, a heading before them and one after. She
// writes it in place: the block is drawn in her editor as a row of three tabs,
// Notes open and the others' words hidden; News pressed opens News; by the
// keyboard alone the arrows move along the row without choosing, Home and End
// go to its ends, and Enter and Space choose. Read again, the tab she chose
// last is open. The page's Contents list the tabs' headings among the page's,
// and an entry for a tab chooses it. Printed, the row goes and every tab is
// there one after another under its heading. Somebody who may only read has
// the page read: the same row, the first tab open for them, and a Contents
// entry for a heading inside a tab not shown opens that tab and takes the page
// to it. On a phone the row fits the screen and nothing lies over anything.
// `/tabs` in the editor puts in a block of three tabs, which saves itself.
// Judged by what the page shows, never by a longer wait. The environment
// variables are those of walkthrough.mjs (`SCHEME`, `LOOK`).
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
const data = join(out, 'tabsblock-data');
const home = join(out, 'tabsblock-home');
const looked = `${process.env.LOOK ? '-looked' : ''}${process.env.SCHEME === 'light' ? '-light' : ''}`;
const shot = (name) => `${out}/tabsblock-${name}${looked}.png`;

const BODY = [
  'The day, at a glance.',
  '',
  '# Thursday',
  '',
  '````tabs',
  '## Notes',
  'A quiet day of notes.',
  '',
  '### Later',
  'Notes written in the evening.',
  '## News',
  'The news of the day.',
  '',
  '```text',
  '## not a tab',
  '```',
  '## Markets',
  'Shares rose a little.',
  '````',
  '',
  '# After',
  'Under the tabs.',
  '',
].join('\n');

await mkdir(out, { recursive: true });
for (const dir of [data, home]) await rm(dir, { recursive: true, force: true });
await mkdir(home, { recursive: true });
const env = { ...process.env, HOME: home, XDG_CONFIG_HOME: join(home, 'config'), XDG_DATA_HOME: join(home, 'share') };
const daemon = spawn(binary, ['serve', '--workspace', 'off', '--data', data, '--listen', '127.0.0.1:0', '--adapter', 'builtin'], { cwd: repo, env, stdio: ['ignore', 'pipe', 'inherit'] });
endsWithThis(daemon);
const url = await saysWhere(daemon);
const cli = (...args) => run(binary, [...args, '--url', url], { cwd: repo, env });

let failed = null;
let lastPage = null;
try {
  await cli('register', '--email', 'ada@example.com', '--name', 'Ada', '--password', 'correct horse');
  const made = JSON.parse((await cli('page', 'make', '--discussion', 'Thursday', '--body', BODY, '--json')).stdout).id;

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
  const DESK = { viewport: { width: 1280, height: 860 } };
  const PHONE = { viewport: { width: 390, height: 844 }, isMobile: true, hasTouch: true, deviceScaleFactor: 2 };
  /** A page signed in on Thursday; one that `reads` is told whoever is signed in holds no `records:write`. */
  const signedIn = async ({ how = DESK, reads = false } = {}) => {
    const context = await browser.newContext({ ...how, colorScheme: process.env.SCHEME ?? 'dark' });
    const page = await context.newPage();
    lastPage = page;
    page.on('pageerror', (err) => problems.push(err.message));
    if (reads) {
      await page.route('**/api/me', async (route) => {
        const answer = await route.fetch();
        const me = await answer.json();
        if (!me.principal) return route.fulfill({ response: answer });
        me.principal.scopes = me.principal.scopes.filter((scope) => !['*', 'records', 'records:write'].includes(scope)).concat(['records:read', 'channels:read', 'inbox:read', 'themes:read', 'themes:write']);
        await route.fulfill({ response: answer, json: me });
      });
    }
    await page.goto(`${url}/page/Thursday`);
    await page.getByLabel('Email').fill('ada@example.com');
    await page.getByLabel('Password').fill('correct horse');
    await page.getByRole('button', { name: 'Sign in', exact: true }).last().click();
    await shown(page.locator(`.topic-page[data-topic="${made}"]`), 'the page Thursday');
    return page;
  };
  const block = (on) => on.locator('.topic-post .tabs-block').first();
  const tab = (on, name) => block(on).locator(`[role="tab"][data-tab="${name}"]`);
  const words = (on, said) => block(on).getByText(said, { exact: true });
  /** The tab open is `name`, and only its words show of the three. */
  const open = async (on, name, what) => {
    await shown(block(on).locator(`[role="tab"][aria-selected="true"][data-tab="${name}"]`), `${name} open ${what}`);
    const said = { Notes: 'A quiet day of notes.', News: 'The news of the day.', Markets: 'Shares rose a little.' };
    for (const [one, line] of Object.entries(said)) {
      const seen = await words(on, line).isVisible();
      expect(`${one}'s words ${one === name ? 'shown' : 'hidden'} with ${name} open ${what}`, seen === (one === name));
    }
  };
  const focused = async (on, name, what) => {
    await on.waitForFunction((name) => document.activeElement?.getAttribute('data-tab') === name, name, { timeout: 5000 }).catch(() => {
      throw new Error(`expected the keyboard on ${name} ${what}`);
    });
  };
  const laid = async (on, what) => {
    const wrong = await pageCrowded(on, '.topic-page');
    expect(`nothing of the page over anything else ${what}: ${wrong.join('; ')}`, wrong.length === 0);
    const sideways = await on.evaluate(() => document.documentElement.scrollWidth - document.documentElement.clientWidth);
    expect(`nothing to scroll sideways ${what}, got ${sideways}px`, sideways <= 0);
    const row = await block(on).locator('[role="tablist"]').boundingBox();
    const width = on.viewportSize().width;
    expect(`the row of tabs inside the screen ${what}, got ${JSON.stringify(row)}`, row && row.x >= 0 && row.x + row.width <= width + 1);
  };

  // ── Ada writes it in place: the block is a row of three tabs, Notes open ─
  const ada = await signedIn();
  await shown(block(ada).locator('[role="tablist"]'), 'the block drawn as a row of tabs in the editor');
  // Drawn again as the editor settles: read once it has its three tabs.
  await shown(block(ada).locator('[role="tab"]').nth(2), 'three tabs');
  const names = await block(ada).getByRole('tab').allInnerTexts();
  expect(`the tabs Notes, News and Markets, got ${JSON.stringify(names)}`, JSON.stringify(names) === JSON.stringify(['Notes', 'News', 'Markets']));
  await open(ada, 'Notes', 'at first');
  await laid(ada, 'at 1280');
  await ada.screenshot({ path: shot('01-notes') });

  // ── Pressed, and by the keyboard alone ──────────────────────────────────
  await tab(ada, 'News').click();
  await open(ada, 'News', 'once pressed');
  // Pointed at, a tab is marked by its words alone, and not by the ground a button takes (the pointer is still on it).
  const ground = await tab(ada, 'News').evaluate((one) => getComputedStyle(one).backgroundColor);
  expect(`no ground behind a tab pointed at, got ${ground}`, ground === 'rgba(0, 0, 0, 0)' || ground === 'transparent');
  expect('the code block in News drawn as code, not as a tab', await words(ada, '## not a tab').isVisible());
  await tab(ada, 'News').focus();
  await ada.keyboard.press('ArrowRight');
  await focused(ada, 'Markets', 'after the right arrow');
  await open(ada, 'News', 'while the arrows only move');
  await ada.keyboard.press('ArrowRight');
  await focused(ada, 'Notes', 'round from the last');
  await ada.keyboard.press('End');
  await focused(ada, 'Markets', 'after End');
  await ada.keyboard.press('Home');
  await focused(ada, 'Notes', 'after Home');
  await ada.keyboard.press('Space');
  await open(ada, 'Notes', 'chosen by Space');
  await ada.keyboard.press('ArrowLeft');
  await focused(ada, 'Markets', 'round from the first');
  await ada.keyboard.press('Enter');
  await open(ada, 'Markets', 'chosen by Enter');
  expect('the tab chosen is the one Tab reaches', (await tab(ada, 'Markets').getAttribute('tabindex')) === '0' && (await tab(ada, 'Notes').getAttribute('tabindex')) === '-1');
  await ada.screenshot({ path: shot('02-markets') });

  // ── Read again: the tab chosen last is open ─────────────────────────────
  await ada.reload();
  await shown(block(ada).locator('[role="tablist"]'), 'the row after reading again');
  await open(ada, 'Markets', 'after reading again');

  // ── Contents list the tabs' headings, and an entry for a tab chooses it ──
  const contents = ada.locator('.topic-page .contents');
  await shown(contents.locator('.contents-entry').first(), 'Contents on the page');
  const entries = await contents.locator('.contents-words').allInnerTexts();
  expect(`Contents listing every heading, the tabs' among them, got ${JSON.stringify(entries)}`, JSON.stringify(entries) === JSON.stringify(['Thursday', 'Notes', 'Later', 'News', 'Markets', 'After']));
  await contents.locator('.contents-entry', { hasText: 'News' }).click();
  await open(ada, 'News', 'by its entry in Contents');
  await ada.screenshot({ path: shot('03-contents') });

  // ── Printed: every tab one after another, under its heading ─────────────
  await ada.emulateMedia({ media: 'print' });
  expect('no row of tabs printed', !(await block(ada).locator('[role="tablist"]').isVisible()));
  for (const line of ['A quiet day of notes.', 'The news of the day.', 'Shares rose a little.']) expect(`${line} printed`, await words(ada, line).isVisible());
  const printed = await block(ada).locator('.tabs-printed').evaluateAll((all) => all.map((one) => (one.checkVisibility() ? one.innerText.trim() : '')));
  expect(`each tab printed under its heading, got ${JSON.stringify(printed)}`, JSON.stringify(printed) === JSON.stringify(['Notes', 'News', 'Markets']));
  const tops = await Promise.all(['A quiet day of notes.', 'The news of the day.', 'Shares rose a little.'].map(async (line) => (await words(ada, line).boundingBox())?.y ?? -1));
  expect(`the tabs one after another, got ${tops.join(', ')}`, tops[0] > 0 && tops[0] < tops[1] && tops[1] < tops[2]);
  await ada.screenshot({ path: shot('04-printed'), fullPage: true });
  await ada.emulateMedia({ media: 'screen' });
  await open(ada, 'News', 'on the screen again');

  // ── `/tabs` puts in a block of three tabs, which saves itself ───────────
  const editor = ada.locator('.topic-post .ProseMirror');
  await editor.getByText('Under the tabs.', { exact: true }).click();
  await ada.keyboard.press('End');
  await ada.keyboard.type(' The end.');
  await ada.keyboard.press('Enter');
  await ada.keyboard.type('/tabs');
  await shown(ada.locator('.topic-post .block-menu').getByText('Tabs', { exact: true }), 'Tabs offered by the / menu');
  await ada.keyboard.press('Enter');
  await ada.waitForFunction(() => [...document.querySelectorAll('.topic-post .ProseMirror pre[data-params="tabs"]')].some((one) => one.innerText.includes('## Markets')), null, { timeout: 10000 });
  await ada.waitForFunction(() => document.querySelector('.topic-top .topic-saved')?.dataset.said === 'Saved', null, { timeout: 15000 });
  const body = JSON.parse((await cli('page', 'show', 'Thursday', '--json')).stdout).page?.data?.body ?? '';
  expect(`the new block saved as plain text, got ${JSON.stringify(body)}`, body.includes('The end.\n\n```tabs\n## Notes\n\n## News\n\n## Markets\n```'));
  expect('the tabs written first kept as written', body.includes(BODY.slice(BODY.indexOf('````tabs'), BODY.indexOf('# After'))));

  // ── Somebody who may only read: the same row, and a heading in a hidden tab taken to ──
  const reader = await signedIn({ reads: true });
  await shown(reader.locator('.topic-post .prose-heading-line[data-section="thursday"]'), 'the page read, not written');
  await open(reader, 'Notes', 'for somebody who reads it, where nothing was chosen');
  await tab(reader, 'Markets').click();
  await open(reader, 'Markets', 'pressed by somebody who reads it');
  await reader.locator('.topic-page .contents .contents-entry', { hasText: 'Later' }).click();
  await open(reader, 'Notes', 'by the entry of a heading inside it');
  await reader.waitForFunction(() => location.hash === '#s/later', null, { timeout: 5000 });
  const later = await block(reader).locator('[data-section="later"]').boundingBox();
  expect(`the heading Later in sight, got ${JSON.stringify(later)}`, later && later.y >= 0 && later.y < 860);
  await laid(reader, 'read at 1280');
  await reader.screenshot({ path: shot('05-read') });

  // ── On a phone ───────────────────────────────────────────────────────────
  const phone = await signedIn({ how: PHONE });
  await shown(block(phone).locator('[role="tablist"]'), 'the row of tabs on a phone');
  await block(phone).scrollIntoViewIfNeeded();
  await tab(phone, 'Markets').tap();
  await open(phone, 'Markets', 'tapped on a phone');
  await laid(phone, 'at 390');
  await phone.screenshot({ path: shot('06-phone') });

  await browser.close();
  if (problems.length) throw new Error(`errors in the page:\n${problems.join('\n')}`);
} catch (err) {
  failed = err;
  await lastPage?.screenshot({ path: shot('failed') }).catch(() => {});
} finally {
  daemon.kill('SIGTERM');
  await new Promise((gone) => daemon.on('exit', gone));
  for (const dir of [data, home]) await rm(dir, { recursive: true, force: true });
}
if (failed) {
  console.error(failed);
  process.exit(1);
}
console.log(`the pictures are in ${out}`);
