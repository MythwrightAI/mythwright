// Every menu, picker and dialog of the main pages by keys alone.
//
//   DAEMON=../target/debug/factory node scripts/keysmenus.mjs [out-dir]
//
// Ada's factory has a channel, a shop with a board and a page of Topics.
// With the pointer never used (any press, movement or wheel of it fails the
// check): on each main page (the start with Channels, Resources, Topics with
// a page, a board, Settings) every button that says it opens a menu or a
// dialog (`aria-haspopup`), and the ones that open dialogs by their names
// (New channel, New group, New project, the page's icon), is found, reached
// by Tab from its pane, and opened by Enter; then what opened must have the
// keyboard, keep it under the arrows, take a letter to a line of its own
// (a menu) or keep Tab inside itself (a dialog), and close by Escape with
// the keyboard given back to what opened it. One in the tools of a page
// being written is reached from what is written by Alt and F10. The palette, the search, the
// shortcuts, a line's menu (Shift and F10), a block's (Ctrl and /, from
// the page's words) and a card's Give (a) are opened
// by their keys and held the same. One that cannot be is named, and the
// check fails naming each. In dark and in light, and at a phone's width.
import { browser, expect, factory, frames, out, pressUntil, ringed, signedIn, step, where } from './keysrig.mjs';

const { cli, url, stop } = await factory('keysmenus');
let failed = null;
const problems = [];
/** What opens over the page: a menu, a dialog, a list of options, a picker. */
const OPENED = '.row-menu, [role="dialog"], [role="menu"], [role="listbox"], .iconpick, .colourpick, .headmenu, .palette, .commands';
try {
  await cli('project', 'create', 'Shop', '--without', 'fleet', '--without', 'docs');
  await cli('board', 'add', 'shop', 'Paint the door');
  await cli('agent', 'add', 'helper', '--template', 'helper', '--yes');
  await cli('channel', 'create', 'general');
  await cli('page', 'make', '--discussion', 'Opening hours', '--body', 'Nine to five.');
  const chrome = await browser();

  for (const [scheme, width] of [['dark', 1360], ['light', 1360], ['dark', 390]]) {
    const page = await signedIn(chrome, url, { scheme, width, height: 860, problems });
    const wrong = [];
    const walked = [];
    /** The kinds of trigger walked already: one still on the page when another is shown is not walked twice. */
    const kinds = new Set();
    const name = `${scheme}${width < 600 ? '-phone' : ''}`;

    /** What is open over the page now, as a count of each. */
    const openNow = () => page.evaluate((sel) => [...document.querySelectorAll(sel)].filter((one) => one.getClientRects().length > 0).length, OPENED);
    /** Whether what has the keyboard is inside what was opened. */
    const inOpened = () => page.evaluate((sel) => Boolean(document.activeElement?.closest(sel)), OPENED);

    /** Holds what was opened (by `open`, from `trigger` marked `data-walk`, where there is one) to the keys, and closes it. */
    const hold = async (said, open, trigger) => {
      const before = await openNow();
      await open();
      let opened = false;
      for (let n = 0; n < 20 && !opened; n += 1) {
        await frames(page);
        opened = (await openNow()) > before;
      }
      if (!opened) {
        wrong.push(`${said}: Enter opened nothing`);
        return;
      }
      for (let n = 0; n < 10 && !(await inOpened()); n += 1) await frames(page);
      if (!(await inOpened())) {
        wrong.push(`${said}: what opened does not have the keyboard (it is on ${(await where(page)).what})`);
        await page.keyboard.press('Escape');
        return;
      }
      ringed(await where(page), said);
      const menu = await page.evaluate(() => Boolean(document.activeElement?.closest('.row-menu, [role="menu"]')));
      await page.keyboard.press('ArrowDown');
      await frames(page);
      if (!(await inOpened())) wrong.push(`${said}: the down arrow took the keyboard out of it`);
      if (menu) {
        // A letter goes to a line it begins.
        const target = await page.evaluate(() => {
          const lines = [...(document.activeElement?.closest('.row-menu, [role="menu"]')?.querySelectorAll('button, [role^="menuitem"]') ?? [])].filter((one) => one.getClientRects().length > 0);
          const names = lines.map((one) => (one.querySelector('.truncate')?.textContent ?? one.textContent ?? '').trim());
          const at = lines.indexOf(document.activeElement);
          const other = names.find((one, nth) => nth !== at && /^[a-z]/i.test(one) && !names.slice(0, nth).some((was) => was[0]?.toLowerCase() === one[0].toLowerCase()) && names[at]?.[0]?.toLowerCase() !== one[0].toLowerCase());
          return other ?? null;
        });
        if (target) {
          await page.keyboard.press(target[0].toLowerCase());
          await frames(page);
          const now = await where(page);
          const line = (now.name || now.label).toLowerCase();
          if (!(await inOpened()) || !line.startsWith(target[0].toLowerCase())) wrong.push(`${said}: typing ${target[0]} did not go to "${target}", the keyboard on "${now.name || now.label}"`);
        }
      } else {
        for (let n = 0; n < 12; n += 1) await page.keyboard.press('Tab');
        if (!(await inOpened())) wrong.push(`${said}: Tab took the keyboard out of the dialog`);
      }
      await page.screenshot({ path: `${out}/keysmenus-${name}-${walked.length}.png` });
      await page.keyboard.press('Escape');
      let closed = false;
      for (let n = 0; n < 20 && !closed; n += 1) {
        await frames(page);
        closed = (await openNow()) <= before;
      }
      if (!closed) {
        wrong.push(`${said}: Escape did not close it`);
        for (let n = 0; n < 3 && (await openNow()) > before; n += 1) await page.keyboard.press('Escape');
        return;
      }
      if (trigger) {
        for (let n = 0; n < 10 && !(await page.evaluate((mark) => document.activeElement?.getAttribute('data-walk') === mark, trigger)); n += 1) await frames(page);
        if (!(await page.evaluate((mark) => document.activeElement?.getAttribute('data-walk') === mark, trigger))) wrong.push(`${said}: closed, the keyboard is not given back to what opened it (it is on ${(await where(page)).what})`);
      }
      walked.push(said);
    };

    /** Every trigger of a menu or a dialog on the page now that shows and is not inside something opened, marked to be found again. */
    const triggers = (names) =>
      page.evaluate(
        ([sel, names, walkedBefore]) => {
          const seen = new Set(walkedBefore);
          const found = [];
          const all = [...document.querySelectorAll('[aria-haspopup]:not([aria-haspopup="false"]), button')];
          for (const one of all) {
            // A block's grip is the pointer's way to its menu: the keys' way, Ctrl and /, is walked from the editor.
            if (one.closest(sel) || one.closest('.block-handle') || one.getClientRects().length === 0 || one.disabled) continue;
            const said = one.getAttribute('aria-label') || one.getAttribute('title') || one.textContent.trim();
            if (!one.hasAttribute('aria-haspopup') && !names.includes(said)) continue;
            // A row's ⋯ is one of a kind: the first of them is walked.
            const kind = one.classList.contains('row-more') ? 'row-more' : said;
            if (seen.has(kind)) continue;
            seen.add(kind);
            const mark = `walk-${Math.random().toString(36).slice(2, 8)}`;
            one.setAttribute('data-walk', mark);
            const pane = one.closest('.rail') ? 'rail' : one.closest('.sidebar') ? 'side' : one.closest('.panes > .tabs') ? 'tabs' : one.closest('.main > .drawer') ? 'drawer' : 'page';
            found.push({ mark, said, pane, kind });
          }
          return found;
        },
        [OPENED, names, [...kinds]],
      );

    /** Reaches a marked trigger by keys: its pane by F6, then Tab. */
    const reach = async (one) => {
      await pressUntil(page, 'F6', (now) => now.pane === one.pane, `the ${one.pane}`, 7);
      // On from where the pane gave the keyboard, and back the other way where it stands before that.
      for (const key of ['Tab', 'Shift+Tab']) {
        for (let n = 0; n < 100; n += 1) {
          if (await page.evaluate((mark) => document.activeElement?.getAttribute('data-walk') === mark, one.mark)) return true;
          await page.keyboard.press(key);
        }
      }
      return false;
    };

    /** To the side panel's tree: the panel by F6, then its line by Tab (the panel gives the keyboard back where it last was). */
    const toTree = async () => {
      await pressUntil(page, 'F6', (now) => now.pane === 'side', 'the side panel', 7);
      await pressUntil(page, 'Tab', (now) => now.pane === 'side' && /nav-item|section-fold/.test(now.what), 'a line of the tree', 40);
    };

    /** Reaches a marked trigger in a row of tools as a writer does: from the box written in beside it, by Alt and F10, then along by Tab. */
    const reachTools = async (one) => {
      const tools = await page.evaluate((mark) => document.querySelector(`[data-walk="${mark}"]`)?.closest('[role="toolbar"]') !== null, one.mark);
      if (!tools) return false;
      await pressUntil(page, 'F6', (now) => now.pane === one.pane, `the ${one.pane}`, 7);
      const writing = () => page.evaluate(() => document.activeElement?.isContentEditable === true);
      for (const key of ['Tab', 'Shift+Tab']) for (let n = 0; n < 60 && !(await writing()); n += 1) await page.keyboard.press(key);
      // The page's tools show while it is written in, from the frame after it has the keyboard.
      await page.waitForFunction((mark) => {
        const one = document.querySelector(`[data-walk="${mark}"]`);
        return one && getComputedStyle(one).visibility !== 'hidden';
      }, one.mark);
      await page.keyboard.press('Alt+F10');
      for (let n = 0; n < 20; n += 1) {
        if (await page.evaluate((mark) => document.activeElement?.getAttribute('data-walk') === mark, one.mark)) return true;
        await page.keyboard.press('Tab');
      }
      return false;
    };

    /** Walks every trigger found on the page as it stands, but those of a kind walked on a page before. */
    const walkPage = async (place, names = []) => {
      const found = await triggers(names);
      for (const one of found) kinds.add(one.kind);
      for (const one of found) {
        const said = `${place}: ${one.said}`;
        await step(page, `${said} is reached by keys`, async () => {
          if ((await reach(one)) || (await reachTools(one))) return;
          wrong.push(`${said}: Tab does not reach it from its pane, nor Alt and F10 from what is written beside it`);
        });
        if (wrong.at(-1)?.startsWith(`${said}: Tab`)) continue;
        // A tab that opens a menu is chosen by Enter, and its menu opened as a context menu is, by Shift and F10.
        const tab = await page.evaluate((mark) => document.querySelector(`[data-walk="${mark}"]`)?.getAttribute('role') === 'tab', one.mark);
        await step(page, `${said} is used by keys`, () => hold(said, () => page.keyboard.press(tab ? 'Shift+F10' : 'Enter'), one.mark));
      }
    };

    await step(page, 'the start, with Channels', async () => {
      await page.keyboard.press('Alt+1');
      await page.locator('.shell > .sidebar').first().waitFor();
      await walkPage('Channels', ['New channel', 'New group']);
    });
    await step(page, 'the palette, the search and the shortcuts by their keys', async () => {
      await pressUntil(page, 'F6', (now) => now.pane === 'page', 'the page', 7);
      await hold('Show all commands (Ctrl+Shift+P)', () => page.keyboard.press('Control+Shift+P'));
      await hold('Search everything (Ctrl+K)', () => page.keyboard.press('Control+K'));
      await hold('Keyboard shortcuts (Ctrl+Shift+/)', () => page.keyboard.press('Control+Shift+Slash'));
    });
    await step(page, 'Resources, and a line menu by Shift and F10', async () => {
      await page.keyboard.press('Alt+3');
      await page.locator('.shell > .sidebar .nav button.nav-item', { hasText: 'Shop' }).waitFor();
      await walkPage('Resources', ['New project']);
      await toTree();
      await page.keyboard.press('Home');
      await page.keyboard.type('sho');
      await hold("Shop's line (Shift+F10)", () => page.keyboard.press('Shift+F10'));
    });
    await step(page, 'the board', async () => {
      // Unfolded, what is under it is read: its Board is gone to once it is there.
      if ((await where(page)).text.endsWith('Shop')) await page.keyboard.press('l');
      await page.locator('.shell > .sidebar .nav [data-project="shop"] .tree button.nav-item', { hasText: /Board$/ }).first().waitFor();
      await pressUntil(page, 'j', (now) => /Board$/.test(now.text), 'the Board of Shop', 4);
      await page.keyboard.press('Enter');
      await page.locator('.board[data-board="shop"] [data-card]').first().waitFor();
      await walkPage('The board');
      await pressUntil(page, 'F6', (now) => now.pane === 'page', 'the page', 7);
      await page.keyboard.press('j');
      await hold("a card's Give (a)", () => page.keyboard.press('a'));
    });
    await step(page, 'Topics, with a page', async () => {
      await page.keyboard.press('Alt+2');
      await page.locator('.shell > .sidebar .nav button.nav-item', { hasText: 'Opening hours' }).waitFor();
      await toTree();
      // o by itself opens a line beside the page: the page is gone to by j.
      await page.keyboard.press('Home');
      await pressUntil(page, 'j', (now) => now.text.endsWith('Opening hours'), 'the line of Opening hours', 12);
      await page.keyboard.press('Enter');
      await page.locator('.view').filter({ hasText: 'Nine to five' }).first().waitFor();
      // The page as it is written in, which comes a moment after its words: its tools are reached from it.
      await page.locator('.view .ProseMirror[contenteditable="true"]').first().waitFor();
      await walkPage('Pages', ['New wiki', 'Add icon', 'Add cover', 'Change the icon', 'Change the cover']);
      await pressUntil(page, 'F6', (now) => now.pane === 'page', 'the page', 7);
      for (const key of ['Tab', 'Shift+Tab']) for (let n = 0; n < 60 && !(await page.evaluate(() => document.activeElement?.isContentEditable === true)); n += 1) await page.keyboard.press(key);
      await hold("a block's menu (Ctrl+/)", () => page.keyboard.press('Control+Slash'));
      // Put away, the block's menu gives the keyboard to the grip it is drawn under, and Escape again gives it to the
      // words (`handled.mjs`); where the page's margin has no room for the grip it is not shown, and the words have it at once.
      const onGrip = () => page.evaluate(() => document.activeElement?.classList.contains('block-grip') === true);
      if (await onGrip()) {
        await page.keyboard.press('Escape');
        for (let n = 0; n < 10 && (await onGrip()); n += 1) await frames(page);
      }
      expect(`the keyboard back in the page's words, got ${(await where(page)).what}`, await page.evaluate(() => document.activeElement?.isContentEditable === true));
    });
    await step(page, 'Settings', async () => {
      // From the list of commands, as from anywhere: at a phone's width the rail is put away with the side panel.
      await page.keyboard.press('Control+Shift+P');
      await page.keyboard.type('Open Settings');
      await page.keyboard.press('Enter');
      await page.locator('.view').filter({ hasText: 'Appearance' }).first().waitFor();
      await walkPage('Settings');
    });
    console.log(`keysmenus ${name}: walked ${walked.length}: ${walked.join(' · ')}`);
    expect(`every menu, picker and dialog to be used and closed by keys alone (${name}):\n  ${wrong.join('\n  ')}`, wrong.length === 0);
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
console.log('keysmenus: every menu, picker and dialog found on the main pages opens, is gone through and closes by keys alone, the keyboard given back');
