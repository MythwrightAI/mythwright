// The side panel's tree by keys alone, as the WAI-ARIA tree pattern has
// one (`treekeys.ts`).
//
//   DAEMON=../target/debug/factory node scripts/keystree.mjs [out-dir]
//
// Ada's factory has two projects, Shop and Garden. With the pointer never
// used (any press, movement or wheel of it fails the step): Resources is
// shown by its key and F6 goes to its tree, where one line can be tabbed
// to and every line says its level, and those that fold whether they are
// unfolded (by their toggle, where they have one). j and k, and the arrows, go line by line; Home and End, and
// g g and G, to the ends; l unfolds Garden and goes into it, h goes back
// up and folds it; letters typed go to the name they begin. Enter opens a
// board, o opens another beside it in a split. Shift and F10 opens a
// line's menu with the keyboard in it, a letter goes to a line of it and
// Escape gives the keyboard back to the line. With Vim mode on, j and k
// are the tree's still. In dark and in light, each line reached wearing
// the ring, and at a phone's width.
import { browser, expect, factory, frames, out, pressUntil, ringed, signedIn, step, vim, where } from './keysrig.mjs';

const { cli, url, stop } = await factory('keystree');
let failed = null;
const problems = [];
try {
  await cli('project', 'create', 'Shop', '--without', 'fleet', '--without', 'docs');
  await cli('project', 'create', 'Garden', '--without', 'fleet', '--without', 'docs');
  const chrome = await browser();
  /** The lines of the tree that show, as the page says them. */
  const lines = (page) =>
    page.evaluate(() =>
      [...document.querySelectorAll('.shell > .sidebar .nav :is(button.nav-item, button.section-fold)')]
        .filter((one) => one.getClientRects().length > 0)
        .map((one) => ({ name: (one.querySelector('.truncate')?.textContent ?? one.textContent).trim(), level: one.getAttribute('aria-level'), tab: one.getAttribute('tabindex'), open: one.getAttribute('aria-expanded') ?? one.parentElement?.querySelector(':scope > button.nav-twist[aria-expanded]')?.getAttribute('aria-expanded') ?? null, focused: one === document.activeElement })),
    );
  const on = async (page) => (await lines(page)).find((one) => one.focused)?.name ?? null;

  for (const scheme of ['dark', 'light']) {
    const page = await signedIn(chrome, url, { scheme, problems });
    const shot = (name) => page.screenshot({ path: `${out}/keystree-${scheme}-${name}.png`, clip: { x: 0, y: 0, width: 520, height: 520 } });
    const isOn = async (name, said) => {
      const now = await on(page);
      expect(`${said}: the keyboard on ${name}, got ${now}`, now === name);
      ringed(await where(page), said);
    };

    await step(page, 'the tree is reached by keys, one line to be tabbed to and every line saying its level', async () => {
      await page.keyboard.press('Alt+3');
      await page.locator('.shell > .sidebar .nav button.nav-item', { hasText: 'Garden' }).waitFor();
      await page.keyboard.press('F6');
      await page.keyboard.press('F6');
      const all = await lines(page);
      expect(`the tree to have the keyboard, got ${(await where(page)).what}`, all.some((one) => one.focused));
      expect(`one line to be tabbed to, got ${all.filter((one) => one.tab === '0').map((one) => one.name)}`, all.filter((one) => one.tab === '0').length === 1);
      expect(`every line to say its level, got ${all.map((one) => `${one.name}:${one.level}`)}`, all.every((one) => Number(one.level) >= 1));
      const garden = all.find((one) => one.name === 'Garden');
      expect(`Garden at level 2, folded, got ${JSON.stringify(garden)}`, garden?.level === '2' && garden.open === 'false');
      await shot('reached');
    });
    await step(page, 'j, k and the arrows go line by line, Home and End and g g and G to the ends', async () => {
      const all = (await lines(page)).map((one) => one.name);
      await page.keyboard.press('Home');
      await isOn(all[0], 'Home');
      await page.keyboard.press('j');
      await isOn(all[1], 'j');
      await page.keyboard.press('ArrowDown');
      await isOn(all[2], 'the down arrow');
      await page.keyboard.press('k');
      await isOn(all[1], 'k');
      await page.keyboard.press('ArrowUp');
      await isOn(all[0], 'the up arrow');
      await page.keyboard.press('End');
      await isOn(all.at(-1), 'End');
      await page.keyboard.press('g');
      await page.keyboard.press('g');
      await isOn(all[0], 'g g');
      await page.keyboard.press('Shift+G');
      await isOn(all.at(-1), 'G');
    });
    await step(page, 'letters typed go to the name they begin', async () => {
      await page.keyboard.press('Home');
      await page.keyboard.type('gar');
      await isOn('Garden', 'gar typed');
      await page.keyboard.press('Home');
      await page.keyboard.type('sh');
      await isOn('Shop', 'sh typed');
    });
    await step(page, 'l unfolds a line and goes into it, h goes back up and folds it', async () => {
      await page.keyboard.press('Home');
      await page.keyboard.type('gar');
      await page.keyboard.press('l');
      await frames(page);
      expect('Garden unfolded', (await lines(page)).find((one) => one.name === 'Garden')?.open === 'true');
      await isOn('Garden', 'l on a folded line stays on it');
      await page.keyboard.press('ArrowRight');
      await isOn('Board', 'the right arrow on an unfolded line goes into it');
      expect('Board at level 3', (await lines(page)).find((one) => one.focused)?.level === '3');
      await shot('unfolded');
      await page.keyboard.press('h');
      await isOn('Garden', 'h from a line goes up to the line it is under');
      await page.keyboard.press('ArrowLeft');
      await frames(page);
      expect('Garden folded', (await lines(page)).find((one) => one.name === 'Garden')?.open === 'false');
      await page.keyboard.press('h');
      await isOn('Resource groups', 'h on a folded line goes up');
    });
    await step(page, "Enter opens Garden's board, and o opens Shop's beside it", async () => {
      await page.keyboard.press('Home');
      await page.keyboard.type('gar');
      await page.keyboard.press('l');
      await page.keyboard.press('l');
      await isOn('Board', 'into Garden');
      await page.keyboard.press('Enter');
      await page.locator('.view .board[data-board="garden"]').waitFor();
      await isOn('Board', 'Enter leaves the keyboard on the line');
      await page.keyboard.press('Home');
      await page.keyboard.type('sh');
      await page.keyboard.press('l');
      await page.keyboard.press('l');
      await page.keyboard.press('o');
      await page.locator('.view .board[data-board="shop"]').waitFor();
      const views = await page.locator('.panes > .view').count();
      expect(`two pages side by side, Garden's and Shop's boards, got ${views}`, views === 2 && (await page.locator('.view .board[data-board="garden"]').count()) === 1);
      await page.screenshot({ path: `${out}/keystree-${scheme}-beside.png` });
    });
    await step(page, "Shift and F10 opens a line's menu with the keyboard in it, and Escape gives the keyboard back", async () => {
      await pressUntil(page, 'k', (now) => now.text === 'Shop' || now.text.endsWith('Shop'), 'the line of Shop', 6);
      await page.keyboard.press('Shift+F10');
      await page.locator('.row-menu').waitFor();
      const inMenu = await where(page);
      expect(`the menu to have the keyboard, got ${inMenu.pane} ${inMenu.what}`, inMenu.pane === 'menu');
      ringed(inMenu, 'the menu');
      const names = await page.locator('.row-menu > button').allTextContents();
      const second = names.map((one) => one.trim()).find((one, nth) => nth > 0 && /^[a-z]/i.test(one));
      if (second) {
        await page.keyboard.press(second[0].toLowerCase());
        const typed = await where(page);
        expect(`a letter to go to a line it begins, ${second[0]}, got ${typed.text}`, typed.text.toLowerCase().startsWith(second[0].toLowerCase()));
      }
      await shot('menu');
      await page.keyboard.press('Escape');
      await page.locator('.row-menu').waitFor({ state: 'detached' });
      expect(`the keyboard back on Shop, got ${await on(page)}`, (await on(page)) === 'Shop');
    });
    await page.context().close();
  }

  await vim(cli, true);
  for (const scheme of ['dark']) {
    const page = await signedIn(chrome, url, { scheme, problems });
    await step(page, "with Vim mode on, j and k and g g are the tree's", async () => {
      await page.keyboard.press('Alt+3');
      await page.locator('.shell > .sidebar .nav button.nav-item', { hasText: 'Garden' }).waitFor();
      await page.keyboard.press('F6');
      await page.keyboard.press('F6');
      const all = (await lines(page)).map((one) => one.name);
      await page.keyboard.press('Home');
      await page.keyboard.press('j');
      expect(`j to the second line with Vim on, got ${await on(page)}`, (await on(page)) === all[1]);
      await page.keyboard.press('k');
      await page.keyboard.press('Shift+G');
      expect(`G to the last line with Vim on, got ${await on(page)}`, (await on(page)) === all.at(-1));
      await page.keyboard.press('g');
      await page.keyboard.press('g');
      expect(`g g to the first, got ${await on(page)}`, (await on(page)) === all[0]);
    });
    await page.context().close();
  }
  await vim(cli, false);

  for (const scheme of ['dark', 'light']) {
    const page = await signedIn(chrome, url, { scheme, width: 390, height: 800, problems });
    await step(page, `the tree by keys at a phone's width (${scheme})`, async () => {
      await page.keyboard.press('Alt+3');
      await page.locator('.shell > .sidebar .nav').waitFor();
      await pressUntil(page, 'F6', (now) => now.pane === 'side' && /nav-item|section-fold/.test(now.what), 'a line of the tree', 8);
      await page.keyboard.press('Home');
      await page.keyboard.press('j');
      ringed(await where(page), "a line at a phone's width");
      await page.screenshot({ path: `${out}/keystree-phone-${scheme}.png` });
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
console.log("keystree: the side panel's tree goes line by line, folds, unfolds, finds by letters, opens and opens beside by keys alone, its menu too, with Vim on and off");
