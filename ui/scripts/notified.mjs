// The notifications, as a check reaches them: a part of the inbox's panel
// since card 1255 (the bell's log at the top right before), shown from the
// inbox's place on the rail and the line at the head of the inbox, the
// side panel brought back first where it is away (at a phone's width the
// rail goes with it). `views/noticesside.tsx` draws them.

/** The notifications' panel of `page`, where it shows. */
export const notificationsOf = (page) => page.getByRole('navigation', { name: 'Notifications', exact: true });

/** What the inbox's place on the rail is called: how many wait in the box, whether a notification waits, and what waits out of sight. */
export const inboxSaid = (page) => page.evaluate(() => document.querySelector('.rail .rail-inbox')?.getAttribute('aria-label') ?? '');

/** Waits for the inbox's place to say that a notification waits unread, or that none does. */
export const ringing = (page, unread = true, timeout = 10000) =>
  page.waitForFunction((unread) => /notifications unread/.test(document.querySelector('.rail .rail-inbox')?.getAttribute('aria-label') ?? '') === unread, unread, { timeout });

/** Shows the notifications in the inbox's panel, pressed by `press` (`click`, or `tap` under a finger), and gives their panel. */
export async function showNotifications(page, press = 'click') {
  const there = notificationsOf(page);
  if (await there.isVisible().catch(() => false)) return there;
  const rail = page.locator('.rail');
  if ((await rail.count()) === 0 || !(await rail.isVisible())) await page.getByRole('button', { name: 'Expand the side panel', exact: true }).first()[press]();
  const box = page.getByRole('navigation', { name: 'Inbox', exact: true });
  if (!(await box.isVisible().catch(() => false)) && !(await there.isVisible().catch(() => false))) await page.locator('.rail .rail-inbox')[press]();
  if (!(await there.isVisible().catch(() => false))) await box.locator('.notices-entry')[press]();
  await there.waitFor();
  return there;
}

/**
 * What the inbox's place is called while `unread` wait in the box, whatever it says besides of notifications and of
 * what waits out of sight: a name to find it by (`getByRole(.., { name })`).
 */
export const boxCounted = (unread) => new RegExp(`^Inbox${unread ? `, ${unread} unread` : ''}(, notifications unread)?(, \\d+ unread in (a channel|channels) of another workspace)?$`);
