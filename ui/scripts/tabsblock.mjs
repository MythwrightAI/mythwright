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
// `/tabs` in the editor puts in a block of three tabs, the caret in the first,
// written in at once and saved.
// In her editor a Contents entry for a heading inside a tab not shown opens
// that tab and takes the page to it, at 1280 and on a phone. Read, the tab
// open has the link mark the page's other headings have, and the link it
// copies opens that tab. On a second page, Friday, two blocks of the same
// tabs keep the tab chosen in each apart in her editor; a question in a tab
// is answered there and kept by the daemon; and tabs inside a tab are shown
// as their code with why, as the daemon reads them. The row scrolls only across,
// never up and down, with the open tab's line standing on the rule under the row
// (card 1484): on Thursday, and on Saturday, a page of twelve tabs that scrolls
// across on a phone.
//
// Written in place (card 1486): on Sunday, whose tabs are Notes, Articles and
// Tasks (empty), Ada clicks under Notes and types, and the words are kept in
// Notes and saved; she switches to Articles and types there, and back, each
// tab keeping its own words; undo takes back what she typed in a tab and
// nothing else; the empty Tasks offers a line she writes in; Edit as text,
// in the menu of the block's grip and not at the row, shows the block whole;
// and two windows of hers writing in two tabs at once both keep their words. Under
// Articles she writes `## Ideas` and Enter: Ideas is a tab of its own at once,
// chosen, between Articles and Tasks, with what she types next, and saved so.
// The tabs are changed where they stand (card 1529): Articles renamed Reading
// by a double press and F2, Escape leaving it; Goals added by the +, moved by
// its menu and removed from the keyboard; Ideas, which holds words, asked of
// before it goes; Tasks dragged first; and the page saved with its tabs so.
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

// Two blocks of the same tabs, a question in a tab (the same as one above it, so its id is the second), and tabs inside a tab.
const FRIDAY = [
  'Ship it?',
  '',
  '```decide',
  'Yes | No',
  '```',
  '',
  '`````tabs',
  '## Plan',
  'The first plan.',
  '## Vote',
  'Ship it?',
  '',
  '```decide',
  'Yes | No',
  '```',
  '## Inside',
  '````tabs',
  '## Deeper',
  'Hidden deeper.',
  '````',
  '`````',
  '',
  '```tabs',
  '## Plan',
  'The second plan.',
  '## Vote',
  'The second vote.',
  '## Inside',
  'The second inside.',
  '```',
  '',
].join('\n');

// Three tabs, the last with nothing in it yet, written in in place (card 1486).
const SUNDAY = ['Sunday.', '', '```tabs', '## Notes', 'First note.', '## Articles', 'An article.', '## Tasks', '```', ''].join('\n');

// Twelve tabs, wider together than a phone (card 1484).
const MONTHS = ['January', 'February', 'March', 'April', 'May', 'June', 'July', 'August', 'September', 'October', 'November', 'December'];
const SATURDAY = ['The year.', '', '````tabs', ...MONTHS.flatMap((month) => [`## ${month}`, `What ${month} held.`]), '````', ''].join('\n');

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
  const fridayId = JSON.parse((await cli('page', 'make', '--discussion', 'Friday', '--body', FRIDAY, '--json')).stdout).id;
  const saturdayId = JSON.parse((await cli('page', 'make', '--discussion', 'Saturday', '--body', SATURDAY, '--json')).stdout).id;
  const sundayId = JSON.parse((await cli('page', 'make', '--discussion', 'Sunday', '--body', SUNDAY, '--json')).stdout).id;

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
  const signedIn = async ({ how = DESK, reads = false, at = 'Thursday' } = {}) => {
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
    await page.goto(`${url}/page/${at}`);
    await page.getByLabel('Email').fill('ada@example.com');
    await page.getByLabel('Password').fill('correct horse');
    await page.getByRole('button', { name: 'Sign in', exact: true }).last().click();
    await shown(page.locator(`.topic-page[data-topic="${{ Thursday: made, Friday: fridayId, Saturday: saturdayId, Sunday: sundayId }[at]}"]`), `the page ${at}`);
    return page;
  };
  // Each hold added for what the first piece left (card 1275's second piece) is kept apart: one that misses is said
  // with the others at the end, and the rest are still held, so that each is seen to miss or hold on its own.
  const missed = [];
  const hold = async (name, run) => {
    try {
      await run();
    } catch (err) {
      missed.push(`${name}: ${err.message}`);
    }
  };
  /** The Contents' entry `name` pressed (on a phone, its box opened first), and the heading `name` in a tab: `inTab` open and the heading in sight. */
  const entryTaken = async (on, name, inTab, what) => {
    const nav = on.locator('.topic-page nav.contents');
    const fold = nav.locator('.contents-fold');
    if (await fold.isVisible()) await fold.click();
    await nav.locator('.contents-entry', { hasText: name }).first().click();
    await shown(block(on).locator(`[role="tab"][aria-selected="true"][data-tab="${inTab}"]`), `${inTab} opened by the entry ${name} ${what}`);
    // Typed in place (card 1486), a tab's headings are the editor's, in its words.
    const heading = block(on).locator('.tabs-panel:not([hidden]) > [role="heading"], .tabs-panel:not([hidden]) > .writer-tab-words > :is(h1, h2, h3)', { hasText: name });
    await on.waitForFunction((at) => {
      const box = at?.getBoundingClientRect();
      return !!box && box.height > 0 && box.top >= 0 && box.bottom <= innerHeight;
    }, await heading.elementHandle(), { timeout: 5000 }).catch(() => {
      throw new Error(`expected the heading ${name} in sight ${what}`);
    });
  };
  /** The link mark beside the tab open, read: shown, saying which, and leading to it. */
  const markOf = async (on, name, what) => {
    const mark = block(on).locator('.tabs-top .prose-heading-mark');
    await block(on).locator('.tabs-top').hover().catch(() => {});
    await shown(mark, `the link mark beside the tab open ${what}`);
    expect(`the mark named for ${name} ${what}`, (await mark.getAttribute('aria-label')) === `Copy link to ${name}`);
    const href = await mark.getAttribute('href');
    expect(`the mark's link to the section ${name} ${what}, got ${href}`, href?.endsWith(`#s/${name.toLowerCase()}`));
    return href;
  };
  /** Friday in Ada's editor: tabs in a tab shown as code, the two blocks of the same tabs kept apart, a question in a tab answered. */
  const friday = async (how, what) => {
    const on = await signedIn({ how, at: 'Friday' });
    // The page's own blocks of tabs, and not one drawn inside a tab.
    const first = () => on.locator('.topic-post .tabs-block:not(.tabs-panel .tabs-block)').first();
    const second = () => on.locator('.topic-post .tabs-block:not(.tabs-panel .tabs-block)').nth(1);
    await shown(second().locator('[role="tab"]').nth(2), `the second block of tabs drawn ${what}`);
    const openIn = (one, name, where) => shown(one.locator(`[role="tab"][aria-selected="true"][data-tab="${name}"]`), `${name} open in the ${where} block ${what}`);
    await hold(`tabs inside a tab ${what}`, async () => {
      await first().locator('[role="tab"][data-tab="Inside"]').click();
      await openIn(first(), 'Inside', 'first');
      const said = first().locator('.tabs-panel:not([hidden]) .code-undrawn-said');
      await shown(said, `tabs inside a tab shown as their code with why ${what}`);
      expect(`why tabs inside a tab are not tabs ${what}`, (await said.innerText()).startsWith('Tabs inside a tab are not drawn as tabs'));
      expect(`no row of tabs inside a tab ${what}`, (await first().locator('.tabs-panel [role="tablist"]').count()) === 0);
    });
    await hold(`two blocks of the same tabs kept apart in the editor ${what}`, async () => {
      await first().locator('[role="tab"][data-tab="Inside"]').click();
      await openIn(first(), 'Inside', 'first');
      await second().locator('[role="tab"][data-tab="Vote"]').click();
      await openIn(second(), 'Vote', 'second');
      await openIn(first(), 'Inside', 'first, the second chosen in apart,');
      await on.reload();
      await shown(second().locator('[role="tab"]').nth(2), `the second block after reading again ${what}`);
      await openIn(second(), 'Vote', 'second, after reading again,');
      await openIn(first(), 'Inside', 'first, after reading again,');
    });
    await hold(`a question in a tab answered in the editor ${what}`, async () => {
      await first().locator('[role="tab"][data-tab="Vote"]').click();
      const asked = first().locator('.tabs-panel:not([hidden]) .decide[data-block="ship-it-2"]');
      await shown(asked, `the question in the tab Vote known by its id in the page ${what}`);
      await asked.getByRole('radio', { name: 'Yes', exact: true }).click();
      await shown(asked.locator('[role="radio"][aria-checked="true"]', { hasText: 'Yes' }), `Yes chosen in the tab ${what}`);
      await on.screenshot({ path: shot(`07-friday-${what.replace(/\W+/g, '-')}`) });
      await on.reload();
      await shown(on.locator('.decide[data-block="ship-it-2"] [role="radio"][aria-checked="true"]', { hasText: 'Yes' }), `the answer in the tab kept ${what}`);
      const listed = (await cli('page', 'show', 'Friday')).stdout;
      expect(`the daemon keeps the answer to the question in the tab: ${listed}`, listed.includes('[Yes] | No'));
    });
    await laid(on, `on Friday ${what}`);
    return on;
  };
  const block = (on) => on.locator('.topic-post .tabs-block').first();
  const tab = (on, name) => block(on).locator(`[role="tab"][data-tab="${name}"]`);
  const words = (on, said) => block(on).getByText(said, { exact: true });
  /** The tab open is `name`, and only its words show of the three. */
  const open = async (on, name, what) => {
    await shown(block(on).locator(`[role="tab"][aria-selected="true"][data-tab="${name}"]`), `${name} open ${what}`);
    const said = { Notes: 'A quiet day of notes.', News: 'The news of the day.', Markets: 'Shares rose a little.' };
    // The editor draws a block again as it settles (read first, then written in): what shows is waited for, a while at
    // most, and then each tab's words are judged as they are.
    await on
      .waitForFunction(
        ({ name, said }) => {
          const at = document.querySelector('.topic-post .tabs-block');
          const shows = (line) => [...(at?.querySelectorAll('*') ?? [])].some((one) => one.childElementCount === 0 && one.textContent.trim() === line && one.checkVisibility());
          return !!at && Object.entries(said).every(([one, line]) => shows(line) === (one === name));
        },
        { name, said },
        { timeout: 5000 },
      )
      .catch(() => {});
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
    const row = await block(on).locator('[role="tablist"]').first().boundingBox();
    const width = on.viewportSize().width;
    expect(`the row of tabs inside the screen ${what}, got ${JSON.stringify(row)}`, row && row.x >= 0 && row.x + row.width <= width + 1);
    await rowHeld(on, block(on), what);
  };
  /**
   * The row of `one` scrolls only across, never up and down, with nothing of its own beside its tabs to scroll by
   * (card 1484: a tab a pixel taller than the row gave it a scrollbar after its last tab); and the open tab's line
   * stands on the rule under the row, where the row has no scrollbar under its tabs. Says how far it scrolls across.
   */
  const rowHeld = async (on, one, what) => {
    const row = await one.locator('.tabs-row').first().evaluate((at) => {
      const style = getComputedStyle(at);
      const top = at.closest('.tabs-top');
      const rule = top.getBoundingClientRect().bottom - parseFloat(getComputedStyle(top).borderBottomWidth);
      const chosen = at.querySelector('[role="tab"][aria-selected="true"]')?.getBoundingClientRect();
      const line = chosen ? parseFloat(getComputedStyle(at.querySelector('[role="tab"][aria-selected="true"]')).borderBottomWidth) : 0;
      return {
        overflowY: style.overflowY,
        upDown: at.scrollHeight - at.clientHeight,
        beside: at.offsetWidth - at.clientWidth,
        under: at.offsetHeight - at.clientHeight,
        across: at.scrollWidth - at.clientWidth,
        rule,
        bottom: chosen?.bottom,
        line,
      };
    });
    expect(`the row scrolling not up and down ${what}, got ${JSON.stringify(row)}`, row.upDown <= 0 && (row.overflowY === 'hidden' || row.overflowY === 'clip'));
    expect(`no scrollbar beside the row ${what}, got ${JSON.stringify(row)}`, row.beside === 0);
    if (row.under === 0) {
      expect(`the open tab's line on the rule ${what}, got ${JSON.stringify(row)}`, row.bottom !== undefined && Math.abs(row.bottom - row.rule) <= 0.5 && row.line >= 2);
    }
    return row;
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
  await hold('a Contents entry for a heading inside a hidden tab, in the editor at 1280', async () => {
    await entryTaken(ada, 'Later', 'Notes', 'in the editor at 1280');
    await open(ada, 'Notes', 'by the entry of a heading inside it in the editor');
    await ada.screenshot({ path: shot('03-contents-later') });
  });

  // ── `/tabs` puts in a block of three tabs, which saves itself ───────────
  const editor = ada.locator('.topic-post .ProseMirror');
  await editor.getByText('Under the tabs.', { exact: true }).click();
  await ada.keyboard.press('End');
  await ada.keyboard.type(' The end.');
  await ada.keyboard.press('Enter');
  await ada.keyboard.type('/tabs');
  await shown(ada.locator('.topic-post .block-menu').getByText('Tabs', { exact: true }), 'Tabs offered by the / menu');
  await ada.keyboard.press('Enter');
  // Typed in place (card 1486): a second row of three tabs, the caret in Notes, written in at once.
  const added = ada.locator('.topic-post .tabs-block').nth(1);
  await shown(added.locator('[role="tab"]').nth(2), 'the new block drawn as a row of three tabs');
  expect('the new tabs Notes, News and Markets', JSON.stringify(await added.getByRole('tab').allInnerTexts()) === JSON.stringify(['Notes', 'News', 'Markets']));
  await ada.keyboard.type('Bought milk.');
  await shown(added.locator('.tabs-panel:not([hidden])').getByText('Bought milk.', { exact: true }), 'the words typed in the new Notes');
  await ada.waitForFunction(() => document.querySelector('.topic-top .topic-saved')?.dataset.said === 'Saved', null, { timeout: 15000 });
  const body = JSON.parse((await cli('page', 'show', 'Thursday', '--json')).stdout).page?.data?.body ?? '';
  expect(`the new block saved as plain text, got ${JSON.stringify(body)}`, body.includes('The end.\n\n```tabs\n## Notes\nBought milk.\n\n## News\n\n## Markets\n```'));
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
  await hold('the link mark of the tab open, read at 1280', async () => {
    await tab(reader, 'News').click();
    const toNews = await markOf(reader, 'News', 'read at 1280');
    await laid(reader, 'read at 1280, the mark shown');
    await reader.screenshot({ path: shot('05-read-mark') });
    await tab(reader, 'Notes').click();
    await open(reader, 'Notes', 'chosen again before the link is followed');
    // Followed as a link from elsewhere is: the page read afresh at it.
    await reader.goto('about:blank');
    await reader.goto(toNews);
    await shown(block(reader).locator('[role="tablist"]'), 'the row after following the link');
    await open(reader, 'News', 'by the link its mark copies');
  });

  // ── On a phone ───────────────────────────────────────────────────────────
  const phone = await signedIn({ how: PHONE });
  await shown(block(phone).locator('[role="tablist"]'), 'the row of tabs on a phone');
  // The editor draws the block again once it has read the page, so the one scrolled to may be swapped under the
  // scrolling (train 177: "not attached to the DOM"): scrolled to again, as drawn now, a few times at most.
  for (let tries = 0; ; tries += 1) {
    try {
      await block(phone).scrollIntoViewIfNeeded({ timeout: 2000 });
      break;
    } catch (err) {
      if (tries >= 4 || !/not attached|detached/i.test(String(err))) throw err;
    }
  }
  await tab(phone, 'Markets').tap();
  await open(phone, 'Markets', 'tapped on a phone');
  await laid(phone, 'at 390');
  await phone.screenshot({ path: shot('06-phone') });
  await hold('a Contents entry for a heading inside a hidden tab, in the editor at 390', async () => {
    await entryTaken(phone, 'Later', 'Notes', 'in the editor at 390');
    await phone.screenshot({ path: shot('06-phone-later') });
  });
  await hold('the link mark of the tab open, read at 390', async () => {
    const phoneReader = await signedIn({ how: PHONE, reads: true });
    await shown(block(phoneReader).locator('[role="tablist"]'), 'the row read on a phone');
    await block(phoneReader).scrollIntoViewIfNeeded();
    await tab(phoneReader, 'Markets').tap();
    const toMarkets = await markOf(phoneReader, 'Markets', 'read at 390');
    await laid(phoneReader, 'read at 390, the mark shown');
    await phoneReader.screenshot({ path: shot('06-phone-mark') });
    await tab(phoneReader, 'Notes').tap();
    await phoneReader.goto('about:blank');
    await phoneReader.goto(toMarkets);
    await shown(block(phoneReader).locator('[role="tablist"]'), 'the row after following the link on a phone');
    await open(phoneReader, 'Markets', 'by the link its mark copies, on a phone');
  });

  // ── Friday: two blocks of the same tabs, a question in a tab, tabs in a tab ──
  await friday(DESK, 'at 1280');
  await friday(PHONE, 'at 390');

  // ── Saturday: twelve tabs, across on a phone and never up and down (card 1484) ──
  // Written and read: in the editor the + that adds a tab stands after the row, over none of its tabs (card 1529).
  for (const [how, what, reads] of [[DESK, 'at 1280', false], [PHONE, 'at 390', false], [DESK, 'read at 1280', true], [PHONE, 'read at 390', true]]) {
    await hold(`twelve tabs scrolling only across ${what}`, async () => {
      const on = await signedIn({ how, at: 'Saturday', reads });
      await shown(block(on).locator('[role="tab"]').nth(11), `twelve tabs ${what}`);
      // The editor draws the block again once it has read the page: scrolled to again, as drawn now (as on a phone above).
      for (let tries = 0; ; tries += 1) {
        try {
          await block(on).scrollIntoViewIfNeeded({ timeout: 2000 });
          break;
        } catch (err) {
          if (tries >= 4 || !/not attached|detached/i.test(String(err))) throw err;
        }
      }
      const first = await rowHeld(on, block(on), `of twelve tabs ${what}`);
      if (how === PHONE) expect(`twelve tabs wider than a phone, to scroll across, got ${JSON.stringify(first)}`, first.across > 0);
      // By the keyboard, which takes the row across to the last tab as it goes there.
      await tab(on, 'January').focus();
      await on.keyboard.press('End');
      await focused(on, 'December', `at the end of twelve ${what}`);
      await on.keyboard.press('Enter');
      await shown(block(on).locator('[role="tab"][aria-selected="true"][data-tab="December"]'), `December open ${what}`);
      const end = await block(on).locator('.tabs-row').evaluate((at) => at.scrollLeft);
      if (how === PHONE) expect(`the row scrolled across to December, got ${end}`, end > 0);
      await rowHeld(on, block(on), `of twelve tabs, December open, ${what}`);
      await laid(on, `on Saturday ${what}`);
      await on.screenshot({ path: shot(`08-saturday-${what.replace(/\W+/g, '-')}`) });
    });
  }

  // ── Sunday: written in place, each tab its own (card 1486) ─────────────
  await hold('words written in place in a tab', async () => {
    const on = await signedIn({ at: 'Sunday' });
    await shown(block(on).locator('[role="tab"]').nth(2), 'the three tabs of Sunday');
    const said = async () => JSON.parse((await cli('page', 'show', 'Sunday', '--json')).stdout).page?.data?.body ?? '';
    const shownIn = (name, line) => shown(block(on).locator(`.tabs-panel:not([hidden])`).getByText(line, { exact: true }), `${line} shown in ${name}`);
    /** What the daemon keeps of Sunday once the window says it saved, held to `holds`. */
    const until = async (what, holds, from = on) => {
      await from.waitForFunction(() => document.querySelector('.topic-top .topic-saved')?.dataset.said === 'Saved', null, { timeout: 15000 });
      const body = await said();
      expect(`${what}, got ${JSON.stringify(body)}`, holds(body));
      return body;
    };
    // Typed under Notes: kept in Notes, and saved there.
    await block(on).getByText('First note.', { exact: true }).click();
    await on.keyboard.press('End');
    await on.keyboard.type(' Typed here.');
    await shownIn('Notes', 'First note. Typed here.');
    await until('the words saved in Notes', (body) => body.includes('## Notes\nFirst note. Typed here.\n## Articles'));
    // Articles chosen and written in; Notes again, and Articles again, each with its own words.
    await tab(on, 'Articles').click();
    await shown(block(on).locator('[role="tab"][aria-selected="true"][data-tab="Articles"]'), 'Articles chosen');
    expect('Notes hidden with Articles chosen', !(await block(on).getByText('First note. Typed here.', { exact: true }).isVisible()));
    await block(on).getByText('An article.', { exact: true }).click();
    await on.keyboard.press('End');
    await on.keyboard.type(' More words.');
    await shownIn('Articles', 'An article. More words.');
    await tab(on, 'Notes').click();
    await shownIn('Notes', 'First note. Typed here.');
    await tab(on, 'Articles').click();
    await shownIn('Articles', 'An article. More words.');
    // Undo, the caret in Articles: what was typed there taken back, Notes keeping its words.
    await block(on).getByText('An article. More words.', { exact: true }).click();
    await on.keyboard.press('Control+z');
    await shownIn('Articles', 'An article.');
    await until('the words typed in Articles taken back and Notes kept', (body) => body.includes('## Notes\nFirst note. Typed here.\n## Articles\nAn article.\n## Tasks'));
    // The empty Tasks offers a line to write in.
    await tab(on, 'Tasks').click();
    const line = block(on).locator('.tabs-panel:not([hidden]) .writer-tab-words > p').first();
    await shown(line, 'a line to write in in the empty Tasks');
    const box = await line.boundingBox();
    expect(`the empty line tall enough to press, got ${JSON.stringify(box)}`, box && box.height >= 12);
    await line.click();
    await on.keyboard.type('Water the plants.');
    await shownIn('Tasks', 'Water the plants.');
    await until('the words saved in Tasks', (body) => body.includes('## Tasks\nWater the plants.\n```'));
    // No Edit as text at the row (card 1529): the block whole as text is in the menu of its grip.
    expect('no Edit as text at the row', (await block(on).getByRole('button', { name: 'Edit as text' }).count()) === 0);
    await on.screenshot({ path: shot('09-sunday-written') });
    await block(on).locator('.tabs-top').hover();
    await on.locator('.block-handle[data-shown="true"] .block-grip').first().click();
    await on.getByRole('menuitem', { name: 'Edit as text', exact: true }).click();
    const area = on.locator('.writer-laid-area');
    await shown(area, 'the block whole as text, from its grip');
    const whole = await area.inputValue();
    expect(`the block whole, its headings and words, got ${JSON.stringify(whole)}`, whole === '## Notes\nFirst note. Typed here.\n## Articles\nAn article.\n## Tasks\nWater the plants.');
    await on.screenshot({ path: shot('09-sunday-as-text') });
    await on.getByRole('button', { name: 'Cancel', exact: true }).click();
    await shown(block(on).locator('[role="tablist"]'), 'the row again after Cancel');
    await laid(on, 'on Sunday at 1280');
    // Two windows of hers writing in two tabs at once: both keep their words.
    const other = await signedIn({ at: 'Sunday' });
    await shown(block(other).locator('[role="tab"]').nth(2), 'Sunday in a second window');
    await tab(on, 'Notes').click();
    await tab(other, 'Tasks').click();
    await block(on).getByText('First note. Typed here.', { exact: true }).click();
    await block(other).getByText('Water the plants.', { exact: true }).click();
    await Promise.all([
      (async () => {
        await on.keyboard.press('End');
        await on.keyboard.type(' From one.', { delay: 20 });
      })(),
      (async () => {
        await other.keyboard.press('End');
        await other.keyboard.type(' From two.', { delay: 20 });
      })(),
    ]);
    await tab(on, 'Tasks').click();
    await shownIn('Tasks', 'Water the plants. From two.');
    await shown(block(other).locator('.tabs-panel').getByText('First note. Typed here. From one.', { exact: true }), 'the first window\'s words in the second', 'attached');
    // One of the two windows saves for both; a third that only reads follows the page and shows both once it is saved.
    const reader = await signedIn({ at: 'Sunday', reads: true });
    await shown(block(reader).getByText('First note. Typed here. From one.', { exact: true }), 'the first window\'s words saved, read', 'attached');
    await shown(block(reader).getByText('Water the plants. From two.', { exact: true }), 'the second window\'s words saved, read', 'attached');
    const both = await said();
    expect(`both windows' words kept by the daemon, got ${JSON.stringify(both)}`, both.includes('First note. Typed here. From one.') && both.includes('Water the plants. From two.'));
    await other.screenshot({ path: shot('09-sunday-two') });
  });

  // ── A `##` heading typed in a tab is a new tab at once (card 1486) ─────
  await hold('a heading typed in a tab a tab of its own', async () => {
    const on = await signedIn({ at: 'Sunday' });
    await shown(block(on).locator('[role="tab"]').nth(2), 'the three tabs of Sunday');
    await tab(on, 'Articles').click();
    await block(on).getByText('An article.', { exact: true }).click();
    await on.keyboard.press('End');
    await on.keyboard.press('Enter');
    await on.keyboard.type('## Ideas');
    // While its words are typed it is a heading in Articles, and the row is as it was.
    expect('no new tab while the heading is typed', (await block(on).getByRole('tab').count()) === 3);
    await on.keyboard.press('Enter');
    await on.keyboard.type('First idea.');
    await shown(block(on).locator('[role="tab"][aria-selected="true"][data-tab="Ideas"]'), 'Ideas a tab of its own, chosen, as Enter leaves its heading');
    const names = (await block(on).getByRole('tab').allInnerTexts()).map((one) => one.trim());
    expect(`the tabs Notes, Articles, Ideas and Tasks, got ${JSON.stringify(names)}`, JSON.stringify(names) === JSON.stringify(['Notes', 'Articles', 'Ideas', 'Tasks']));
    await shown(block(on).locator('.tabs-panel:not([hidden])').getByText('First idea.', { exact: true }), 'the words typed under it in Ideas');
    expect('no heading of Ideas left in its words', (await block(on).locator('.tabs-panel h2').count()) === 0);
    // Saved by whichever of her windows saves for them all: somebody who reads the page sees Ideas a tab with its words.
    const reader = await signedIn({ at: 'Sunday', reads: true });
    await shown(block(reader).locator('[role="tab"][data-tab="Ideas"]'), 'Ideas a tab for somebody who reads the page, once saved');
    await shown(block(reader).getByText('First idea.', { exact: true }), 'its words, read', 'attached');
    const body = JSON.parse((await cli('page', 'show', 'Sunday', '--json')).stdout).page?.data?.body ?? '';
    expect(`Ideas saved as a tab between Articles and Tasks, got ${JSON.stringify(body)}`, /## Articles\nAn article\.\n## Ideas\nFirst idea\.\n## Tasks\n/.test(body));
    await tab(on, 'Articles').click();
    await shown(block(on).locator('.tabs-panel:not([hidden])').getByText('An article.', { exact: true }), 'Articles with its own words alone');
    await laid(on, 'on Sunday with Ideas at 1280');
    await on.screenshot({ path: shot('10-sunday-heading-a-tab') });
  });

  // ── Tabs renamed, added, moved and removed where they stand (card 1529) ─────
  await hold('tabs changed where they stand', async () => {
    const on = await signedIn({ at: 'Sunday' });
    await shown(block(on).locator('[role="tab"]').nth(3), 'the four tabs of Sunday');
    const names = async () => (await block(on).getByRole('tab').allInnerTexts()).map((one) => one.trim()).join(', ');
    const are = async (what, wanted) => {
      for (let tries = 0; (await names()) !== wanted && tries < 100; tries += 1) await on.evaluate(() => new Promise((done) => requestAnimationFrame(done)));
      expect(`${what}: ${wanted}, got ${await names()}`, (await names()) === wanted);
    };
    const openIs = (name) => shown(block(on).locator(`[role="tab"][aria-selected="true"][data-tab="${name}"]`), `${name} open`);
    const line = () => block(on).locator('.tabs-rename');
    /** What the daemon keeps once somebody who only reads the page sees `first` its first tab: whichever of her windows saves for them all has. */
    const saysNow = async (what, first, holds) => {
      const reader = await signedIn({ at: 'Sunday', reads: true });
      await shown(block(reader).locator(`[role="tab"]:first-child[data-tab="${first}"]`), `${first} the first tab for somebody who reads the page, once saved`);
      const body = JSON.parse((await cli('page', 'show', 'Sunday', '--json')).stdout).page?.data?.body ?? '';
      expect(`${what}, got ${JSON.stringify(body)}`, holds(body));
    };
    // A double press: its name written where it stands, over its own tab; Escape leaves it, Enter keeps it.
    await tab(on, 'Articles').dblclick();
    await shown(line(), 'the name of Articles to write');
    const [field, over, next] = [await line().boundingBox(), await tab(on, 'Articles').boundingBox(), await block(on).locator('.tabs-top').boundingBox()];
    expect(`the field over its tab and inside the row, got ${JSON.stringify({ field, over, next })}`, Math.abs(field.x - over.x) < 2 && Math.abs(field.y - over.y) < 2 && field.x + field.width <= next.x + next.width + 1);
    await on.screenshot({ path: shot('11-sunday-renaming') });
    await on.keyboard.type('Nothing');
    await on.keyboard.press('Escape');
    await line().waitFor({ state: 'detached' });
    await are('the names left by Escape', 'Notes, Articles, Ideas, Tasks');
    // F2 from the keyboard, which is back on the tab.
    await on.keyboard.press('F2');
    await shown(line(), 'the name again by F2');
    await on.keyboard.type('Reading');
    await on.keyboard.press('Enter');
    await are('renamed', 'Notes, Reading, Ideas, Tasks');
    await openIs('Reading');
    await shown(block(on).locator('.tabs-panel:not([hidden])').getByText('An article.', { exact: true }), 'its words its own still');
    // The + after the last, shown as the row is pointed at: a tab of its own, its name to be written.
    await on.mouse.move(5, 5);
    const plus = block(on).getByRole('button', { name: 'Add a tab', exact: true });
    await block(on).locator('.tabs-top').hover();
    await on.waitForFunction(() => [...document.querySelectorAll('.tabs-add')].some((one) => getComputedStyle(one).opacity === '1'));
    const [add, last] = [await plus.boundingBox(), await tab(on, 'Tasks').boundingBox()];
    expect(`the + after the last tab and over none, got ${JSON.stringify({ add, last })}`, add.x >= last.x + last.width - 0.5);
    await plus.click();
    await shown(line(), 'the new tab\'s name to write');
    await on.keyboard.type('Goals');
    await on.keyboard.press('Enter');
    await are('added', 'Notes, Reading, Ideas, Tasks, Goals');
    await openIs('Goals');
    // Its menu, by a right press and by the keyboard.
    await tab(on, 'Goals').click({ button: 'right' });
    const menu = on.getByRole('menu', { name: 'Tab Goals', exact: true });
    await shown(menu, 'the menu of Goals');
    const offers = (await menu.getByRole('menuitem').allInnerTexts()).map((one) => one.trim()).join(', ');
    expect(`Rename, Move left and Remove for the last tab, got ${offers}`, offers === 'Rename, Move left, Remove');
    await on.screenshot({ path: shot('11-sunday-menu') });
    await menu.getByRole('menuitem', { name: 'Move left', exact: true }).click();
    await are('moved left', 'Notes, Reading, Ideas, Goals, Tasks');
    await openIs('Goals');
    await tab(on, 'Goals').focus();
    await on.keyboard.press('Shift+F10');
    await menu.getByRole('menuitem', { name: 'Remove', exact: true }).click();
    await are('an empty one removed at once', 'Notes, Reading, Ideas, Tasks');
    // One that holds words is asked of first.
    await tab(on, 'Ideas').click({ button: 'right' });
    await on.getByRole('menuitem', { name: 'Remove', exact: true }).click();
    await shown(on.getByRole('menuitem', { name: 'Remove Ideas', exact: true }), 'asked before Ideas goes');
    await on.screenshot({ path: shot('11-sunday-removing') });
    await on.getByRole('menuitem', { name: 'Keep it', exact: true }).click();
    await are('kept', 'Notes, Reading, Ideas, Tasks');
    await tab(on, 'Ideas').click({ button: 'right' });
    await on.getByRole('menuitem', { name: 'Remove', exact: true }).click();
    await on.getByRole('menuitem', { name: 'Remove Ideas', exact: true }).click();
    await are('removed', 'Notes, Reading, Tasks');
    // Dragged before the first, the line showing where it lands.
    const [from, to] = [await tab(on, 'Tasks').boundingBox(), await tab(on, 'Notes').boundingBox()];
    await on.mouse.move(from.x + from.width / 2, from.y + from.height / 2);
    await on.mouse.down();
    await on.mouse.move(to.x + 4, to.y + to.height / 2, { steps: 8 });
    await shown(block(on).locator('.tabs-drop'), 'the line where it lands');
    await on.screenshot({ path: shot('11-sunday-dragging') });
    await on.mouse.up();
    await are('dragged first', 'Tasks, Notes, Reading');
    await saysNow('the page with its tabs so, each with its words', 'Tasks', (body) => /## Tasks\nWater the plants\. From two\.\n+## Notes\nFirst note\. Typed here\. From one\.\n+## Reading\nAn article\.\n/.test(body) && !body.includes('Ideas'));
    await laid(on, 'on Sunday with its tabs changed');
    // On a phone the + is there with nothing pointing, and over nothing.
    const phone = await signedIn({ how: PHONE, at: 'Sunday' });
    await shown(block(phone).getByRole('button', { name: 'Add a tab', exact: true }), 'the + on a phone');
    await phone.screenshot({ path: shot('11-sunday-phone') });
  });

  await browser.close();
  if (problems.length) throw new Error(`errors in the page:\n${problems.join('\n')}`);
  if (missed.length) throw new Error(`${missed.length} held not:\n${missed.join('\n')}`);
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
