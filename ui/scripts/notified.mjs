// The notifications, as a check reaches them: a part of the inbox's panel
// since card 1255 (the bell's log at the top right before), shown by their
// command (`notifications.show`, Alt, Shift and N; Show notifications in the
// palette) since card 1293 took their line away from the head of the inbox
// and what the inbox's place on the rail said of them. `views/noticesside.tsx`
// draws them.

import { sideSettled } from './drawer.mjs';

/** The notifications' panel of `page`, where it shows. */
export const notificationsOf = (page) => page.getByRole('navigation', { name: 'Notifications', exact: true });

/** What the inbox's place on the rail is called: how many wait in the box, and what waits out of sight; nothing of the notifications (card 1293). */
export const inboxSaid = (page) => page.evaluate(() => document.querySelector('.rail .rail-inbox')?.getAttribute('aria-label') ?? '');

/**
 * Waits for a notification to wait unread for whoever `page` is signed in as, or for none to: as the daemon says it,
 * since nothing outside the notifications' own panel says it on the page (card 1293). And holds that the inbox's place
 * on the rail says nothing of it either way, by its name or an orange dot.
 */
export async function ringing(page, unread = true, timeout = 10000) {
  await page.waitForFunction(
    async (unread) => {
      const said = await fetch('/api/notices?limit=1', { headers: { 'x-page-key': localStorage.getItem('page-key') ?? '' } }).then((answer) => answer.json(), () => null);
      return said !== null && said.unread > 0 === unread;
    },
    unread,
    { timeout, polling: 100 },
  );
  const tray = await page.evaluate(() => {
    const place = document.querySelector('.rail .rail-inbox');
    return { name: place?.getAttribute('aria-label') ?? '', orange: place?.querySelectorAll('.inbox-dot.rings').length ?? 0 };
  });
  if (/notification/i.test(tray.name) || tray.orange > 0) throw new Error(`expected the inbox's place on the rail to say nothing of the notifications, got ${JSON.stringify(tray)}`);
}

/**
 * Shows the notifications in the inbox's panel by their command's keys (Alt, Shift and N), the side panel brought with
 * them where it is away, and gives their panel. Nothing at the head of the inbox leads to them (card 1293).
 */
export async function showNotifications(page) {
  const there = notificationsOf(page);
  if (await there.isVisible().catch(() => false)) return there;
  await page.keyboard.press('Alt+Shift+N');
  await there.waitFor();
  // Where the side panel was away (as it starts on a phone), it slides in with them: measured once at rest.
  await sideSettled(page);
  return there;
}

/**
 * What the inbox's place is called while `unread` wait in the box, whatever it says besides of what waits out of sight,
 * and nothing of the notifications: a name to find it by (`getByRole(.., { name })`).
 */
export const boxCounted = (unread) => new RegExp(`^Inbox${unread ? `, ${unread} unread` : ''}(, \\d+ unread in (a channel|channels) of another workspace)?$`);
