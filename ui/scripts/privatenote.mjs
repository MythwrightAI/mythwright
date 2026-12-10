// A private note on a member (card 1279).
//
//   DAEMON=../target/debug/factory node scripts/privatenote.mjs [out-dir]
//
// Ada, who owns the factory, and Nell, both in `general`. At 1280 and at a
// phone's width, Ada presses Nell's picture beside what Nell said, and Nell's
// details have a field labelled Private note with "Only you see this." under
// it, empty at first. Ada writes in it; it is saved as she types ("Saved."),
// and after the page is read again Nell's details have it still, as she wrote
// it (and at the phone's width, what she wrote at 1280 first). Nell, on a page
// of her own, opens her own details and Ada's: the field is there for her own
// notes, and empty, and nothing Ada wrote is anywhere on her page. Nothing of
// the field leaves the Tools panel or scrolls sideways. The environment
// variables are those of walkthrough.mjs.
import { execFile, spawn } from 'node:child_process';
import { mkdir, readdir, rm } from 'node:fs/promises';
import { homedir } from 'node:os';
import { join, resolve } from 'node:path';
import { promisify } from 'node:util';
import { chromium } from 'playwright-core';
import { toolsAtRest } from './drawer.mjs';
import { endsWithThis } from './ends.mjs';
import { unfoldChannels } from './folded.mjs';
import { saysWhere } from './where.ts';

const run = promisify(execFile);
const out = resolve(process.argv[2] ?? 'shots');
const binary = resolve(process.env.DAEMON ?? '../target/debug/factory');
const repo = resolve('..');
const data = join(out, 'privatenote-data');
const home = join(out, 'privatenote-home');
const hers = join(out, 'privatenote-home-nell');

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

let failed = null;
const pages = [];
try {
  await cli('register', '--email', 'ada@example.com', '--name', 'Ada', '--password', 'correct horse');
  await cli('tier', 'premium');
  const code = (await cli('invite', 'nell@example.com')).stdout.split('\n')[0].replace('invitation code: ', '').trim();
  await nell('register', '--email', 'nell@example.com', '--name', 'Nell', '--password', 'correct horse', '--invite', code);
  await cli('channel', 'create', 'general');
  await cli('channel', 'add', 'general', 'Nell');
  await nell('post', 'general', 'the medlar count');
  await cli('post', 'general', 'the quince ledger');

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
  const row = (one, called) =>
    one.getByRole('navigation', { name: 'Channels' }).locator('.grouped-channel', { has: one.locator('.nav-item .truncate', { hasText: new RegExp(`^${called}$`) }) });
  /** `general` open, at 1280, the Tools panel showing. */
  const inGeneral = async (one) => {
    await one.setViewportSize({ width: 1280, height: 860 });
    await one.locator('.rail').waitFor();
    if ((await one.getByRole('heading', { name: '# general' }).count()) === 0) {
      await unfoldChannels(one);
      await row(one, 'general').locator('.nav-item').first().click();
      await one.getByRole('heading', { name: '# general' }).waitFor();
    }
    if ((await one.locator('.context').count()) === 0) await one.getByRole('button', { name: 'Expand the tools panel' }).click();
    await toolsAtRest(one).waitFor();
  };
  /** Somebody's page, signed in, with `general` open. */
  const opened = async (email) => {
    const context = await browser.newContext({ viewport: { width: 1280, height: 860 }, colorScheme: process.env.SCHEME ?? 'dark' });
    const one = await context.newPage();
    pages.push(one);
    one.setDefaultTimeout(20_000);
    one.on('pageerror', (err) => problems.push(`${email}: ${err.message}`));
    await one.goto(url);
    await one.getByLabel('Email').fill(email);
    await one.getByLabel('Password').fill('correct horse');
    await one.getByRole('button', { name: 'Sign in', exact: true }).last().click();
    await inGeneral(one);
    return one;
  };
  const about = (one) => one.locator('.context .context-about');
  const note = (one) => about(one).getByLabel('Private note', { exact: true });
  /** The details of whoever said `words` in `general`, read by pressing their picture, at `width`. */
  const readAbout = async (one, words, who, width) => {
    await inGeneral(one);
    await one.setViewportSize({ width, height: 860 });
    const said = one.locator('.split > .messages > .message', { hasText: words }).last();
    if (width < 600) {
      // At a phone's width the Tools panel has the screen; its way back shows the channel, where the picture is.
      await one.getByRole('button', { name: 'Back to the channel' }).click();
      await one.locator('.context').waitFor({ state: 'detached' });
    }
    await said.locator('.avatar').first().click();
    await about(one).locator('.context-card-title', { hasText: who }).waitFor();
    // At rest where it slid in, so that what is measured and pictured is where it stays.
    await toolsAtRest(one).waitFor();
    await note(one).waitFor();
    await one.waitForFunction(() => !document.querySelector('.private-note-text')?.disabled);
  };
  /** The field and its line inside the Tools panel, and nothing scrolling sideways. */
  const boxed = async (one, what) => {
    const [panel, field] = await Promise.all([one.locator('.context').boundingBox(), one.locator('.private-note').boundingBox()]);
    expect(`${what}: the note inside the Tools panel (${JSON.stringify(field)} in ${JSON.stringify(panel)})`, panel && field && field.x >= panel.x - 0.5 && field.x + field.width <= panel.x + panel.width + 0.5);
    const hint = (await about(one).locator('.private-note-hint').innerText()).trim();
    expect(`${what}: "Only you see this." under it, got "${hint}"`, hint.startsWith('Only you see this.'));
    const sideways = await one.evaluate(() => document.documentElement.scrollWidth - window.innerWidth);
    expect(`${what}: nothing scrolling sideways, got ${sideways}px`, sideways <= 0);
  };

  const page = await opened('ada@example.com');
  const theirs = await opened('nell@example.com');
  let before = '';
  for (const width of (process.env.WIDTHS ?? '1280,390').split(',').map(Number)) {
    const words = `Nell keeps the medlar count; ask her on Tuesdays (${width}).`;
    // ── Ada writes a note on Nell, saved as she types ───────────────────────────────────────
    await readAbout(page, 'the medlar count', 'Nell', width);
    await boxed(page, `Ada at ${width}`);
    const was = await note(page).inputValue();
    expect(`Ada's note on Nell to be "${before}" before she writes at ${width}, got "${was}"`, was === before);
    await note(page).fill(words);
    await about(page).locator('.private-note-said', { hasText: 'Saved.' }).waitFor();
    await page.screenshot({ path: `${out}/privatenote-${width}-1-written.png` });

    // ── Read again, the note is kept ───────────────────────────────────────────────────────
    await page.reload();
    await readAbout(page, 'the medlar count', 'Nell', width);
    const kept = await note(page).inputValue();
    expect(`Ada's note to be kept after the page is read again at ${width}, got "${kept}"`, kept === words);
    await page.screenshot({ path: `${out}/privatenote-${width}-2-kept.png` });
    before = words;

    // ── Nell sees no note of Ada's: her own details, and Ada's, have the field empty ──────────
    await theirs.reload();
    await readAbout(theirs, 'the medlar count', 'Nell', width);
    await boxed(theirs, `Nell at ${width}`);
    expect(`Nell's own details to have no note, got "${await note(theirs).inputValue()}"`, (await note(theirs).inputValue()) === '');
    await theirs.screenshot({ path: `${out}/privatenote-${width}-3-nell-own.png` });
    await readAbout(theirs, 'the quince ledger', 'Ada', width);
    expect(`Nell's details of Ada to have no note, got "${await note(theirs).inputValue()}"`, (await note(theirs).inputValue()) === '');
    const anywhere = await theirs.evaluate(() => document.body.innerText + [...document.querySelectorAll('textarea, input')].map((one) => one.value).join(' '));
    expect(`nothing Ada wrote to be on Nell's page at ${width}`, !anywhere.includes('medlar count;') && !anywhere.includes('Tuesdays'));
    await theirs.screenshot({ path: `${out}/privatenote-${width}-4-nell-of-ada.png` });
  }

  // ── Cleared, it is gone, and stays gone after the page is read again ─────────────────────
  await readAbout(page, 'the medlar count', 'Nell', 1280);
  await note(page).fill('');
  await about(page).locator('.private-note-said', { hasText: 'Saved.' }).waitFor();
  await page.reload();
  await readAbout(page, 'the medlar count', 'Nell', 1280);
  expect(`the note cleared to stay cleared, got "${await note(page).inputValue()}"`, (await note(page).inputValue()) === '');

  console.log('privatenote: a private note on a member, saved as it is typed, kept, and seen by nobody but its writer, at 1280 and 390');
  await browser.close();
  if (problems.length) throw new Error(`errors in the page:\n${problems.join('\n')}`);
} catch (err) {
  failed = err;
  for (const [index, one] of pages.entries()) await one.screenshot({ path: `${out}/privatenote-failed-${index}.png` }).catch(() => {});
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
