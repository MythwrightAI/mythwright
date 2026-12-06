// A number given as an element's style is in pixels, as it was with `preact/compat` (card 957's follow-up): Preact 11
// sets a style's value as it is given, and `width: 178` set as it is is no width at all. Compat said it on every element
// drawn with a hook that did much else (card 955); this says it alone, and only of an element given a style of its own
// that has a number in it, copying that style rather than changing it. Imported first (`main.tsx`), before anything is
// drawn. Which names take a number as it is (`opacity`, `zIndex`, `flex`, `lineHeight`...) is Preact's own list.
import { options } from 'preact';
import type { VNode } from 'preact';

/** The style names whose number is no length, as `preact/compat` reads them. */
const NOT_A_LENGTH = /^(-|f[lo].*[^se]$|g.{5,}[^ps]$|z|o[pr]|(W.{5})?[lL]i.*(t|mp)$|an|(bo|s).{4}Im|sca|m.{6}[ds]|ta|c.*[st]$|wido|ini|asp|fill|st)/;

/** `style` with each number that is a length said in pixels: itself where none is, else a copy. */
export function inPixels(style: Record<string, unknown>): Record<string, unknown> {
  let copied: Record<string, unknown> | null = null;
  for (const key in style) {
    const value = style[key];
    if (typeof value === 'number' && !NOT_A_LENGTH.test(key)) {
      copied ??= { ...style };
      copied[key] = `${value}px`;
    }
  }
  return copied ?? style;
}

const before = options.vnode;
options.vnode = (vnode: VNode) => {
  if (typeof vnode.type === 'string') {
    const props = vnode.props as { style?: unknown };
    const style = props.style;
    if (style && typeof style === 'object' && (style as object).constructor === Object) props.style = inPixels(style as Record<string, unknown>);
  }
  before?.(vnode);
};
