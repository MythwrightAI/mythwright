// The side panel folding away, as `channel.mjs` holds it: that check's own
// part, in a file of its own because the check was past its limit of
// lines. It starts no daemon and no browser: it is handed the page
// `channel.mjs` has open on #general.
//
// A button at the panel's head, across from what it is called, folds it
// away for room; what brings it back, showing what it showed, is then where
// the tabs begin, and not on the rail. Ctrl and backslash do the same, and
// Ctrl, Shift and slash list the keys there are.
import { sideSettled } from './drawer.mjs';

/** Turns the side panel to a view on the rail, unless it is showing already. */
export async function side(page, name) {
  // The rail's: the Resources panel has lines called Channels and Settings too.
  const button = page.locator('.rail').getByRole('button', { name, exact: true });
  if ((await button.getAttribute('aria-pressed')) !== 'true') await button.click();
}

/** Folds the side panel away and back, by its button and by the keyboard, on the page of a channel. */
export async function sideFolds({ page, out, expect }) {
  // A button at the panel's head, across from what it is called, folds it
  // away for room. What brings it back, showing what it showed, is then
  // where the tabs begin, and not on the rail.
  const fold = page.getByRole('button', { name: 'Collapse the side panel', exact: true });
  const head = await page.locator('.sidebar .brand').boundingBox();
  const folds = await fold.boundingBox();
  expect(
    `the button that folds the panel to be at the right of its head, got ${JSON.stringify(folds)} in ${JSON.stringify(head)}`,
    folds.y >= head.y && folds.y + folds.height <= head.y + head.height && folds.x + folds.width > head.x + head.width - 24,
  );
  expect('no such button on the rail', (await page.locator('.rail').getByRole('button', { name: /the side panel/ }).count()) === 0);
  await fold.click();
  await sideSettled(page);
  expect('the side panel to be gone', (await page.locator('.sidebar').count()) === 0);
  const unfold = page.getByRole('button', { name: 'Expand the side panel', exact: true });
  const firstTab = await page.getByRole('tab').first().boundingBox();
  const unfolds = await unfold.boundingBox();
  expect(
    `what brings it back to be before the first tab, in its row, got ${JSON.stringify(unfolds)} before ${JSON.stringify(firstTab)}`,
    Math.abs(unfolds.x + unfolds.width - firstTab.x) < 2 && Math.abs(unfolds.y - firstTab.y) < 2 && Math.abs(unfolds.height - firstTab.height) < 2,
  );
  await page.screenshot({ path: `${out}/channel-7-folded.png` });
  await unfold.click();
  await sideSettled(page);
  await page.getByRole('navigation', { name: 'Channels' }).waitFor();
  await side(page, 'Resources');
  await page.getByRole('button', { name: 'Collapse the side panel', exact: true }).click();
  await sideSettled(page);
  await page.getByRole('button', { name: 'Expand the side panel', exact: true }).click();
  await sideSettled(page);
  await page.getByRole('navigation', { name: 'Resources' }).waitFor();
  await side(page, 'Channels');
  // The same from the keyboard; and the keys there are, are listed on asking.
  await page.keyboard.press('Control+Backslash');
  expect('Ctrl and backslash to fold the side panel away', (await page.locator('.sidebar').count()) === 0);
  await page.keyboard.press('Control+Backslash');
  await sideSettled(page);
  await page.getByRole('navigation', { name: 'Channels' }).waitFor();
  await page.keyboard.press('Control+Shift+Slash');
  const keys = page.getByRole('dialog');
  await keys.getByText('Keyboard shortcuts').first().waitFor();
  const shortcuts = (await keys.locator('.shortcut').allInnerTexts()).map((one) => one.replace(/\s+/g, ' ').trim());
  expect(`the shortcuts to be listed with their keys, got ${shortcuts.slice(0, 4).join(' | ')}`, shortcuts.includes('Search everything Ctrl + K') && shortcuts.includes('Keyboard shortcuts Ctrl + Shift + /') && shortcuts.includes('Collapse or expand the side panel Ctrl + \\'));
  await page.screenshot({ path: `${out}/channel-8-shortcuts.png` });
  await page.waitForTimeout(200);
  await page.keyboard.press('Escape');
  await keys.waitFor({ state: 'detached' });
}
