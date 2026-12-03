// What a check of a page at a phone's or a tablet's width holds of it by the boxes, beside `crowded.mjs` (nothing over
// anything else or past the window): what is pressed is large enough for a finger, and what lies over the page (a
// menu, a popover, the drawer) is wholly on the screen. Each answers what is wrong, a sentence a thing, and nothing
// where all is well.
//
// What is large enough is said where it is asked: 44 px each way where a finger is what presses it most (a page's own
// tools, a drawer's ways on, a token's value), and the phone's own floor elsewhere (`phone.css`: a button 34 px tall,
// and as wide as its words), which a check asks for by saying 34.

/** What a finger presses. */
const PRESSED = 'button, [role="tab"], [role="radio"], [role="menuitem"], [role="option"], select, input:not([type="hidden"]), a[href]';

/**
 * What is pressed inside `within` (a selector) and shown, but less than `least` px tall, or less than `wide` px wide
 * (`least` where nothing is said; 34, the phone's own button, where `least` is not said either). `except` is a selector of what is left out on purpose, said where it is used.
 */
export const tooSmall = (page, within, least = 34, { wide = least, except = '' } = {}) =>
  page.evaluate(
    ([within, pressed, least, wide, except]) => {
      const said = [];
      for (const root of document.querySelectorAll(within)) {
        for (const one of root.querySelectorAll(pressed)) {
          if (except && one.matches(except)) continue;
          if (one.disabled) continue;
          const box = one.getBoundingClientRect();
          if (box.width < 1 || box.height < 1) continue;
          const style = getComputedStyle(one);
          if (style.visibility === 'hidden' || Number(style.opacity) === 0) continue;
          // What a checkbox or a radio is pressed by is its label, which is measured where it is one.
          const by = one.matches('input[type="checkbox"], input[type="radio"]') ? (one.closest('label') ?? one) : one;
          const at = by.getBoundingClientRect();
          // Only what is in the window: what is scrolled out of sight is measured where it is scrolled to.
          if (at.bottom <= 0 || at.top >= window.innerHeight || at.right <= 0 || at.left >= window.innerWidth) continue;
          if (at.height < least - 0.5 || at.width < wide - 0.5) {
            const name = (one.getAttribute('aria-label') ?? one.textContent ?? one.tagName).trim().replace(/\s+/g, ' ').slice(0, 32) || one.tagName.toLowerCase();
            said.push(`"${name}" is ${Math.round(at.width)} by ${Math.round(at.height)}`);
          }
        }
      }
      return said;
    },
    [within, PRESSED, least, wide, except],
  );

/** Whether all of what `locator` finds first is on the screen: a sentence saying where it is if not, and nothing if it is. */
export async function offScreen(page, locator, what) {
  const box = await locator.first().boundingBox();
  const screen = page.viewportSize();
  if (!box) return [`${what} is not shown`];
  const ok = box.x >= -0.5 && box.y >= -0.5 && box.x + box.width <= screen.width + 0.5 && box.y + box.height <= screen.height + 0.5;
  return ok ? [] : [`${what} is not wholly on the screen: ${Math.round(box.x)},${Math.round(box.y)} ${Math.round(box.width)} by ${Math.round(box.height)} in ${screen.width} by ${screen.height}`];
}
