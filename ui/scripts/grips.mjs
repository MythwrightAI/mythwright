// A property's grip (cards 1138, 1210, 1211; `views/carrylines.tsx`), as the checks of the lists that have them read it:
// where each grip is beside its own line, and what a press, a drag and Escape on one do. Shared by `propsorder.mjs`
// (a row's tab and its drawer) and `linkrow.mjs` (the side view a link's row is drawn in).

/**
 * Each grip of the list `list` (a locator), by its line: the grip's box, the box of its name's words, its line's (its
 * name and its value together, a line drawing nothing of its own), and the box of the nearest thing round it that cuts
 * off what goes past it (the panel's edge).
 */
export const gripsOf = (list) =>
  list.evaluate((root) => {
    const union = (boxes) => {
      const real = boxes.filter((box) => box.width > 0 || box.height > 0);
      if (real.length === 0) return null;
      const [left, top] = [Math.min(...real.map((box) => box.left)), Math.min(...real.map((box) => box.top))];
      const [right, bottom] = [Math.max(...real.map((box) => box.right)), Math.max(...real.map((box) => box.bottom))];
      return { left, top, right, bottom };
    };
    const clipOf = (from) => {
      for (let at = from.parentElement; at; at = at.parentElement) {
        if (getComputedStyle(at).overflowX !== 'visible') return at.getBoundingClientRect();
      }
      return { left: 0, top: 0, right: window.innerWidth, bottom: window.innerHeight };
    };
    return [...root.querySelectorAll('[data-carry]')]
      .filter((line) => line.querySelector('.carry-grip'))
      .map((line) => {
        const grip = line.querySelector('.carry-grip');
        const name = line.querySelector('dt') ?? line;
        const words = [...name.childNodes].filter((node) => node.nodeType === Node.TEXT_NODE && node.textContent.trim());
        const range = document.createRange();
        const label = union(
          words.map((node) => {
            range.selectNodeContents(node);
            return range.getBoundingClientRect();
          }),
        );
        const box = grip.getBoundingClientRect();
        const clip = clipOf(line);
        return {
          name: line.dataset.carry,
          grip: { left: box.left, top: box.top, right: box.right, bottom: box.bottom },
          label,
          line: union([...line.children].map((part) => part.getBoundingClientRect())) ?? line.getBoundingClientRect().toJSON(),
          clip: { left: clip.left, right: clip.right },
        };
      });
  });

/**
 * What is wrong with where the grips of `list` are drawn: each beside its own line, a little room between it and its
 * name, nothing of it past the panel's edge, nor past the edge of the box `within` it is drawn in where there is one.
 */
export async function gripsAstray(list, width, within = null) {
  const wrong = [];
  const box = within ? await within.boundingBox() : null;
  for (const one of await gripsOf(list)) {
    if (box && one.grip.left < box.x + 2) wrong.push(`${one.name}'s grip on or past the edge of the box it is in (${JSON.stringify({ grip: one.grip, box })})`);
    const middle = (one.grip.top + one.grip.bottom) / 2;
    if (middle < one.line.top || middle > one.line.bottom) wrong.push(`${one.name}'s grip not beside its own line (${JSON.stringify({ grip: one.grip, line: one.line })})`);
    if (one.label && one.label.left - one.grip.right < 4) wrong.push(`${one.name}'s grip ${Math.round(one.label.left - one.grip.right)} px from its name, less than a little room of its own`);
    if (one.grip.left < Math.max(0, one.clip.left) || one.grip.right > Math.min(width, one.clip.right)) wrong.push(`${one.name}'s grip past the panel's edge (${JSON.stringify({ grip: one.grip, clip: one.clip })})`);
  }
  return wrong;
}

/** Counts the requests that put a column somewhere else (`PATCH …/fields/<field>`) a page sends from now. */
export function placings(page) {
  const said = { count: 0 };
  page.on('request', (request) => {
    if (request.method() === 'PATCH' && /\/fields\/[^/?]+/.test(new URL(request.url()).pathname)) said.count += 1;
  });
  return said;
}

/** The centre of a grip's box. */
export async function middleOf(grip) {
  const box = await grip.boundingBox();
  return { x: box.x + box.width / 2, y: box.y + box.height / 2 };
}
