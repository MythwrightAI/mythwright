// A question's long list of choices (cards 1479, 1480): choices put under
// headings drawn as sections, each folded past six; past twelve, a box above
// them finds a choice by its words; keys as in any grid of choices; as many
// choices as the factory's `decide.most`, raised from a terminal; and the
// conductor's note under an agent's message of many choices under none.
//
//   DAEMON=../target/debug/factory node scripts/decidelong.mjs [out-dir]
//
// Ada owns the factory and made the channel palette, with scout, an agent
// from outside, in it. scout asks which colour, forty choices in five groups:
// Ada sees five sections under their headings, six of each group's eight shown
// and `2 more`, and a box to find one. She types `metal 5`: only Metal 5 is
// left, and Enter chooses it. She empties the box, presses 3 among the choices
// and Warm 3 is chosen, then opens the rest of Cool and chooses Cool 8 from her
// terminal by its group and words (`Cool/Cool 8`). scout then asks with
// fourteen choices under no heading: the conductor answers under its message,
// addressed to it, and the block is answered as it is. A question of a hundred
// and one choices says it is not answered as written, naming `decide.most`;
// raised to 150 from her terminal, it is drawn as its sections and answered. At
// a phone's width every choice is inside the screen. Judged by what the page
// shows, never by a longer wait. The environment variables are those of
// walkthrough.mjs (`SCHEME`, `LOOK`).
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
const data = join(out, 'decidelong-data');
const home = join(out, 'decidelong-home');
const outside = join(out, 'decidelong-home-scout');
const looked = `${process.env.LOOK ? '-looked' : ''}${process.env.SCHEME === 'light' ? '-light' : ''}`;

const GROUPS = ['Warm', 'Cool', 'Earth', 'Metal', 'Neon'];
const PICK = ['Which colour should the editor open with?', '', '```decide', 'name: colour', ...GROUPS.flatMap((group) => [`group: ${group}`, ...Array.from({ length: 8 }, (_, nth) => `${group} ${nth + 1}`)]), '```'].join('\n');
const PLAIN = ['Which panel first?', '', '```decide', 'name: plain', ...Array.from({ length: 14 }, (_, nth) => `Panel ${nth + 1}`), '```'].join('\n');
const TOO = ['Which tile?', '', '```decide', 'name: tile', ...Array.from({ length: 101 }, (_, nth) => `Tile ${nth + 1}`), '```'].join('\n');

await mkdir(out, { recursive: true });
for (const dir of [data, home, outside]) await rm(dir, { recursive: true, force: true });
for (const dir of [home, outside]) await mkdir(dir, { recursive: true });
const as = (dir) => ({ ...process.env, HOME: dir, XDG_CONFIG_HOME: join(dir, 'config'), XDG_DATA_HOME: join(dir, 'share') });
const env = as(home);
const daemon = spawn(binary, ['serve', '--workspace', 'off', '--data', data, '--listen', '127.0.0.1:0', '--adapter', 'builtin'], { cwd: repo, env, stdio: ['ignore', 'pipe', 'inherit'] });
endsWithThis(daemon);
const url = await saysWhere(daemon);
const cli = (...args) => run(binary, [...args, '--url', url], { cwd: repo, env });
/** The agent's own command line, from a home of its own. */
const scout = (...args) => run(binary, ['--as', 'scout', ...args, '--url', url], { cwd: repo, env: as(outside) });
/** A command of the agent's own home handed `said` on standard input. */
const handed = (said, ...args) =>
  new Promise((done) => {
    const child = spawn(binary, [...args, '--url', url], { cwd: repo, env: as(outside), stdio: ['pipe', 'pipe', 'pipe'] });
    let printed = '';
    for (const stream of [child.stdout, child.stderr]) stream.on('data', (chunk) => (printed += chunk));
    child.on('close', (code) => done({ ok: code === 0, said: printed }));
    child.stdin.end(`${said}\n`);
  });

let failed = null;
let shownLast = null;
try {
  await cli('register', '--email', 'ada@example.com', '--name', 'Ada', '--password', 'correct horse');
  const invited = (await cli('agent', 'invite', 'scout', '--template', 'helper')).stdout;
  const invitation = invited.split('\n').find((line) => line.trim().startsWith('enrol_'))?.trim();
  const joined = await handed(invitation, 'agent', 'join');
  if (!joined.ok) throw new Error(`expected the agent to join, got ${joined.said}`);
  await cli('channel', 'create', 'palette');
  await cli('channel', 'add', 'palette', 'scout');
  const post = async (body) => {
    const posted = JSON.parse((await scout('post', 'palette', body, '--json')).stdout);
    return { id: posted.id ?? posted.message?.id, channel: posted.channel ?? posted.message?.channel };
  };
  const pick = await post(PICK);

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
  const context = await browser.newContext({ viewport: { width: 1280, height: 860 }, colorScheme: process.env.SCHEME ?? 'dark' });
  const page = await context.newPage();
  shownLast = page;
  page.on('pageerror', (err) => problems.push(err.message));
  await page.goto(url);
  await page.getByLabel('Email').fill('ada@example.com');
  await page.getByLabel('Password').fill('correct horse');
  await page.getByRole('button', { name: 'Sign in', exact: true }).last().click();
  await shown(page.locator('.rail'), 'the client, signed in');

  const said = page.locator('.message', { hasText: 'Which colour should the editor open with?' });
  const colour = said.locator('.decide[data-block="colour"]');
  const marked = async (block, want, what) => shown(block.and(page.locator(`[data-chosen="${want}"]`)), `${what}: ${want} chosen`);

  // ── Five sections under their headings, folded past six, with a box ─────
  await page.goto(`${url}/channels/${encodeURIComponent(pick.channel)}`);
  await shown(colour.locator('.decide-section').nth(4), 'the five groups drawn as sections');
  const headings = await colour.locator('.decide-group > span:first-child').allTextContents();
  expect(`the headings in order: ${headings}`, headings.join(',') === GROUPS.join(','));
  expect('six of each eight shown', (await colour.locator('.decide-section[data-group="Warm"] button.decide-choice').count()) === 6);
  await shown(colour.locator('.decide-section[data-group="Warm"] .decide-more', { hasText: '2 more' }), 'the rest of Warm folded');
  const find = colour.getByRole('searchbox');
  await shown(find, 'the box to find a choice');
  await page.screenshot({ path: `${out}/decidelong-01-sections${looked}.png` });

  // ── Found by its words, chosen by Enter ─────────────────────────────────
  await find.fill('metal 5');
  await shown(colour.locator('button.decide-choice').first().and(page.locator('[data-choice="Metal 5"]')), 'Metal 5 found first');
  expect('only Metal 5 left', (await colour.locator('button.decide-choice').count()) === 1);
  await page.screenshot({ path: `${out}/decidelong-02-found${looked}.png` });
  await find.press('Enter');
  await marked(colour, 'Metal 5', 'the colour, found');

  // ── By its key, among what is shown ─────────────────────────────────────
  await find.press('Escape');
  await shown(colour.locator('.decide-section').nth(4), 'every section again once the box is empty');
  await colour.locator('button.decide-choice').first().focus();
  await page.keyboard.press('3');
  await marked(colour, 'Warm 3', 'the colour, by its key');
  // The choice pressed by its key keeps the keyboard once its answer is sent: its button is disabled meanwhile.
  await shown(colour.locator('button.decide-choice[data-choice="Warm 3"]:focus'), 'the keyboard back on Warm 3 once its answer is sent');
  await page.keyboard.press('ArrowDown');
  const focused = await page.evaluate(() => document.activeElement?.getAttribute('data-choice'));
  expect(`the arrow moving down a row of Warm, two columns of six: ${focused}`, focused === 'Warm 5');

  // ── The rest of a group, and a choice by its group and words ────────────
  await colour.locator('.decide-section[data-group="Cool"] .decide-more').click();
  expect('all eight of Cool once opened', (await colour.locator('.decide-section[data-group="Cool"] button.decide-choice').count()) === 8);
  await cli('decide', pick.id, 'colour', 'Cool/Cool 8');
  await page.reload();
  await marked(colour, 'Cool 8', 'the colour, from her terminal by its group and words');
  const wide = await pageCrowded(page, '.message .decide');
  expect(`nothing of a question over anything else: ${wide.join('; ')}`, wide.length === 0);

  // ── The conductor's note under an agent's long list under no heading ───
  const plain = await post(PLAIN);
  const asked = page.locator('.message', { hasText: 'Which panel first?' });
  await shown(asked.locator('button.replies', { hasText: '1 reply' }), "the conductor's note under scout's message");
  const thread = (await cli('read', 'palette', '--thread', plain.id)).stdout;
  expect(`the conductor's note to scout under its message: ${thread}`, thread.includes('@scout') && thread.includes('14 choices') && thread.includes('group:'));
  await shown(asked.locator('.decide[data-block="plain"] .decide-find'), 'fourteen choices drawn with a box to find one');
  await asked.getByRole('radio', { name: 'Panel 14' }).click();
  await marked(asked.locator('.decide[data-block="plain"]'), 'Panel 14', 'the block answered as it was posted');

  // ── Past the factory's most, refused until it is raised ─────────────────
  const too = await post(TOO);
  const tile = page.locator('.message', { hasText: 'Which tile?' }).locator('.decide[data-block="tile"]');
  await shown(tile.locator('.decide-wrong', { hasText: 'decide.most' }), 'a hundred and one choices not answered as written, naming the setting');
  const refused = await cli('decide', too.id, 'tile', 'Tile 101').catch((error) => error);
  expect(`her terminal refused too: ${refused.stderr}`, refused instanceof Error && `${refused.stderr}`.includes('decide.most'));
  await page.screenshot({ path: `${out}/decidelong-03-too-many${looked}.png` });
  const set = (await cli('decide', '--set', 'most=150')).stdout;
  expect(`the setting raised: ${set}`, set.includes('decide.most = 150'));
  await page.reload();
  await shown(tile.locator('.decide-find'), 'the hundred and one drawn with a box once the setting is raised');
  expect('nothing wrong said once raised', (await tile.locator('.decide-wrong').count()) === 0);
  await cli('decide', too.id, 'tile', 'Tile 101');

  // ── At a phone's width ──────────────────────────────────────────────────
  await page.setViewportSize({ width: 390, height: 800 });
  await page.reload();
  await shown(colour, "the colour at a phone's width");
  await colour.scrollIntoViewIfNeeded();
  const missed = await colour.locator('button.decide-choice').evaluateAll((all) =>
    all.flatMap((one) => {
      const box = one.getBoundingClientRect();
      const inside = box.left >= 0 && box.right <= window.innerWidth;
      return inside ? [] : [`${one.textContent} at ${box.left}..${box.right}`];
    }),
  );
  expect(`every choice inside the screen at a phone's width: ${missed.join('; ')}`, missed.length === 0);
  const narrow = await pageCrowded(page, '.message .decide');
  expect(`nothing of a question over anything else at a phone's width: ${narrow.join('; ')}`, narrow.length === 0);
  await page.screenshot({ path: `${out}/decidelong-04-phone${looked}.png` });

  expect(`no errors on the page: ${problems.join('; ')}`, problems.length === 0);
  await browser.close();
} catch (error) {
  failed = error;
  if (shownLast) await shownLast.screenshot({ path: `${out}/decidelong-failed${looked}.png` }).catch(() => {});
} finally {
  daemon.kill('SIGTERM');
  await new Promise((gone) => daemon.on('exit', gone));
  for (const dir of [data, home, outside]) await rm(dir, { recursive: true, force: true });
}
if (failed) {
  console.error(failed);
  process.exit(1);
}
console.log(`decidelong: all good; pictures in ${out}`);
