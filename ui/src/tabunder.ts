// The tab shown is drawn over the + so that its foot, curving into the page, is whole where the + stands snug after it;
// scrolled so that a tab passes under the +, the + is drawn over it instead (`data-under`, `tabstrip.css`), so the +
// is never covered: a tab's words stand a layer up, over its own pill (card 1020: the row narrower by the program's
// mark, a scroll half way put a tab's words over the +).

import type { RefObject } from 'preact';
import { useEffect } from 'preact/hooks';

/** Whether any of `tabs` passes under `plus`, by their boxes. */
export function passesUnder(tabs: { left: number; right: number }[], plus: { left: number; right: number } | null): boolean {
  return plus !== null && tabs.some((tab) => tab.right > plus.left + 1 && tab.left < plus.right - 1);
}

/** Keeps `data-under` on the row while a tab passes under its +, looked at as the row scrolls and as `deps` change. */
export function useUnderPlus(row: RefObject<HTMLDivElement | null>, deps: unknown[]): void {
  useEffect(() => {
    const strip = row.current;
    if (!strip) return;
    const looked = () => {
      const plus = strip.querySelector<HTMLElement>('.tabs-new')?.getBoundingClientRect() ?? null;
      const under = passesUnder([...strip.querySelectorAll<HTMLElement>('.tab')].map((one) => one.getBoundingClientRect()), plus);
      if (under !== strip.hasAttribute('data-under')) strip.toggleAttribute('data-under', under);
    };
    looked();
    strip.addEventListener('scroll', looked, { passive: true });
    return () => strip.removeEventListener('scroll', looked);
    // Looked at again whenever what the row holds changes, as the caller says.
  }, deps);
}
