// What stays in sight at the top of a page as it scrolls, over what is written on it.

/** How much of the top of what scrolls is covered over an editor at `at`, on a page whose top row stays in sight (`--top-row`), and its head's line of tools while it is written (`--held-head`). */
export function heldOver(at: Element): number {
  const page = at.closest('.topic-page');
  if (!page) return 0;
  const style = getComputedStyle(page);
  return (parseFloat(style.getPropertyValue('--top-row')) || 0) + (parseFloat(style.getPropertyValue('--held-head')) || 0);
}
