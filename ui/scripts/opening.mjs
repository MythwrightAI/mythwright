// Waiting for a page that is slow to open because the machine is busy, and
// not because it is stuck.
//
// A design canvas draws each screen in a frame of its own, and on a machine
// running eight checks at once on two processors the first frame came once
// after more than the thirty seconds a wait is given (designprototype,
// designedit). A longer bound only moves where a busy machine fails. So a
// wait here is bounded by the page saying nothing new: it goes on while
// what the page shows still changes (how many elements and frames it has,
// what it says), and gives up after `quiet` with nothing changed, saying
// what the page shows. It gives up after `most` all the same, for a page
// that changes forever and never comes to what is waited for.

/** What the page shows, in short: enough to tell whether it is still coming to something. */
const shown = (page) =>
  page.evaluate(() => {
    const frames = [...document.querySelectorAll('iframe')].map((frame) => frame.title || frame.dataset.screen || 'a frame');
    const words = (document.body?.innerText ?? '').replace(/\s+/g, ' ').trim();
    return `${document.querySelectorAll('*').length} elements, frames ${frames.join(', ') || 'none'}; it says: ${words.slice(0, 300)}`;
  });

/**
 * Waits for `locator` to show while the page is still changing: `what` says
 * what is waited for, in the words of the error that says it never came.
 */
export async function whileChanging(page, locator, what, { quiet = 30_000, most = 240_000 } = {}) {
  const began = Date.now();
  let was = await shown(page);
  for (;;) {
    try {
      await locator.waitFor({ timeout: quiet });
      return;
    } catch (error) {
      if (error?.name !== 'TimeoutError') throw error;
      const now = await shown(page);
      if (now === was || Date.now() - began >= most) {
        const why = now === was ? `nothing on the page changed for ${quiet / 1000} s` : `it was still changing after ${most / 1000} s`;
        throw new Error(`expected ${what}; ${why}, and the page shows ${now}`);
      }
      was = now;
    }
  }
}
