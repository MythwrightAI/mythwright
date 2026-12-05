// A page's editing tools on one row, whatever its width (the owner: they never wrap): what does not fit is under "…"
// at the row's end, the tools going in the order they drop, the last of them first, and Comment, which a person reaches
// for most, last of all. Plain values with cases (`toolsfold.test.ts`); `views/toolsfolded.tsx` measures and draws.

/** A thing of the row: a tool by its name, the kind of line's menu (`lines`), or Comment (`comment`). */
export type Folded = string;

/** What drops first from the row's end, as it narrows: the block of code first, Comment last. */
export const DROPS: readonly Folded[] = ['block', 'code', 'quote', 'todo', 'bullets', 'numbers', 'lines', 'strike', 'underline', 'italic', 'bold', 'comment'];

/** The things off the row where `count` of them have dropped, of those the row has (`has`). */
export function droppedOf(count: number, has: readonly Folded[]): Folded[] {
  return DROPS.filter((one) => has.includes(one)).slice(0, Math.max(0, count));
}

/** What "…" offers of what dropped, in the row's own order (`order`), the kind of line's menu as each kind it offers. */
export function moreOf(dropped: readonly Folded[], order: readonly Folded[], lines: readonly Folded[]): Folded[] {
  return order.filter((one) => dropped.includes(one)).flatMap((one) => (one === 'lines' ? [...lines] : [one]));
}
