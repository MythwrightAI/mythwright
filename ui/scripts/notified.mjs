// The inbox as a check reaches it, now that it is the one place anybody is
// told anything (card 1307, the owner: "just ditch notifications, just make
// the inbox be the primary notification center"): a notice, a message that
// names one, a page one follows, each a line of the box (`views/inbox.tsx`),
// counted in its one count and its grey dot. There is no notifications panel,
// no Show notifications and no Alt, Shift and N (`noticesside.tsx` went), and
// nothing on the rail is orange.

import { sideSettled } from './drawer.mjs';

/** The inbox's panel of `page`, where it shows the box. */
export const inboxOf = (page) => page.getByRole('navigation', { name: 'Inbox', exact: true });

/** What the inbox's place on the rail is called: how many wait in the box, notices with the rest, and what waits out of sight. */
export const inboxSaid = (page) => page.evaluate(() => document.querySelector('.rail .rail-inbox')?.getAttribute('aria-label') ?? '');

/**
 * Waits for a line to wait unread in the box of whoever `page` is signed in as, or for none to, as the daemon says it;
 * with `kind`, a line of that kind (`notice`, `named`, `followed`). And holds that the inbox's place on the rail says it
 * as one count, by its name, and never by a word of notifications or an orange dot (cards 1293, 1307).
 */
export async function waitsUnread(page, unread = true, kind = null, timeout = 10000) {
  await page.waitForFunction(
    async ([unread, kind]) => {
      const said = await fetch('/api/inbox', { headers: { 'x-page-key': localStorage.getItem('page-key') ?? '' } }).then((answer) => answer.json(), () => null);
      if (said === null) return false;
      const waiting = kind ? (said.lines ?? []).filter((line) => line.kind === kind && line.read === null).length : said.unread;
      return waiting > 0 === unread;
    },
    [unread, kind],
    { timeout, polling: 100 },
  );
  const tray = await page.evaluate(() => {
    const place = document.querySelector('.rail .rail-inbox');
    return { name: place?.getAttribute('aria-label') ?? '', orange: place?.querySelectorAll('.inbox-dot.rings').length ?? 0 };
  });
  if (/notification/i.test(tray.name) || tray.orange > 0) throw new Error(`expected the inbox's place on the rail to say one count and nothing of notifications, got ${JSON.stringify(tray)}`);
}

/**
 * Shows the box in the side panel by its key (Alt and 4), the side panel brought with it where it is away, and gives its
 * panel. A notice is a line of it as any other.
 */
export async function showInbox(page) {
  const there = inboxOf(page);
  if (await there.isVisible().catch(() => false)) return there;
  await page.keyboard.press('Alt+4');
  await there.waitFor();
  // Where the side panel was away (as it starts on a phone), it slides in with it: measured once at rest.
  await sideSettled(page);
  return there;
}

/**
 * What the inbox's place is called while `unread` wait in the box, whatever it says besides of what waits out of sight:
 * a name to find it by (`getByRole(.., { name })`).
 */
export const boxCounted = (unread) => new RegExp(`^Inbox${unread ? `, ${unread} unread` : ''}(, \\d+ unread in (a channel|channels) of another workspace)?$`);
