// A list kept at its foot stays at its foot as anything in it grows.
//
// A channel and a thread are kept at their newest message while the reader
// is there. New messages put them back (they are counted), but a message
// also grows after it is drawn: reactions come under it (an agent's 👍 and
// ⏳ as it takes what it was asked), a picture in it loads, its late parts
// come, and the box the list is in is made shorter by what comes under it
// (who is at work, what waits to be sent). Each of those left the newest
// message cut off at the list's foot, and the reader at the bottom had to
// scroll to read what had come.
//
// So the list's size is followed, as the browser tells it and never on a
// timer: the list's own box (made shorter or taller) and each thing in it
// (a `ResizeObserver` on every child, the new ones added as they come,
// which a `MutationObserver` on the list's children says). Whenever any of
// them is laid out at another size and the list was at its foot, it is put
// back there. A reader who has scrolled up is not at the foot, and is left
// where they are: what grows under them is out of sight below.

import { useLayoutEffect } from 'preact/hooks';

/**
 * Keeps `list` at its foot as it and what is in it change size, while
 * `kept()` says it is to be (the reader was there, and nothing else is to
 * be held in sight). `toFoot` puts it there, so that whoever keeps where it
 * was last put can tell its own scroll from the reader's.
 */
export function useKeptAtFoot(list: { current: HTMLElement | null }, kept: () => boolean, toFoot: (box: HTMLElement) => void, again: unknown[] = []): void {
  useLayoutEffect(() => {
    const box = list.current;
    if (!box || typeof ResizeObserver === 'undefined') return;
    const sized = new ResizeObserver(() => {
      if (kept()) toFoot(box);
    });
    sized.observe(box);
    for (const one of box.children) sized.observe(one);
    const came = new MutationObserver((changes) => {
      for (const change of changes) {
        for (const one of change.addedNodes) if (one instanceof Element) sized.observe(one);
        for (const one of change.removedNodes) if (one instanceof Element) sized.unobserve(one);
      }
    });
    came.observe(box, { childList: true });
    return () => {
      came.disconnect();
      sized.disconnect();
    };
  }, again);
}
