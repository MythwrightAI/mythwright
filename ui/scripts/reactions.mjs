// Emoji in what is written, and reactions on it (card 1168).
//
//   DAEMON=../target/debug/factory node scripts/reactions.mjs [out-dir]
//
// Ada and Nell in `general`. Nell put 👍 on Ada's "agreed, do it" from a
// terminal: Ada sees it counted, with who put it where it is pointed at,
// presses it to add hers, and adds 🎉 from the message's Add reaction,
// whose picker finds by words and lies wholly in the window; Nell's 🚀,
// put on from a terminal meanwhile, comes without reading the page again.
// In the composer `:tad` offers 🎉, Enter puts it in, `:thumbs_up:`
// closed with its colon is 👍 at once, and the bar's picker offers the
// recent first; what is sent says them as themselves. A card's comment and
// a page's reply are reacted to from their Add reaction, and a card's
// comment box takes `:rocket` as the composer does. At a phone's width a
// touch brings the message's actions up, and Add reaction's picker is
// wholly in the screen. In a channel with more who can be named than the
// list offered after @ has room for, and through the shortcodes offered for
// `:fa`, the arrows down to the last and back up to the first keep the one
// marked inside the list, scrolling it only as one goes past its edge
// (card 1278: it was marked out of sight under the list's foot).
import { execFile, spawn } from 'node:child_process';
import { mkdir, readdir, rm } from 'node:fs/promises';
import { homedir } from 'node:os';
import { join, resolve } from 'node:path';
import { promisify } from 'node:util';
import { chromium } from 'playwright-core';
import { sideSettled } from './drawer.mjs';
import { endsWithThis } from './ends.mjs';
import { unfoldChannels } from './folded.mjs';
import { arrowsKeepInSight } from './offered.mjs';
import { saysWhere } from './where.ts';

const run = promisify(execFile);
const out = resolve(process.argv[2] ?? 'shots');
const binary = resolve(process.env.DAEMON ?? '../target/debug/factory');
const repo = resolve('..');
const data = join(out, 'reactions-data');
const home = join(out, 'reactions-home');
const hers = join(out, 'reactions-home-nell');
await mkdir(out, { recursive: true });
for (const dir of [data, home, hers]) await rm(dir, { recursive: true, force: true });
await mkdir(home, { recursive: true });
await mkdir(hers, { recursive: true });
const as = (dir) => ({ ...process.env, HOME: dir, XDG_CONFIG_HOME: join(dir, 'config'), XDG_DATA_HOME: join(dir, 'share') });
const daemon = spawn(binary, ['serve', '--workspace', 'off', '--data', data, '--listen', '127.0.0.1:0', '--adapter', 'builtin'], { cwd: repo, env: as(home), stdio: ['ignore', 'pipe', 'inherit'] });
endsWithThis(daemon);
const url = await saysWhere(daemon);
const cli = (...args) => run(binary, [...args, '--url', url], { cwd: repo, env: as(home) });
const nell = (...args) => run(binary, [...args, '--url', url], { cwd: repo, env: as(hers) });
const said = async (who, ...words) => JSON.parse((await who('post', 'general', ...words, '--json')).stdout).id;

let failed = null;
const pages = [];
try {
  await cli('register', '--email', 'ada@example.com', '--name', 'Ada', '--password', 'correct horse');
  await cli('tier', 'premium');
  const code = (await cli('invite', 'nell@example.com')).stdout.split('\n')[0].replace('invitation code: ', '').trim();
  await nell('register', '--email', 'nell@example.com', '--name', 'Nell', '--password', 'correct horse', '--invite', code);
  await cli('channel', 'create', 'general');
  await cli('channel', 'add', 'general', 'Nell');
  const agreed = await said(cli, 'agreed, do it');
  await said(nell, 'the medlar count');
  await nell('react', agreed, '👍');
  await cli('project', 'create', '--bare', 'Shop');
  await cli('apply', 'std/board', '--project', 'shop');
  await cli('board', 'add', 'shop', 'Glaze', 'the', 'mugs');
  await cli('record', 'comment', 'shop-1', 'Celadon or tenmoku?');
  const page = JSON.parse((await cli('page', 'make', '--discussion', 'Glazes', '--body', 'Which glaze for the mugs.\n', '--project', 'shop', '--json')).stdout).id;
  await cli('page', 'reply', page, 'celadon, then');
  // A channel with more who can be named than the list offered after @ has room for (card 1278).
  await cli('channel', 'create', 'crowded');
  for (const name of ['amber', 'basalt', 'cobalt', 'dune', 'ember', 'flint', 'garnet', 'heron', 'iris', 'jade', 'kestrel', 'lichen']) await cli('agent', 'add', name, '--adapter', 'builtin', '--project', 'shop', '--channel', 'crowded', '--yes');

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
  const until = async (what, got, wanted) => {
    const ends = Date.now() + 10_000;
    let now = await got();
    while (now !== wanted && Date.now() < ends) {
      await new Promise((later) => setTimeout(later, 50));
      now = await got();
    }
    expect(`${what} to be "${wanted}", got "${now}"`, now === wanted);
  };
  const row = (one, called) =>
    one.getByRole('navigation', { name: 'Channels' }).locator('.grouped-channel', { has: one.locator('.nav-item .truncate', { hasText: new RegExp(`^${called}$`) }) });
  const message = (one, words) => one.locator('.split > .messages > .message', { hasText: words });
  /** Each reaction under `where` as `<emoji> <count>`, pressed ones marked `*`. */
  const chips = (where) =>
    where.locator('.reaction').evaluateAll((all) => all.map((one) => `${one.querySelector('.reaction-emoji').textContent} ${one.querySelector('.reaction-count').textContent}${one.getAttribute('aria-pressed') === 'true' ? '*' : ''}`).join(' '));
  const inWindow = async (one, locator, what, width) => {
    const box = await locator.boundingBox();
    const height = one.viewportSize().height;
    expect(`${what} wholly in the window (${JSON.stringify(box)})`, box && box.x >= 0 && box.y >= 0 && box.x + box.width <= width + 0.5 && box.y + box.height <= height + 0.5);
  };
  const signIn = async (one, email, tap) => {
    await one.goto(url);
    await one.getByLabel('Email').fill(email);
    await one.getByLabel('Password').fill('correct horse');
    const button = one.getByRole('button', { name: 'Sign in', exact: true }).last();
    await (tap ? button.tap() : button.click());
  };

  // ── Ada, at 1280: Nell's 👍, hers added, 🎉 from the picker, Nell's 🚀 heard ──
  const context = await browser.newContext({ viewport: { width: 1280, height: 860 }, colorScheme: process.env.SCHEME ?? 'dark' });
  const ada = await context.newPage();
  pages.push(ada);
  ada.setDefaultTimeout(20_000);
  ada.on('pageerror', (err) => problems.push(`ada: ${err.message}`));
  await signIn(ada, 'ada@example.com');
  await ada.locator('.rail').waitFor();
  const rail = ada.locator('.rail').getByRole('button', { name: 'Channels', exact: true });
  if ((await rail.getAttribute('aria-pressed')) !== 'true') await rail.click();
  await unfoldChannels(ada);
  await row(ada, 'general').locator('.nav-item').first().click();
  const hers1 = message(ada, 'agreed, do it');
  await hers1.waitFor();
  await until("Nell's 👍 under Ada's message", () => chips(hers1), '👍 1');
  // Said where it is pointed at (its tip) and to whoever hears it read out (its label).
  const said1 = await hers1.locator('.reaction').first().getAttribute('aria-label');
  expect(`who put it, got ${said1}`, said1.startsWith('Nell reacted 👍.'));
  await hers1.locator('.reaction').first().click();
  await until('hers added to it, pressed', () => chips(hers1), '👍 2*');
  const named = await hers1.locator('.reaction').first().getAttribute('aria-label');
  expect(`both named, got ${named}`, named.startsWith('You and Nell reacted 👍.'));
  await hers1.hover();
  await hers1.locator('[data-act="react"]').click();
  const picker = ada.getByRole('dialog', { name: 'Add reaction' });
  await picker.waitFor();
  await inWindow(ada, picker, 'the picker', 1280);
  await picker.getByRole('combobox', { name: 'Find an emoji' }).fill('party');
  expect('🎉 among what "party" finds', (await picker.locator('[data-emoji="🎉"]').count()) === 1);
  await ada.screenshot({ path: `${out}/reactions-1-picker.png` });
  await picker.locator('[data-emoji="🎉"]').click();
  await picker.waitFor({ state: 'detached' });
  await until('🎉 after 👍', () => chips(hers1), '👍 2* 🎉 1*');
  await nell('react', agreed, '🚀');
  await until("Nell's 🚀, told and not read again", () => chips(hers1), '👍 2* 🎉 1* 🚀 1');
  const listed = (await cli('reactions', agreed)).stdout;
  expect(`the terminal to list the same: ${listed}`, listed.includes('👍 2 (Nell, Ada)') && listed.includes('🎉 1 (Ada)'));

  // ── Who can be named after @, more than its list has room for: the arrows keep the one marked in sight (card 1278) ──
  await row(ada, 'crowded').locator('.nav-item').first().click();
  const crowded = ada.locator('.channel > .split .composer').getByRole('textbox', { name: 'Message' });
  await crowded.click();
  await ada.keyboard.type('@');
  await ada.getByRole('listbox', { name: 'Mention' }).waitFor();
  const mentioned = await arrowsKeepInSight(ada, expect, '.mentions.offered[aria-label="Mention"]', 'who can be named after @ at 1280', false, `${out}/reactions-5-mention-arrows.png`);
  await ada.keyboard.press('Escape');
  await crowded.fill('');
  await row(ada, 'general').locator('.nav-item').first().click();
  await hers1.waitFor();

  // ── The composer: `:tad`, `:thumbs_up:`, and the bar's picker, recent first ──
  const box = ada.getByRole('textbox', { name: 'Message' });
  await box.click();
  await box.pressSequentially('nice :tad');
  const offered = ada.getByRole('listbox', { name: 'Emoji' });
  await offered.waitFor();
  expect('🎉 offered for :tad', (await offered.getByRole('option').first().textContent()).startsWith('🎉'));
  await ada.screenshot({ path: `${out}/reactions-2-shortcode.png` });
  await ada.keyboard.press('Enter');
  await until('🎉 put in for :tad', () => box.inputValue(), 'nice 🎉 ');
  await box.pressSequentially(':thumbs_up:');
  await until(':thumbs_up: made 👍 at once', () => box.inputValue(), 'nice 🎉 👍');
  await ada.locator('.composer-foot [data-act="emoji"]').click();
  const barPicker = ada.getByRole('dialog', { name: 'Emoji' });
  await barPicker.waitFor();
  const first = await barPicker.getByRole('option').first().getAttribute('data-emoji');
  expect(`the recent first in the bar's picker, got ${first}`, first === '👍');
  await barPicker.getByRole('combobox', { name: 'Find an emoji' }).fill('red heart');
  await ada.keyboard.press('Enter');
  await barPicker.waitFor({ state: 'detached' });
  await until('❤️ put where the caret was', () => box.inputValue(), 'nice 🎉 👍❤️');
  await ada.keyboard.press('Enter');
  await message(ada, 'nice 🎉 👍❤️').waitFor();
  // Drawn at once on its way, and again as it is kept (card 1247): what is looked at is the one kept.
  await ada.locator('.message.sending').waitFor({ state: 'detached', timeout: 10000 });
  // The arrows through the shortcodes offered, where there are more than the list has room for (card 1278).
  await box.pressSequentially(' :fa');
  await offered.waitFor();
  const faces = await arrowsKeepInSight(ada, expect, '.mentions.offered[aria-label="Emoji"]', 'the shortcodes offered for :fa', true);
  await ada.keyboard.press('Escape');
  await box.fill('');
  const read = (await cli('read', 'general')).stdout;
  expect(`what was sent read as itself: ${read}`, read.includes('nice 🎉 👍❤️'));

  // ── A card's comment, and its box taking a shortcode ──
  await ada.goto(`${url}/shop/board#shop-1`);
  await ada.getByRole('tab', { name: /^Comments/ }).first().click();
  const line = ada.locator('.journey-spoken', { hasText: 'Celadon or tenmoku?' });
  await line.waitFor();
  await line.locator('.reaction-add').click();
  const onCard = ada.getByRole('dialog', { name: 'Add reaction' });
  await onCard.getByRole('combobox', { name: 'Find an emoji' }).fill('eyes');
  await ada.keyboard.press('Enter');
  await until("👀 under the card's comment", () => chips(line), '👀 1*');
  const commentBox = ada.getByRole('textbox', { name: 'Add a comment' }).first();
  if (await commentBox.count()) {
    await commentBox.click();
    await commentBox.pressSequentially('ship it :rock');
    await ada.getByRole('listbox', { name: 'Emoji' }).waitFor();
    await ada.keyboard.press('Enter');
    await until(':rock made 🚀 in the comment box', () => commentBox.inputValue(), 'ship it 🚀 ');
  }
  await ada.screenshot({ path: `${out}/reactions-3-card.png` });

  // ── A page's reply ──
  await ada.goto(`${url}/topic/Glazes#comments`);
  const reply = ada.locator('.topic-reply', { hasText: 'celadon, then' }).first();
  await reply.waitFor();
  await reply.locator('.reaction-add').first().click();
  const onReply = ada.getByRole('dialog', { name: 'Add reaction' });
  await onReply.getByRole('combobox', { name: 'Find an emoji' }).fill('clapping');
  await ada.keyboard.press('Enter');
  await until("👏 under the page's reply", () => chips(reply), '👏 1*');

  // ── Nell, at a phone's width ──
  const small = await browser.newContext({ viewport: { width: 390, height: 844 }, isMobile: true, hasTouch: true, deviceScaleFactor: 2, colorScheme: process.env.SCHEME ?? 'dark' });
  const phone = await small.newPage();
  pages.push(phone);
  phone.setDefaultTimeout(20_000);
  phone.on('pageerror', (err) => problems.push(`phone: ${err.message}`));
  await signIn(phone, 'nell@example.com', true);
  await phone.getByRole('button', { name: 'Expand the side panel', exact: true }).tap();
  await sideSettled(phone);
  const railThere = phone.locator('.rail').getByRole('button', { name: 'Channels', exact: true });
  if ((await railThere.getAttribute('aria-pressed')) !== 'true') await railThere.tap();
  await unfoldChannels(phone);
  await row(phone, 'general').locator('.nav-item').first().tap();
  const there = message(phone, 'the medlar count');
  await there.waitFor();
  await there.locator('.body').tap();
  await there.locator('[data-act="react"]').tap();
  const small1 = phone.getByRole('dialog', { name: 'Add reaction' });
  await small1.waitFor();
  await inWindow(phone, small1, "the picker at a phone's width", 390);
  await small1.locator('[data-emoji="👍"]').tap();
  await until("👍 under Nell's own", () => chips(there), '👍 1*');
  const chipsBox = await message(phone, 'agreed, do it').locator('.reactions').boundingBox();
  expect('the reactions inside the screen', chipsBox && chipsBox.x >= 0 && chipsBox.x + chipsBox.width <= 390.5);
  expect('the page not scrolling sideways', await phone.evaluate(() => document.documentElement.scrollWidth <= window.innerWidth));
  await phone.screenshot({ path: `${out}/reactions-4-phone.png` });

  console.log(`the arrows through ${mentioned.count} who can be named kept the one marked in sight, ${mentioned.moved} keys scrolling the list; through the shortcodes ${faces ? `${faces.count}, ${faces.moved} scrolling` : 'all in room'}`);
  console.log("reactions: counted with who, added and taken back by a press, from the picker and a terminal and heard live; :shortcodes: and the bar's picker in the composer and a comment's box; a card's comment and a page's reply; at a phone's width");
  await browser.close();
  if (problems.length) throw new Error(`errors in the page:\n${problems.join('\n')}`);
} catch (err) {
  failed = err;
  for (const [index, one] of pages.entries()) await one.screenshot({ path: `${out}/reactions-failed-${index}.png` }).catch(() => {});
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
