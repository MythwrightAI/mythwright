// A board by keys alone (`views/boardkeys.tsx`).
//
//   DAEMON=../target/debug/factory node scripts/keysboard.mjs [out-dir]
//
// Ada's shop (and a store, and a stall, one for each pass) has cards in Backlog and Ready, sixty in Done (read fifty at a
// time, with Show more), and an agent, helper. With the pointer never used
// (any press, movement or wheel of it fails the step): the board is opened
// from the side panel's tree and gone to; j and k, h and l and the arrows go
// card by card and column by column, each card reached wearing the
// ring; m shows every column's letter and moves the card by one, or by a
// column's number, the keyboard going with it, and Escape leaves it where it
// is; x chooses two cards and m moves both; a gives a card to helper from a
// menu by a letter and Enter; / searches the board and Escape clears it;
// Enter opens a card in the drawer and Escape gives the keyboard back to the
// card. In Done, G goes to the last card read, j to Show more, Enter reads
// the rest with the keyboard on the first of them, and the column still
// draws only what is in its sight. With Vim on, j is the board's still. In
// dark and in light, and at a phone's width.
import { browser, expect, factory, frames, out, pressUntil, ringed, signedIn, step, vim, where } from './keysrig.mjs';

const { cli, url, stop } = await factory('keysboard');
let failed = null;
const problems = [];
try {
  // A project for each pass, so that each begins from the cards as they were made.
  const made = async (name) => {
    await cli('project', 'create', name, '--without', 'fleet', '--without', 'docs');
    const p = name.toLowerCase();
    for (const title of ['Paint the door', 'Count the stock', 'Fix the till']) await cli('board', 'add', p, title);
    for (const title of ['Sweep the floor', 'Order the paint']) await cli('board', 'add', p, title, '--status', 'ready');
    const done = Array.from({ length: 60 }, (_, n) => `Old job ${String(n + 1).padStart(2, '0')}`);
    for (let at = 0; at < done.length; at += 8) await Promise.all(done.slice(at, at + 8).map((title) => cli('board', 'add', p, title, '--status', 'done')));
  };
  await cli('agent', 'add', 'helper', '--template', 'helper', '--yes');
  for (const name of ['Shop', 'Store', 'Stall']) await made(name);
  const chrome = await browser();

  /** Opens the board of `name` from the side panel's tree, by its name typed and l until its Board's line. */
  const openBoard = async (page, name) => {
    await page.keyboard.press('Alt+3');
    await page.locator('.shell > .sidebar .nav button.nav-item', { hasText: name }).waitFor();
    await pressUntil(page, 'F6', (now) => now.pane === 'side' && /nav-item|section-fold/.test(now.what), 'a line of the tree', 8);
    await page.keyboard.press('Home');
    await page.keyboard.type(name.toLowerCase());
    // Unfolded, what is under it is read: its Board is typed to once it is there, nearest after it.
    if ((await where(page)).text.endsWith(name)) await page.keyboard.press('l');
    await page.locator(`.shell > .sidebar .nav [data-project="${name.toLowerCase()}"] .tree button.nav-item`, { hasText: /Board$/ }).first().waitFor();
    await pressUntil(page, 'j', (now) => /Board$/.test(now.text), `the Board of ${name}`, 4);
    await page.keyboard.press('Enter');
    await page.locator(`.board[data-board="${name.toLowerCase()}"] [data-card]`).first().waitFor();
  };
  for (const [scheme, name] of [['dark', 'Shop'], ['light', 'Store']]) {
    const p = name.toLowerCase();
    const page = await signedIn(chrome, url, { scheme, problems });
    const shot = (name) => page.screenshot({ path: `${out}/keysboard-${scheme}-${name}.png` });
    const cards = () => page.evaluate(async (p) => (await (await fetch(`/api/board/${p}`, { headers: { 'x-page-key': localStorage.getItem('page-key') ?? '' } })).json()).items, p);
    const card = async (said) => {
      const now = await where(page);
      ringed(now, said);
      return now.card;
    };
    const columnOf = (id) => page.evaluate((id) => document.querySelector(`[data-card="${id}"]`)?.closest('[data-column]')?.getAttribute('data-column') ?? null, id);

    await step(page, "the board is opened from the side panel's tree and gone to", async () => {
      await openBoard(page, name);
      await page.keyboard.press('Control+w');
      await page.keyboard.press('l');
      await page.keyboard.press('j');
      expect(`j from the page to the first card, shop-1, got ${await card('the first card')}`, (await card('the first card')) === `${p}-1`);
      await shot('first');
    });
    await step(page, 'j, k, h, l and the arrows go card by card and column by column', async () => {
      await page.keyboard.press('j');
      expect('j to shop-2', (await card('j')) === `${p}-2`);
      await page.keyboard.press('ArrowDown');
      expect('the down arrow to shop-3', (await card('down')) === `${p}-3`);
      await page.keyboard.press('k');
      expect('k to shop-2', (await card('k')) === `${p}-2`);
      await page.keyboard.press('l');
      expect(`l to Ready's second card, shop-5, got ${await card('l')}`, (await card('l')) === `${p}-5`);
      await page.keyboard.press('ArrowLeft');
      expect('the left arrow back to shop-2', (await card('left')) === `${p}-2`);
      await page.keyboard.press('ArrowUp');
      expect('the up arrow to shop-1', (await card('up')) === `${p}-1`);
    });
    await step(page, "m shows each column's letter and moves the card by one, the keyboard going with it", async () => {
      await page.keyboard.press('m');
      await page.locator('.column-key').first().waitFor();
      const letters = await page.locator('.column-key').allTextContents();
      expect(`a letter for each of the five columns, got ${letters}`, letters.join('') === 'abcde');
      await page.locator('.board-moving').waitFor();
      await shot('moving');
      await page.keyboard.press('c');
      await page.locator(`[data-column="doing"] [data-card="${p}-1"]`).waitFor();
      await frames(page);
      expect('the letters put away', (await page.locator('.column-key').count()) === 0);
      expect(`the keyboard still on shop-1, got ${(await where(page)).card}`, (await card('moved')) === `${p}-1`);
      expect('shop-1 in Doing as the daemon has it', (await cards()).find((one) => one.id === `${p}-1`)?.status === 'doing');
    });
    await step(page, "m then Escape leaves the card where it is, and m then a column's number moves it there", async () => {
      await page.keyboard.press('m');
      await page.locator('.column-key').first().waitFor();
      await page.keyboard.press('Escape');
      await frames(page);
      expect('the letters put away by Escape', (await page.locator('.column-key').count()) === 0);
      expect('shop-1 still in Doing', (await columnOf(`${p}-1`)) === 'doing');
      await page.keyboard.press('m');
      await page.keyboard.press('2');
      await page.locator(`[data-column="ready"] [data-card="${p}-1"]`).waitFor();
      await page.waitForFunction((id) => document.activeElement?.closest('[data-column="ready"]') && document.activeElement?.getAttribute('data-card') === id, `${p}-1`);
    });
    await step(page, 'x chooses two cards, and m moves both', async () => {
      await page.keyboard.press('h');
      await pressUntil(page, 'k', (now) => now.card === `${p}-2`, `${p}-2`, 4);
      await page.keyboard.press('x');
      await page.keyboard.press('j');
      await page.keyboard.press('x');
      await frames(page);
      const picked = await page.locator('.card-picked').evaluateAll((all) => all.map((one) => one.getAttribute('data-card')));
      expect(`shop-2 and shop-3 chosen, got ${picked}`, picked.sort().join() === `${p}-2,${p}-3`);
      await shot('picked');
      await page.keyboard.press('m');
      await page.keyboard.press('d');
      await page.locator(`[data-column="review"] [data-card="${p}-2"]`).waitFor();
      await page.locator(`[data-column="review"] [data-card="${p}-3"]`).waitFor();
      // The keyboard goes with the card it was on.
      await page.waitForFunction((id) => document.activeElement?.closest('[data-column="review"]') && document.activeElement?.getAttribute('data-card') === id, `${p}-3`);
      expect('none chosen once moved', (await page.locator('.card-picked').count()) === 0);
    });
    await step(page, 'a gives the card to helper from a menu, by a letter and Enter', async () => {
      await page.keyboard.press('a');
      await page.locator('.row-menu').waitFor();
      const menu = await where(page);
      expect(`the menu to have the keyboard, got ${menu.pane}`, menu.pane === 'menu');
      await page.keyboard.press('h');
      expect(`h to go to helper, got ${(await where(page)).text}`, (await where(page)).text.startsWith('helper'));
      await shot('give');
      const given = (await where(page)).card;
      await page.keyboard.press('Enter');
      await page.locator('.row-menu').waitFor({ state: 'detached' });
      const now = await where(page);
      expect(`the keyboard back on the card, got ${now.what}`, now.card !== null);
      const id = now.card;
      for (let n = 0; n < 40 && (await cards()).find((one) => one.id === id)?.assignee !== 'agent:helper'; n += 1) await frames(page);
      expect(`${id} given to helper (${given})`, (await cards()).find((one) => one.id === id)?.assignee === 'agent:helper');
    });
    await step(page, '/ searches the board, and Escape clears it', async () => {
      await page.keyboard.press('/');
      const box = await where(page);
      expect(`the board's search to have the keyboard, got ${box.what}`, box.what.startsWith('input.view-find-box'));
      const look = await page.locator('.view-find-box').evaluate((one) => { const style = getComputedStyle(one); return { outline: style.outlineStyle, border: style.borderTopColor, shadow: style.boxShadow }; });
      expect(`the board's search with no ring and no border as it has the keyboard, got ${JSON.stringify(look)}`, look.outline === 'none' && /rgba\(0, 0, 0, 0\)|transparent/.test(look.border) && look.shadow === 'none');
      await page.keyboard.type('till');
      await page.waitForFunction(() => document.querySelectorAll('.board [data-card]').length === 1);
      await page.keyboard.press('Escape');
      await page.waitForFunction(() => document.querySelectorAll('.board [data-card]').length > 1);
    });
    await step(page, 'Enter opens a card in the drawer, and Escape gives the keyboard back to it', async () => {
      await page.keyboard.press('Control+w');
      await page.keyboard.press('h');
      await page.keyboard.press('Control+w');
      await page.keyboard.press('l');
      await page.keyboard.press('j');
      const id = await card('a card again');
      await page.keyboard.press('Enter');
      await page.locator('.main > .drawer').waitFor();
      await page.keyboard.press('Alt+Shift+D');
      await page.keyboard.press('Escape');
      await page.locator('.main > .drawer').waitFor({ state: 'detached' });
      await frames(page);
      expect(`the keyboard back on ${id}, got ${(await where(page)).what}`, (await where(page)).card === id);
    });
    await step(page, 'in Done, G goes to the last card read, j to Show more, and Enter reads the rest with the keyboard on the first of them', async () => {
      for (let n = 0; n < 6 && (await columnOf((await where(page)).card)) !== 'done'; n += 1) await page.keyboard.press('l');
      expect(`l to Done, got ${await columnOf((await where(page)).card)}`, (await columnOf((await where(page)).card)) === 'done');
      await page.keyboard.press('Shift+G');
      await frames(page);
      const last = await card('G in Done');
      await page.keyboard.press('j');
      const more = await where(page);
      expect(`j past the last card read to Show more, got ${more.what} after ${last}`, more.what.includes('cards-more'));
      ringed(more, 'Show more');
      await shot('more');
      await page.keyboard.press('Enter');
      await page.waitForFunction(() => document.activeElement?.closest('[data-card]') !== null, null, { timeout: 10_000 });
      const first = await card('the first card read by Show more');
      await page.keyboard.press('j');
      await page.keyboard.press('j');
      const drawn = await page.locator('[data-column="done"] [data-card]').count();
      expect(`Done to draw what is in its sight, not its sixty, got ${drawn}`, drawn < 60);
      expect(`the keyboard going on from ${first}, got ${(await where(page)).card}`, (await where(page)).card !== first);
      await page.keyboard.press('g');
      await page.keyboard.press('g');
      await page.waitForFunction(() => document.activeElement?.closest('[data-card]') && document.querySelector('[data-column="done"] .cards').scrollTop < 5, null, { timeout: 10_000 });
    });
    await page.context().close();
  }

  await vim(cli, true);
  {
    const page = await signedIn(chrome, url, { problems });
    await step(page, "with Vim mode on, j and k are the board's", async () => {
await openBoard(page, 'Stall');
      await page.keyboard.press('Control+w');
      await page.keyboard.press('l');
      await page.keyboard.press('j');
      const one = (await where(page)).card;
      await page.keyboard.press('j');
      const two = (await where(page)).card;
      expect(`j twice from card to card with Vim on, got ${one} then ${two}`, one && two && one !== two);
    });
    await page.context().close();
  }
  await vim(cli, false);

  for (const scheme of ['dark', 'light']) {
    const page = await signedIn(chrome, url, { scheme, width: 390, height: 800, problems });
    await step(page, `the board by keys at a phone's width (${scheme})`, async () => {
await openBoard(page, 'Stall');
      await pressUntil(page, 'F6', (now) => now.pane === 'page', 'the page', 8);
      await page.keyboard.press('j');
      await page.keyboard.press('l');
      ringed(await where(page), "a card at a phone's width");
      expect('a card with the keyboard', (await where(page)).card !== null);
      await page.screenshot({ path: `${out}/keysboard-phone-${scheme}.png` });
    });
    await page.context().close();
  }
  expect(`no errors on the page: ${problems.join('; ')}`, problems.length === 0);
  await chrome.close();
} catch (err) {
  failed = err;
} finally {
  stop();
}
if (failed) {
  console.error(failed);
  process.exit(1);
}
console.log('keysboard: a board goes card by card, moves, gives, chooses several, searches and reads its long columns by keys alone, with Vim on and off');
