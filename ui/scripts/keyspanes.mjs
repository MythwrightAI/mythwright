// The keyboard between the panes of the frame, by keys alone (`panekeys.ts`).
//
//   DAEMON=../target/debug/factory node scripts/keyspanes.mjs [out-dir]
//
// Ada's factory has a shop with a board of three cards. Signed in, and from
// then on with the pointer never used (any press, movement or wheel of it
// fails the step that needed it): F6 goes round the rail, the side panel,
// the tabs and the page, and Shift and F6 back; Ctrl and W then h, j, k
// and l go to the pane that way, as Vim's windows. Each pane reached wears
// the one ring, in the theme's accent. The board is opened from the side
// panel's tree, a card from the board, and the drawer is gone to (Alt,
// Shift and D), its tabs turned by Ctrl and Page Down, left by Ctrl and W
// then h, gone back to, and closed by Escape with the keyboard back on the
// page. In dark and in light, and round again at a phone's width.
import { browser, expect, factory, frames, out, pressUntil, ringed, signedIn, step, where } from './keysrig.mjs';

const { cli, url, stop } = await factory('keyspanes');
let failed = null;
const problems = [];
try {
  await cli('project', 'create', 'Shop', '--without', 'fleet', '--without', 'docs');
  for (const title of ['Paint the door', 'Count the stock', 'Fix the till']) await cli('board', 'add', 'shop', title);
  const chrome = await browser();
  for (const scheme of ['dark', 'light']) {
    const page = await signedIn(chrome, url, { scheme, problems });
    const shot = (name) => page.screenshot({ path: `${out}/keyspanes-${scheme}-${name}.png` });
    const at = async (pane, said) => {
      const now = await where(page);
      expect(`${said}: the keyboard in the ${pane}, got ${now.pane} (${now.what})`, now.pane === pane);
      ringed(now, said);
      return now;
    };

    await step(page, 'F6 from nowhere goes to the rail', async () => {
      await page.keyboard.press('F6');
      await at('rail', 'F6 first');
      await shot('rail');
    });
    await step(page, 'F6 goes round the side panel, the tabs and the page, and back to the rail', async () => {
      const order = [];
      for (const pane of ['side', 'tabs', 'page', 'rail']) {
        await page.keyboard.press('F6');
        order.push((await at(pane, `F6 to the ${pane}`)).pane);
        if (pane !== 'rail') await shot(pane);
      }
      expect(`the order rail, side, tabs, page, rail, got ${order}`, order.join() === 'side,tabs,page,rail');
    });
    await step(page, 'Shift and F6 go back', async () => {
      await page.keyboard.press('Shift+F6');
      await at('page', 'Shift+F6 from the rail');
      await page.keyboard.press('Shift+F6');
      await at('tabs', 'Shift+F6 from the page');
    });
    await step(page, "Ctrl and W then h, j, k and l go as Vim's windows do", async () => {
      const go = async (way, pane) => {
        await page.keyboard.press('Control+w');
        await page.keyboard.press(way);
        await at(pane, `Ctrl+W ${way}`);
      };
      await go('j', 'page');
      await go('h', 'side');
      await go('h', 'rail');
      await go('l', 'side');
      await go('l', 'page');
      await go('k', 'tabs');
      await go('j', 'page');
    });
    await step(page, "the board is opened from the side panel's tree", async () => {
      // Resources, by its key, then the tree; Shop typed to, unfolded, and its Board found by its letter.
      await page.keyboard.press('Alt+2');
      await page.keyboard.press('Control+w');
      await page.keyboard.press('h');
      await at('side', 'the side panel showing Resources');
      await page.keyboard.type('sho');
      await pressUntil(page, 'j', (now) => now.text.startsWith('Shop'), 'the line of Shop', 1);
      const shop = await where(page);
      if (shop.text.startsWith('Shop')) await page.keyboard.press('l');
      await frames(page);
      await page.keyboard.press('j');
      await pressUntil(page, 'j', (now) => /Board$/.test(now.text), 'the line of Board', 12);
      await page.keyboard.press('Enter');
      await page.locator('.board [data-card]').first().waitFor();
    });
    await step(page, 'a card is opened from the board, and the drawer gone to', async () => {
      await page.keyboard.press('Control+w');
      await page.keyboard.press('l');
      await at('page', 'the page with the board');
      await page.keyboard.press('j');
      const card = await where(page);
      expect(`j on the board to go to its first card, got ${card.what}`, card.card !== null);
      await page.keyboard.press('Enter');
      await page.locator('.main > .drawer').waitFor();
      await page.keyboard.press('Alt+Shift+D');
      await at('drawer', 'Alt+Shift+D');
      await shot('drawer');
    });
    await step(page, "the drawer's tabs turn by Ctrl and Page Down while it has the keyboard", async () => {
      const shownTab = () => page.locator('.main > .drawer [role="tablist"] [role="tab"][aria-selected="true"]').first().textContent();
      const tabs = await page.locator('.main > .drawer [role="tablist"] [role="tab"]').count();
      if (tabs > 1) {
        const before = await shownTab();
        await page.keyboard.press('Control+PageDown');
        await frames(page);
        expect(`another tab of the drawer shown, still ${before}`, (await shownTab()) !== before);
        await page.keyboard.press('Control+PageUp');
        await frames(page);
        expect(`the first again, got ${await shownTab()}`, (await shownTab()) === before);
      }
      expect('the drawer still with the keyboard', (await where(page)).pane === 'drawer');
    });
    await step(page, 'the drawer is left and gone back to, and Escape closes it with the keyboard back on the page', async () => {
      await page.keyboard.press('Control+w');
      await page.keyboard.press('h');
      await at('page', 'Ctrl+W h from the drawer');
      await page.keyboard.press('F6');
      await at('drawer', 'F6 from the page with the drawer open');
      await page.keyboard.press('Escape');
      await page.locator('.main > .drawer').waitFor({ state: 'detached' });
      await frames(page);
      await at('page', 'Escape in the drawer');
    });
    await page.context().close();
  }

  // At a phone's width: whatever panes there are, F6 goes round them with the ring on each.
  for (const scheme of ['dark', 'light']) {
    const page = await signedIn(chrome, url, { scheme, width: 390, height: 800, problems });
    await step(page, `F6 goes round the panes at a phone's width (${scheme})`, async () => {
      const seen = new Set();
      for (let n = 0; n < 6; n += 1) {
        await page.keyboard.press('F6');
        const now = await where(page);
        ringed(now, `F6 at a phone's width, ${n + 1}`);
        seen.add(now.pane);
      }
      expect(`the page among the panes at a phone's width, got ${[...seen]}`, seen.has('page'));
      await page.screenshot({ path: `${out}/keyspanes-phone-${scheme}.png` });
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
console.log('keyspanes: F6 and Ctrl+W go round and between the panes by keys alone, each wearing the accent ring, the drawer reached, turned and left');
