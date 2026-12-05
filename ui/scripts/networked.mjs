// A browser drops every request in flight when the system says the network
// changed, loopback included (`net::ERR_NETWORK_CHANGED`, `client.md`). On
// this machine WSL changes its network now and then while a check runs, and
// a check failed for it twice in one walk (the walkthrough on the console
// line the browser wrote, sideslow on a card its own setup sent). Neither is
// the client's doing: what the page opens with is loaded again by the page
// itself, a read made later is sent once more by the client (`sentOnce`), and
// anything else made later and dropped is reported as any failure is, which
// the check then finds in what the page shows.
//
// So a check that fails on the page's console lines does not fail on that
// one (`droppedByNetwork`), nor on the client saying the daemon did not
// answer the request that was dropped (`pageErrors`, which says any other
// failed request with the page's errors: head failed so once), and what a check sends from the page for its own
// setup is sent once more where the browser dropped it (`sendsAgain`, then
// `window.sentAgain` in place of `fetch`). Nothing the client sends itself is
// sent again: that would hide what the client does when it is dropped.

/** Whether a line of the page's console is the browser saying it dropped a request as the network changed. */
export const droppedByNetwork = (text) => /net::ERR_NETWORK_CHANGED/.test(text);

/**
 * Gives the page, as it is and after every navigation, `window.sentAgain`:
 * `fetch`, sent once more where the browser threw (`Failed to fetch`), as it
 * does for a request it dropped. Only for what a check sends for itself. A
 * change sent again could be made twice where the daemon had made it before
 * the answer was lost; of 227 cards dropped so in a crowd here (card 892),
 * none had been, and a check that counts what it made (`boardrows`,
 * `boardspeed`) would say one made twice as a count one too many.
 */
export async function sendsAgain(page) {
  const define = () => {
    window.sentAgain = async (...asked) => {
      try {
        return await fetch(...asked);
      } catch (dropped) {
        if (!(dropped instanceof TypeError)) throw dropped;
        return fetch(...asked);
      }
    };
  };
  await page.addInitScript(define);
  await page.evaluate(define);
}

/**
 * Hears `page`'s errors into `problems`, but for the client's own word that
 * the daemon did not answer where a request of the page had just been
 * dropped as the network changed: that is the same drop, said by the page
 * that made the request. Any other failed request is said with it.
 */
export function pageErrors(page, problems) {
  const dropped = [];
  const failed = [];
  page.on('requestfailed', (request) => {
    const why = request.failure()?.errorText ?? '';
    (droppedByNetwork(why) ? dropped : failed).push(`${request.method()} ${new URL(request.url()).pathname}: ${why}`);
  });
  page.on('pageerror', (error) => {
    if (error.message === 'The daemon is not answering.' && dropped.length > 0) return;
    problems.push(failed.length > 0 ? `${error.message} (requests that failed: ${failed.join(', ')})` : error.message);
  });
}
