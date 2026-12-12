// The Search panel: the search of everything in the side panel, below the
// inbox on the rail (`views/searchside.tsx`).
//
//   DAEMON=../target/debug/factory node scripts/sidesearch.mjs [out-dir]
//
// A shop's board with two cards that say "cart", and a channel, cart-talk,
// with a message that says it too. On the rail Search stands directly
// under the inbox and over Extensions, as big as they are, and its tip says
// the keys of the dialog. Pressed, it shows the Search panel with the
// caret in its box; "cart" lists what is found, each with its kind and
// where it is, every line inside the panel and none over another; the
// kinds to look among wrap inside the panel, and Cards narrows what is
// found to the cards, the caret staying in the box. Enter opens the hit
// chosen in a tab and the list stays, the caret still in the box: Down and
// Enter open the next one in a tab of its own. The icon at the panel's
// head opens the dialog with what was typed and the kind chosen; Ctrl and
// K open it empty from the page, and Ctrl, Shift and F too. Another panel
// shown and Search pressed again, what was typed, the kind and what was
// found are there. At a phone's width, touched, the panel lies over the
// page as the others do, nothing of it over anything else or scrolling
// sideways, and a hit pressed opens and puts the panel away. Pictures in
// dark and light; the environment variables are those of walkthrough.mjs.
import { execFile, spawn } from 'node:child_process';
import { mkdir, readdir, rm } from 'node:fs/promises';
import { homedir } from 'node:os';
import { join, resolve } from 'node:path';
import { promisify } from 'node:util';
import { chromium } from 'playwright-core';
import { pageCrowded } from './crowded.mjs';
import { sideSettled } from './drawer.mjs';
import { endsWithThis } from './ends.mjs';
import { saysWhere } from './where.ts';

const run = promisify(execFile);
const out = resolve(process.argv[2] ?? 'shots');
const binary = resolve(process.env.DAEMON ?? '../target/debug/factory');
const repo = resolve('..');
const own = `sidesearch-${process.pid}`;
const data = join(out, `${own}-data`);
const home = join(out, `${own}-home`);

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
  await cli('project', 'create', 'Shop', '--without', 'fleet', '--without', 'docs');
  await cli('board', 'add', 'shop', 'Add a cart', '--body', 'A basket that keeps what was chosen');
  await cli('board', 'add', 'shop', 'Cart icon');
  await cli('board', 'add', 'shop', 'Paint the door');
  await cli('channel', 'create', 'cart-talk');
  await cli('post', 'cart-talk', 'the cart wheel squeaks');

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
  const signedIn = async (viewport, scheme, more = {}) => {
    const page = await (await browser.newContext({ viewport, colorScheme: scheme, ...more })).newPage();
    page.on('pageerror', (err) => problems.push(err.message));
    await page.goto(url);
    await page.getByLabel('Email').fill('ada@example.com');
    await page.getByLabel('Password').fill('correct horse');
    await page.getByRole('button', { name: 'Sign in', exact: true }).last().click();
    await page.locator('.rail').waitFor({ state: 'attached' });
    lastPage = page;
    return page;
  };
  /** Each hit in the panel as it reads: its kind, what it is called and where it is. */
  const HITS = `[...document.querySelectorAll('nav[aria-label="Search"] .hit')].map((hit) => [...hit.querySelectorAll('.row > *')].map((one) => one.textContent.trim()).filter(Boolean).join(' | '))`;
  /**
   * Everything "cart" finds, the daemon's answer in: what the page holds that is called so (the channel) is listed the
   * moment a key or a kind is pressed, and the daemon's answer goes after it (card 1301), so a wait for the channel alone
   * reads the list before the cards and the message are in it.
   */
  const ALL_FOUND = `((hits) => hits.length === 4 && ['channel | #cart-talk', 'card | Add a cart', 'card | Cart icon', 'message | #cart-talk'].every((one) => hits.some((hit) => hit.startsWith(one))))(${HITS})`;
  /** Waits until `ok` holds in the page, and says what `readNow` reads where it never does. */
  const until = async (page, ok, what, readNow, arg) => {
    const held = await page.waitForFunction(ok, arg, { timeout: 15000 }).then(
      () => true,
      () => false,
    );
    expect(held ? what : `${what}, got ${JSON.stringify(await readNow())}`, held);
  };
  const rail = (page, name) => page.locator('.rail').getByRole('button', { name, exact: true });
  const panelOf = (page) => page.getByRole('navigation', { name: 'Search', exact: true });
  const boxOf = (page) => panelOf(page).getByRole('searchbox', { name: 'Search everything', exact: true });
  const caretIn = (page) => page.evaluate(() => document.activeElement?.closest('nav[aria-label="Search"]') !== null && document.activeElement?.getAttribute('aria-label') === 'Search everything');
  /** The panel by its boxes: the box under the head, the kinds and the hits under it, all inside the panel, none over another, nothing sideways. */
  const laid = async (page, where) => {
    const got = await panelOf(page).evaluate((nav) => {
      const box = (one) => {
        const { left, right, top, bottom } = one.getBoundingClientRect();
        return { left, right, top, bottom };
      };
      const list = nav.querySelector('.search-side-hits');
      return {
        side: box(nav),
        head: box(nav.querySelector(':scope > .brand')),
        seek: box(nav.querySelector('input')),
        kinds: [...nav.querySelectorAll('.search-side-kinds button')].map((one) => ({ says: one.textContent, ...box(one) })),
        list: box(list),
        hits: [...list.querySelectorAll('.hit')].map((one) => ({ says: one.textContent.slice(0, 30), ...box(one), parts: [...one.querySelectorAll('.row > *, .snippet')].filter((part) => part.getClientRects().length > 0).map(box) })),
        sideways: Math.max(nav.scrollWidth - nav.clientWidth, list.scrollWidth - list.clientWidth),
        page: document.documentElement.scrollWidth - window.innerWidth,
      };
    });
    const told = JSON.stringify(got);
    const inside = (one, of = got.side) => one.left >= of.left - 0.5 && one.right <= of.right + 0.5;
    expect(`the box under the panel's head and over its kinds, inside it, ${where}: ${told}`, inside(got.seek) && got.seek.top >= got.head.bottom - 0.5 && got.kinds.every((one) => one.top >= got.seek.bottom - 0.5));
    expect(`every kind inside the panel, over the list, ${where}: ${told}`, got.kinds.length === 12 && got.kinds.every((one) => inside(one) && one.bottom <= got.list.top + 0.5));
    expect(`the kinds to wrap onto more than one line in the narrow panel ${where}: ${told}`, new Set(got.kinds.map((one) => Math.round(one.top))).size > 1);
    const over = (all) => all.find((one, at) => all.some((other, nth) => nth !== at && one.top < other.bottom - 0.5 && other.top < one.bottom - 0.5 && one.left < other.right - 0.5 && other.left < one.right - 0.5));
    expect(`no kind over another ${where}: ${JSON.stringify(over(got.kinds))}`, !over(got.kinds));
    expect(`every hit and every part of it inside the panel ${where}: ${told}`, got.hits.every((one) => inside(one, got.list) && one.parts.every((part) => inside(part, one))));
    expect(`no hit over another ${where}: ${JSON.stringify(over(got.hits))}`, !over(got.hits));
    expect(`nothing of the panel or the page scrolling sideways ${where}: ${told}`, got.sideways <= 0 && got.page <= 0);
  };
  const shot = (page, name) => page.screenshot({ path: `${out}/sidesearch-${name}.png`, animations: 'disabled' });

  // ── On a desk ──
  const page = await signedIn({ width: 1360, height: 860 }, process.env.SCHEME ?? 'dark');
  const read = () => page.evaluate(HITS);

  // The rail: Search directly under the inbox and over Extensions, as big as they are; its tip says the keys of the dialog.
  const placed = await page.evaluate(() => [...document.querySelectorAll('.rail > .rail-button')].map((one) => ({ name: one.getAttribute('aria-label').replace(/, \d+ unread$/, ''), box: one.getBoundingClientRect().toJSON() })));
  const names = placed.map((one) => one.name);
  expect(`Search after the inbox and before Extensions on the rail, got ${names.join(', ')}`, names.indexOf('Search') === names.indexOf('Inbox') + 1 && names.indexOf('Extensions') === names.indexOf('Search') + 1);
  const [inbox, search, packages] = ['Inbox', 'Search', 'Extensions'].map((name) => placed[names.indexOf(name)].box);
  expect(`Search to stand under the inbox and over Extensions, as big as they are: ${JSON.stringify({ inbox, search, packages })}`, search.top >= inbox.bottom - 0.5 && packages.top >= search.bottom - 0.5 && Math.abs(search.width - inbox.width) < 0.5 && Math.abs(search.height - inbox.height) < 0.5 && Math.abs(search.left - inbox.left) < 0.5);
  const tip = await rail(page, 'Search').getAttribute('data-tip');
  expect(`the rail's Search to say both keys of the dialog, got ${tip}`, tip === 'Search (in a dialog: Ctrl K · Ctrl Shift F)');

  // Pressed, the panel, with the caret in its box.
  await rail(page, 'Search').click();
  await boxOf(page).waitFor();
  expect('the rail\'s Search pressed', (await rail(page, 'Search').getAttribute('aria-pressed')) === 'true');
  expect('the caret in the Search panel\'s box as it is shown', await caretIn(page));
  await page.getByText('Type to search everything you may read').waitFor();
  await page.mouse.move(800, 500);
  await shot(page, '1-open');

  // Typed, what is found is listed, each with its kind.
  await page.keyboard.type('cart');
  await until(page, ALL_FOUND, '"cart" to find the cards, the channel and the message', read);
  await laid(page, 'with "cart" found');
  await shot(page, '2-found');

  // A kind narrows it, and the caret stays in the box.
  await panelOf(page).getByRole('button', { name: 'Cards', exact: true }).click();
  await until(page, `${HITS}.length === 2 && ${HITS}.every((one) => one.startsWith('card | '))`, 'Cards to narrow what is found to the two cards', read);
  expect('the caret still in the box after a kind was chosen', await caretIn(page));
  expect('Cards pressed', (await panelOf(page).getByRole('button', { name: 'Cards', exact: true }).getAttribute('aria-pressed')) === 'true');
  await shot(page, '3-cards');
  await panelOf(page).getByRole('button', { name: 'All', exact: true }).click();
  await until(page, ALL_FOUND, 'All to list everything again, the daemon\'s answer in', read);

  // Enter opens the one chosen in a tab and the list stays; Down and Enter open the next.
  const hits = await read();
  const channelAt = hits.findIndex((one) => one.startsWith('channel | #cart-talk'));
  const cardAt = hits.findIndex((one) => one.startsWith('card | Add a cart'));
  const chosenAt = () => page.evaluate(() => [...document.querySelectorAll('nav[aria-label="Search"] .hit')].findIndex((one) => one.getAttribute('aria-selected') === 'true'));
  const step = async (to) => {
    while ((await chosenAt()) !== to) await page.keyboard.press('ArrowDown');
  };
  await step(channelAt);
  await page.keyboard.press('Enter');
  await until(page, () => document.querySelector('.tab[aria-selected="true"]')?.textContent.includes('cart-talk') ?? false, 'Enter to open the channel in a tab', () => page.locator('.tab[aria-selected="true"]').first().innerText());
  expect(`what was found still listed after one was opened, got ${JSON.stringify(await read())}`, JSON.stringify(await read()) === JSON.stringify(hits));
  expect('the caret still in the box after Enter', await caretIn(page));
  await step(cardAt);
  await page.keyboard.press('Enter');
  await until(page, () => [...document.querySelectorAll('.tab')].some((one) => one.textContent.includes('Shop')), 'Down and Enter to open the card on its board in a tab', () => page.locator('.tab').allInnerTexts());
  const tabs = await page.locator('.tab').allInnerTexts();
  expect(`the channel's tab still there beside the board's, got ${tabs.join(' | ')}`, tabs.some((one) => one.includes('cart-talk')) && tabs.some((one) => one.includes('Shop')));
  expect('what was found still listed after the second was opened', JSON.stringify(await read()) === JSON.stringify(hits));
  // The card itself, in the drawer over its board, and the caret still in the box once it is there.
  await until(page, () => document.querySelector('.drawer-head')?.textContent.includes('shop-1') ?? false, 'the card opened in the drawer', () => page.locator('.drawer-head').innerText().catch(() => ''));
  expect('the caret still in the box once the card was drawn', await caretIn(page));
  await page.mouse.move(800, 500);
  await shot(page, '4-opened');
  await page.locator('.drawer').getByRole('button', { name: 'Close', exact: true }).click();
  await page.locator('.drawer').waitFor({ state: 'detached' });

  // The icon at the panel's head opens the dialog with what was typed and the kind chosen.
  await panelOf(page).getByRole('button', { name: 'Cards', exact: true }).click();
  await until(page, `${HITS}.length === 2`, 'Cards again', read);
  await panelOf(page).getByRole('button', { name: 'Open in a dialog', exact: true }).click();
  const dialogBox = page.locator('.search-dialog').getByRole('textbox', { name: 'Search', exact: true });
  await dialogBox.waitFor();
  expect(`the dialog to open with "cart", got "${await dialogBox.inputValue()}"`, (await dialogBox.inputValue()) === 'cart');
  expect('the dialog to look among the cards', (await page.locator('.search-dialog').getByRole('button', { name: 'Cards', exact: true }).getAttribute('aria-pressed')) === 'true');
  await until(page, () => document.querySelectorAll('.search-dialog .palette-results .hit').length === 2, 'the dialog to find the two cards', () => page.locator('.search-dialog .hit').count());
  await shot(page, '5-dialog');
  await page.keyboard.press('Escape');
  await dialogBox.waitFor({ state: 'detached' });

  // Ctrl and K open it from the page, empty; Ctrl, Shift and F too.
  for (const keys of ['Control+k', 'Control+Shift+F']) {
    await page.evaluate(() => document.activeElement instanceof HTMLElement && document.activeElement.blur());
    await page.keyboard.press(keys);
    await dialogBox.waitFor();
    expect(`${keys} to open the dialog empty, got "${await dialogBox.inputValue()}"`, (await dialogBox.inputValue()) === '');
    await page.keyboard.press('Escape');
    await dialogBox.waitFor({ state: 'detached' });
  }

  // Another panel shown, and Search again: what was typed, the kind and what was found are there.
  await rail(page, 'Channels').click();
  await page.getByRole('navigation', { name: 'Channels', exact: true }).waitFor();
  expect('the Search panel gone while another is shown', (await panelOf(page).count()) === 0);
  await rail(page, 'Search').click();
  await boxOf(page).waitFor();
  expect(`the words kept, got "${await boxOf(page).inputValue()}"`, (await boxOf(page).inputValue()) === 'cart');
  expect('the kind kept', (await panelOf(page).getByRole('button', { name: 'Cards', exact: true }).getAttribute('aria-pressed')) === 'true');
  expect(`what was found there at once, got ${JSON.stringify(await read())}`, (await read()).length === 2);
  expect('the caret in the box again', await caretIn(page));
  // Escape in the box empties it, and only that.
  await page.keyboard.press('Escape');
  await page.getByText('Type to search everything you may read').waitFor();
  expect('Escape to empty the box', (await boxOf(page).inputValue()) === '');

  // ── In light, on a desk and on a phone; on a phone in dark too ──
  for (const scheme of ['light', 'dark']) {
    if (scheme === 'light') {
      const lit = await signedIn({ width: 1360, height: 860 }, 'light');
      await rail(lit, 'Search').click();
      await boxOf(lit).fill('cart');
      await until(lit, ALL_FOUND, 'in light, "cart" to find the cards, the channel and the message', () => lit.evaluate(HITS));
      await laid(lit, 'in light');
      await lit.mouse.move(800, 500);
      await shot(lit, '6-light');
    }
    for (const width of [390, 412]) {
      const phone = await signedIn({ width, height: 844 }, scheme, { hasTouch: true, isMobile: true });
      await phone.getByRole('button', { name: 'Expand the side panel', exact: true }).tap();
      await sideSettled(phone);
      await rail(phone, 'Search').tap();
      await boxOf(phone).waitFor();
      await sideSettled(phone);
      await boxOf(phone).fill('cart');
      await until(phone, ALL_FOUND, `at ${width} wide, "cart" to find the cards, the channel and the message`, () => phone.evaluate(HITS));
      await laid(phone, `at ${width} wide, ${scheme}`);
      const crowded = await pageCrowded(phone, 'nav[aria-label="Search"]');
      expect(`nothing of the Search panel over anything else at ${width} wide, ${scheme}: ${crowded.join('; ')}`, crowded.length === 0);
      const side = await panelOf(phone).evaluate((nav) => nav.getBoundingClientRect().toJSON());
      expect(`the panel inside the screen at ${width} wide: ${JSON.stringify(side)}`, side.left >= 0 && side.right <= width + 0.5);
      await shot(phone, `7-phone-${width}-${scheme}`);
      // Pressed, a hit opens and the panel is put away, as a line of any panel does on a phone.
      await panelOf(phone).locator('.hit', { hasText: 'cart-talk' }).first().tap();
      await until(phone, () => document.querySelector('.tab[aria-selected="true"], .view-head')?.textContent.includes('cart-talk') ?? false, `at ${width} wide, the channel opened`, () => phone.locator('.view-head').first().innerText());
      await sideSettled(phone);
      expect(`at ${width} wide, the panel put away once a hit was opened`, (await panelOf(phone).count()) === 0);
      await phone.context().close();
    }
  }

  await browser.close();
  if (problems.length) throw new Error(`errors in the page:\n${problems.join('\n')}`);
} catch (err) {
  failed = err;
  await lastPage?.screenshot({ path: `${out}/sidesearch-failed.png` }).catch(() => {});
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
