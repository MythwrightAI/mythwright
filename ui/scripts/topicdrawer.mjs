// The drawer of a topic's page, as the checks reach it: opened from the
// gear at the right of the page's head, its tabs (Details, Comments and
// History on an article; Details and History on a thread), and the one
// showing, found once the drawer is at rest (`drawer.mjs`).

import { BAND, DRAWER_AT_REST } from './drawer.mjs';

/** The Page a locator is of, or the page itself. */
const pageOf = (on) => (typeof on.page === 'function' ? on.page() : on);

/**
 * The gear at the right of a topic's page's head, which opens its drawer and puts it away: in the band over the drawer
 * while the drawer is open beside the page (card 1013, `drawer.mjs`).
 */
export const drawerGear = (on) => on.locator('.topic-top .topic-drawer-open').or(pageOf(on).locator(`${BAND} .topic-drawer-open`));

/** A tab of the open drawer of a topic's page, by what the tab is (`details`, `comments`, `history`). */
export const paneTab = (on, pane) => pageOf(on).locator(`.drawer .topic-drawer [role="tab"][data-tab="${pane}"]`);

/** The open drawer of a topic's page at rest, at the tab `pane`. */
export const paneShowing = (on, pane) => pageOf(on).locator(`${DRAWER_AT_REST} .topic-drawer[data-pane="${pane}"]`);

/** Waits for the drawer of a topic's page to be at rest at `pane`. */
export async function inPane(on, pane, what) {
  await paneShowing(on, pane)
    .waitFor({ timeout: 10000 })
    .catch(() => {
      throw new Error(`expected the topic's drawer at ${pane}: ${what}`);
    });
  return paneShowing(on, pane);
}

/** Opens the drawer of the topic's page `on` shows by its gear, where it is not open, and shows its tab `pane`: what it shows then. */
export async function openPane(on, pane, what = `${pane} opened`) {
  const page = pageOf(on);
  if ((await page.locator('.drawer .topic-drawer').count()) === 0) await drawerGear(page).click();
  await page.locator(`${DRAWER_AT_REST} .topic-drawer`).waitFor({ timeout: 10000 });
  if ((await paneTab(page, pane).getAttribute('aria-selected')) !== 'true') await paneTab(page, pane).click();
  return inPane(page, pane, what);
}

/** Puts the drawer away by the arrow at the end of its head (it lies over the page's gear), and waits for it to be gone. */
export async function closePane(on) {
  const page = pageOf(on);
  if ((await page.locator('.drawer .topic-drawer').count()) === 0) return;
  await page.locator('.drawer .drawer-head .drawer-fold').click();
  await page.locator('.drawer').waitFor({ state: 'detached', timeout: 10000 });
}
