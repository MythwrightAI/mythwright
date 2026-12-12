// A page's colour scheme, typeface and text size (card 1221, the page builder's
// This page; `pagesettings.ts` reads them from its row): each a token of its
// design library, worn as the page's own custom properties, the same in the
// factory and on its site, which draws a page by this same code
// (`topicsite.ts`). Which of the three a page says is listed in `data-look`
// (`scheme typeface text`), and each sheet (`designpanel.css` in the factory,
// `crates/design/src/topical.css` on a site) reads the properties where it is
// said: a scheme's ground and words, and what is drawn on it, as a block's
// scheme is (`blockstyles.ts`); a typography's size, leading, weight and
// tracking; a font family.
//
// In the factory whoever reads keeps their own Aa: where they chose a text size
// or a typeface of their own it wins over the page's (`appearance.css`), and a
// site always draws the page's.

import { SCHEME_COLOURS } from './blockstyles.ts';

/** What a page says of how it looks, each a token's path, nothing where it says nothing. */
export interface Look {
  scheme?: string | null;
  typeface?: string | null;
  text?: string | null;
}

/** How a page wears its look: which it says (`data-look`), and the custom properties they set; nothing where it says none. */
export interface LookMarks {
  'data-look'?: string;
  style: Record<string, string>;
}

/** The marks of a page's look, a token drawn as the variable `variable` names it (`--page-scheme-dark-text` in the factory, `--scheme-dark-text` on a site). */
export function lookMarks(look: Look, variable: (path: string) => string): LookMarks {
  const said: string[] = [];
  const style: Record<string, string> = {};
  if (look.scheme) {
    said.push('scheme');
    for (const colour of SCHEME_COLOURS) style[`--look-scheme-${colour === 'background' ? 'bg' : colour}`] = `var(${variable(`${look.scheme}.${colour}`)})`;
  }
  if (look.typeface) {
    said.push('typeface');
    style['--look-font'] = `var(${variable(look.typeface)})`;
  }
  if (look.text) {
    said.push('text');
    const of = variable(look.text);
    // A typography is its parts' variables (`-font-size`, …); a dimension is the size alone.
    style['--look-text-size'] = `var(${of}-font-size, var(${of}))`;
    style['--look-text-leading'] = `var(${of}-line-height, 1.6)`;
    style['--look-text-weight'] = `var(${of}-font-weight, 400)`;
    style['--look-text-tracking'] = `var(${of}-letter-spacing, normal)`;
  }
  return said.length === 0 ? { style } : { 'data-look': said.join(' '), style };
}
