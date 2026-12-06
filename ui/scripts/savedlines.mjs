// A line of the inbox saved to come back to (card 992).
//
//   DAEMON=../target/debug/factory node scripts/savedlines.mjs [out-dir]
//
// Ada is told something by a blueprint (a told line, as the nightly
// release's is), and Nell writes her a conversation (a line of something
// said). In her inbox each line has a bookmark beside its Put away: she
// saves the told line from it (filled, and said Remove from saved), and
// the conversation's by keys (s, with the keyboard on the line), which saves
// its latest message, so that the message's own bookmark in the channel is filled
// too. Saved at the head of the inbox counts two items. She puts the told
// line away: it leaves the box and stays on Saved, listed with who told it
// and its words beside the message; pressed there, it opens its own page.
// She takes it off Saved from there and the list holds the message alone.
// At a phone's width the bookmark beside Put away is a finger's size inside
// the screen, and takes the message off Saved with a touch, which her other
// page follows. The environment
// variables are those of walkthrough.mjs.
import { execFile, spawn } from 'node:child_process';
import { mkdir, readdir, rm } from 'node:fs/promises';
import { homedir } from 'node:os';
import { join, resolve } from 'node:path';
import { promisify } from 'node:util';
import { chromium } from 'playwright-core';
import { blueprint, loaded } from './behaved.mjs';
import { sideSettled } from './drawer.mjs';
import { endsWithThis } from './ends.mjs';
import { saysWhere } from './where.ts';

const run = promisify(execFile);
const out = resolve(process.argv[2] ?? 'shots');
const binary = resolve(process.env.DAEMON ?? '../target/debug/factory');
const repo = resolve('..');
const data = join(out, 'savedlines-data');
const home = join(out, 'savedlines-home');
const hers = join(out, 'savedlines-home-nell');

await mkdir(out, { recursive: true });
for (const dir of [data, home, hers]) await rm(dir, { recursive: true, force: true });
for (const dir of [home, hers]) await mkdir(dir, { recursive: true });
// The daemon and each command line are given a home of their own, so that nothing here reads or writes what a
// factory already on this machine keeps.
const as = (dir) => ({ ...process.env, HOME: dir, XDG_CONFIG_HOME: join(dir, 'config'), XDG_DATA_HOME: join(dir, 'share') });
const daemon = spawn(binary, ['serve', '--workspace', 'off', '--data', data, '--listen', '127.0.0.1:0', '--adapter', 'builtin'], { cwd: repo, env: as(home), stdio: ['ignore', 'pipe', 'inherit'] });
endsWithThis(daemon);
const url = await saysWhere(daemon);
const cli = (...args) => run(binary, [...args, '--url', url], { cwd: repo, env: as(home) });
const nell = (...args) => run(binary, [...args, '--url', url], { cwd: repo, env: as(hers) });

// Tells whoever applied it what it is handed, as a blueprint tells somebody something.
const TELLS = blueprint({
  name: 'tells',
  holds: ['inbox'],
  takes: [{ name: 'says', kind: 'text', sentence: 'What it tells.' }],
  steps: [{ key: 'tell', do: 'inbox.tell', with: ({ about }) => ({ to: 'applier', says: about.says, why: 'built' }) }],
});
const NIGHTLY = 'The nightly release went out.';

let failed = null;
const pages = [];
try {
  await cli('register', '--email', 'ada@example.com', '--name', 'Ada', '--password', 'correct horse');
  await cli('tier', 'premium');
  const code = (await cli('invite', 'nell@example.com')).stdout.split('\n')[0].replace('invitation code: ', '').trim();
  await nell('register', '--email', 'nell@example.com', '--name', 'Nell', '--password', 'correct horse', '--invite', code);
  await loaded(cli, home, TELLS);
  await cli('apply', 'tells', '--key', 'one', '--param', `says=${NIGHTLY}`);
  await nell('to', 'Ada', '--subject', 'The till', 'the', 'till', 'is', 'short');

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
  /** Waits until `got` comes to `wanted`, saying what it came to where it does not. */
  const until = async (what, got, wanted) => {
    const ends = Date.now() + 10_000;
    let now = await got();
    while (now !== wanted && Date.now() < ends) {
      await new Promise((later) => setTimeout(later, 50));
      now = await got();
    }
    expect(`${what} to be "${wanted}", got "${now}"`, now === wanted);
  };
  const signIn = async (one, tap) => {
    await one.goto(url);
    await one.getByLabel('Email').fill('ada@example.com');
    await one.getByLabel('Password').fill('correct horse');
    const signs = one.getByRole('button', { name: 'Sign in', exact: true }).last();
    await (tap ? signs.tap() : signs.click());
    // On a phone the rail is put away with the side panel until it is brought out.
    await one.locator('.rail').waitFor({ state: tap ? 'attached' : 'visible' });
  };
  const box = (one) => one.getByRole('navigation', { name: 'Inbox' });
  const told = (one) => box(one).locator('.inbox-line[data-kind="told"]');
  const talked = (one) => box(one).locator('.inbox-line[data-kind="conversation"]');
  const pressed = (line) => line.locator('.inbox-save').getAttribute('aria-pressed');

  // ── Ada saves the told line from its bookmark, and the conversation's by keys ─────────────────────────
  const context = await browser.newContext({ viewport: { width: 1280, height: 860 }, colorScheme: process.env.SCHEME ?? 'dark' });
  const page = await context.newPage();
  pages.push(page);
  page.setDefaultTimeout(20_000);
  page.on('pageerror', (err) => problems.push(err.message));
  await signIn(page, false);
  await page.locator('.rail .rail-inbox').click();
  await told(page).waitFor();
  await talked(page).waitFor();
  await page.screenshot({ path: `${out}/savedlines-0-before.png` });
  await told(page).hover();
  const bookmark = told(page).locator('.inbox-save');
  expect('the bookmark just before Put away', await told(page).locator('.inbox-acts').evaluate((acts) => acts.querySelector('.inbox-save')?.nextElementSibling?.classList.contains('inbox-away') === true));
  const [mark, away] = [await bookmark.boundingBox(), await told(page).locator('.inbox-away').boundingBox()];
  expect(`the bookmark beside Put away and as large (${JSON.stringify(mark)} ${JSON.stringify(away)})`, mark && away && Math.abs(mark.y - away.y) < 1 && Math.abs(mark.height - away.height) < 1 && mark.x + mark.width <= away.x + 1);
  expect(`its tip to say what it does, got "${await bookmark.getAttribute('title')}"`, (await bookmark.getAttribute('title')).startsWith('Save for later (s)'));
  await bookmark.click();
  await until('the told line saved, its bookmark pressed', () => pressed(told(page)), 'true');
  expect('its name to say it takes it off now', (await bookmark.getAttribute('aria-label')).startsWith('Remove from saved'));
  await page.screenshot({ path: `${out}/savedlines-1-saved.png` });
  await talked(page).locator('.inbox-open').focus();
  await page.keyboard.press('s');
  await until("s to save the conversation's line", () => pressed(talked(page)), 'true');
  const entry = box(page).locator('.saved-entry');
  await until('the Saved line to count two', () => entry.getAttribute('aria-label'), 'Saved: 2 items');
  // Saved as its message: the message's own bookmark in the channel is filled too.
  await talked(page).locator('.inbox-open').click();
  const message = page.locator('.split > .messages > .message', { hasText: 'the till is short' });
  await message.waitFor();
  await until("the message's own bookmark", () => message.locator('[data-act="save"]').getAttribute('aria-pressed'), 'true');

  // ── Put away, the told line leaves the box and stays on Saved ─────────────────────────────────
  await told(page).hover();
  await told(page).locator('.inbox-away').click();
  await told(page).waitFor({ state: 'detached' });
  await entry.click();
  const list = page.getByRole('navigation', { name: 'Saved' });
  const words = () => list.locator('.saved-line .inbox-words').allInnerTexts().then((all) => all.sort().join(' | '));
  await until('the Saved list', words, `${NIGHTLY} | the till is short`);
  const kept = list.locator('.saved-line[data-line]');
  expect(`who told it, got "${await kept.locator('.inbox-from').innerText()}"`, (await kept.locator('.inbox-from').innerText()).length > 0);
  await page.screenshot({ path: `${out}/savedlines-2-list.png` });
  await kept.locator('.inbox-open').click();
  await page.locator('.inbox-page .inbox-page-words', { hasText: NIGHTLY }).waitFor();
  // Taken off from the list: the message alone is left.
  await kept.hover();
  await kept.getByRole('button', { name: /^Remove from saved: / }).click();
  await until('the Saved list after one is taken off', words, 'the till is short');
  await list.getByRole('button', { name: 'Back to the inbox' }).click();
  await until('the Saved line to count one', () => box(page).locator('.saved-entry').getAttribute('aria-label'), 'Saved: 1 item');
  await page.screenshot({ path: `${out}/savedlines-3-taken-off.png` });

  // ── At a phone's width the bookmark is a finger's size, and a touch takes the message off ─────────
  const phoneContext = await browser.newContext({ viewport: { width: 390, height: 844 }, isMobile: true, hasTouch: true, deviceScaleFactor: 2, colorScheme: process.env.SCHEME ?? 'dark' });
  const phone = await phoneContext.newPage();
  pages.push(phone);
  phone.setDefaultTimeout(20_000);
  phone.on('pageerror', (err) => problems.push(`phone: ${err.message}`));
  await signIn(phone, true);
  // On a phone the side panel starts put away, and the rail comes with it.
  await phone.getByRole('button', { name: 'Expand the side panel', exact: true }).tap();
  await sideSettled(phone);
  await phone.locator('.rail .rail-inbox').tap();
  await talked(phone).waitFor();
  const small = talked(phone).locator('.inbox-save');
  await small.waitFor({ state: 'visible' });
  const smallBox = await small.boundingBox();
  expect(`the bookmark inside the screen and a finger's size (${JSON.stringify(smallBox)})`, smallBox.x >= 0 && smallBox.x + smallBox.width <= 390.5 && smallBox.width >= 36 && smallBox.height >= 36);
  expect('filled, since its message is saved', (await pressed(talked(phone))) === 'true');
  await phone.screenshot({ path: `${out}/savedlines-4-phone.png` });
  await small.tap();
  await until('a touch to take it off Saved', () => pressed(talked(phone)), 'false');
  await until("Ada's other page to follow", () => pressed(talked(page)), 'false');

  console.log('savedlines: a told line saved from its bookmark beside Put away, a conversation\'s line by s as its message, the told one kept on Saved once put away and opened from there, taken off; at a phone\'s width a touch');
  await browser.close();
  if (problems.length) throw new Error(`errors in the page:\n${problems.join('\n')}`);
} catch (err) {
  failed = err;
  for (const [index, one] of pages.entries()) await one.screenshot({ path: `${out}/savedlines-failed-${index}.png` }).catch(() => {});
} finally {
  daemon.kill('SIGTERM');
  await new Promise((gone) => daemon.on('exit', gone));
  for (const dir of [data, home, hers]) await rm(dir, { recursive: true, force: true });
}
if (failed) {
  console.error(failed);
  process.exit(1);
}
console.log(`pictures are in ${out}`);
