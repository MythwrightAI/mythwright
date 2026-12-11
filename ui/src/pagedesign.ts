// A page's Design panel (card 1221, spec 1246), what is not drawn of it: the
// command and key that open and close it, the widths a page is previewed at,
// how wide a page drawn as a web page is, and which block of the page a press
// chooses. The panel itself is `views/designpanel.tsx`.
//
// - The command `page.design` (Alt, Shift and B, `commandspecs.ts`) asks the
//   page in front, which knows its drawer, as `page.properties` does
//   (`propsasked.ts`): a page that may be designed says so on its element
//   (`data-designable`) and hears the asking as an event of its own.
// - The preview's width is yours alone, and only while the panel is open: a
//   page is drawn at a phone's or a tablet's width in place, its column that
//   wide, its blocks laid out as they are there (the columns one over another
//   below a tablet's), and at a desktop's as it is.
// - A press on a block of the page while the panel is open chooses it by its
//   id (`chosenblock.ts`): the innermost block pressed that says one; one that
//   says none is given one first by the editor it is drawn in, written into its
//   own text as any change of the page is (`write/blockmarked.ts`), where the
//   one pressing may write the page.

import { signal } from '@preact/signals';
import { askBlockNamed } from './chosenblock.ts';
import { FULL } from './pagesettings.ts';

/** The command that opens a page's Design panel, or closes it. */
export const DESIGN_COMMAND = 'page.design';

/** What a page that may be designed hears when its panel is asked for. */
export const DESIGN_ASKED = 'design-asked';

/** The keys that open and close the panel, as the panel shows them. */
export const DESIGN_KEYS = 'Alt+Shift+B';

/** The page that may be designed in the view `from` is in, or the one in front: what the command asks. */
function pageAsked(from: Element | null): Element | null {
  const view = from?.closest('.view') ?? document.querySelector('.view[data-focused="true"]');
  return (view ?? document).querySelector('.topic-page[data-designable]');
}

/** Asks the page in front for its Design panel; whether there was one to ask. */
export function askDesign(from: Element | null): boolean {
  const page = pageAsked(from);
  page?.dispatchEvent(new CustomEvent(DESIGN_ASKED));
  return page !== null;
}

/** Whether a page in front may be designed. */
export function designOffered(): boolean {
  return pageAsked(null) !== null;
}

/** A width a page is previewed at. */
export type PreviewAt = 'phone' | 'tablet' | 'desktop';

/** The widths offered, each with what it is called and how wide it is drawn (a desktop's: as the page is). */
export const PREVIEWS: readonly { at: PreviewAt; label: string; width: number | null }[] = [
  { at: 'phone', label: 'Phone 390', width: 390 },
  { at: 'tablet', label: 'Tablet 768', width: 768 },
  { at: 'desktop', label: 'Desktop', width: null },
];

/** The width the page in front is previewed at in its Design panel: yours, and this window's. */
export const previewAt = signal<PreviewAt>('desktop');

/** The widest a page drawn as a web page is where it says no width of its own: the library's `width.wide`. */
const WIDE = 'var(--page-width-wide, 1040px)';

/**
 * How wide the column of a page drawn as a web page is, as a value of CSS: the width its settings say (a token of its
 * library, as the page's tokens give it, `--page-width-wide`; or the whole width), else the library's wide one.
 */
export function webWidth(width: string | null): string {
  if (width === FULL) return '100vw';
  if (width && /^[A-Za-z0-9][A-Za-z0-9._-]*$/.test(width)) return `var(--page-${width.replaceAll('.', '-')}, 1040px)`;
  return WIDE;
}

/**
 * The block a press on `target` chooses, by its id: the innermost block drawn there that says one, a block shown as
 * its text by the first id it says, or the block pressed given one by its editor (`naming`, where it may be written);
 * nothing where no block was pressed or none could be named.
 */
export function blockPressed(target: Element | null, naming: boolean): string | null {
  const shown = target?.closest<HTMLElement>('[data-block-text]');
  if (shown) return shown.dataset.blockText?.split(' ')[0] || null;
  const laid = target?.closest<HTMLElement>('.laid');
  if (!laid) return null;
  if (laid.dataset.block) return laid.dataset.block;
  // A block that says no id, inside one that says one: that one. Else the page's own block it is (or is in) is given
  // one by its editor, which writes the line into its text; a block inside it is named by its own text, later (P5).
  const holder = laid.parentElement?.closest<HTMLElement>('.laid[data-block]');
  if (holder) return holder.dataset.block ?? null;
  let top = laid;
  while (top.parentElement?.closest('.laid')) top = top.parentElement.closest<HTMLElement>('.laid')!;
  return naming ? askBlockNamed(top) : null;
}
