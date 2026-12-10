// A page's editing tools on one row, whatever its width (the owner: they never wrap): what does not fit is under "…"
// at the row's end, the tools going in the order they drop, the last of them first, and Comment, which a person reaches
// for most, last of all. The composer's bar the same (card 1071; the owner, of a phone's width: "make sure we make the
// composer bar responsive"), keeping what is used most on its line at any width: attaching, bold, a list, the link and
// Send. Plain values with cases (`toolsfold.test.ts`); `views/toolsfolded.tsx` and `views/composerfold.tsx` measure
// and draw.

/** A thing of the row: a tool by its name, the kind of line's menu (`lines`), or Comment (`comment`). */
export type Folded = string;

/** What drops first from the row's end, as it narrows: the block of code first, Comment last. */
export const DROPS: readonly Folded[] = ['block', 'code', 'quote', 'todo', 'bullets', 'numbers', 'lines', 'strike', 'underline', 'italic', 'bold', 'comment'];

/** The composer's bar in its own order, between attaching and Send: the emoji picker's button (`emoji`), the marks, the kind of line's menu after them, then the link and the lists, the code, and what moves the box into the panel (`widen`). */
export const COMPOSER_ORDER: readonly Folded[] = ['emoji', 'bold', 'italic', 'underline', 'strike', 'lines', 'link', 'numbers', 'bullets', 'quote', 'code', 'block', 'widen'];

/** What Ask them to discuss is on the composer's bar, where it is: last to go, and going, it says Discuss alone rather than drop under "…". */
export const DISCUSS: Folded = 'discuss';

/**
 * What drops first from the composer's bar as it narrows. Bold, the link and the bulleted list never drop: with attaching
 * and Send they are what is used most. The emoji picker's button goes after the marks and before Ask them to discuss is
 * said short: with it kept, Send was past the bar's end at a phone's width (card 1168 put it on the bar; `:` and its name
 * still put an emoji in with it under "…").
 */
export const COMPOSER_DROPS: readonly Folded[] = ['block', 'code', 'quote', 'numbers', 'lines', 'strike', 'underline', 'widen', 'italic', 'emoji', DISCUSS];

/** The things off the row where `count` of them have dropped, of those the row has (`has`), dropping in the order `drops`. */
export function droppedOf(count: number, has: readonly Folded[], drops: readonly Folded[] = DROPS): Folded[] {
  return drops.filter((one) => has.includes(one)).slice(0, Math.max(0, count));
}

/** How many of the row's things can drop at all: those of `drops` it has. */
export const droppable = (has: readonly Folded[], drops: readonly Folded[] = DROPS): number => drops.filter((one) => has.includes(one)).length;

/** What "…" offers of what dropped, in the row's own order (`order`), the kind of line's menu as each kind it offers. */
export function moreOf(dropped: readonly Folded[], order: readonly Folded[], lines: readonly Folded[]): Folded[] {
  return order.filter((one) => dropped.includes(one)).flatMap((one) => (one === 'lines' ? [...lines] : [one]));
}
