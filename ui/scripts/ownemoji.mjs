// The factory's own emoji (card 1253).
//
//   DAEMON=../target/debug/factory node scripts/ownemoji.mjs [out-dir]
//
// Ada and Nell in `general`. Ada, at 1280, opens the composer's emoji
// picker, finds Custom first with Add emoji, adds `:shipit:` from a
// picture chosen (its name made from the file's, changed by hand, and how
// it will look shown before Add), chooses it, and sends a message that
// draws it as its picture; she reacts with it from the message's Add
// reaction, found by the same search. Nell, at a phone's width, sees it in
// the message and the reaction without reading the page again, adds
// `:lgtm:` from Add reaction's picker, wholly in the screen, and reacts
// with it. Ada removes `:shipit:` from the picker's foot: Moved to Trash,
// and wherever it was written or reacted it reads `:shipit:` as text, for
// both, at once; Undo gives the picture back.
//
// As the list of checks said it (docs/working/client-checks.md, moved here by card 1331):
// the factory's own emoji (card 1253): Ada at 1280 opens the composer's picker,
// finds Custom before Emoji with Add emoji, adds `:shipit:` from a chosen
// picture (its name made from the file's, changed by hand, how it will look
// shown before Add), finds it marked and Enter puts it in; the message sent
// draws it as its picture, loaded; she reacts with it found by "ship" (and
// "zzqx" finds nothing). Nell at a phone's width sees both with nothing read
// again, adds `:lgtm:` from Add reaction's picker (it and its form wholly in
// the screen) and reacts with it, which Ada hears. Ada removes `:shipit:` from
// the picker's foot: Moved to Trash, and the message and the reaction read
// `:shipit:` as text for both at once; Undo draws the picture again; `mw emoji
// list` lists both. The pictures are drawn by the check as PNGs, nothing
// fetched. screen, the reactions inside it and nothing scrolling sideways. In a
// channel of twelve agents the arrows go down through who can be named after @
// to the last and back up to the first, and through the shortcodes offered for
// `:fa` (card 1278, `arrowsKeepInSight` in `offered.mjs`): after each key the
// one marked is wholly inside the list's room, and where it was in sight
// already the list has not scrolled (before, it was marked out of sight under
// the list's foot). The headless browser here has no colour emoji font: the
// pictures draw each emoji as a box.
import { execFile, spawn } from 'node:child_process';
import { mkdir, rm, writeFile, readdir } from 'node:fs/promises';
import { homedir } from 'node:os';
import { join, resolve } from 'node:path';
import { promisify } from 'node:util';
import { crc32, deflateSync } from 'node:zlib';
import { chromium } from 'playwright-core';
import { sideSettled } from './drawer.mjs';
import { endsWithThis } from './ends.mjs';
import { unfoldChannels } from './folded.mjs';
import { saysWhere } from './where.ts';

const run = promisify(execFile);
const out = resolve(process.argv[2] ?? 'shots');
const binary = resolve(process.env.DAEMON ?? '../target/debug/factory');
const repo = resolve('..');
const data = join(out, 'ownemoji-data');
const home = join(out, 'ownemoji-home');
const hers = join(out, 'ownemoji-home-nell');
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

/** A round picture of `rgb` on nothing, `size` square, as a PNG: made here, so that nothing is fetched. */
function png(size, [r, g, b]) {
  const rows = [];
  for (let y = 0; y < size; y += 1) {
    const row = [0];
    for (let x = 0; x < size; x += 1) {
      const inside = (x - size / 2 + 0.5) ** 2 + (y - size / 2 + 0.5) ** 2 <= (size / 2) ** 2;
      row.push(r, g, b, inside ? 255 : 0);
    }
    rows.push(...row);
  }
  const chunk = (kind, body) => {
    const head = Buffer.alloc(4);
    head.writeUInt32BE(body.length);
    const typed = Buffer.concat([Buffer.from(kind, 'ascii'), body]);
    const sum = Buffer.alloc(4);
    sum.writeUInt32BE(crc32(typed));
    return Buffer.concat([head, typed, sum]);
  };
  const header = Buffer.alloc(13);
  header.writeUInt32BE(size, 0);
  header.writeUInt32BE(size, 4);
  header.set([8, 6, 0, 0, 0], 8);
  return Buffer.concat([Buffer.from([0x89, 0x50, 0x4e, 0x47, 0x0d, 0x0a, 0x1a, 0x0a]), chunk('IHDR', header), chunk('IDAT', deflateSync(Buffer.from(rows))), chunk('IEND', Buffer.alloc(0))]);
}

let failed = null;
const pages = [];
try {
  const shipit = join(out, 'Ship It.png');
  const lgtm = join(out, 'looks-good.png');
  await writeFile(shipit, png(32, [232, 120, 40]));
  await writeFile(lgtm, png(32, [60, 170, 90]));
  await cli('register', '--email', 'ada@example.com', '--name', 'Ada', '--password', 'correct horse');
  await cli('tier', 'premium');
  const code = (await cli('invite', 'nell@example.com')).stdout.split('\n')[0].replace('invitation code: ', '').trim();
  await nell('register', '--email', 'nell@example.com', '--name', 'Nell', '--password', 'correct horse', '--invite', code);
  await cli('channel', 'create', 'general');
  await cli('channel', 'add', 'general', 'Nell');
  await nell('post', 'general', 'the medlar count');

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
  /** Each reaction under `where` as `<emoji> <count>`, one of the factory's own drawn as `[name]` and as its words where it is not. */
  const chips = (where) =>
    where.locator('.reaction').evaluateAll((all) =>
      all
        .map((one) => {
          const picture = one.querySelector('.reaction-emoji img.own-emoji');
          const drawn = picture ? (picture.complete && picture.naturalWidth > 0 ? `[${picture.dataset.own}]` : '[unloaded]') : one.querySelector('.reaction-emoji').textContent;
          return `${drawn} ${one.querySelector('.reaction-count').textContent}`;
        })
        .join(' '),
    );
  /** How a message's words draw one of the factory's own: `[name]` where it is its picture, loaded, and its words where not. */
  const drawn = (where) =>
    where.locator('.body').first().evaluate((body) => {
      const picture = body.querySelector('img.own-emoji');
      if (picture) return picture.complete && picture.naturalWidth > 0 ? `[${picture.dataset.own}]` : '[unloaded]';
      return (body.textContent ?? '').match(/:[a-z0-9_-]+:/)?.[0] ?? 'nothing';
    });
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

  // ── Ada, at 1280: Custom first, Add emoji, chosen and sent ──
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
  await message(ada, 'the medlar count').waitFor();
  const box = ada.getByRole('textbox', { name: 'Message' });
  await box.click();
  await box.pressSequentially('ready ');
  await ada.locator('.composer-foot [data-act="emoji"]').click();
  const barPicker = ada.getByRole('dialog', { name: 'Emoji' });
  await barPicker.waitFor();
  const heads = await barPicker.locator('.iconpick-head > span').allTextContents();
  expect(`Custom first, then the built-in, got ${heads}`, heads.join(',') === 'Custom,Emoji');
  await barPicker.getByRole('button', { name: 'Add emoji' }).click();
  const form = barPicker.getByRole('form', { name: 'Add emoji' });
  await form.waitFor();
  await form.locator('.ownemoji-file').setInputFiles(shipit);
  const name = form.getByRole('textbox', { name: 'Name' });
  await until('a name made from the file', () => name.inputValue(), 'ship-it');
  await name.fill('shipit');
  await until('how it will look', () => form.locator('.ownemoji-looks').textContent(), 'Looks like  where :shipit: is written');
  await inWindow(ada, barPicker, 'the picker with its form', 1280);
  await ada.screenshot({ path: `${out}/ownemoji-1-add.png` });
  await form.getByRole('button', { name: 'Add', exact: true }).click();
  await form.waitFor({ state: 'detached' });
  const found = barPicker.locator('[data-emoji=":shipit:"]');
  await found.waitFor();
  expect('it found and marked at once', (await found.getAttribute('aria-selected')) === 'true');
  await until('the foot says who added it', () => barPicker.locator('.iconpick-foot .grow').textContent(), ':shipit:  added by Ada');
  await ada.screenshot({ path: `${out}/ownemoji-2-found.png` });
  await ada.keyboard.press('Enter');
  await barPicker.waitFor({ state: 'detached' });
  await until(':shipit: put where the caret was', () => box.inputValue(), 'ready :shipit:');
  await ada.keyboard.press('Enter');
  const sent = message(ada, 'ready');
  await sent.waitFor();
  await until('the message drawing it as its picture', () => drawn(sent), '[shipit]');
  const read = (await cli('read', 'general')).stdout;
  expect(`what was sent read as its name: ${read}`, read.includes('ready :shipit:'));

  // ── Reacted with, found by the same search ──
  await sent.hover();
  await sent.locator('[data-act="react"]').click();
  const picker = ada.getByRole('dialog', { name: 'Add reaction' });
  await picker.getByRole('combobox', { name: 'Find an emoji' }).fill('ship');
  const first = await picker.getByRole('option').first().getAttribute('data-emoji');
  expect(`:shipit: first for "ship", got ${first}`, first === ':shipit:');
  await picker.getByRole('combobox', { name: 'Find an emoji' }).fill('zzqx');
  await picker.locator('.iconpick-none').first().waitFor();
  await picker.getByRole('combobox', { name: 'Find an emoji' }).fill('shipit');
  await ada.keyboard.press('Enter');
  await picker.waitFor({ state: 'detached' });
  await until('the reaction drawn as its picture', () => chips(sent), '[shipit] 1');
  await ada.screenshot({ path: `${out}/ownemoji-3-used.png` });

  // ── Nell, at a phone's width: seen at once, one of hers added from Add reaction ──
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
  const theirs = message(phone, 'ready');
  await theirs.waitFor();
  await until("Ada's emoji in Nell's message", () => drawn(theirs), '[shipit]');
  await until("Ada's reaction for Nell", () => chips(theirs), '[shipit] 1');
  await theirs.locator('.body').tap();
  await theirs.locator('[data-act="react"]').tap();
  const small1 = phone.getByRole('dialog', { name: 'Add reaction' });
  await small1.waitFor();
  await inWindow(phone, small1, "the picker at a phone's width", 390);
  await small1.getByRole('button', { name: 'Add emoji' }).tap();
  const herForm = small1.getByRole('form', { name: 'Add emoji' });
  await herForm.locator('.ownemoji-file').setInputFiles(lgtm);
  await herForm.getByRole('textbox', { name: 'Name' }).fill('lgtm');
  await inWindow(phone, small1, "the form at a phone's width", 390);
  await phone.screenshot({ path: `${out}/ownemoji-4-phone-add.png` });
  await herForm.getByRole('button', { name: 'Add', exact: true }).tap();
  await small1.locator('[data-emoji=":lgtm:"]').tap();
  await until("Nell's own reaction beside Ada's", () => chips(theirs), '[shipit] 1 [lgtm] 1');
  expect('the page not scrolling sideways', await phone.evaluate(() => document.documentElement.scrollWidth <= window.innerWidth));
  await phone.screenshot({ path: `${out}/ownemoji-5-phone.png` });
  await until('Ada told of hers without reading again', () => chips(sent), '[shipit] 1 [lgtm] 1');

  // ── Removed from the picker's foot: its name as text wherever it was, for both; Undo gives it back ──
  await ada.locator('.composer-foot [data-act="emoji"]').click();
  const again = ada.getByRole('dialog', { name: 'Emoji' });
  await again.getByRole('combobox', { name: 'Find an emoji' }).fill('shipit');
  await again.getByRole('button', { name: 'Remove' }).click();
  await ada.locator('.toast', { hasText: ':shipit: Moved to Trash' }).waitFor();
  await until('the message reading its name', () => drawn(sent), ':shipit:');
  await until('the reaction reading its name', () => chips(sent), ':shipit: 1 [lgtm] 1');
  await until("Nell's message reading its name", () => drawn(theirs), ':shipit:');
  await ada.keyboard.press('Escape');
  await ada.screenshot({ path: `${out}/ownemoji-6-removed.png` });
  await phone.screenshot({ path: `${out}/ownemoji-7-phone-removed.png` });
  await ada.locator('.toast', { hasText: ':shipit: Moved to Trash' }).getByRole('button', { name: 'Undo' }).click();
  await until('the picture back after Undo', () => drawn(sent), '[shipit]');
  await until("and back for Nell", () => chips(theirs), '[shipit] 1 [lgtm] 1');
  const listed = (await cli('emoji', 'list')).stdout;
  expect(`the terminal to list both: ${listed}`, listed.includes(':lgtm:') && listed.includes(':shipit:'));

  console.log("own emoji: added from the picker at 1280 and at a phone's width, drawn in a message and a reaction, found by the search, removed to its name as text for everybody at once, and given back by Undo");
  await browser.close();
  if (problems.length) throw new Error(`errors in the page:\n${problems.join('\n')}`);
} catch (err) {
  failed = err;
  for (const [index, one] of pages.entries()) await one.screenshot({ path: `${out}/ownemoji-failed-${index}.png` }).catch(() => {});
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
